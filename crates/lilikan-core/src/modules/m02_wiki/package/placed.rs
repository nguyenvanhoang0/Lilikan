//! Bản ghi con của gói Wiki: liên kết tên đi theo Doc, lượt đưa ý đi theo ý.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    super::lifecycle::resolve_profile_in,
    PROFILE_KIND,
    copies::child,
    records::{ADOPTION, CITATION, IDEA_KIND, Record, TEXT_LINK, unreadable},
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::{
        import::ImportLoadContext,
        package::{ExternalEndpoint, PackageSelection},
    },
};

const CONFIRMED: &str = "confirmed";
const REJECTED: &str = "rejected";
pub(super) const OUTSIDE: &str = "Endpoint is outside the selected scope";

/// Quyết định của tác giả ở một lần gắn của neo.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct TextLink {
    pub id: Uuid,
    /// Chép lại `id` lúc chụp. N1 chỉ đổi `id` khi Sao chép, nên khác nhau nghĩa là bản sao.
    pub origin_id: Uuid,
    pub doc_id: Uuid,
    pub context_id: Uuid,
    pub anchor_id: Uuid,
    pub binding_no: i64,
    /// Trống khi và chỉ khi tác giả đã từ chối chỗ này.
    pub profile_id: Option<Uuid>,
    pub name_id: Option<Uuid>,
    pub confirm_code: String,
    pub created_utc_ms: UtcMs,
}

/// Neo của phần ý đã đưa vào, kèm lần gắn đầu để N1 kiểm neo thuộc đúng Doc.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct SourceAnchor {
    pub anchor_id: Uuid,
    pub binding_no: i64,
    pub doc_id: Uuid,
}

/// Một lượt đưa ý vào hồ sơ.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Adoption {
    pub id: Uuid,
    /// Như `TextLink::origin_id`.
    pub origin_id: Uuid,
    pub idea_id: Uuid,
    pub profile_id: Uuid,
    pub context_id: Uuid,
    pub operation_id: Uuid,
    pub source_doc_id: Option<Uuid>,
    pub source_revision_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_anchor: Option<SourceAnchor>,
    pub adopted_utc_ms: UtcMs,
    /// Có giá trị khi tác giả đã gỡ lượt này. Khi nhập, trạng thái gỡ theo lựa chọn của hồ sơ chứ
    /// không theo ý, xem [`take_removals`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_utc_ms: Option<UtcMs>,
}

impl TextLink {
    pub(super) fn validate(&self) -> Result<(), AppError> {
        let confirmed = match self.confirm_code.as_str() {
            CONFIRMED => true,
            REJECTED => false,
            _ => return Err(unreadable("Unknown Wiki text link decision")),
        };
        if confirmed != self.profile_id.is_some()
            || (self.name_id.is_some() && !confirmed)
            || self.binding_no < 1
        {
            return Err(unreadable("Invalid Wiki text link"));
        }
        Ok(())
    }

    /// Trỏ hồ sơ và tên của bản sao. Tên nằm trong bản ghi hồ sơ nên đổi như `copies`.
    pub(super) fn remap(
        &mut self,
        db: &Connection,
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        let Some(original) = self.profile_id else {
            return Ok(());
        };
        let target = target_profile(db, ctx, original, self.id != self.origin_id)?;
        if target != original {
            self.profile_id = Some(target);
            self.name_id = self.name_id.map(|name| child(target, "name_id", name));
        }
        Ok(())
    }

    /// Hàng mà kho này nhận được: tên không còn ở máy thì để trống, liên kết vẫn còn.
    fn settled(&self, db: &Connection) -> Result<Self, AppError> {
        let mut row = self.clone();
        if let Some(name) = row.name_id
            && !exists(db, "SELECT 1 FROM wiki_names WHERE name_id=?1", name)?
        {
            row.name_id = None;
        }
        Ok(row)
    }

    /// Lấy bản gói thì thay hàng cùng liên kết hay cùng lần gắn: N1 đã đổi số lần gắn theo kho này, nên
    /// hàng cũ của chính liên kết đó có thể nằm ở số khác. Liên kết không có lần gắn ở máy được bỏ qua
    /// và báo cho N1 ghi `keep_local`.
    pub(super) fn load(
        &self,
        tx: &Transaction<'_>,
        ctx: Option<&ImportLoadContext>,
    ) -> Result<(), AppError> {
        if let Some(ctx) = ctx
            && ctx.takes_incoming(self.doc_id)
        {
            let bound = tx
                .prepare_cached(
                    "SELECT 1 FROM anchor_revisions b JOIN text_anchors a USING (anchor_id)
                     WHERE b.anchor_id=?1 AND b.binding_no=?2 AND a.doc_id=?3 AND a.context_id=?4",
                )?
                .exists(params![
                    self.anchor_id.as_bytes(),
                    self.binding_no,
                    self.doc_id.as_bytes(),
                    self.context_id.as_bytes()
                ])?;
            if !bound {
                ctx.skip_record(TEXT_LINK, self.id);
                return Ok(());
            }
            tx.prepare_cached(
                "DELETE FROM wiki_text_links
                 WHERE link_id=?3 OR (anchor_id=?1 AND binding_no=?2)",
            )?
            .execute(params![
                self.anchor_id.as_bytes(),
                self.binding_no,
                self.id.as_bytes()
            ])?;
        }
        if let Some(profile) = self.profile_id {
            keep_purged_row(tx, profile)?;
        }
        let row = self.settled(tx)?;
        tx.prepare_cached(
            "INSERT INTO wiki_text_links
                (link_id,profile_id,context_id,anchor_id,binding_no,name_id,confirm_code,created_utc_ms)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        )?
        .execute(params![
            row.id.as_bytes(),
            row.profile_id.as_ref().map(Uuid::as_bytes),
            row.context_id.as_bytes(),
            row.anchor_id.as_bytes(),
            row.binding_no,
            row.name_id.as_ref().map(Uuid::as_bytes),
            row.confirm_code,
            row.created_utc_ms
        ])?;
        Ok(())
    }

    pub(super) fn is_stored(&self, db: &Connection) -> Result<bool, AppError> {
        let stored = db
            .prepare_cached(&format!("{LINKS} WHERE l.link_id=?1"))?
            .query_row([self.id.as_bytes()], read_link)
            .optional()?;
        // Lượt chép đổi `id` mà giữ `origin_id`, còn kho chỉ có một ID.
        let mut expected = self.settled(db)?;
        expected.origin_id = expected.id;
        Ok(stored == Some(expected))
    }

    /// Hàng này đã có ở máy, theo ID hay theo lần gắn.
    pub(super) fn is_present(&self, db: &Connection) -> Result<bool, AppError> {
        Ok(db
            .prepare_cached(
                "SELECT 1 FROM wiki_text_links WHERE link_id=?1 OR (anchor_id=?2 AND binding_no=?3)",
            )?
            .exists(params![
                self.id.as_bytes(),
                self.anchor_id.as_bytes(),
                self.binding_no
            ])?)
    }
}

impl Adoption {
    pub(super) fn validate(&self) -> Result<(), AppError> {
        if self.source_doc_id.is_some() != self.source_revision_id.is_some() {
            return Err(unreadable("Incomplete Wiki adoption source"));
        }
        Ok(())
    }

    /// Bản sao cần `operation_id` riêng vì khóa đó duy nhất trong kho. Suy từ hai ID để lượt
    /// chạy tiếp và hậu kiểm ra cùng kết quả.
    pub(super) fn remap(
        &mut self,
        db: &Connection,
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        let copied = self.id != self.origin_id;
        self.profile_id = target_profile(db, ctx, self.profile_id, copied)?;
        if copied {
            self.operation_id = child(self.id, "operation_id", self.origin_id);
        }
        Ok(())
    }

    /// Giữ hay Lấy Doc của ý đều có thể làm revision hay neo của gói không vào kho. Khi đó
    /// phần thiếu để trống, nghĩa là «đưa vào từ cả ý».
    fn settled(&self, db: &Connection) -> Result<Self, AppError> {
        let mut row = self.clone();
        if let (Some(doc), Some(revision)) = (row.source_doc_id, row.source_revision_id)
            && !db
                .prepare_cached("SELECT 1 FROM doc_revisions WHERE doc_id=?1 AND revision_id=?2")?
                .exists(params![doc.as_bytes(), revision.as_bytes()])?
        {
            (row.source_doc_id, row.source_revision_id) = (None, None);
        }
        if let Some(anchor) = &row.source_anchor
            && !db
                .prepare_cached("SELECT 1 FROM text_anchors WHERE anchor_id=?1 AND doc_id=?2")?
                .exists(params![
                    anchor.anchor_id.as_bytes(),
                    anchor.doc_id.as_bytes()
                ])?
        {
            row.source_anchor = None;
        }
        Ok(row)
    }

    pub(super) fn load(
        &self,
        tx: &Transaction<'_>,
        ctx: Option<&ImportLoadContext>,
    ) -> Result<(), AppError> {
        let mut removed = self.removed_utc_ms;
        if ctx.is_some_and(|ctx| ctx.takes_incoming(self.idea_id)) {
            // Lấy ý của gói không được làm sống lại lượt đã gỡ ở máy.
            if let Some(local) = removal(tx, self.id)? {
                removed = local;
            }
            tx.prepare_cached(
                "DELETE FROM wiki_adoptions WHERE adoption_id=?1 OR operation_id=?2",
            )?
            .execute(params![self.id.as_bytes(), self.operation_id.as_bytes()])?;
        }
        keep_purged_row(tx, self.profile_id)?;
        let row = self.settled(tx)?;
        tx.prepare_cached(
            "INSERT INTO wiki_adoptions
                (adoption_id,idea_id,idea_kind,profile_id,context_id,operation_id,source_doc_id,
                 source_revision_id,source_anchor_id,adopted_utc_ms,removed_utc_ms)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        )?
        .execute(params![
            row.id.as_bytes(),
            row.idea_id.as_bytes(),
            IDEA_KIND,
            row.profile_id.as_bytes(),
            row.context_id.as_bytes(),
            row.operation_id.as_bytes(),
            row.source_doc_id.as_ref().map(Uuid::as_bytes),
            row.source_revision_id.as_ref().map(Uuid::as_bytes),
            row.source_anchor
                .as_ref()
                .map(|anchor| anchor.anchor_id.as_bytes()),
            row.adopted_utc_ms,
            removed
        ])?;
        Ok(())
    }

    /// So khi nhập. Khác mỗi trạng thái gỡ thì vẫn là giống, để lượt nhập hỏi ở hồ sơ, không ở ý.
    pub(super) fn is_stored(&self, db: &Connection) -> Result<bool, AppError> {
        self.matches(db, false)
    }

    /// Hậu kiểm dựng kho: trạng thái gỡ cũng phải đúng.
    pub(super) fn is_restored(&self, db: &Connection) -> Result<bool, AppError> {
        self.matches(db, true)
    }

    fn matches(&self, db: &Connection, with_removal: bool) -> Result<bool, AppError> {
        let stored = db
            .prepare_cached(&format!("{ADOPTIONS} WHERE w.adoption_id=?1"))?
            .query_row([self.id.as_bytes()], read_adoption)
            .optional()?;
        let mut expected = self.settled(db)?;
        expected.origin_id = expected.id;
        if !with_removal && let Some(stored) = &stored {
            expected.removed_utc_ms = stored.removed_utc_ms;
        }
        Ok(stored == Some(expected))
    }

    /// Hàng này đã có ở máy, theo ID hay theo thao tác.
    pub(super) fn is_present(&self, db: &Connection) -> Result<bool, AppError> {
        Ok(db
            .prepare_cached("SELECT 1 FROM wiki_adoptions WHERE adoption_id=?1 OR operation_id=?2")?
            .exists(params![self.id.as_bytes(), self.operation_id.as_bytes()])?)
    }
}

/// Trạng thái gỡ ở máy; `None` ngoài cùng khi máy chưa có lượt này.
fn removal(db: &Connection, adoption: Uuid) -> Result<Option<Option<UtcMs>>, AppError> {
    Ok(db
        .prepare_cached("SELECT removed_utc_ms FROM wiki_adoptions WHERE adoption_id=?1")?
        .query_row([adoption.as_bytes()], |row| row.get(0))
        .optional()?)
}

/// Lấy hồ sơ của gói thì lượt đưa ý đã có ở máy theo trạng thái gỡ của gói, cả khi giữ ý. Lượt
/// của hồ sơ đã gộp theo hồ sơ hiện hành, vì đó là hồ sơ tác giả thấy và chọn.
pub(super) fn take_removals(
    tx: &Transaction<'_>,
    replacements: &BTreeSet<Uuid>,
    ctx: &ImportLoadContext,
) -> Result<(), AppError> {
    if replacements.is_empty() {
        return Ok(());
    }
    for record in ctx.module_records() {
        if record["kind"] != ADOPTION {
            continue;
        }
        let Record::Adoption(item) = Record::decode(record)? else {
            continue;
        };
        if replacements.contains(&resolve_profile_in(tx, item.profile_id)?) {
            tx.prepare_cached("UPDATE wiki_adoptions SET removed_utc_ms=?2 WHERE adoption_id=?1")?
                .execute(params![item.id.as_bytes(), item.removed_utc_ms])?;
        }
    }
    Ok(())
}

/// Hồ sơ mà bản ghi phải trỏ tới. Chỉ bản sao mới theo hồ sơ được chép: chép riêng một hồ sơ
/// không được kéo liên kết của Doc cũ sang hồ sơ mới. Ngoại lệ khi máy không có hồ sơ gốc.
pub(super) fn target_profile(
    db: &Connection,
    ctx: &ImportLoadContext,
    original: Uuid,
    copied: bool,
) -> Result<Uuid, AppError> {
    let Some(target) = ctx.remapped_id(PROFILE_KIND, original) else {
        return Ok(original);
    };
    let here = "SELECT 1 FROM wiki_profiles WHERE profile_id=?1";
    Ok(if copied || !exists(db, here, original)? {
        target
    } else {
        original
    })
}

fn exists(db: &Connection, sql: &str, id: Uuid) -> Result<bool, AppError> {
    Ok(db.prepare_cached(sql)?.exists([id.as_bytes()])?)
}

/// Hồ sơ đã xóa vĩnh viễn ở máy có thể chỉ còn dòng sổ. Thêm hàng trống cho khóa ngoại như lúc
/// nạp lượt gộp; bên đọc coi quyết định trỏ tới đó là không còn.
fn keep_purged_row(tx: &Transaction<'_>, profile: Uuid) -> Result<(), AppError> {
    tx.prepare_cached(
        "INSERT INTO wiki_profiles (profile_id,title,created_utc_ms,updated_utc_ms)
         SELECT object_id,'',created_utc_ms,updated_utc_ms FROM objects
         WHERE object_id=?1 AND kind=?2 AND lifecycle='purged_stub'
         ON CONFLICT(profile_id) DO NOTHING",
    )?
    .execute(params![profile.as_bytes(), PROFILE_KIND])?;
    Ok(())
}

const LINKS: &str = "SELECT l.link_id,a.doc_id,l.context_id,l.anchor_id,l.binding_no,l.profile_id,
        l.name_id,l.confirm_code,l.created_utc_ms,c.scope_id,s.scope_kind='library'
     FROM wiki_text_links l JOIN text_anchors a ON a.anchor_id=l.anchor_id
     JOIN contexts c ON c.context_id=l.context_id JOIN scopes s ON s.scope_id=c.scope_id";

const ADOPTIONS: &str = "SELECT w.adoption_id,w.idea_id,w.profile_id,w.context_id,w.operation_id,
        w.source_doc_id,w.source_revision_id,w.source_anchor_id,a.doc_id,
        (SELECT min(b.binding_no) FROM anchor_revisions b WHERE b.anchor_id=a.anchor_id),
        w.adopted_utc_ms,c.scope_id,s.scope_kind='library',
        o.presence='present' AND o.lifecycle<>'purged_stub',w.removed_utc_ms
     FROM wiki_adoptions w JOIN objects o ON o.object_id=w.idea_id
     JOIN contexts c ON c.context_id=w.context_id JOIN scopes s ON s.scope_id=c.scope_id
     LEFT JOIN text_anchors a ON a.anchor_id=w.source_anchor_id";

pub(super) fn id_at(row: &Row<'_>, index: usize) -> rusqlite::Result<Uuid> {
    row.get(index).map(Uuid::from_bytes)
}

fn optional_id_at(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<Uuid>> {
    Ok(row.get::<_, Option<[u8; 16]>>(index)?.map(Uuid::from_bytes))
}

fn read_link(row: &Row<'_>) -> rusqlite::Result<TextLink> {
    let id = id_at(row, 0)?;
    Ok(TextLink {
        id,
        origin_id: id,
        doc_id: id_at(row, 1)?,
        context_id: id_at(row, 2)?,
        anchor_id: id_at(row, 3)?,
        binding_no: row.get(4)?,
        profile_id: optional_id_at(row, 5)?,
        name_id: optional_id_at(row, 6)?,
        confirm_code: row.get(7)?,
        created_utc_ms: row.get(8)?,
    })
}

fn read_adoption(row: &Row<'_>) -> rusqlite::Result<Adoption> {
    let id = id_at(row, 0)?;
    let source_anchor = match optional_id_at(row, 7)? {
        Some(anchor_id) => Some(SourceAnchor {
            anchor_id,
            doc_id: id_at(row, 8)?,
            binding_no: row.get(9)?,
        }),
        None => None,
    };
    Ok(Adoption {
        id,
        origin_id: id,
        idea_id: id_at(row, 1)?,
        profile_id: id_at(row, 2)?,
        context_id: id_at(row, 3)?,
        operation_id: id_at(row, 4)?,
        source_doc_id: optional_id_at(row, 5)?,
        source_revision_id: optional_id_at(row, 6)?,
        source_anchor,
        adopted_utc_ms: row.get(10)?,
        removed_utc_ms: row.get(14)?,
    })
}

/// Các hàng thuộc phạm vi đang chụp, trước khi biết hồ sơ đích có đi cùng gói không.
pub(super) struct Candidates {
    links: Vec<TextLink>,
    /// Lượt đưa ý, kèm việc ý có đi cùng gói không.
    adoptions: Vec<(Adoption, bool)>,
}

pub(super) struct Captured {
    pub links: Vec<TextLink>,
    pub adoptions: Vec<Adoption>,
}

impl Candidates {
    pub(super) fn read(db: &Connection, selection: &PackageSelection) -> Result<Self, AppError> {
        // Ngữ cảnh Thư viện luôn có trong gói. Ngữ cảnh của Truyện khác thì không được lộ ra.
        let visible = |scope: Uuid, library: bool| library || selection.contains_scope(scope);
        let mut links = Vec::new();
        let mut query = db.prepare(LINKS)?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let link = read_link(row)?;
            if visible(id_at(row, 9)?, row.get(10)?) && selection.contains_object(link.doc_id) {
                links.push(link);
            }
        }
        let mut adoptions = Vec::new();
        let mut query = db.prepare(ADOPTIONS)?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let item = read_adoption(row)?;
            let idea = row.get::<_, bool>(13)? && selection.contains_object(item.idea_id);
            if visible(id_at(row, 11)?, row.get(12)?)
                && (idea || selection.contains_object(item.profile_id))
            {
                adoptions.push((item, idea));
            }
        }
        Ok(Self { links, adoptions })
    }

    /// Đích hiện hành của hồ sơ Dùng chung đã gộp mà các hàng này trỏ tới. Chuyển hướng nằm ở
    /// bản ghi của đích, nên thiếu đích thì hồ sơ đã gộp sống lại ở kho nhận.
    pub(super) fn merged_into(
        &self,
        db: &Connection,
        selection: &PackageSelection,
        marked: impl Iterator<Item = Uuid>,
    ) -> Result<BTreeSet<Uuid>, AppError> {
        let links = self.links.iter().filter_map(|link| link.profile_id);
        let adoptions = self
            .adoptions
            .iter()
            .filter_map(|(item, idea)| idea.then_some(item.profile_id));
        let mut open: BTreeSet<_> = links
            .chain(adoptions)
            .chain(marked)
            .filter(|id| selection.contains_object(*id))
            .collect();
        let mut next = db.prepare_cached(
            "SELECT r.to_profile_id FROM wiki_redirects r
             JOIN objects o ON o.object_id=r.to_profile_id JOIN scopes s ON s.scope_id=o.owner_scope_id
             WHERE r.from_profile_id=?1 AND s.scope_kind='library'
               AND o.presence='present' AND o.lifecycle<>'purged_stub'",
        )?;
        let mut found = BTreeSet::new();
        while let Some(id) = open.pop_first() {
            let target = next
                .query_row([id.as_bytes()], |row| id_at(row, 0))
                .optional()?;
            if let Some(target) = target
                && found.insert(target)
            {
                open.insert(target);
            }
        }
        Ok(found)
    }

    /// Bỏ hàng thiếu ý hoặc hồ sơ ở gói và báo đúng đầu mút thiếu. Chỗ đã từ chối không trỏ hồ
    /// sơ nào nên luôn đi theo Doc.
    pub(super) fn settle(
        self,
        profiles: &BTreeSet<Uuid>,
        endpoints: &mut BTreeSet<ExternalEndpoint>,
    ) -> Captured {
        let mut present = |id: Uuid, kind: &str, found: bool| {
            if !found {
                endpoints.insert(ExternalEndpoint {
                    id,
                    kind: kind.to_owned(),
                    reason: OUTSIDE.to_owned(),
                });
            }
            found
        };
        let links = self
            .links
            .into_iter()
            .filter(|link| {
                link.profile_id
                    .is_none_or(|id| present(id, PROFILE_KIND, profiles.contains(&id)))
            })
            .collect();
        let adoptions = self
            .adoptions
            .into_iter()
            .filter_map(|(item, idea)| {
                let profile = profiles.contains(&item.profile_id);
                // Lượt đã gỡ không còn là nguồn, nên thiếu đầu mút thì bỏ mà không báo.
                if item.removed_utc_ms.is_some() && !(profile && idea) {
                    return None;
                }
                let profile = present(item.profile_id, PROFILE_KIND, profile);
                (present(item.idea_id, IDEA_KIND, idea) && profile).then_some(item)
            })
            .collect();
        Captured { links, adoptions }
    }
}

/// Đường dẫn của tham chiếu trong hai loại bản ghi. Hồ sơ không khai ở đây vì N1 đổi mọi đường
/// đã khai theo bản sao, kể cả ở bản ghi không được chép; xem `target_profile`.
pub(super) fn references(kind: &str) -> &'static [(&'static str, &'static str)] {
    match kind {
        TEXT_LINK => &[
            ("doc_id", "doc"),
            ("context_id", "context"),
            ("anchor_id", "text_anchor"),
        ],
        ADOPTION => &[
            ("idea_id", IDEA_KIND),
            ("context_id", "context"),
            ("source_doc_id", "doc"),
            ("source_revision_id", "doc_revision"),
            ("source_anchor.anchor_id", "text_anchor"),
            ("source_anchor.doc_id", "doc"),
        ],
        _ => &[],
    }
}

pub(super) fn anchors(
    kind: &str,
) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    match kind {
        TEXT_LINK => &[("", "anchor_id", "binding_no", "doc_id")],
        CITATION => &[("", "anchor_id", "binding_no", "doc_id")],
        ADOPTION => &[("source_anchor", "anchor_id", "binding_no", "doc_id")],
        _ => &[],
    }
}

//! Mỗi quyết định nhập chỉ xuất hiện một lần trong bản xem trước.

use uuid::Uuid;

/// Truyện ở kho đang dùng một mục chung.
#[derive(Debug, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ImportStory {
    /// ID ở kho.
    pub id: Uuid,
    /// Tên hiện tại.
    pub title: String,
}

/// Hạn chế sao chép đầu tiên theo thứ tự của phép nhập.
#[derive(Debug, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ImportCopyBlock {
    /// Loại cha bắt buộc.
    pub parent_kind: String,
    /// ID nguồn của cha.
    pub parent_id: Uuid,
    /// Tên cha trong gói nếu có.
    pub parent_title: Option<String>,
    /// Khóa lý do của codec hoặc Lưu trữ.
    pub reason_key: String,
}

/// Số mục của một loại trong gói so với kho.
#[derive(Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ImportKindCount {
    /// Loại mục ở nguồn.
    pub kind: String,
    /// Chưa có ở kho.
    pub new: usize,
    /// Giống hệt, dùng lại.
    pub same: usize,
    /// Khác nội dung, cần chọn.
    pub different: usize,
    /// Trùng định danh phiên bản nhưng khác nội dung.
    pub collides: usize,
}

/// Mục cần quyết định hoặc phải giữ vì trùng định danh.
#[derive(Debug, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ImportItem {
    /// Khóa gửi cho phép nhập.
    pub id: Uuid,
    /// Loại mục ở nguồn.
    pub kind: String,
    /// Tên từ gói, không tự đặt nhãn.
    pub title: Option<String>,
    /// Số chương đang hiển thị ở kho. Bản dịch mang số của Chương nó thuộc về.
    #[ts(type = "number | null")]
    pub chapter_no: Option<i64>,
    /// Ngôn ngữ của bản dịch, chỉ có khi mục là bản dịch của một Chương, để phân biệt với chính Chương đó.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub language_tag: Option<String>,
    /// Mục này giống hệt, chỉ phải chọn khi một trong các mục nêu ở đây được Sao chép, vì nó
    /// trỏ vào phần được chép. Lựa chọn sẵn là giữ bản máy. Trống khi chính mục này đã khác.
    pub pulled_by: Vec<Uuid>,
    /// Các Truyện tham chiếu tại kho.
    pub using_stories: Vec<ImportStory>,
    /// Không được thay phiên bản trùng ID khác nội dung.
    pub identity_conflict: bool,
    /// Mốc sửa ở kho nếu biết.
    #[ts(type = "number | null")]
    pub local_utc_ms: Option<i64>,
    /// Mốc sửa ở gói nếu biết.
    #[ts(type = "number | null")]
    pub incoming_utc_ms: Option<i64>,
    /// Cha phải được sao chép cùng.
    pub copy_blocked: Option<ImportCopyBlock>,
    /// Mọi dòng lệch đều có thể lấy từ gói.
    pub take_incoming_allowed: bool,
    /// Khóa lý do của codec, hoặc `doc_moved`, `chapter_structure`, `identity_conflict`,
    /// `field_conflict` của N1. Luôn có khi `take_incoming_allowed` là `false`.
    pub take_incoming_blocked: Option<String>,
    /// Phần khác nhau mà Lấy bản gói không đổi: `placement`, `language`, và `same_language` khi
    /// bản gốc với bản dịch ở kho đang cùng ngôn ngữ.
    pub kept_local: Vec<String>,
    /// Các Doc cần giữ để hết khác biệt.
    pub settled_by_keeping: Vec<Uuid>,
}

/// Một mục lượt nhập chưa xử lý, đã gom mọi bản ghi của mục. Mục tác giả chọn giữ thì không kể.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ImportLeftover {
    /// Loại mục ở nguồn.
    pub kind: String,
    /// ID trong gói, cùng khóa với mục ở bản xem trước.
    pub id: Uuid,
    /// Tên ở máy, kể cả khi mục đã cất vào Lưu trữ. Trống khi chưa đặt tên hoặc không đọc được.
    pub title: Option<String>,
    /// Số chương ở máy; Chương ở Lưu trữ thì như lúc chưa cất.
    #[ts(type = "number | null")]
    pub chapter_no: Option<i64>,
    /// Tên Truyện chứa mục.
    pub story_title: Option<String>,
    /// `identity` khi trùng định danh khác nội dung, còn lại `conflict.state`.
    pub reason: String,
}

use super::{
    ImportComparison, ImportConflict, ImportCopyRestriction, ImportLocalState, ImportMatch,
    RestoreCodecRegistry,
    reconcile::{
        ImportRows, Reconciliation, is_translation,
        metadata::{CHAPTER_STRUCTURE, DOC_MOVED, FIELD_CONFLICT, IDENTITY, MetadataChange},
    },
    records::{CompareRows, Match, is_config_kind},
};
use crate::{
    common::{error::AppError, language::same_language},
    foundation::n1_vault::{
        object_registry::read_object,
        package::{IncomingSupport, PackageScope, RestoreCodec, identity::record_uuid as uuid},
    },
    foundation::n2_library::chapter_no_sql,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Dữ liệu hiển thị mà chỉ codec chủ sở hữu mới đọc được.
#[derive(Default)]
pub struct ImportMetadata {
    /// Mã trường của mục, dùng để gắn xung đột. Bỏ trống nếu codec chỉ báo theo lô.
    pub field_codes: Option<BTreeSet<String>>,
    /// Tên ở nguồn.
    pub title: Option<String>,
    /// Mốc sửa trong kho.
    pub local_utc_ms: Option<i64>,
    /// Mốc sửa trong gói.
    pub incoming_utc_ms: Option<i64>,
}

#[derive(Default)]
pub(super) struct Summary {
    pub(super) story_title: Option<String>,
    pub(super) new_count: usize,
    pub(super) same_count: usize,
    pub(super) kind_counts: Vec<ImportKindCount>,
    pub(super) items: Vec<ImportItem>,
    pub(super) pulled_items: Vec<ImportItem>,
    pub(super) story_copy_blocked: Option<ImportCopyBlock>,
}

#[derive(Default)]
struct Difference {
    identity: bool,
    field_conflict: bool,
    /// Khóa lý do đầu tiên. Có thì không lấy được bản gói.
    blocked: Option<&'static str>,
    times: Option<(i64, i64)>,
    /// Khác vị trí, bản chính hoặc nhãn tiến độ.
    place: bool,
    placement: bool,
    language: bool,
    same_language: bool,
}

impl Difference {
    fn restrict(&mut self, support: &IncomingSupport) {
        match support {
            IncomingSupport::Allowed => {}
            IncomingSupport::Unsupported => self.block(FIELD_CONFLICT),
            // Lý do của codec nói rõ hơn mã chung.
            IncomingSupport::Blocked { reason_key, .. } => self.blocked = Some(reason_key),
        }
    }

    fn block(&mut self, reason: &'static str) {
        self.blocked.get_or_insert(reason);
    }

    fn differ(&mut self, change: MetadataChange) {
        match change {
            // Phần nhận được đã ghi ở `ItemMetadata`, xem trước không tự tính lại.
            MetadataChange::Own {
                language,
                placement,
                ..
            } => {
                self.language |= language;
                self.place |= placement;
                self.placement |= placement;
            }
            MetadataChange::Placement => {
                self.place = true;
                self.placement = true;
            }
            MetadataChange::MainVersion | MetadataChange::Label => self.place = true,
            MetadataChange::NewLabel | MetadataChange::Untitled | MetadataChange::Role => {}
            MetadataChange::Fixed(reason) => self.block(reason),
        }
    }

    /// Vì sao không lấy được bản gói. `lock` là lý do của cả mục, `has_offer` là mục có phần để nhận, cả hai
    /// theo phép nhập.
    fn reason(&self, lock: Option<&'static str>, has_offer: bool) -> Option<&'static str> {
        if self.identity {
            return Some(IDENTITY);
        }
        lock.or(self.blocked)
            .or(self.field_conflict.then_some(FIELD_CONFLICT))
            // Chỉ khác chỗ đứng hay nhãn thì Lấy bản gói không đổi được gì.
            .or((self.place && !has_offer).then_some(CHAPTER_STRUCTURE))
    }

    fn kept_local(&self) -> Vec<String> {
        [
            (self.placement, "placement"),
            (self.language, "language"),
            (self.same_language, "same_language"),
        ]
        .into_iter()
        .filter(|(kept, _)| *kept)
        .map(|(_, code)| code.to_owned())
        .collect()
    }
}

type Changes = BTreeMap<Uuid, Difference>;
type Roots<'a> = BTreeMap<Uuid, (&'a str, &'a Value, Option<&'a dyn RestoreCodec>)>;

pub(super) struct PreviewRows<'a> {
    pub(super) rows: ImportRows<'a>,
    pub(super) scope: PackageScope,
    pub(super) matches: &'a [ImportMatch],
    pub(super) restrictions: &'a [ImportCopyRestriction],
    pub(super) conflicts: &'a [ImportConflict],
    pub(super) blocked_children: BTreeMap<Uuid, IncomingSupport>,
}

fn title(row: &Value) -> Option<String> {
    row["title"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

// Cùng thứ tự với N2 read_chapters. Đếm trên toàn ngữ cảnh trước khi lọc mục lệch. `archived` là
// Chương ở Lưu trữ vẫn được đếm, như lúc nó chưa cất.
pub(super) fn chapter_order(
    db: &Connection,
    context: Uuid,
    archived: Option<Uuid>,
) -> Result<Vec<(Uuid, Option<i64>)>, AppError> {
    let mut stmt=db.prepare_cached(concat!(
        "SELECT c.chapter_id, ", chapter_no_sql!("(SELECT scope_id FROM contexts WHERE context_id = ?1)"), "
         FROM chapter_placements p JOIN chapters c USING(chapter_id)
         JOIN chapter_kinds k ON k.story_id=c.story_id AND k.kind_id=c.kind_id
         JOIN objects o ON o.object_id=c.chapter_id
         LEFT JOIN volumes v ON v.volume_id=p.volume_id LEFT JOIN objects vo ON vo.object_id=v.volume_id
         WHERE p.context_id=?1 AND (c.chapter_id IS ?2 OR (c.detached=0 AND o.lifecycle='active' AND o.presence='present'
          AND (p.volume_id IS NULL OR (v.detached=0 AND vo.lifecycle='active' AND vo.presence='present'))))
         WINDOW story AS (ORDER BY p.sort_key,c.chapter_id), kind AS (PARTITION BY c.kind_id ORDER BY p.sort_key,c.chapter_id)
         ORDER BY p.sort_key,c.chapter_id"))?;
    Ok(stmt
        .query_map(
            params![context.as_bytes(), archived.as_ref().map(Uuid::as_bytes)],
            |r| Ok((Uuid::from_bytes(r.get(0)?), r.get(1)?)),
        )?
        .collect::<Result<_, _>>()?)
}

fn working_times(
    db: &Connection,
    head: &Value,
    revisions: &BTreeMap<Uuid, &Value>,
) -> Result<Option<(i64, i64, bool)>, AppError> {
    let Some((doc, ctx)) = uuid(head, "doc_id").zip(uuid(head, "context_id")) else {
        return Ok(None);
    };
    let Some(rev) = uuid(head, "working_revision_id").and_then(|id| revisions.get(&id)) else {
        return Ok(None);
    };
    let Some(time) = rev["saved_utc_ms"].as_i64() else {
        return Ok(None);
    };
    Ok(db.prepare_cached("SELECT r.saved_utc_ms,r.content_key FROM doc_heads h JOIN doc_revisions r ON r.revision_id=h.working_revision_id WHERE h.doc_id=?1 AND h.context_id=?2")?
        .query_row([doc.as_bytes(),ctx.as_bytes()],|r|Ok((r.get(0)?,time,rev["content_key"]!=r.get::<_,String>(1)?))).optional()?)
}

// Giữ cùng thứ tự với apply_record: dùng lại trước, rồi mới xét đầu Doc
// và cấu hình. Dòng mới thông thường không tạo câu hỏi cho cha đã có.
fn core_changes(
    db: &Connection,
    plan: &Reconciliation<'_>,
    probe: &mut CompareRows,
    rows: &[Value],
    owner: &impl Fn(Uuid) -> Uuid,
) -> Result<Changes, AppError> {
    let revisions = rows
        .iter()
        .filter(|r| r["kind"] == "doc_revision")
        .filter_map(|r| Some((uuid(r, "id")?, r)))
        .collect();
    let mut changes = Changes::new();
    for &(id, _) in plan.empty_incoming_kit_targets() {
        changes.entry(id).or_default();
    }
    for row in rows {
        let kind = row["kind"].as_str().unwrap_or_default();
        let Some(id) = plan.row_item(row) else {
            continue;
        };
        if plan.is_purged_config_owner(row)
            || plan.is_removed_chapter(db, row)?
            || plan.targets_local_library(row)
            || row["presence"] == "outside_package"
        {
            continue;
        }
        let mapped = plan.remap(row);
        let state = probe.compare(db, &mapped)?.state;
        if state == Match::Same && plan.has_other_label(db, row, &mapped)? {
            changes.entry(id).or_default();
            continue;
        }
        if state == Match::Same {
            if plan.kit_divergence(row).is_some_and(|(_, d)| {
                !d.has_row_change
                    && (d.incoming_active.is_empty()
                        || uuid(row, "apply_id").is_some_and(|a| d.incoming_active.contains(&a)))
            }) {
                changes.entry(id).or_default();
            }
            continue;
        }
        if plan.identity_conflict(row) {
            changes.entry(id).or_default().identity = true;
            continue;
        }
        if let Some(metadata) = plan.metadata(row) {
            if !metadata.settled && metadata.change != MetadataChange::NewLabel {
                changes.entry(id).or_default().differ(metadata.change);
            }
            continue;
        }
        if plan
            .reused_working_target(db, probe, row, &mapped)?
            .is_some()
        {
            continue;
        }
        if let Some(d) = plan.changed_document(row).filter(|_| kind != "doc") {
            if plan.is_settled_document(d) {
                continue;
            }
            let diff = changes.entry(id).or_default();
            if plan.moved_docs.contains(&d) {
                diff.block(DOC_MOVED);
            } else if kind == "chapter_doc" && state == Match::Different {
                diff.block(CHAPTER_STRUCTURE);
            }
            if kind == "doc_head"
                && let Some((local, incoming, true)) = working_times(db, &mapped, &revisions)?
            {
                diff.times = Some((local, incoming));
            }
        } else if plan.bindings.covers(row) {
            continue;
        } else if state == Match::New
            && let Some(d) = plan.missing_reused_revision_dependency(db, row)?
        {
            if !plan.is_settled_document(d) {
                changes.entry(owner(d)).or_default().block(FIELD_CONFLICT);
            }
        } else if state == Match::Different || plan.existing_config_owner(row).is_some() {
            let diff = changes.entry(id).or_default();
            if !is_config_kind(kind) {
                diff.block(if kind == "chapter_doc" {
                    CHAPTER_STRUCTURE
                } else {
                    FIELD_CONFLICT
                });
            }
        }
    }
    for (chapter, settled) in plan.chapter_drafts() {
        if settled {
            changes.remove(&chapter);
        } else {
            changes.entry(chapter).or_default();
        }
    }
    Ok(changes)
}

impl PreviewRows<'_> {
    /// Liên kết dịch trong gói nối hai bài mà ở kho đang cùng ngôn ngữ (P-G24 đổi được từng bên).
    /// Vẫn nhận liên kết, chỉ đánh dấu vì ngôn ngữ giữ như kho.
    fn mark_same_language(
        &self,
        db: &Connection,
        codecs: &RestoreCodecRegistry<'_>,
        owner: &impl Fn(Uuid) -> Uuid,
        changes: &mut Changes,
    ) -> Result<(), AppError> {
        let mut local = db.prepare_cached("SELECT language_tag FROM docs WHERE doc_id = ?1")?;
        let mut language = |doc: Uuid| -> Result<Option<String>, AppError> {
            let stored = local
                .query_row([doc.as_bytes()], |row| row.get::<_, String>(0))
                .optional()?;
            Ok(stored.or_else(|| {
                let row = self
                    .rows
                    .core
                    .iter()
                    .find(|row| row["kind"] == "doc" && uuid(row, "id") == Some(doc))?;
                row["language_tag"].as_str().map(str::to_owned)
            }))
        };
        for (name, records) in self.rows.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for (translated, source) in records.iter().filter_map(|row| codec.language_pair(row)) {
                if let Some(diff) = changes.get_mut(&owner(translated))
                    && let Some((left, right)) = language(translated)?.zip(language(source)?)
                {
                    diff.same_language |= same_language(&left, &right);
                }
            }
        }
        Ok(())
    }

    pub(super) fn summarize(
        self,
        db: &Connection,
        plan: &Reconciliation<'_>,
        probe: &mut CompareRows,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<Summary, AppError> {
        let rows = self.rows.core;
        let mut summary = Summary::default();
        let mut owners = BTreeMap::new();
        let mut order = BTreeMap::new();
        let mut contexts = BTreeSet::new();
        for row in rows {
            // Bản dịch là một mục riêng, không thuộc mục của Chương.
            if row["kind"] == "chapter_doc"
                && !is_translation(row)
                && let Some((doc, chapter)) = uuid(row, "doc_id").zip(uuid(row, "chapter_id"))
            {
                owners.insert(doc, chapter);
            }
            if row["kind"] == "chapter_placement"
                && let Some(ctx) = uuid(row, "context_id")
                && contexts.insert(ctx)
            {
                for (rank, (id, no)) in chapter_order(db, ctx, None)?.into_iter().enumerate() {
                    order.entry(id).or_insert((rank, no));
                }
            }
        }
        let owner = |id| owners.get(&id).copied().unwrap_or(id);
        let mut changes = core_changes(db, plan, probe, rows, &owner)?;
        let mut roots = Roots::new();
        for row in rows {
            let kind = row["kind"].as_str().unwrap_or_default();
            if matches!(kind, "story" | "volume" | "chapter" | "doc" | "asset")
                && let Some(id) = uuid(row, "id")
                && owner(id) == id
                && !plan.drops_chapter(row)
            {
                if self.scope == PackageScope::Story(id) {
                    summary.story_title = title(row)
                }
                roots.insert(id, (kind, row, None));
            }
        }
        let mut metadata = BTreeMap::new();
        for (name, records) in self.rows.modules {
            let fields = self
                .conflicts
                .iter()
                .filter(|f| f.module == *name)
                .map(|f| f.field_code.as_str())
                .collect::<BTreeSet<_>>();
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for row in records {
                let Some(id) = uuid(row, "id") else { continue };
                let kind = row["kind"].as_str().unwrap_or_default();
                let parent = plan.child_parent(kind, id);
                let independent = plan.independent_module_item(kind, id);
                if independent {
                    roots.insert(id, (kind, row, Some(codec)));
                    if matches!(
                        plan.module_comparison(id),
                        Some(ImportComparison::Different | ImportComparison::LegacyDifference)
                    ) {
                        let support = codec.supports_incoming(db, row, records)?;
                        changes.entry(id).or_default().restrict(&support);
                    }
                }
                if !fields.is_empty() {
                    let info = codec.preview_metadata(db, row)?;
                    // Mã trường chỉ duy nhất trong một phạm vi. Để codec ánh xạ
                    // Thư viện và so đúng định nghĩa của chính bản ghi này.
                    if let Some(codes) = &info.field_codes
                        && (!codes.iter().any(|code| fields.contains(code.as_str()))
                            || codec
                                .check_conflicts(db, std::slice::from_ref(row))?
                                .is_empty())
                    {
                        continue;
                    }
                    if independent {
                        metadata.insert(id, info);
                    }
                    let target = parent
                        .map(|(_, id)| id)
                        .or(independent.then_some(id))
                        .or_else(|| uuid(row, "owner_scope_id"));
                    if let Some(target) = target {
                        changes.entry(owner(target)).or_default().field_conflict = true;
                    }
                }
            }
        }
        let mut matched = BTreeMap::new();
        let mut settled = BTreeMap::<Uuid, BTreeSet<Uuid>>::new();
        for m in self.matches.iter().filter(|m| m.kind != "doc_revision") {
            if m.conflict.is_some() {
                let diff = changes.entry(owner(m.id)).or_default();
                if let Some(support) = self.blocked_children.get(&m.id) {
                    diff.restrict(support);
                }
            }
            if !m.settled_by_keeping.is_empty() {
                settled
                    .entry(owner(m.id))
                    .or_default()
                    .extend(&m.settled_by_keeping);
            }
            matched.insert(m.id, m);
        }
        self.mark_same_language(db, codecs, &owner, &mut changes)?;
        let mut restrictions = BTreeMap::new();
        for r in self.restrictions {
            restrictions.entry(owner(r.source_id)).or_insert(r);
        }
        // Cha có thể là chính mục đang xét hoặc không nằm trong danh sách lệch.
        let block = |id: Uuid, own: Option<&String>| -> Result<Option<ImportCopyBlock>, AppError> {
            let Some(r) = restrictions.get(&id) else {
                return Ok(None);
            };
            let parent_title = match roots.get(&r.parent_id) {
                _ if r.parent_id == id => own.cloned(),
                Some((_, parent, Some(codec))) => codec.preview_metadata(db, parent)?.title,
                Some((_, parent, None)) => title(parent),
                None => None,
            };
            Ok(Some(ImportCopyBlock {
                parent_id: r.parent_id,
                parent_kind: r.parent_kind.clone(),
                reason_key: r.reason_key.clone(),
                parent_title: parent_title.filter(|s| !s.is_empty()),
            }))
        };
        // Truyện giống hệt không thành một mục, nên lý do chặn sao chép cả Truyện báo riêng.
        if let PackageScope::Story(id) = self.scope {
            summary.story_copy_blocked = block(id, summary.story_title.as_ref())?;
        }
        let mut pulled = self.pulled(db, plan, codecs, &roots, &changes, &owner, |id| {
            restrictions.contains_key(&id)
        })?;
        let mut counts = BTreeMap::<&str, ImportKindCount>::new();
        let mut story_query = db.prepare_cached("SELECT title FROM stories WHERE story_id=?1")?;
        for (&id, &(kind, row, codec)) in &roots {
            let state = read_object(db, id)?.and_then(|obj| obj.import_state());
            if state == Some(ImportLocalState::Purged) {
                continue;
            }
            let diff = changes.remove(&id);
            let count = counts.entry(kind).or_insert_with(|| ImportKindCount {
                kind: kind.to_owned(),
                new: 0,
                same: 0,
                different: 0,
                collides: 0,
            });
            // Một dòng giữ chỗ chưa có thân để so. Chỉ xung đột kiểu trường
            // hoặc định danh có thể cần báo ngay cả khi đích chưa có mục.
            // Chương mà kho đang giữ bài ở dạng bản thảo thì không mới, phải hỏi.
            if (state != Some(ImportLocalState::Present) || plan.unfinished_object(id))
                && !plan.is_chapter_draft(id)
                && !diff
                    .as_ref()
                    .is_some_and(|d| d.identity || d.field_conflict)
            {
                summary.new_count += 1;
                count.new += 1;
                continue;
            }
            let mut pulled_by = Vec::new();
            let diff = if let Some(diff) = diff {
                if diff.identity {
                    count.collides += 1;
                } else {
                    count.different += 1;
                }
                diff
            } else {
                // Mục bị kéo vẫn giống hệt nên đếm như mọi mục giống hệt.
                summary.same_count += 1;
                count.same += 1;
                let Some((by, support)) = pulled.remove(&id) else {
                    continue;
                };
                pulled_by.extend(by);
                let mut diff = Difference::default();
                diff.restrict(&support);
                diff
            };
            let meta = if let Some(info) = metadata.remove(&id) {
                info
            } else if let Some(codec) = codec {
                codec.preview_metadata(db, row)?
            } else {
                ImportMetadata {
                    title: title(row),
                    field_codes: None,
                    local_utc_ms: diff.times.map(|t| t.0),
                    incoming_utc_ms: diff.times.map(|t| t.1),
                }
            };
            let mut using_stories = Vec::new();
            let settled_by_keeping = settled
                .remove(&id)
                .unwrap_or_default()
                .into_iter()
                .collect();
            if let Some(m) = matched.get(&id) {
                for &story in &m.using_stories {
                    using_stories.push(ImportStory {
                        id: story,
                        title: story_query.query_row([story.as_bytes()], |r| r.get(0))?,
                    });
                }
            }
            let copy_blocked = block(id, meta.title.as_ref())?;
            let reason = diff.reason(plan.lock_reason(id), plan.has_offer(id));
            let chapter = plan.translated_chapter(id);
            let list = if pulled_by.is_empty() {
                &mut summary.items
            } else {
                &mut summary.pulled_items
            };
            list.push(ImportItem {
                id,
                pulled_by,
                kind: kind.into(),
                title: meta.title.filter(|s| !s.is_empty()),
                chapter_no: order.get(&chapter.unwrap_or(id)).and_then(|t| t.1),
                language_tag: chapter.and(row["language_tag"].as_str()).map(str::to_owned),
                local_utc_ms: meta.local_utc_ms,
                incoming_utc_ms: meta.incoming_utc_ms,
                using_stories,
                settled_by_keeping,
                identity_conflict: diff.identity,
                take_incoming_allowed: reason.is_none(),
                take_incoming_blocked: reason.map(str::to_owned),
                kept_local: diff.kept_local(),
                copy_blocked,
            });
        }
        summary.kind_counts = counts.into_values().collect();
        for list in [&mut summary.items, &mut summary.pulled_items] {
            list.sort_by(|a, b| {
                let rank = |i: &ImportItem| {
                    let place = plan.translated_chapter(i.id).unwrap_or(i.id);
                    order.get(&place).map_or(usize::MAX, |t| t.0)
                };
                rank(a)
                    .cmp(&rank(b))
                    .then_with(|| a.kind.cmp(&b.kind))
                    .then_with(|| a.title.cmp(&b.title))
            });
        }
        Ok(summary)
    }

    /// Mục giống hệt mà việc Sao chép một mục trong danh sách sẽ bắt phải chọn, kèm các mục kéo
    /// nó. Mục bị kéo cũng có thể được Sao chép, nên xét tiếp từ nó.
    #[expect(
        clippy::too_many_arguments,
        reason = "dùng lại các bảng của một lượt tóm tắt"
    )]
    fn pulled(
        &self,
        db: &Connection,
        plan: &Reconciliation<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        roots: &Roots<'_>,
        changes: &Changes,
        owner: &impl Fn(Uuid) -> Uuid,
        copy_blocked: impl Fn(Uuid) -> bool,
    ) -> Result<BTreeMap<Uuid, (BTreeSet<Uuid>, IncomingSupport)>, AppError> {
        let mut pulled = BTreeMap::<Uuid, (BTreeSet<Uuid>, IncomingSupport)>::new();
        let present = |id| -> Result<bool, AppError> {
            Ok(!plan.unfinished_object(id)
                && read_object(db, id)?.and_then(|object| object.import_state())
                    == Some(ImportLocalState::Present))
        };
        let mut pending = Vec::new();
        for &id in changes.keys().filter(|id| roots.contains_key(id)) {
            if present(id)? {
                pending.push(id);
            }
        }
        if pending.is_empty() || self.rows.modules.is_empty() {
            return Ok(pulled);
        }
        let pulls = plan.copy_pulls(self.rows, codecs)?;
        let mut members = BTreeMap::<Uuid, Vec<(&dyn RestoreCodec, &Value, &[Value])>>::new();
        for (name, records) in self.rows.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                if let Some((kind, id)) = record["kind"].as_str().zip(uuid(record, "id")) {
                    let item = plan.child_parent(kind, id).map_or(id, |(_, parent)| parent);
                    let group = members.entry(owner(item)).or_default();
                    group.push((codec, record, records));
                }
            }
        }
        // Lấy bản gói của mục bị kéo cũng là thay bản ghi, nên codec phải cho phép.
        let support = |item: Uuid| -> Result<IncomingSupport, AppError> {
            for &(codec, record, records) in members.get(&item).into_iter().flatten() {
                let support = codec.supports_incoming(db, record, records)?;
                if support != IncomingSupport::Allowed {
                    return Ok(support);
                }
            }
            Ok(IncomingSupport::Allowed)
        };
        while let Some(source) = pending.pop() {
            if copy_blocked(source) {
                continue;
            }
            for item in pulls.pulled(source).into_iter().map(owner) {
                if item == source || changes.contains_key(&item) || !roots.contains_key(&item) {
                    continue;
                }
                if let Some((by, _)) = pulled.get_mut(&item) {
                    by.insert(source);
                } else if present(item)? {
                    pulled.insert(item, (BTreeSet::from([source]), support(item)?));
                    pending.push(item);
                }
            }
        }
        Ok(pulled)
    }
}

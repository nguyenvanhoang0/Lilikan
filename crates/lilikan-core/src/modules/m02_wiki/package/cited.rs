//! Bản ghi nguồn của hồ sơ trong gói Wiki. Bản ghi không khai cha: nguồn đi theo **hồ sơ**, nên
//! codec tự quyết nạp hay bỏ theo hồ sơ rồi báo N1 phần bỏ.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    PROFILE_KIND,
    copies::child,
    load,
    records::{CITATION, unreadable},
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        import::ImportLoadContext,
        package::{ExternalEndpoint, PackageSelection},
    },
};

const OUTSIDE: &str = "Endpoint is outside the selected scope";

/// Một hàng `wiki_citations` trỏ vào bản văn.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Citation {
    pub id: Uuid,
    /// Phạm vi của hồ sơ, để N1 cấp ID mới khi Sao chép cả Truyện.
    pub owner_scope_id: Uuid,
    pub profile_id: Uuid,
    pub attribute_id: Option<Uuid>,
    pub doc_id: Uuid,
    /// Chép lại `doc_id` lúc chụp. N1 không đổi trường này, nên khác nhau nghĩa là Doc được chép.
    pub origin_doc_id: Uuid,
    pub anchor_id: Uuid,
    pub binding_no: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Khóa ở kho khi khác `id`: chỉ chép hồ sơ thì N1 không cấp ID mới cho nguồn.
    #[serde(skip)]
    row_id: Option<Uuid>,
}

impl Citation {
    pub(super) fn validate(&self) -> Result<(), AppError> {
        if self.binding_no < 1 {
            return Err(unreadable("Invalid Wiki citation"));
        }
        Ok(())
    }

    /// Trường nằm trong bản ghi hồ sơ nên đổi ID như `copies`. Lượt nạp và hậu kiểm cùng gọi.
    pub(super) fn remap(&mut self, ctx: &ImportLoadContext) {
        if ctx.copy_origin(self.profile_id).is_none() {
            return;
        }
        self.attribute_id = self
            .attribute_id
            .map(|field| child(self.profile_id, "attribute_id", field));
        // `copy_origin` có khi N1 đã cấp ID mới, tức là cả Truyện được chép.
        if ctx.copy_origin(self.id).is_none() {
            self.row_id = Some(child(self.profile_id, "citation_id", self.id));
        }
    }

    fn row_id(&self) -> Uuid {
        self.row_id.unwrap_or(self.id)
    }

    /// Nguồn này có vào kho trong lượt nhập không. `profiles` là hồ sơ mà bản của gói đang có mặt
    /// ở máy sau lượt này: mới, được Lấy, được chép, hoặc vốn đã giống.
    fn accepted(
        &self,
        db: &Connection,
        ctx: &ImportLoadContext,
        profiles: &BTreeSet<Uuid>,
    ) -> Result<bool, AppError> {
        // Hồ sơ Dùng chung giữ nguyên khi chép Truyện: thêm nguồn trỏ Chương của bản sao thì mỗi
        // lần chép lại có một loạt nguồn trùng chữ.
        let doc_copied = self.doc_id != self.origin_doc_id;
        if !profiles.contains(&self.profile_id)
            || (doc_copied && ctx.copy_origin(self.profile_id).is_none())
        {
            return Ok(false);
        }
        // Giữ Chương của máy thì neo của gói có thể không vào kho.
        let bound = db
            .prepare_cached(
                "SELECT 1 FROM anchor_revisions b JOIN text_anchors a USING (anchor_id)
                 WHERE b.anchor_id=?1 AND b.binding_no=?2 AND a.doc_id=?3",
            )?
            .exists(params![
                self.anchor_id.as_bytes(),
                self.binding_no,
                self.doc_id.as_bytes()
            ])?;
        let stored = db
            .prepare_cached("SELECT 1 FROM wiki_citations WHERE citation_id=?1")?
            .exists([self.row_id().as_bytes()])?;
        Ok(bound && !stored)
    }

    pub(super) fn is_stored(&self, db: &Connection) -> Result<bool, AppError> {
        let stored = db
            .prepare_cached(&format!("{CITATIONS} AND c.citation_id=?1"))?
            .query_row([self.row_id().as_bytes()], read)
            .optional()?;
        let expected = Self {
            id: self.row_id(),
            origin_doc_id: self.doc_id,
            row_id: None,
            ..self.clone()
        };
        Ok(stored == Some(expected))
    }

    fn insert(&self, tx: &Transaction<'_>) -> Result<(), AppError> {
        let owned = tx
            .prepare_cached(
                "INSERT INTO wiki_citations
                    (citation_id,profile_id,attribute_id,doc_id,anchor_id,binding_no,note)
                 SELECT ?1,?2,?3,?4,?5,?6,?7 WHERE ?3 IS NULL OR EXISTS
                    (SELECT 1 FROM wiki_attributes WHERE attribute_id=?3 AND profile_id=?2)",
            )?
            .execute(params![
                self.row_id().as_bytes(),
                self.profile_id.as_bytes(),
                self.attribute_id.as_ref().map(Uuid::as_bytes),
                self.doc_id.as_bytes(),
                self.anchor_id.as_bytes(),
                self.binding_no,
                self.note
            ])?;
        if owned == 0 {
            return Err(unreadable("Wiki citation field is outside its profile"));
        }
        Ok(())
    }
}

/// Nạp mọi nguồn của lô, sau hồ sơ và trường. `loaded` là các hồ sơ vừa ghi trong lô.
pub(super) fn load_all<'r>(
    tx: &Transaction<'_>,
    citations: impl Iterator<Item = &'r Citation>,
    ctx: Option<&ImportLoadContext>,
    loaded: &[Uuid],
) -> Result<(), AppError> {
    let mut present: BTreeSet<Uuid> = loaded.iter().copied().collect();
    let mut asked = BTreeMap::new();
    for citation in citations {
        let Some(ctx) = ctx else {
            citation.insert(tx)?;
            continue;
        };
        // Hồ sơ không ở trong lô là đang giữ ở máy. Giống hệt bản của gói thì nguồn vẫn theo
        // được; khác thì tác giả đã chọn bản của máy.
        let profile = citation.profile_id;
        if !present.contains(&profile)
            && let std::collections::btree_map::Entry::Vacant(entry) = asked.entry(profile)
        {
            let same = match profile_record(ctx, profile) {
                Some(record) => load::is_stored(tx, record)?,
                None => false,
            };
            entry.insert(());
            if same {
                present.insert(profile);
            }
        }
        if citation.accepted(tx, ctx, &present)? {
            citation.insert(tx)?;
        } else {
            ctx.skip_record(CITATION, citation.id);
        }
    }
    Ok(())
}

fn profile_record<'c>(
    ctx: &'c ImportLoadContext<'_>,
    profile: Uuid,
) -> Option<&'c serde_json::Value> {
    ctx.module_records().iter().find(|record| {
        record["kind"] == PROFILE_KIND
            && record["id"]
                .as_str()
                .and_then(|id| Uuid::parse_str(id).ok())
                == Some(profile)
    })
}

/// Nguồn của các hồ sơ trong gói. Nguồn ở Truyện khác không đi theo và được báo từng cái bằng ID
/// của chính nó, để biết số lượng mà không lộ Chương của Truyện kia.
pub(super) fn capture(
    db: &Connection,
    selection: &PackageSelection,
    profiles: &BTreeSet<Uuid>,
    endpoints: &mut BTreeSet<ExternalEndpoint>,
) -> Result<Vec<Citation>, AppError> {
    let mut query = db.prepare(&format!("{CITATIONS} ORDER BY c.citation_id"))?;
    let mut captured = Vec::new();
    for citation in query.query_map([], read)? {
        let citation = citation?;
        if !profiles.contains(&citation.profile_id) {
            continue;
        }
        if selection.contains_object(citation.doc_id) {
            captured.push(citation);
        } else {
            endpoints.insert(ExternalEndpoint {
                id: citation.id,
                kind: CITATION.to_owned(),
                reason: OUTSIDE.to_owned(),
            });
        }
    }
    Ok(captured)
}

const CITATIONS: &str = "SELECT c.citation_id,o.owner_scope_id,c.profile_id,c.attribute_id,
        c.doc_id,c.anchor_id,c.binding_no,c.note
     FROM wiki_citations c JOIN objects o ON o.object_id=c.profile_id
     WHERE c.doc_id IS NOT NULL AND c.anchor_id IS NOT NULL";

fn read(row: &Row<'_>) -> rusqlite::Result<Citation> {
    let id = |index: usize| row.get(index).map(Uuid::from_bytes);
    let doc_id = id(4)?;
    Ok(Citation {
        id: id(0)?,
        owner_scope_id: id(1)?,
        profile_id: id(2)?,
        attribute_id: row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes),
        doc_id,
        origin_doc_id: doc_id,
        anchor_id: id(5)?,
        binding_no: row.get(6)?,
        note: row.get(7)?,
        row_id: None,
    })
}

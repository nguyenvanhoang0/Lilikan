//! M2 giữ hợp đồng gói v1 và giao giao dịch chụp, nạp cho N1.

mod capture;
mod chapter_marks;
mod cited;
mod conflicts;
mod copies;
mod incoming;
mod load;
mod placed;
mod records;

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        import::{ImportComparison, ImportConflict, ImportLoadContext},
        package::{
            ExternalObject, IncomingSupport, ModuleRecords, PackageCodec, PackageSelection,
            RestoreCodec,
        },
    },
};

use super::PROFILE_KIND;
use records::{
    ADOPTION, CHAPTER_REVIEW, CITATION, IDEA_KIND, MERGE, Record, RefState, SUGGESTION_MARK,
    TEXT_LINK, unreadable,
};

/// Đường dẫn tới bài viết của từng mục trong bản ghi hồ sơ.
const SECTION_BODY: &str = "sections[].body_doc_id";

/// Codec gói Wiki v1. Dữ liệu không hợp lệ trả `io.unreadable`; lượt nạp dùng giao dịch của N1.
pub struct WikiPackageCodec;

impl PackageCodec for WikiPackageCodec {
    fn name(&self) -> &str {
        "m02_wiki"
    }

    fn capture(
        &self,
        workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        capture::capture(workspace, selection)
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        match record["kind"].as_str() {
            Some(PROFILE_KIND) => &[
                ("owner_scope_id", "scope"),
                ("body_doc_id", "doc"),
                (SECTION_BODY, "doc"),
                ("cover_asset_id", "asset"),
            ],
            Some(records::CATALOG) => &[("owner_scope_id", "scope")],
            Some(MERGE) if !record["kept_stub"].is_null() => &[("merged_profile_id", PROFILE_KIND)],
            Some(MERGE) => &[
                ("kept_profile_id", PROFILE_KIND),
                ("merged_profile_id", PROFILE_KIND),
            ],
            // N1 đổi `profile_id` theo mọi bản sao: bản của gói được chép thì nguồn theo bản đó.
            Some(CITATION) => &[
                ("owner_scope_id", "scope"),
                ("profile_id", PROFILE_KIND),
                ("doc_id", "doc"),
                ("anchor_id", "text_anchor"),
            ],
            Some(kind @ (SUGGESTION_MARK | CHAPTER_REVIEW)) => chapter_marks::references(kind),
            Some(kind) => placed::references(kind),
            None => &[],
        }
    }

    fn anchor_bindings(
        &self,
        record: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        placed::anchors(record["kind"].as_str().unwrap_or_default())
    }

    fn capture_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        (record["kind"] == ADOPTION).then_some(("idea_id", IDEA_KIND))
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        Record::decode(record).map(|_| ())
    }
}

impl RestoreCodec for WikiPackageCodec {
    fn supports_incoming(
        &self,
        db: &Connection,
        record: &Value,
        group: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        incoming::support(db, record, group)
    }

    fn already_stored(&self, db: &Connection, record: &Value) -> Result<Option<bool>, AppError> {
        load::merge_stored(db, record)
    }

    fn item_title(
        &self,
        db: &Connection,
        kind: &str,
        id: Uuid,
    ) -> Result<Option<String>, AppError> {
        use rusqlite::OptionalExtension;
        if kind != PROFILE_KIND {
            return Ok(None);
        }
        Ok(db
            .prepare_cached("SELECT title FROM wiki_profiles WHERE profile_id=?1")?
            .query_row([id.as_bytes()], |row| row.get(0))
            .optional()?)
    }

    fn refused_target(
        &self,
        db: &Connection,
        kind: &str,
        ids: &std::collections::BTreeSet<Uuid>,
    ) -> Result<Option<Uuid>, AppError> {
        if kind != PROFILE_KIND {
            return Ok(None);
        }
        incoming::merged_away(db, ids)
    }

    fn preview_metadata(
        &self,
        db: &Connection,
        row: &Value,
    ) -> Result<crate::foundation::n1_vault::import::ImportMetadata, AppError> {
        use rusqlite::OptionalExtension;
        if row["kind"] != PROFILE_KIND {
            return Ok(crate::foundation::n1_vault::import::ImportMetadata {
                field_codes: Some(Default::default()),
                ..Default::default()
            });
        }
        let Some(id) = row["id"]
            .as_str()
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
        else {
            return Ok(Default::default());
        };
        let local = db
            .prepare_cached("SELECT updated_utc_ms FROM wiki_profiles WHERE profile_id=?1")?
            .query_row([id.as_bytes()], |r| r.get(0))
            .optional()?;
        Ok(crate::foundation::n1_vault::import::ImportMetadata {
            title: row["title"].as_str().map(str::to_owned),
            incoming_utc_ms: row["updated_utc_ms"].as_i64(),
            local_utc_ms: local,
            field_codes: Some(
                row["attributes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a["attribute_code"].as_str().map(str::to_owned))
                    .collect(),
            ),
        })
    }

    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        PackageCodec::validate(self, record)
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        PackageCodec::reference_targets(self, record)
    }

    fn anchor_bindings(
        &self,
        record: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        PackageCodec::anchor_bindings(self, record)
    }

    fn import_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        match record["kind"].as_str() {
            Some(TEXT_LINK | SUGGESTION_MARK | CHAPTER_REVIEW) => Some(("doc_id", "doc")),
            Some(ADOPTION) => Some(("idea_id", IDEA_KIND)),
            _ => None,
        }
    }

    fn import_child_present(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<Option<bool>, AppError> {
        Ok(match Record::decode(record)? {
            Record::Link(link) => Some(link.is_present(db)?),
            Record::Adoption(adoption) => Some(adoption.is_present(db)?),
            Record::Mark(mark) => Some(mark.is_present(db)?),
            Record::Review(review) => Some(review.is_present(db)?),
            _ => None,
        })
    }

    // Dấu thiếu hồ sơ và lượt duyệt thiếu revision được bỏ kể cả khi Doc là mới hay bản sao.
    fn may_skip_child(&self, kind: &str) -> bool {
        matches!(kind, SUGGESTION_MARK | CHAPTER_REVIEW)
    }

    // Không khai hồ sơ của dấu ở gợi ý: khai thì gói bị từ chối trước khi kịp bỏ dấu.
    // Hồ sơ đích phải có trong gói, nhưng việc đổi theo bản sao do `placed` quyết định.
    fn required_targets(&self, record: &Value) -> Result<Vec<(String, Uuid)>, AppError> {
        let target = match Record::decode(record)? {
            Record::Link(link) => link.profile_id,
            Record::Adoption(adoption) => Some(adoption.profile_id),
            _ => None,
        };
        Ok(target
            .map(|id| (PROFILE_KIND.to_owned(), id))
            .into_iter()
            .collect())
    }

    fn optional_reference_targets(
        &self,
        record: &Value,
    ) -> &'static [(&'static str, &'static str)] {
        match record["kind"].as_str() {
            // Đích của trường và nguồn chuyển hướng đổi ở `copies`: khai ở đây thì hồ sơ
            // không được chép cũng đổi theo và bị coi là khác bản ở máy.
            Some(PROFILE_KIND) => &[
                ("attributes[].refs[].target_scope_id", "story"),
                ("placements[].context_id", "context"),
                ("placements[].volume_id", "volume"),
            ],
            Some(CHAPTER_REVIEW) => &[chapter_marks::REVIEWED_REVISION],
            _ => &[],
        }
    }

    // Hai hồ sơ không được trỏ chung một bài, nên bài đi theo hồ sơ được Sao chép.
    fn owned_documents(&self, record: &Value) -> &'static [&'static str] {
        match record["kind"].as_str() {
            Some(PROFILE_KIND) => &[SECTION_BODY],
            _ => &[],
        }
    }

    fn local_value_ids(
        &self,
        db: &Connection,
        records: &[Value],
        target: &dyn Fn(Uuid) -> Uuid,
    ) -> Result<BTreeMap<Uuid, Uuid>, AppError> {
        load::local_value_ids(db, records, target)
    }

    fn check_conflicts(
        &self,
        workspace: &Connection,
        records: &[Value],
    ) -> Result<Vec<ImportConflict>, AppError> {
        self.check_import_conflicts(workspace, records, &BTreeSet::new())
    }

    fn check_import_conflicts(
        &self,
        workspace: &Connection,
        records: &[Value],
        used: &BTreeSet<(Uuid, String)>,
    ) -> Result<Vec<ImportConflict>, AppError> {
        conflicts::check(workspace, PackageCodec::name(self), records, used)
    }

    fn external_objects(&self, record: &Value) -> Result<Vec<ExternalObject>, AppError> {
        let profile = match Record::decode(record)? {
            Record::Profile(_, profile) => profile,
            Record::Merge(merge) => {
                return Ok(merge
                    .kept_stub
                    .into_iter()
                    .map(|stub| ExternalObject {
                        id: merge.log.kept_profile_id,
                        kind: PROFILE_KIND.to_owned(),
                        owner_scope_id: stub.owner_scope_id,
                        purged: true,
                    })
                    .collect());
            }
            Record::Catalog(catalog) => {
                return Ok(catalog
                    .outside_profile_ids
                    .into_iter()
                    .map(|id| ExternalObject {
                        id,
                        kind: PROFILE_KIND.to_owned(),
                        owner_scope_id: Some(catalog.owner_scope_id),
                        purged: false,
                    })
                    .collect());
            }
            Record::Link(_)
            | Record::Adoption(_)
            | Record::Mark(_)
            | Record::Review(_)
            | Record::Citation(_) => {
                return Ok(Vec::new());
            }
        };
        let Some(details) = profile.details else {
            return Ok(Vec::new());
        };
        Ok(details
            .attributes
            .into_iter()
            .flat_map(|field| field.refs)
            .filter_map(|link| match link.state {
                RefState::OutsidePackage | RefState::PurgedStub => Some(ExternalObject {
                    id: link.target_id,
                    kind: link.target_kind,
                    owner_scope_id: link.target_scope_id,
                    purged: link.state == RefState::PurgedStub,
                }),
                _ => None,
            })
            .collect())
    }

    fn load(&self, workspace: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        load::load(workspace, records, None)
    }

    fn load_import(
        &self,
        workspace: &Transaction<'_>,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load::load(workspace, records, Some(context))
    }

    fn load_import_with_replacements(
        &self,
        workspace: &Transaction<'_>,
        records: &[Value],
        replacements: &BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load::load_replacing(workspace, records, Some(context), replacements)
    }

    fn matches_existing(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<ImportComparison, AppError> {
        Ok(if load::is_stored(db, record)? {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }

    fn verify_import(
        &self,
        workspace: &Connection,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load::verify(workspace, records, Some(context))
    }

    fn verify(&self, workspace: &Connection, records: &[Value]) -> Result<(), AppError> {
        load::verify(workspace, records, None)
    }
}

/// Bộ đọc tên thư mục `wiki` của D03. Codec mới chỉ chụp dưới tên `m02_wiki`.
pub struct LegacyWikiCodec;

impl PackageCodec for LegacyWikiCodec {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords::default())
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        if record["kind"] != PROFILE_KIND {
            return Err(unreadable("Unexpected record in legacy Wiki package"));
        }
        PackageCodec::validate(&WikiPackageCodec, record)
    }
}

impl RestoreCodec for LegacyWikiCodec {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        PackageCodec::validate(self, record)
    }

    fn load(&self, workspace: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            RestoreCodec::validate(self, record)?;
        }
        load::load(workspace, records, None)
    }

    fn verify(&self, workspace: &Connection, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            RestoreCodec::validate(self, record)?;
        }
        load::verify(workspace, records, None)
    }
}

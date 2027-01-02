//! Codec gói của M5. N1 giữ giao dịch, sổ đối tượng và biên nhận.
//!
//! Lịch và sự kiện nhận quyết định riêng; dòng chính và mốc gốc theo Truyện; giờ của cảnh theo
//! cảnh. Quan hệ thứ tự không có cha nên codec tự xét theo cặp sự kiện (`load`).

mod capture;
mod extras;
mod load;
mod records;
mod storage;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction};
use serde_json::Value;
use uuid::Uuid;

use super::{CALENDAR_KIND, Result, events::EVENT_KIND};
use crate::foundation::n1_vault::{
    import::{ImportComparison, ImportLoadContext, ImportMetadata, ImportParent},
    package::{IncomingSupport, ModuleRecords, PackageCodec, PackageSelection, RestoreCodec},
};
use records::{LINE, ORDER, ORIGIN, Record, SCENE_TIME};

const SCENE_PARENT: (&str, &str) = ("scene_id", "tl_scene");
const STORY_PARENT: (&str, &str) = ("owner_scope_id", "story");
const KINDS: [&str; 6] = [CALENDAR_KIND, EVENT_KIND, LINE, ORIGIN, SCENE_TIME, ORDER];

/// Chụp và nạp Lịch v1, kể cả khi `tl.cal`, `tl.world` tắt. Bảng hay cột M5 chưa ghi mà có giá
/// trị thì chụp trả `io.unreadable` kèm tên ở `fields`; gói sai cũng trả `io.unreadable`.
pub struct CalendarPackageCodec;

impl PackageCodec for CalendarPackageCodec {
    fn name(&self) -> &str {
        "m05_cal"
    }

    fn capture(&self, db: &Connection, selection: &PackageSelection) -> Result<ModuleRecords> {
        Ok(ModuleRecords {
            records: capture::capture(db, selection)?,
            ..Default::default()
        })
    }

    // Dòng sổ của đối tượng đang dùng chỉ vào gói khi được khai ở đây. Cảnh thuộc codec Timeline:
    // thiếu dòng đó thì mọi lượt nhập báo thiếu cha. Lịch cần nó để N1 thấy hai bên khác trạng
    // thái Lưu trữ, và để đổi ID lịch nằm trong mốc `at`.
    fn capture_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        match record["kind"].as_str() {
            Some(SCENE_TIME) => Some(SCENE_PARENT),
            Some(CALENDAR_KIND) => Some(("id", CALENDAR_KIND)),
            _ => None,
        }
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        match record["kind"].as_str() {
            Some(CALENDAR_KIND) => &[("owner_scope_id", "scope")],
            Some(EVENT_KIND) => &[
                ("owner_scope_id", "scope"),
                ("context_id", "context"),
                ("tellings[].scene_id", "tl_scene"),
            ],
            Some(LINE) => &[("owner_scope_id", "story"), ("context_id", "context")],
            Some(ORIGIN) => &[("owner_scope_id", "story")],
            Some(SCENE_TIME) => &[
                ("scene_id", "tl_scene"),
                ("context_id", "context"),
                ("shown_calendar_id", CALENDAR_KIND),
            ],
            Some(ORDER) => &[
                ("owner_scope_id", "scope"),
                ("context_id", "context"),
                ("left_event_id", EVENT_KIND),
                ("right_event_id", EVENT_KIND),
            ],
            _ => &[],
        }
    }

    fn validate(&self, record: &Value) -> Result<()> {
        Record::decode(record).map(drop)
    }
}

impl RestoreCodec for CalendarPackageCodec {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn preview_metadata(&self, _: &Connection, record: &Value) -> Result<ImportMetadata> {
        let title = match record["kind"].as_str() {
            Some(CALENDAR_KIND) => &record["name"],
            _ => &record["title"],
        };
        Ok(ImportMetadata {
            title: title.as_str().map(str::to_owned),
            ..Default::default()
        })
    }

    fn extra_children(
        &self,
        db: &Connection,
        parents: &BTreeMap<Uuid, &str>,
        records: &[Value],
    ) -> Result<BTreeSet<ImportParent>> {
        let found = extras::find(db, parents, records)?;
        Ok(found.iter().map(extras::Extra::parent).collect())
    }

    fn drop_extra_children(
        &self,
        tx: &Transaction<'_>,
        parents: &BTreeMap<Uuid, &str>,
        records: &[Value],
    ) -> Result<BTreeSet<ImportParent>> {
        extras::drop(tx, parents, records)
    }

    fn item_title(&self, db: &Connection, kind: &str, id: Uuid) -> Result<Option<String>> {
        storage::item_title(db, kind, id)
    }

    fn supports_incoming(
        &self,
        _: &Connection,
        record: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport> {
        Ok(IncomingSupport::for_kind(
            KINDS.iter().any(|kind| record["kind"] == *kind),
        ))
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        PackageCodec::reference_targets(self, record)
    }

    fn optional_reference_targets(
        &self,
        record: &Value,
    ) -> &'static [(&'static str, &'static str)] {
        if record["kind"] == SCENE_TIME {
            &[
                ("start_mark[]", CALENDAR_KIND),
                ("end_mark[]", CALENDAR_KIND),
            ]
        } else {
            &[]
        }
    }

    fn import_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        match record["kind"].as_str() {
            Some(SCENE_TIME) => Some(SCENE_PARENT),
            Some(LINE | ORIGIN) => Some(STORY_PARENT),
            _ => None,
        }
    }

    fn validate(&self, record: &Value) -> Result<()> {
        PackageCodec::validate(self, record)
    }

    fn matches_existing(&self, db: &Connection, record: &Value) -> Result<ImportComparison> {
        Ok(if Record::decode(record)?.same_in(db)? {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }

    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<()> {
        load::load(tx, records, &BTreeSet::new(), None)
    }

    fn load_import(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<()> {
        load::load(tx, records, &BTreeSet::new(), Some(context))
    }

    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        replacements: &BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<()> {
        load::load(tx, records, replacements, Some(context))
    }

    fn verify(&self, db: &Connection, records: &[Value]) -> Result<()> {
        load::verify(db, records, None)
    }

    fn verify_import(
        &self,
        db: &Connection,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<()> {
        load::verify(db, records, Some(context))
    }
}

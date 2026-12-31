//! Codec trao đổi của M6 (P-M86). Mỗi mệnh đề là một bản ghi tự đủ, chụp và nạp kể cả khi
//! công tắc tắt. N1 giữ giao dịch, sổ đối tượng và lượt Lưu trữ.
mod record;
mod storage;

use super::{turn_read::ORPHAN_CODES, *};
use crate::foundation::n1_vault::{
    import::{ImportChoices, ImportComparison, ImportLoadContext, ImportMetadata},
    package::{
        ExternalEndpoint, ExternalObject, IncomingSupport, ModuleRecords, PackageCodec,
        PackageSelection, RestoreCodec,
    },
};
use record::{Endpoint, External, KIND, REFERENCES, Record, unreadable};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) use record::copied_turn;

const NAME: &str = "m06_prop";

/// Chụp và nạp mệnh đề kèm đáp án, người, ghim, lượt và lần đóng.
/// Bản ghi sai trả `io.unreadable` trước khi ghi.
pub struct PropositionPackageCodec;

impl PackageCodec for PropositionPackageCodec {
    fn name(&self) -> &str {
        NAME
    }
    fn capture(
        &self,
        db: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        storage::check_tables(db)?;
        let purged = storage::purged_endpoints(db)?;
        let mut out = ModuleRecords::default();
        let mut outside = BTreeSet::new();
        for mut record in storage::read(db, None)? {
            if !selection.contains_object(record.id) {
                continue;
            }
            let (scenes, profiles) = record.endpoints();
            for (kind, ends) in [("tl_scene", scenes), ("wiki_profile", profiles)] {
                for end in ends {
                    let id = end.id();
                    if selection.contains_object(id) {
                        continue;
                    }
                    let gone = purged.contains(&id);
                    *end = Endpoint::Outside {
                        outside_id: id,
                        external: if gone {
                            External::PurgedStub
                        } else {
                            External::OutsidePackage
                        },
                    };
                    outside.insert(ExternalEndpoint {
                        id,
                        kind: kind.to_owned(),
                        reason: if gone {
                            "Endpoint has been purged"
                        } else {
                            "Endpoint is outside the selected scope"
                        }
                        .to_owned(),
                    });
                }
            }
            record.check()?;
            out.records.push(
                serde_json::to_value(&record)
                    .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))?,
            );
        }
        out.external_endpoints = outside.into_iter().collect();
        Ok(out)
    }
    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        REFERENCES
    }
    fn validate(&self, record: &Value) -> Result<(), AppError> {
        Record::parse(record).map(drop)
    }
}

impl RestoreCodec for PropositionPackageCodec {
    fn name(&self) -> &str {
        NAME
    }
    fn preview_metadata(&self, _: &Connection, record: &Value) -> Result<ImportMetadata, AppError> {
        Ok(ImportMetadata {
            title: record["question"].as_str().map(str::to_owned),
            ..Default::default()
        })
    }
    fn supports_incoming(
        &self,
        _: &Connection,
        record: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::for_kind(record["kind"] == KIND))
    }
    fn check_choices(
        &self,
        db: &Connection,
        incoming: &[&Value],
        choices: &ImportChoices<'_>,
    ) -> Result<Option<Uuid>, AppError> {
        storage::missing_answer(db, incoming, choices)
    }
    // Hồ sơ đã gộp ở máy không nhận lại người của gói: việc gộp theo máy (P-M88, Bất biến 6).
    fn asks_target_owners(&self) -> bool {
        true
    }
    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        REFERENCES
    }
    fn validate(&self, record: &Value) -> Result<(), AppError> {
        Record::parse(record).map(drop)
    }
    fn external_objects(&self, record: &Value) -> Result<Vec<ExternalObject>, AppError> {
        let mut record = Record::parse(record)?;
        let (scenes, profiles) = record.endpoints();
        let found = [("tl_scene", scenes), ("wiki_profile", profiles)]
            .into_iter()
            .flat_map(|(kind, ends)| ends.into_iter().map(move |end| (kind, *end)))
            .filter_map(|(kind, end)| match end {
                Endpoint::Inside { .. } => None,
                Endpoint::Outside {
                    outside_id,
                    external,
                } => Some(ExternalObject {
                    id: outside_id,
                    kind: kind.to_owned(),
                    owner_scope_id: None,
                    purged: external == External::PurgedStub,
                }),
            })
            .collect();
        Ok(found)
    }
    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        storage::write(tx, &expected(records, None)?, &BTreeSet::new())
    }
    fn load_import(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        storage::write(tx, &expected(records, Some(context))?, &BTreeSet::new())
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        replacements: &BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        storage::write(tx, &expected(records, Some(context))?, replacements)
    }
    fn matches_existing(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<ImportComparison, AppError> {
        let expected = Record::parse(record)?;
        let stored = storage::read_one(db, expected.id)?.map(Record::comparable);
        Ok(if stored == Some(expected.comparable()) {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }
    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        for record in expected(records, None)? {
            let stored = storage::read_one(db, record.id)?;
            compare(stored, record)?;
        }
        Ok(())
    }
    fn verify_import(
        &self,
        db: &Connection,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        for record in expected(records, Some(context))? {
            let mut stored = storage::read_one(db, record.id)?;
            // Đáp án ngoài gói chỉ được ở lại khi mệnh đề khác còn ngụ ý nó.
            if let Some(stored) = &mut stored {
                let held = storage::held_answers(db, stored)?;
                stored.answers.retain(|a| {
                    let key = (a.answer_id, a.answer_version);
                    !held.contains(&key)
                        || record
                            .answers
                            .iter()
                            .any(|b| (b.answer_id, b.answer_version) == key)
                });
            }
            compare(stored, record)?;
        }
        Ok(())
    }
    fn remap_merge_part(
        &self,
        log: &Value,
        ids: &dyn Fn(Uuid) -> Option<Uuid>,
    ) -> Result<Option<Value>, AppError> {
        merge::remap_log(log, ids)
    }
}

fn expected(
    records: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<Vec<Record>, AppError> {
    records
        .iter()
        .map(|record| Record::expected(record, context))
        .collect()
}

fn compare(stored: Option<Record>, expected: Record) -> Result<(), AppError> {
    let id = expected.id;
    if stored.map(Record::comparable) == Some(expected.comparable()) {
        Ok(())
    } else {
        Err(unreadable(format!(
            "Stored proposition differs from the exchange record: {id}"
        )))
    }
}

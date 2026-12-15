use std::num::NonZeroUsize;

use rusqlite::Connection;

use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n1_vault::{
        import::{ImportRequest, stage_import_package, vault_import},
        jobs::JobPhase,
        package::{
            ModuleRecords, PackageCodec, PackageSelection, RestoreCodecRegistry, open_package,
        },
    },
};

struct FutureCodec;

impl PackageCodec for FutureCodec {
    fn name(&self) -> &str {
        "future"
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: (0..2)
                .map(|index| {
                    json!({"kind": "future_record", "codec_version": 1,
                    "id": Uuid::new_v4(), "position": index})
                })
                .collect(),
            ..Default::default()
        })
    }
}

// Nghiệm thu P-A25 ca 1: lỗi sau INSERT biên nhận của mục thứ hai ở lô sau.
#[test]
fn receipt_breakpoint_keeps_prior_batches_and_rolls_back_the_current_batch() {
    const POINT: &str = "import.after_item_result";
    let source = Fixture::new();
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let mut writers = CodecRegistry::default();
    writers.register(&FutureCodec).unwrap();
    let package = capture_package(
        source.vault(),
        &CaptureRequest {
            destination: &source.root,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(story.0),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &writers,
        || false,
    )
    .unwrap();

    let target = Fixture::new();
    target.initialize_vault_id();
    let readers = RestoreCodecRegistry::default();
    let job = Uuid::new_v4();
    let staged = stage_import_package(target.vault(), &package.directory, job, &readers).unwrap();
    let preceding = open_package(&package.directory, &CodecRegistry::default())
        .unwrap()
        .records
        .len();
    let fail_at = NonZeroUsize::new(preceding + 2).unwrap();
    assert!(preceding > 0);
    let (result, visits) = with_breakpoints(&[(POINT, fail_at)], || {
        vault_import(
            target.vault(),
            staged,
            &readers,
            &ImportRequest {
                allow_partial: true,
                ..Default::default()
            },
        )
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), POINT));
    assert_eq!(visits[POINT], fail_at.get());
    let status = target.vault().job_status(job).unwrap();
    assert_eq!(status.phase, JobPhase::Failed);
    assert_eq!(status.item_count, preceding as i64);
    target
        .vault()
        .read(DbFile::Workspace, |db| {
            for (table, expected) in [
                ("stories", 1),
                ("op_item_results", preceding as i64),
                ("pkg_foreign_records", 0),
                ("import_receipts", 0),
            ] {
                let count: i64 =
                    db.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                        row.get(0)
                    })?;
                assert_eq!(count, expected, "{table}");
            }
            let error: String = db.query_row(
                "SELECT error_code FROM op_attempts WHERE job_id = ?1",
                [job.as_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(error, "internal.bug");
            Ok(())
        })
        .unwrap();
}

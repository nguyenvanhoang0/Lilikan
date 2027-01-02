//! Nghiệm thu P-M99, ca 9: ngắt sau lô codec rồi chạy tiếp vẫn đủ biên nhận của cặp bị bỏ.
use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n1_vault::{import::*, package::*},
};
use std::{num::NonZeroUsize, path::Path};

fn readers() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&CalendarPackageCodec).unwrap();
    codecs
}

fn pack(case: &Case) -> std::path::PathBuf {
    let mut codecs = CodecRegistry::default();
    codecs.register(&CalendarPackageCodec).unwrap();
    let request = CaptureRequest {
        destination: &case.dir.0,
        job_id: Uuid::new_v4(),
        scope: PackageScope::Story(case.story.0),
        history: HistoryPolicy::Full,
        policy_version: 1,
        config_version: 1,
    };
    capture_package(case.vault(), &request, &codecs, || false)
        .unwrap()
        .directory
}

fn import(vault: &Vault, path: &Path, job: Uuid, taken: Option<Uuid>) -> Result<ImportResult> {
    let codecs = readers();
    let staged = stage_import_package(vault, path, job, &codecs)?;
    let request = ImportRequest {
        decisions: taken
            .into_iter()
            .map(|id| (id, ImportDecision::TakeIncoming))
            .collect(),
        allow_partial: false,
    };
    vault_import(vault, staged, &codecs, &request)
}

#[test]
fn resume_keeps_skipped_receipts() {
    let source = Case::new();
    let [a, b, c] = source.events(["A", "B", "C"]);
    let dir = TempDir::new();
    let target = Vault::open(&dir.0).unwrap();
    for vault in [source.vault(), &target] {
        vault
            .write(DbFile::Workspace, |t| {
                t.execute(
                    "INSERT INTO vault_info(singleton,vault_id,format_version,created_utc_ms,
                     created_app_version) SELECT 1,randomblob(16),user_version,1,'0.1.0'
                     FROM pragma_user_version",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
    }
    import(&target, &pack(&source), Uuid::new_v4(), None).unwrap();
    source
        .write(|t| {
            update_event(t, source.context, a, "Đổi", None)?;
            set_event_order(t, source.context, a, b, Some(Before), 7)
        })
        .unwrap();
    target
        .write(DbFile::Workspace, |t| {
            for (left, right) in [(b, c), (c, a)] {
                t.execute(
                    "INSERT INTO cal_event_constraints(constraint_id,context_id,left_event_id,
                     right_event_id,constraint_code) VALUES(randomblob(16),?,?,?,'before')",
                    params![source.context.to_bytes(), left.as_bytes(), right.as_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let package = pack(&source);
    let job = Uuid::new_v4();
    let point = "import.after_batch_commit";
    let (stopped, _) = with_breakpoints(&[(point, NonZeroUsize::new(2).unwrap())], || {
        import(&target, &package, job, Some(a))
    })
    .unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), point));
    let state = || {
        target
            .write(DbFile::Workspace, |t| {
                Ok((
                    count(t, "cal_event_constraints"),
                    t.query_row(
                        "SELECT group_concat(result) FROM op_item_results
                         WHERE job_id=? AND target_kind='cal_event_constraint'",
                        [job.as_bytes()],
                        |r| r.get::<_, Option<String>>(0),
                    )?,
                ))
            })
            .unwrap()
    };
    let expected = (2, Some("keep_local".to_owned()));
    assert_eq!(state(), expected, "the codec batch is already durable");
    import(&target, &package, job, Some(a)).unwrap();
    assert_eq!(state(), expected);
}

// Nghiệm thu P-G46: ca kề 4. Ngắt trước và sau lúc bỏ mốc gốc thì chạy tiếp vẫn ra một kết quả.
#[test]
fn resume_drops_the_origin_once() {
    let source = Case::new();
    let dir = TempDir::new();
    let target = Vault::open(&dir.0).unwrap();
    for vault in [source.vault(), &target] {
        vault
            .write(DbFile::Workspace, |t| {
                t.execute(
                    "INSERT INTO vault_info(singleton,vault_id,format_version,created_utc_ms,
                     created_app_version) SELECT 1,randomblob(16),user_version,1,'0.1.0'
                     FROM pragma_user_version",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
    }
    let package = pack(&source);
    import(&target, &package, Uuid::new_v4(), None).unwrap();
    target
        .write(DbFile::Workspace, |t| {
            t.execute(
                "INSERT INTO cal_story_origins(story_id,gap_threshold_min) VALUES(?,60)",
                [source.story.0.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let job = Uuid::new_v4();
    let run = || import(&target, &package, job, Some(source.story.0));
    let state = || {
        target
            .write(DbFile::Workspace, |t| {
                let receipts: i64 = t.query_row(
                    "SELECT count(*) FROM op_item_results
                     WHERE job_id=? AND result='take_incoming'",
                    [job.as_bytes()],
                    |r| r.get(0),
                )?;
                Ok((count(t, "cal_story_origins"), receipts))
            })
            .unwrap()
    };
    let point = "import.after_batch_commit";
    for expected in [(1, 0), (0, 1)] {
        let (stopped, _) =
            with_breakpoints(&[(point, NonZeroUsize::new(1).unwrap())], run).unwrap();
        assert!(is_breakpoint(&stopped.unwrap_err(), point));
        assert_eq!(state(), expected);
    }
    run().unwrap();
    assert_eq!(state(), (0, 1));
}

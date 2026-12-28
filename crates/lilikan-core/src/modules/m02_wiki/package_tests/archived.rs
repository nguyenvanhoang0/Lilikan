//! Nghiệm thu P-A68, phần hồ sơ Wiki: ca 2 và ca 11.
use std::num::NonZeroUsize;

use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n1_vault::archive::ArchiveOperation,
    modules::m02_wiki::profile::{archive_profile, restore_profile},
};

const AFTER_BATCH: &str = "import.after_batch_commit";

fn operation() -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: H,
        reason: None,
        now: 31,
    }
}

fn shelved_package(source: &Fixture) -> (OpId, PathBuf) {
    let story = source.story();
    let scope = ScopeTarget::Story(StoryId(story));
    super::super::tests::set_wiki_level(&source.vault, scope, ModuleLevel::Basic);
    source.write(|tx| {
        profile(tx, story, H, "Hạnh")?;
        names_and_tag(tx, story, H)
    });
    let op = operation();
    archive_profile(&source.vault, &op).unwrap();
    (op.op_id, source.capture(story, &WikiCodec))
}

fn check_imported(target: &Fixture, op: OpId) {
    let row = target.vault.read_object(H).unwrap().unwrap();
    assert_eq!(row.lifecycle, "archived");
    assert_eq!(row.archive_op_id, Some(op.0));
    assert_eq!(row.presence, "present");
    assert_eq!(target.count("SELECT count(*) FROM archive_ops"), 1);
    assert_eq!(target.count("SELECT count(*) FROM archive_op_items"), 1);
    assert_eq!(target.count("SELECT count(*) FROM wiki_names"), 3);
}

fn check_restores(target: &Fixture) {
    restore_profile(&target.vault, &operation()).unwrap();
    assert_eq!(
        target.vault.read_object(H).unwrap().unwrap().lifecycle,
        "active"
    );
}

// Ca 2.
#[test]
fn archived_profile_imports_and_restores() {
    let source = Fixture::new();
    let (op, path) = shelved_package(&source);
    let target = Fixture::new();
    target.import(&path, None).unwrap();
    check_imported(&target, op);
    check_restores(&target);
}

// Ca 11: lượt phải bền trước lô mô-đun, vì dòng giữ chỗ chỉ nối lại ở lô đó.
#[test]
fn archived_profile_reconnects_its_placeholder() {
    let source = Fixture::new();
    let (op, path) = shelved_package(&source);
    for stop in [None, Some(1), Some(2)] {
        let target = Fixture::new();
        target.write(|tx| {
            create_object(tx, H, "wiki_profile", None, 1)?;
            tx.execute(
                "UPDATE objects SET presence='outside_package' WHERE object_id=?1",
                [H.as_bytes()],
            )?;
            Ok(())
        });
        let job = Uuid::new_v4();
        if let Some(at) = stop {
            let points = [(AFTER_BATCH, NonZeroUsize::new(at).unwrap())];
            let (result, _) =
                with_breakpoints(&points, || target.import_job(&path, None, job)).unwrap();
            assert!(is_breakpoint(&result.unwrap_err(), AFTER_BATCH));
            assert_eq!(
                target.count("SELECT count(*) FROM archive_op_items JOIN archive_ops USING(op_id)"),
                1,
                "{stop:?}"
            );
        }
        target.import_job(&path, None, job).unwrap();
        check_imported(&target, op);
        check_restores(&target);
    }
}

// Nghiệm thu P-A71 ca 2, ngắt sau lô lõi rồi đổi việc.
#[test]
fn a71_archived_profile() {
    let source = Fixture::new();
    let (op, path) = shelved_package(&source);
    let target = Fixture::new();
    let (result, hits) = with_breakpoints(&[(AFTER_BATCH, NonZeroUsize::MIN)], || {
        target.import(&path, None)
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), AFTER_BATCH));
    assert_eq!(hits[AFTER_BATCH], 1);
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 0);
    target.import(&path, None).unwrap();
    check_imported(&target, op);
    check_restores(&target);
}

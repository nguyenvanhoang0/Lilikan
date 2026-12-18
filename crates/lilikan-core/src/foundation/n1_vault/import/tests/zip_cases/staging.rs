use std::{
    cell::Cell,
    num::NonZeroUsize,
    sync::atomic::{AtomicBool, Ordering},
};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        clock::SystemClock,
    },
    foundation::{
        n1_vault::{
            import::{
                resume::proof_path,
                staging::{StageControl, stage},
            },
            jobs::JobPhase,
            package::{PackageScope, RestoreCodecRegistry},
        },
        n2_library::{LibVolumeCreateReq, lib_volume_create},
    },
};

fn story_package(source: &Fixture) -> (PathBuf, Vec<Uuid>) {
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let volume = lib_volume_create(
        source.vault(),
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: story,
        },
        2,
    )
    .unwrap()
    .volume_id;
    let mut chapters = Vec::new();
    for (now, volume_id) in [(3, None), (4, Some(volume))] {
        let chapter = lib_chapter_create(
            source.vault(),
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: story,
                context_id: None,
                volume_id,
            },
            now,
        )
        .unwrap();
        chapters.push(chapter.chapter_id.0);
    }
    chapters.sort_unstable();
    let captured = capture_package(
        source.vault(),
        &CaptureRequest {
            destination: &source.root,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(story.0),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    (captured.directory, chapters)
}

fn receiver() -> Fixture {
    let target = Fixture::new();
    target.initialize_vault_id();
    target
}

fn import(
    target: &Fixture,
    source: &Path,
    job: Uuid,
    request: &ImportRequest,
) -> Result<ImportResult, AppError> {
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(target.vault(), source, job, &codecs)?;
    vault_import(target.vault(), staged, &codecs, request)
}

fn staged_path(target: &Fixture, job: Uuid) -> PathBuf {
    target.vault().directory().join(format!(".tmp-{job}"))
}

fn state(target: &Fixture) -> (Vec<Uuid>, i64, i64) {
    target
        .vault()
        .read_transaction(DbFile::Workspace, |tx| {
            let mut query = tx.prepare("SELECT chapter_id FROM chapters ORDER BY chapter_id")?;
            let chapters = query
                .query_map([], |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes))?
                .collect::<Result<Vec<_>, _>>()?;
            let receipts =
                tx.query_row("SELECT count(*) FROM import_receipts", [], |row| row.get(0))?;
            Ok((chapters, workspace_commit_seq(tx)?, receipts))
        })
        .unwrap()
}

fn manifest_only<T>(operation: impl FnOnce() -> T) -> T {
    let (result, visits) = with_breakpoints(&[], operation).unwrap();
    assert_eq!(visits.get("import.zip_manifest_open"), Some(&1));
    assert_eq!(visits.get("import.zip_payload_open"), None);
    assert_eq!(visits.get("import.zip_before_staging"), None);
    result
}

fn compressed_story(source: &Fixture) -> (PathBuf, Vec<Uuid>) {
    let (package, chapters) = story_package(source);
    let zip = write_zip(
        source,
        "goi.zip",
        &build_zip(&package_entries(&package), false, 0),
    );
    (zip, chapters)
}

// Nghiệm thu P-A36 ca 1: cùng ZIP đi từ xem trước tới ghi bền đủ hai Chương.
#[test]
fn c01_zip_preview_to_commit() {
    let source = Fixture::new();
    let target = receiver();
    let (zip, chapters) = compressed_story(&source);
    basic_preview(&target, &zip).unwrap();
    let imported = import(&target, &zip, Uuid::new_v4(), &ImportRequest::default()).unwrap();
    assert_eq!(imported.status.phase, JobPhase::Done);
    assert_eq!(state(&target).0, chapters);
}

// Nghiệm thu P-A36 ca 2: gửi lại sau dọn trả đúng biên nhận đã commit.
#[test]
fn c02_replays_after_done_and_cleanup() {
    let source = Fixture::new();
    let target = receiver();
    let (package, _) = story_package(&source);
    let entries = package_entries(&package);
    let zip = write_zip(&source, "goi.zip", &build_zip(&entries, false, 0));
    let job = Uuid::new_v4();
    let request = ImportRequest::default();
    let first = import(&target, &zip, job, &request).unwrap();
    assert!(!staged_path(&target, job).exists());
    let before = state(&target);
    // Byte nén khác, manifest gốc giữ nguyên.
    fs::write(&zip, build_zip(&entries, true, 4)).unwrap();
    let replay = manifest_only(|| import(&target, &zip, job, &request)).unwrap();
    assert_eq!(replay.scope, first.scope);
    assert_eq!(replay.status.phase, JobPhase::Done);
    assert_eq!(replay.status.item_count, first.status.item_count);
    assert_eq!(replay.status.receipt, first.status.receipt);
    assert_eq!(replay.unsupported_codecs, first.unsupported_codecs);
    assert_eq!(state(&target), before);
    assert!(!staged_path(&target, job).exists());
}

// Nghiệm thu P-A36 ca 3: dừng sau công bố và trước khi bind hay ghi.
#[test]
fn c03_resumes_immediately_after_staging() {
    let source = Fixture::new();
    let target = receiver();
    let (zip, chapters) = compressed_story(&source);
    let job = Uuid::new_v4();
    let request = ImportRequest::default();
    let before = state(&target);
    let point = "import.after_zip_staging";
    let (result, visits) = with_breakpoints(&[(point, NonZeroUsize::MIN)], || {
        import(&target, &zip, job, &request)
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(visits[point], 1);
    assert!(staged_path(&target, job).is_dir());
    assert!(!proof_path(&staged_path(&target, job)).exists());
    assert_eq!(state(&target), before);
    manifest_only(|| import(&target, &zip, job, &request)).unwrap();
    let after = state(&target);
    assert_eq!(after.0, chapters);
    assert_eq!(after.2, before.2 + 1);
}

// Nghiệm thu P-A36 ca 4: cùng chẩn đoán P-A28, chưa tạo vùng tạm.
#[test]
fn c04_invalid_entry_keeps_preview_error() {
    let target = receiver();
    let mut entries = package_entries(&target.package());
    entries.push(("../x".into(), b"not a package entry".to_vec()));
    let zip = write_zip(&target, "goi.zip", &build_zip(&entries, false, 0));
    let before = listing(&target);
    let (preview, probe) = probed(&target, &zip, Limits::from_catalog().unwrap());
    let expected = preview.unwrap_err();
    assert_eq!(probe.opens, 0);
    let (actual, visits) = with_breakpoints(&[], || {
        import(&target, &zip, Uuid::new_v4(), &ImportRequest::default())
    })
    .unwrap();
    assert_eq!(visits.get("import.zip_manifest_open"), None);
    assert_eq!(visits.get("import.zip_payload_open"), None);
    assert_eq!(visits.get("import.zip_before_staging"), None);
    let actual = actual.unwrap_err();
    assert_eq!(
        (actual.code, actual.detail),
        (expected.code, expected.detail)
    );
    assert_eq!(listing(&target), before);
}

fn at_ratio_limit(package: &Path) -> (Entries, usize, usize) {
    const ZIP_BYTES: usize = 1024 * 1024;
    let ratio = Limits::from_catalog().unwrap().ratio as usize;
    let expanded_limit = ZIP_BYTES * ratio;
    let overhead = package_entries(package)
        .iter()
        .map(|(_, bytes)| bytes.len())
        .sum::<usize>();
    let mut asset = vec![0; expanded_limit - overhead - 1024];
    // Đầu ảnh khó nén; phần dư toàn số 0 để đưa độ dài ZIP vào tầm chèn chú thích.
    let mut seed = 1_u32;
    for byte in &mut asset[..ZIP_BYTES - 48 * 1024] {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        *byte = seed.to_le_bytes()[0];
    }
    let hash = format!("{:x}", Sha256::digest(&asset));
    rewrite(
        package,
        &format!("assets/{}/{hash}", &hash[..2]),
        "asset",
        &asset,
    );
    let mut entries = package_entries(package);
    let expanded = entries.iter().map(|(_, bytes)| bytes.len()).sum::<usize>();
    entries[0]
        .1
        .extend(std::iter::repeat_n(b' ', expanded_limit - expanded));
    (entries, ZIP_BYTES, expanded_limit)
}

// Nghiệm thu P-A36 ca 5: trần đúng thì dựng được; thêm đúng 1 byte thì chưa dựng.
#[test]
fn c05_staging_checks_exact_ratio_and_next_byte() {
    let source = Fixture::new();
    let target = receiver();
    let (package, _) = story_package(&source);
    let (mut entries, archive_bytes, expanded_limit) = at_ratio_limit(&package);
    let exact = build_zip(&entries, false, 0);
    let exact = build_zip(&entries, false, archive_bytes - exact.len());
    assert_eq!(exact.len(), archive_bytes);
    entries[0].1.push(b' ');
    let above = build_zip(&entries, false, 0);
    let above = build_zip(&entries, false, exact.len() - above.len());
    assert_eq!(above.len(), exact.len());
    let zip = write_zip(&source, "goi.zip", &above);
    let before = listing(&target);
    let limits = Limits::from_catalog().unwrap();
    let (preview, probe) = probed(&target, &zip, limits);
    assert!(preview.is_err());
    assert_eq!(probe.bytes_read, expanded_limit as u64 + 1);
    let (result, visits) = with_breakpoints(&[], || {
        import(&target, &zip, Uuid::new_v4(), &ImportRequest::default())
    })
    .unwrap();
    assert!(visits.contains_key("import.zip_payload_open"));
    assert_eq!(visits.get("import.zip_before_staging"), None);
    let error = result.unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    let detail: Value = serde_json::from_str(error.detail.as_deref().unwrap()).unwrap();
    assert_eq!(detail["reason"], "limit");
    assert_eq!(listing(&target), before);
    fs::write(&zip, exact).unwrap();
    stage_import_package(
        target.vault(),
        &zip,
        Uuid::new_v4(),
        &RestoreCodecRegistry::default(),
    )
    .unwrap();
}

// Nghiệm thu P-A36 ca 6: hủy sau khối đầu, khi mục đang đọc còn byte.
#[test]
fn c06_cancels_after_first_private_write() {
    let source = Fixture::new();
    let target = receiver();
    let (package, _) = story_package(&source);
    let asset = vec![0; 32 * 1024];
    let hash = format!("{:x}", Sha256::digest(&asset));
    let asset_path = format!("assets/{}/{hash}", &hash[..2]);
    rewrite(&package, &asset_path, "asset", &asset);
    let mut header = manifest(&package);
    let entries = header["files"].as_array_mut().unwrap();
    let last = entries.pop().unwrap();
    assert_eq!(last["path"], asset_path);
    entries.insert(0, last);
    write_manifest(&package, &header);
    let zip = write_zip(
        &source,
        "goi.zip",
        &build_zip(&package_entries(&package), false, 4096),
    );
    let listing_before = listing(&target);
    let state_before = state(&target);
    let job = Uuid::new_v4();
    let cancel = AtomicBool::new(false);
    let clock = SystemClock::default();
    let observed = Cell::new(0);
    let after_write = |path: &Path, written| {
        assert!(path.ends_with(&asset_path));
        assert_eq!(fs::metadata(path).unwrap().len(), written);
        assert!(written > 0 && written < asset.len() as u64);
        assert!(!staged_path(&target, job).exists());
        observed.set(written);
        cancel.store(true, Ordering::Relaxed);
    };
    let mut control = StageControl::new(&clock, &cancel);
    control.after_zip_write = Some(&after_write);
    let (result, visits) = with_breakpoints(&[], || {
        stage(
            target.vault(),
            &zip,
            job,
            &RestoreCodecRegistry::default(),
            &control,
        )
    })
    .unwrap();
    assert_eq!(result.err().unwrap().code, "op.cancelled");
    assert_eq!(visits.get("import.after_zip_chunk"), Some(&1));
    assert!(observed.get() > 0);
    assert_eq!(listing(&target), listing_before);
    assert_eq!(state(&target), state_before);
    assert!(!staged_path(&target, job).exists());
}

// Nghiệm thu P-A36 ca 7: hồi quy, xanh trên mã cũ.
#[test]
fn c07_directory_preview_to_commit() {
    let source = Fixture::new();
    let target = receiver();
    let (package, chapters) = story_package(&source);
    basic_preview(&target, &package).unwrap();
    let result = import(&target, &package, Uuid::new_v4(), &ImportRequest::default()).unwrap();
    assert_eq!(result.status.phase, JobPhase::Done);
    assert_eq!(state(&target).0, chapters);
}

// Nghiệm thu P-A36 ca 8: ZIP thay manifest xung đột trước khi ghi, cả sau Done.
#[test]
fn c08_rejects_replacement_before_apply_and_after_done() {
    let source = Fixture::new();
    let replacement = Fixture::new();
    let target = receiver();
    let (zip, _) = compressed_story(&source);
    let (different, _) = compressed_story(&replacement);
    let original_bytes = fs::read(&zip).unwrap();
    let job = Uuid::new_v4();
    let request = ImportRequest::default();
    let codecs = RestoreCodecRegistry::default();
    let stage = stage_import_package(target.vault(), &zip, job, &codecs).unwrap();
    let before = state(&target);
    let stage_files = listing(&target);
    let (_, package_path) = stage.staged_source().unwrap();
    let staged_bytes = package_entries(package_path);
    fs::copy(&different, &zip).unwrap();
    let error = replacement_error(&target, &zip, job, &request);
    assert_eq!(error.code, "conflict.state");
    assert_eq!(state(&target), before);
    assert_eq!(listing(&target), stage_files);
    assert_eq!(package_entries(package_path), staged_bytes);
    fs::write(&zip, original_bytes).unwrap();
    let done = vault_import(target.vault(), stage, &codecs, &request).unwrap();
    let before = state(&target);
    fs::copy(&different, &zip).unwrap();
    let error = replacement_error(&target, &zip, job, &request);
    assert_eq!(error.code, "conflict.state");
    assert_eq!(state(&target), before);
    assert!(!staged_path(&target, job).exists());
    assert_eq!(
        target.vault().job_status(job).unwrap().receipt,
        done.status.receipt
    );
}

fn replacement_error(target: &Fixture, zip: &Path, job: Uuid, request: &ImportRequest) -> AppError {
    let (result, visits) = with_breakpoints(&[], || import(target, zip, job, request)).unwrap();
    assert_eq!(visits.get("import.zip_compare_manifest"), Some(&1));
    assert_eq!(visits.get("import.zip_manifest_open"), Some(&1));
    assert_eq!(visits.get("import.zip_payload_open"), None);
    assert_eq!(visits.get("import.zip_before_staging"), None);
    result.unwrap_err()
}

// Không dọn vùng tạm thiếu căn cứ hoặc nhận quyết định mới sau khi đã bind.
#[test]
fn keeps_unproven_stage_and_rejects_changed_request() {
    let source = Fixture::new();
    let target = receiver();
    let (zip, _) = compressed_story(&source);
    let request = ImportRequest::default();
    let unproven = Uuid::new_v4();
    let directory = staged_path(&target, unproven);
    fs::create_dir(&directory).unwrap();
    let file = directory.join("keep");
    fs::write(&file, b"keep").unwrap();
    assert_eq!(
        manifest_only(|| import(&target, &zip, unproven, &request))
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(fs::read(file).unwrap(), b"keep");

    let codecs = RestoreCodecRegistry::default();
    let job = Uuid::new_v4();
    let staged = stage_import_package(target.vault(), &zip, job, &codecs).unwrap();
    let cancel = AtomicBool::new(true);
    let original = state(&target);
    let result = crate::foundation::n1_vault::import::vault_import_with_cancel(
        target.vault(),
        staged,
        &codecs,
        &request,
        &cancel,
    );
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    assert!(proof_path(&staged_path(&target, job)).is_file());
    let changed = ImportRequest {
        allow_partial: true,
        ..request
    };
    let result = manifest_only(|| import(&target, &zip, job, &changed));
    assert_eq!(result.unwrap_err().code, "conflict.state");
    assert_eq!(state(&target), original);
    assert!(staged_path(&target, job).is_dir());
}

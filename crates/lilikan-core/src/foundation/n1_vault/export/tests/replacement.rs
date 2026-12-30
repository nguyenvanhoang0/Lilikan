use super::*;

const AUTHOR_EDIT: &[u8] = "Tác giả sửa ngoài Lilikan".as_bytes();
const FIRST_CHAPTER: &str = "001-Gặp lại.md";
const SINGLE_CHAPTER: &str = "003-Gặp lại.md";
const SECOND_CHAPTER: &str = "002-Chương 2 Ra khơi.md";
const THIRD_CHAPTER: &str = "003-Gặp lại.md";
const STAGED: &str = "markdown_export.after_stage";

fn chapter_request(fixture: &StoryFixture) -> MarkdownExportRequest {
    let mut request = fixture.request();
    request.scope = ExportScope::Chapter(fixture.third.chapter_id);
    request
}

fn assert_conflicting_files(error: AppError, names: &[&str]) {
    assert_eq!(error.code, "conflict.state");
    let fields = error.fields.expect("expected structured file conflicts");
    assert_eq!(fields.len(), names.len());
    for (field, name) in fields.iter().zip(names) {
        assert_eq!(field.field, *name);
        assert_eq!(field.reason_key, "exists");
    }
}

// Nghiệm thu P-A39, ca 1: một tệp tác giả đã sửa phải được liệt kê và giữ nguyên.
#[test]
fn lists_the_edited_chapter_without_replacing_it() {
    let fixture = StoryFixture::new();
    fixture.run(chapter_request(&fixture));
    let path = fixture.output.join(SINGLE_CHAPTER);
    fs::write(&path, AUTHOR_EDIT).unwrap();
    let job = fixture
        .vault
        .enqueue_markdown_export(chapter_request(&fixture))
        .unwrap();

    let error = fixture
        .vault
        .run_markdown_export(job, &AtomicBool::new(false))
        .unwrap_err();

    assert_eq!(fs::read(path).unwrap(), AUTHOR_EDIT);
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
    assert_conflicting_files(error, &[SINGLE_CHAPTER]);
}

// Nghiệm thu P-A39, ca 2: lượt mới giữ bản cũ cho tới khi đổi tên tệp tạm.
#[test]
fn replaces_an_edited_chapter_after_staging_with_a_new_job() {
    let fixture = StoryFixture::new();
    fixture.run(chapter_request(&fixture));
    let path = fixture.output.join(SINGLE_CHAPTER);
    let expected = fs::read(&path).unwrap();
    fs::write(&path, AUTHOR_EDIT).unwrap();
    let original_job = fixture
        .vault
        .enqueue_markdown_export(chapter_request(&fixture))
        .unwrap();
    let cancel = AtomicBool::new(false);
    let error = fixture
        .vault
        .run_markdown_export(original_job, &cancel)
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");

    let mut retry = chapter_request(&fixture);
    retry.job_id = original_job;
    retry.replace_existing = true;
    let error = fixture.vault.enqueue_markdown_export(retry).unwrap_err();
    assert_eq!(error.code, "conflict.state");

    let mut request = chapter_request(&fixture);
    request.replace_existing = true;
    let job = fixture.vault.enqueue_markdown_export(request).unwrap();
    assert_ne!(job, original_job);
    let (result, visits) = with_breakpoints(&[(STAGED, NonZeroUsize::MIN)], || {
        fixture.vault.run_markdown_export(job, &cancel)
    })
    .unwrap();

    assert!(result.is_err());
    assert_eq!(
        visits.get(STAGED),
        Some(&1),
        "must reach the staging boundary"
    );
    assert_eq!(fs::read(&path).unwrap(), AUTHOR_EDIT);
    assert_eq!(
        fs::read(fixture.output.join(format!(".{}.tmp", job.simple()))).unwrap(),
        expected
    );
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
    let status = fixture.vault.run_markdown_export(job, &cancel).unwrap();
    assert_eq!((status.phase, status.item_count), (JobPhase::Done, 1));
    assert_eq!(fs::read(path).unwrap(), expected);
    assert_eq!(fixture.names(), [SINGLE_CHAPTER]);
}

// Nghiệm thu P-A39, ca 3: hồi quy, xanh trên mã cũ.
#[test]
fn accepts_identical_chapter_bytes_without_publication() {
    let fixture = StoryFixture::new();
    fixture.run(chapter_request(&fixture));
    let path = fixture.output.join(SINGLE_CHAPTER);
    let expected = fs::read(&path).unwrap();
    let job = fixture
        .vault
        .enqueue_markdown_export(chapter_request(&fixture))
        .unwrap();

    let (result, visits) = with_breakpoints(&[], || {
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
    })
    .unwrap();

    let status = result.unwrap();
    assert_eq!((status.phase, status.item_count), (JobPhase::Done, 1));
    assert_eq!(visits.get(PUBLISHED), None);
    assert_eq!(visits.get(STAGED), None);
    assert_eq!(fs::read(path).unwrap(), expected);
}

// Nghiệm thu P-A39, ca 5: xung đột ở mục 2 chặn cả lượt.
#[test]
fn scans_later_conflicts_before_publishing_the_first_chapter() {
    let fixture = StoryFixture::new();
    let path = fixture.output.join(SECOND_CHAPTER);
    fs::write(&path, AUTHOR_EDIT).unwrap();
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();

    let (result, visits) = with_breakpoints(&[], || {
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
    })
    .unwrap();

    let error = result.unwrap_err();
    assert_eq!(
        visits.get(PUBLISHED),
        None,
        "chapter 1 was published before the conflict"
    );
    assert_eq!(visits.get(STAGED), None);
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
    assert_eq!(fixture.names(), [SECOND_CHAPTER]);
    assert_eq!(fs::read(path).unwrap(), AUTHOR_EDIT);
    assert_conflicting_files(error, &[SECOND_CHAPTER]);
}

// Nghiệm thu P-A39, ca kề ca 5: thu đủ tên, theo thứ tự xuất.
#[test]
fn lists_all_conflicting_chapters_in_export_order() {
    let fixture = StoryFixture::new();
    for name in [SECOND_CHAPTER, THIRD_CHAPTER] {
        fs::write(fixture.output.join(name), AUTHOR_EDIT).unwrap();
    }
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();

    let error = fixture
        .vault
        .run_markdown_export(job, &AtomicBool::new(false))
        .unwrap_err();

    assert_conflicting_files(error, &[SECOND_CHAPTER, THIRD_CHAPTER]);
    assert_eq!(fixture.names(), [SECOND_CHAPTER, THIRD_CHAPTER]);
}

// Nghiệm thu P-A39, ca kề ca 4: kiểm xung đột trước cả lúc khôi phục tệp đã commit.
#[test]
fn does_not_restore_a_missing_committed_file_before_checking_later_files() {
    let fixture = StoryFixture::new();
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();
    let cancel = AtomicBool::new(false);
    let (result, _) = with_breakpoints(
        &[("markdown_export.cancel_at_boundary", NonZeroUsize::MIN)],
        || fixture.vault.run_markdown_export(job, &cancel),
    )
    .unwrap();
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 1);
    fs::remove_file(fixture.output.join(FIRST_CHAPTER)).unwrap();
    fs::write(fixture.output.join(THIRD_CHAPTER), AUTHOR_EDIT).unwrap();

    let (result, visits) = with_breakpoints(&[], || {
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
    })
    .unwrap();

    let error = result.unwrap_err();
    assert_eq!(
        visits.get(STAGED),
        None,
        "a file was staged before detecting the conflict"
    );
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 1);
    assert_eq!(fixture.names(), [THIRD_CHAPTER]);
    assert_conflicting_files(error, &[THIRD_CHAPTER]);
}

// Nghiệm thu P-A39, ca kề ca 2: cờ chỉ cho phép thay tệp thường.
#[test]
fn refuses_a_directory_at_the_chapter_path_even_with_replacement_enabled() {
    let fixture = StoryFixture::new();
    fs::create_dir(fixture.output.join(SECOND_CHAPTER)).unwrap();
    let mut request = fixture.request();
    request.replace_existing = true;
    let job = fixture.vault.enqueue_markdown_export(request).unwrap();

    let (result, visits) = with_breakpoints(&[], || {
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
    })
    .unwrap();

    assert_conflicting_files(result.unwrap_err(), &[SECOND_CHAPTER]);
    assert_eq!(visits.get(STAGED), None);
    assert_eq!(fixture.names(), [SECOND_CHAPTER]);
    assert!(fixture.output.join(SECOND_CHAPTER).is_dir());
}

// Nghiệm thu P-A39: việc đã lưu trước khi có cờ giữ mặc định an toàn.
#[test]
fn a_saved_request_without_the_replacement_flag_keeps_the_existing_file() {
    let fixture = StoryFixture::new();
    let job = fixture
        .vault
        .enqueue_markdown_export(chapter_request(&fixture))
        .unwrap();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE op_item_results
                 SET result = json_remove(result, '$.selection.replace_existing')
                 WHERE job_id = ?1 AND item_key = ''",
                [job.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let path = fixture.output.join(SINGLE_CHAPTER);
    fs::write(&path, AUTHOR_EDIT).unwrap();
    let error = fixture
        .vault
        .run_markdown_export(job, &AtomicBool::new(false))
        .unwrap_err();

    assert_conflicting_files(error, &[SINGLE_CHAPTER]);
    assert_eq!(fs::read(path).unwrap(), AUTHOR_EDIT);
}

const LATER_EDIT: &[u8] = "Tác giả vừa lưu thêm một đoạn".as_bytes();

fn enqueue_confirmed_export(fixture: &StoryFixture, mut request: MarkdownExportRequest) -> Uuid {
    request.replace_existing = true;
    fixture.vault.enqueue_markdown_export(request).unwrap()
}

// Duyệt P-A39 vòng 1, B1a: sau khi ghi tệp tạm, mở lại kho và giữ bản mới của tác giả.
#[test]
fn confirmed_retry_preserves_an_edit_after_staging() {
    let fixture = StoryFixture::new();
    fixture.run(chapter_request(&fixture));
    let path = fixture.output.join(SINGLE_CHAPTER);
    fs::write(&path, AUTHOR_EDIT).unwrap();
    let unconfirmed = fixture
        .vault
        .enqueue_markdown_export(chapter_request(&fixture))
        .unwrap();
    let cancel = AtomicBool::new(false);
    assert_eq!(
        fixture
            .vault
            .run_markdown_export(unconfirmed, &cancel)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    let job = enqueue_confirmed_export(&fixture, chapter_request(&fixture));
    let (result, visits) = with_breakpoints(&[(STAGED, NonZeroUsize::MIN)], || {
        fixture.vault.run_markdown_export(job, &cancel)
    })
    .unwrap();
    assert!(result.is_err());
    assert_eq!(visits.get(STAGED), Some(&1));
    assert_eq!(fs::read(&path).unwrap(), AUTHOR_EDIT);
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);

    let vault_path = fixture.vault.directory().to_owned();
    drop(fixture.vault);
    fs::write(&path, LATER_EDIT).unwrap();
    let vault = Vault::open(vault_path).unwrap();
    let result = vault.run_markdown_export(job, &cancel);

    assert_eq!(fs::read(path).unwrap(), LATER_EDIT);
    assert_eq!(vault.job_status(job).unwrap().item_count, 0);
    assert_conflicting_files(result.unwrap_err(), &[SINGLE_CHAPTER]);
}

fn interrupt_second_publication(fixture: &StoryFixture) -> Uuid {
    let path = fixture.output.join(SECOND_CHAPTER);
    fs::write(&path, AUTHOR_EDIT).unwrap();
    let job = enqueue_confirmed_export(fixture, fixture.request());
    let (result, visits) = with_breakpoints(&[(PUBLISHED, NonZeroUsize::new(2).unwrap())], || {
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
    })
    .unwrap();
    assert!(result.is_err());
    assert_eq!(visits.get(PUBLISHED), Some(&2));
    assert_eq!(fs::read(path).unwrap(), expected(SECOND_CHAPTER).as_bytes());
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 1);
    job
}

// Duyệt P-A39 vòng 1, B1b: tệp 2 đã đổi tên nhưng tiến độ mới commit tệp 1.
#[test]
fn confirmed_retry_preserves_an_edit_after_uncommitted_publication() {
    let fixture = StoryFixture::new();
    let job = interrupt_second_publication(&fixture);
    let path = fixture.output.join(SECOND_CHAPTER);
    fs::write(&path, LATER_EDIT).unwrap();

    let result = fixture
        .vault
        .run_markdown_export(job, &AtomicBool::new(false));

    assert_eq!(fs::read(path).unwrap(), LATER_EDIT);
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 1);
    assert!(!fixture.output.join(THIRD_CHAPTER).exists());
    assert_conflicting_files(result.unwrap_err(), &[SECOND_CHAPTER]);
}

// Duyệt P-A39 vòng 1, kề B1b: hồi quy, xanh trên mã cũ nếu tệp 2 giữ nguyên.
#[test]
fn confirmed_retry_reuses_an_unchanged_uncommitted_publication() {
    let fixture = StoryFixture::new();
    let job = interrupt_second_publication(&fixture);
    let (status, visits) = with_breakpoints(&[], || {
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
            .unwrap()
    })
    .unwrap();

    assert_eq!((status.phase, status.item_count), (JobPhase::Done, 3));
    assert_eq!(visits.get(PUBLISHED), Some(&1));
    assert_eq!(
        fs::read(fixture.output.join(SECOND_CHAPTER)).unwrap(),
        expected(SECOND_CHAPTER).as_bytes()
    );
}

// Duyệt P-A39 vòng 1, B1c: tệp 3 mới xuất hiện sau khi xác nhận chỉ tệp 1.
#[test]
fn confirmed_retry_preserves_a_new_file_and_does_not_publish_earlier_files() {
    let fixture = StoryFixture::new();
    fs::write(fixture.output.join(FIRST_CHAPTER), AUTHOR_EDIT).unwrap();
    let job = enqueue_confirmed_export(&fixture, fixture.request());
    let cancel = AtomicBool::new(false);
    let boundary = "markdown_export.cancel_at_boundary";
    let (result, visits) = with_breakpoints(&[(boundary, NonZeroUsize::MIN)], || {
        fixture.vault.run_markdown_export(job, &cancel)
    })
    .unwrap();
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    assert_eq!(visits.get(boundary), Some(&1));
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 1);
    let path = fixture.output.join(THIRD_CHAPTER);
    fs::write(&path, LATER_EDIT).unwrap();

    let (result, visits) = with_breakpoints(&[], || {
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
    })
    .unwrap();

    assert_eq!(fs::read(path).unwrap(), LATER_EDIT);
    assert_eq!(visits.get(STAGED), None);
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 1);
    assert!(!fixture.output.join(SECOND_CHAPTER).exists());
    assert_conflicting_files(result.unwrap_err(), &[THIRD_CHAPTER]);
}

// Quyết định TL vòng 1: hồi quy, xanh trên mã cũ nếu tệp đổi trước lần kiểm cuối.
#[test]
fn final_destination_check_preserves_an_edit_during_staging() {
    let fixture = StoryFixture::new();
    let path = fixture.output.join(SINGLE_CHAPTER);
    fs::write(&path, AUTHOR_EDIT).unwrap();
    let job = enqueue_confirmed_export(&fixture, chapter_request(&fixture));
    let staged_path = path.clone();
    files::AFTER_STAGE.set(Some(Box::new(move || {
        assert_eq!(fs::read(&staged_path).unwrap(), AUTHOR_EDIT);
        fs::write(&staged_path, LATER_EDIT).unwrap();
    })));

    let (result, visits) = with_breakpoints(&[], || {
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
    })
    .unwrap();

    assert_eq!(visits.get(STAGED), Some(&1));
    assert_eq!(visits.get(PUBLISHED), None);
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
    assert_eq!(fs::read(path).unwrap(), LATER_EDIT);
    assert_conflicting_files(result.unwrap_err(), &[SINGLE_CHAPTER]);
}

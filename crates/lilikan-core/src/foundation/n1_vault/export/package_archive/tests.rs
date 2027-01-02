use std::{collections::BTreeMap, io::Read, num::NonZeroUsize};

use rusqlite::params;

use super::*;
use crate::{
    common::file_ops::{Fault, with_faults},
    foundation::n1_vault::{
        backup::{Backup, BackupPolicy, BackupRequest},
        export::{
            ExportScope,
            test_support::{StoryFixture, save, scene},
        },
    },
};

type Files = BTreeMap<String, Vec<u8>>;

// Gói ghi mã kho nguồn; kho thật có hàng này từ lúc tạo kho.
fn package_fixture() -> StoryFixture {
    let fixture = StoryFixture::new();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT OR IGNORE INTO vault_info
                    (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, 1, 1, 'test')",
                [Uuid::new_v4().as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    fixture
}

fn request(fixture: &StoryFixture, name: &str) -> PackageExportRequest {
    PackageExportRequest {
        job_id: Uuid::new_v4(),
        story_id: fixture.story_id,
        destination: fixture.output.join(name),
        replace_existing: false,
        policy_version: 1,
        config_version: 1,
    }
}

fn prepare(fixture: &StoryFixture, req: &PackageExportRequest) -> PackageExport {
    fixture
        .vault
        .prepare_package_export(req, &CodecRegistry::default())
        .unwrap()
}

fn run(export: PackageExport) -> Result<JobStatus, AppError> {
    export.run(&AtomicBool::new(false))
}

fn unzip(path: &Path) -> Files {
    let mut archive = zip::ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
    (0..archive.len())
        .map(|index| {
            let mut entry = archive.by_index(index).unwrap();
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            (entry.name().unwrap().into_owned(), bytes)
        })
        .collect()
}

fn read_folder(root: &Path) -> Files {
    fn walk(root: &Path, folder: &Path, files: &mut Files) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let text = path.to_string_lossy();
            if path.is_dir() {
                walk(root, &path, files);
            } else if !text.ends_with("-shm") && !text.ends_with(".lock") {
                // Kho đang mở thì Windows không cho đọc tệp khóa và chỉ mục bộ nhớ chung của WAL; cả hai không
                // phải dữ liệu.
                let name = path.strip_prefix(root).unwrap().to_str().unwrap();
                files.insert(name.replace('\\', "/"), fs::read(&path).unwrap());
            }
        }
    }
    let mut files = Files::new();
    walk(root, root, &mut files);
    files
}

// ID gói và giờ tạo là của riêng từng lượt chụp; mọi trường khác phải trùng.
fn without_identity(mut files: Files) -> Files {
    let mut manifest: serde_json::Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    for field in ["package_id", "created_utc_ms"] {
        assert!(manifest.as_object_mut().unwrap().remove(field).is_some());
    }
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    files
}

fn backup(fixture: &StoryFixture) -> Files {
    let destination = fixture._root.0.join("backups");
    fs::create_dir_all(&destination).unwrap();
    let clock = SystemClock::default();
    let generation = Backup::new(&fixture.vault, &clock)
        .run(
            Uuid::new_v4(),
            &BackupRequest {
                destination: &destination,
                scope: PackageScope::Story(fixture.story_id.0),
                policy: BackupPolicy::Manual,
                policy_version: 1,
                config_version: 1,
                tz_offset_min: 0,
                shared_dependencies: None,
                journal_mark: None,
            },
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
    read_folder(&generation.package_directory())
}

// Nghiệm thu P-A90: ca 2, giải nén ra đúng từng byte của gói thư mục cùng mốc.
#[test]
fn archive_holds_the_same_bytes_as_the_folder_package() {
    let fixture = package_fixture();
    let export = prepare(&fixture, &request(&fixture, "Mùa gió chướng.lilikan"));
    let status = run(export).unwrap();
    let path = fixture.output.join("Mùa gió chướng.lilikan");
    assert_eq!(status.phase, JobPhase::Done);
    assert_eq!(
        status.receipt.unwrap(),
        json!({"file_name": "Mùa gió chướng.lilikan", "size_bytes": fs::metadata(&path).unwrap().len()})
    );
    assert_eq!(
        without_identity(unzip(&path)),
        without_identity(backup(&fixture))
    );
    assert_eq!(fixture.names(), ["Mùa gió chướng.lilikan"]);
}

// Nghiệm thu P-A90: ca 6, chữ gõ sau lúc bấm không vào gói.
#[test]
fn typing_during_the_export_stays_out_of_the_package() {
    let fixture = package_fixture();
    let expected = without_identity(backup(&fixture));
    let export = prepare(&fixture, &request(&fixture, "a.lilikan"));
    save(
        &fixture.vault,
        fixture.context_id,
        fixture.second.doc_id,
        scene(),
    );
    run(export).unwrap();
    let actual = without_identity(unzip(&fixture.output.join("a.lilikan")));
    assert_eq!(actual, expected);
}

// Nghiệm thu P-A90: ca 5 và ca 11, tệp trùng tên chỉ bị thay khi đã đồng ý.
#[test]
fn an_occupied_name_needs_consent() {
    let fixture = package_fixture();
    let path = fixture.output.join("a.lilikan");
    let mut req = request(&fixture, "a.lilikan");
    // Tệp xuất hiện sau khi đã chốt mốc.
    let export = prepare(&fixture, &req);
    fs::write(&path, "Tệp của tác giả").unwrap();
    let error = run(export).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let field = &error.fields.unwrap()[0];
    assert_eq!(
        (field.field.as_str(), field.reason_key.as_str()),
        ("a.lilikan", "exists")
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "Tệp của tác giả");
    assert_eq!(fixture.names(), ["a.lilikan"]);

    req.replace_existing = true;
    run(prepare(&fixture, &req)).unwrap();
    assert!(unzip(&path).contains_key("manifest.json"));
    assert_eq!(fixture.names(), ["a.lilikan"]);

    // Thư mục trùng tên thì không bao giờ thay.
    fs::create_dir(fixture.output.join("b.lilikan")).unwrap();
    let mut folder = request(&fixture, "b.lilikan");
    folder.replace_existing = true;
    assert_eq!(
        run(prepare(&fixture, &folder)).unwrap_err().code,
        "conflict.state"
    );
}

// Nghiệm thu P-A90: ca 4, lỗi ở từng bước ghi trả đúng mã và giữ tệp cũ.
#[test]
fn a_failed_write_keeps_the_old_file_and_leaves_no_temporary() {
    // Tiền tố phải ngắn hơn lần ghi đầu, vốn chỉ là đầu mục của tệp nén.
    let full = || Fault::DiskFull { bytes_written: 1 };
    for (point, fault, code) in [
        (
            "package_export.create",
            Fault::AccessDenied,
            "io.permission",
        ),
        ("package_export.write", full(), "io.disk_full"),
        ("package_export.sync", full(), "io.disk_full"),
        (
            "package_export.rename",
            Fault::AccessDenied,
            "io.permission",
        ),
    ] {
        let fixture = package_fixture();
        let path = fixture.output.join("a.lilikan");
        fs::write(&path, "Gói tuần trước").unwrap();
        let mut req = request(&fixture, "a.lilikan");
        req.replace_existing = true;
        let export = prepare(&fixture, &req);
        // Điểm lỗi không được chạm thì `with_faults` tự báo lỗi.
        let (result, _) =
            with_faults(&[(point, NonZeroUsize::MIN, fault)], || run(export)).unwrap();
        assert_eq!(result.unwrap_err().code, code, "{point}");
        assert_eq!(fs::read_to_string(&path).unwrap(), "Gói tuần trước");
        assert_eq!(fixture.names(), ["a.lilikan"], "{point}");
    }
}

// Nghiệm thu P-A90: ca 4, hủy ở từng nhịp ghi không để lại gì.
#[test]
fn cancelling_leaves_nothing_behind() {
    let fixture = package_fixture();
    let export = prepare(&fixture, &request(&fixture, "a.lilikan"));
    let cancelled = AtomicBool::new(true);
    assert_eq!(export.run(&cancelled).unwrap_err().code, "op.cancelled");
    assert!(fixture.names().is_empty());

    // Dừng giữa hai mục của tệp nén đang ghi dở.
    let export = prepare(&fixture, &request(&fixture, "a.lilikan"));
    let temporary = fixture.output.join("half.tmp");
    let clock = SystemClock::default();
    let io = StagingIo(Some(&clock));
    let mut steps = 0;
    let error = export
        .snapshot
        .write_archive(
            &fixture.vault,
            io.create("package_export.create", &temporary).unwrap(),
            true,
            export.limits,
            (io, &mut |_| {
                steps += 1;
                if steps == 2 {
                    Err(AppError::new("op.cancelled"))
                } else {
                    Ok(())
                }
            }),
        )
        .unwrap_err();
    assert_eq!((error.code.as_str(), steps), ("op.cancelled", 2));
}

// Đồng hồ đổi tệp trong lúc lượt ghi chờ thử lại ở bước đồng bộ, tức là sau khi đã ghi đủ gói.
struct ChangingClock<F> {
    clock: SystemClock,
    change: F,
}

impl<F: Fn() + Send + Sync> Clock for ChangingClock<F> {
    fn utc_now_ms(&self) -> Result<crate::common::UtcMs, AppError> {
        self.clock.utc_now_ms()
    }

    fn monotonic_elapsed(&self) -> std::time::Duration {
        self.clock.monotonic_elapsed()
    }

    fn wait(&self, _: std::time::Duration) {
        (self.change)();
    }
}

// Sửa một byte của tệp nén.
fn damage(file: &Path) {
    let mut bytes = fs::read(file).unwrap();
    // Byte đầu của nội dung mục thứ nhất: sau đầu mục 30 byte, tên và phần thêm.
    let length = |at: usize| usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
    let at = 30 + length(26) + length(28);
    bytes[at] ^= 1;
    fs::write(file, bytes).unwrap();
}

fn run_changing(
    export: PackageExport,
    change: impl Fn() + Send + Sync,
) -> Result<JobStatus, AppError> {
    let clock = ChangingClock {
        clock: SystemClock::default(),
        change,
    };
    let fault = (
        "package_export.sync",
        NonZeroUsize::MIN,
        Fault::SharingViolation,
    );
    with_faults(&[fault], || {
        export.run_with_clock(&AtomicBool::new(false), &clock)
    })
    .unwrap()
    .0
}

// Nghiệm thu P-A90: ca 9, một byte hỏng sau khi ghi thì báo lỗi, giữ tệp cũ, không để lại tệp tạm.
#[test]
fn a_damaged_archive_is_never_published() {
    let fixture = package_fixture();
    let path = fixture.output.join("a.lilikan");
    fs::write(&path, "Gói tuần trước").unwrap();
    let mut req = request(&fixture, "a.lilikan");
    req.replace_existing = true;
    let export = prepare(&fixture, &req);
    let temporary = fixture.output.join(format!(".{}.tmp", req.job_id.simple()));
    let result = run_changing(export, || damage(&temporary));
    assert_eq!(result.unwrap_err().code, "io.unreadable");
    assert_eq!(fs::read_to_string(&path).unwrap(), "Gói tuần trước");
    assert_eq!(fixture.names(), ["a.lilikan"]);
}

// Nghiệm thu P-C50: hàng 2, tệp cùng tên xuất hiện sau khi gói tạm đã ghi xong thì không bị thay.
#[test]
fn a_file_that_appears_while_syncing_is_kept() {
    let fixture = package_fixture();
    let path = fixture.output.join("a.lilikan");
    let export = prepare(&fixture, &request(&fixture, "a.lilikan"));
    let error = run_changing(export, || fs::write(&path, "Tệp của tác giả").unwrap()).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.fields.unwrap()[0].reason_key, "exists");
    assert_eq!(fs::read_to_string(&path).unwrap(), "Tệp của tác giả");
    assert_eq!(fixture.names(), ["a.lilikan"]);
}

// Nghiệm thu P-A90: ca 9, tệp nén đọc được nhưng không khớp kê khai thì bị từ chối đúng lý do.
#[test]
fn an_archive_must_match_its_manifest() {
    let fixture = package_fixture();
    run(prepare(&fixture, &request(&fixture, "a.lilikan"))).unwrap();
    let files = unzip(&fixture.output.join("a.lilikan"));
    let payload = files
        .keys()
        .find(|name| name.starts_with("content/"))
        .unwrap()
        .clone();
    // Ghi lại tệp nén để mã CRC luôn đúng: chỉ kê khai mới phát hiện được.
    let check = |files: &Files| {
        let path = fixture._root.0.join("rebuilt.lilikan");
        let mut writer = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        for (name, bytes) in files {
            let options = zip::write::SimpleFileOptions::default();
            writer.start_file(name, options).unwrap();
            io::Write::write_all(&mut writer, bytes).unwrap();
        }
        writer.finish().unwrap();
        let limits = Limits::from_catalog().unwrap();
        verify_archive(&path, limits, &AtomicBool::new(false))
    };
    check(&files).unwrap();

    let mut altered = files.clone();
    altered.get_mut(&payload).unwrap()[0] ^= 1;
    let mut longer = files.clone();
    longer.get_mut(&payload).unwrap().push(b'\n');
    let mut missing = files.clone();
    missing.remove(&payload);
    let mut extra = files.clone();
    extra.insert("content/extra.jsonl".into(), b"{}\n".to_vec());
    for (files, reason) in [
        (altered, "SHA-256 mismatch"),
        (longer, "SHA-256 mismatch"),
        (missing, "missing"),
        (extra, "not declared"),
    ] {
        let error = check(&files).unwrap_err();
        assert_eq!(error.code, "io.unreadable", "{reason}");
        let detail = error.detail.unwrap();
        assert!(detail.contains(reason), "{detail}");
    }
}

// Nghiệm thu P-A90: gói nén quá tỷ lệ mà bộ nhập nhận thì ghi lại không nén, cùng một mốc.
#[test]
fn a_package_that_compresses_too_well_is_stored() {
    let fixture = package_fixture();
    let expected = without_identity(backup(&fixture));
    let mut export = prepare(&fixture, &request(&fixture, "a.lilikan"));
    export.limits.ratio = 1;
    save(
        &fixture.vault,
        fixture.context_id,
        fixture.second.doc_id,
        scene(),
    );
    run(export).unwrap();
    let path = fixture.output.join("a.lilikan");
    let mut archive = zip::ZipArchive::new(fs::File::open(&path).unwrap()).unwrap();
    for index in 0..archive.len() {
        assert_eq!(
            archive.by_index(index).unwrap().compression(),
            zip::CompressionMethod::Stored
        );
    }
    assert_eq!(without_identity(unzip(&path)), expected);
}

// Nghiệm thu P-A90: vượt trần của bộ nhập thì từ chối lúc xuất.
#[test]
fn a_package_over_the_import_limits_is_refused() {
    let fixture = package_fixture();
    for set in [
        |limits: &mut Limits| limits.bytes = 1_000,
        |limits: &mut Limits| limits.files = 2,
    ] {
        let mut export = prepare(&fixture, &request(&fixture, "a.lilikan"));
        set(&mut export.limits);
        assert_eq!(run(export).unwrap_err().code, "input.too_large");
        assert!(fixture.names().is_empty());
    }
}

// Nghiệm thu P-A90: ca 8 và 12, tên gợi ý dùng cùng luật làm sạch với tệp Markdown.
#[test]
fn suggested_names_are_valid_on_windows() {
    let fixture = package_fixture();
    let name = |title: &str, millis: i64| {
        fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE stories SET title = ?1 WHERE story_id = ?2",
                    params![title, fixture.story_id.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        fixture
            .vault
            .package_file_name(fixture.story_id, millis)
            .unwrap()
    };
    // 2026-12-30 23:59:59,999 giờ trên máy.
    let day = 1_798_675_199_999;
    assert_eq!(
        name("Mùa gió chướng", day),
        "Mùa gió chướng · 2026-12-30.lilikan"
    );
    assert_eq!(
        name("Mùa gió chướng", day + 1),
        "Mùa gió chướng · 2026-12-31.lilikan"
    );
    assert_eq!(
        name("Gió: đi / về?", day),
        "Gió đi  về · 2026-12-30.lilikan"
    );
    assert_eq!(name("CON", day), "CON_ · 2026-12-30.lilikan");
    assert_eq!(name("???", day), "Chưa đặt tên · 2026-12-30.lilikan");
    let long = name(&"a".repeat(300), day);
    assert!(long.ends_with(" · 2026-12-30.lilikan"));
    assert_eq!(long.encode_utf16().count(), 240);
}

fn reopen_read_only(fixture: &mut StoryFixture) {
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities
                    (capability_key, owner_part, format_version, need_to_write,
                     first_app_version, added_utc_ms)
                 VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    // Một tiến trình giữ một đối tượng cho mỗi kho, nên phải thả đối tượng cũ rồi mới mở lại.
    let directory = fixture.vault.directory().to_path_buf();
    fixture.vault = Vault::open(fixture._root.0.join("placeholder")).unwrap();
    fixture.vault = Vault::open(directory).unwrap();
    assert!(fixture.vault.is_read_only());
}

// Nghiệm thu P-A90: ca 7, dữ liệu của mô-đun chưa có codec thì từ chối và nêu mô-đun.
#[test]
fn data_without_a_codec_is_refused_by_module() {
    let fixture = package_fixture();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects
                    (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'idea', 'm01_idea', ?2, 1, 1)",
                params![Uuid::new_v4().as_bytes(), fixture.story_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let error = fixture
        .vault
        .prepare_package_export(&request(&fixture, "a.lilikan"), &CodecRegistry::default())
        .err()
        .unwrap();
    assert_eq!(error.code, "io.unreadable");
    let field = &error.fields.unwrap()[0];
    assert_eq!(
        (field.field.as_str(), field.reason_key.as_str()),
        ("m01_idea", "missing_codec")
    );
    assert!(fixture.names().is_empty());
}

fn vault_bytes(vault: &Vault) -> Files {
    read_folder(vault.directory())
}

// Nghiệm thu P-A90: ca 10 và 13, kho chỉ đọc xuất được cả hai dạng, kho không đổi một byte.
#[test]
fn a_read_only_vault_exports_without_changing() {
    let mut fixture = package_fixture();
    reopen_read_only(&mut fixture);
    let before = vault_bytes(&fixture.vault);

    run(prepare(&fixture, &request(&fixture, "a.lilikan"))).unwrap();

    let markdown = fixture.request();
    let job_id = markdown.job_id;
    let status = fixture
        .vault
        .prepare_markdown_export(markdown)
        .unwrap()
        .run(&fixture.vault, &AtomicBool::new(false))
        .unwrap();
    assert_eq!((status.phase, status.item_count), (JobPhase::Done, 3));
    assert_eq!(fixture.names().len(), 4);
    assert_eq!(
        fixture.vault.job_status(job_id).unwrap_err().code,
        "notfound.object"
    );
    assert_eq!(vault_bytes(&fixture.vault), before);

    // Luật tệp trùng giữ như kho thường: hỏi trước, và không công bố nửa chừng.
    let first = fixture.output.join("001-Gặp lại.md");
    fs::write(&first, "Tệp của tác giả").unwrap();
    fs::remove_file(fixture.output.join("002-Chương 2 Ra khơi.md")).unwrap();
    let mut again = fixture.request();
    let error = fixture
        .vault
        .prepare_markdown_export(fixture.request())
        .unwrap()
        .run(&fixture.vault, &AtomicBool::new(false))
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.fields.unwrap().len(), 1);
    assert_eq!(fixture.names().len(), 3);
    again.replace_existing = true;
    again.scope = ExportScope::Chapter(fixture.first.chapter_id);
    let status = fixture
        .vault
        .prepare_markdown_export(again)
        .unwrap()
        .run(&fixture.vault, &AtomicBool::new(false))
        .unwrap();
    assert_eq!(status.receipt.unwrap()["file_name"], "001-Gặp lại.md");
    assert_ne!(fs::read_to_string(&first).unwrap(), "Tệp của tác giả");
}

// Nghiệm thu P-A90: Truyện không còn trên Kệ thì từ chối trước khi tạo tệp.
#[test]
fn unknown_stories_and_missing_folders_are_refused() {
    let fixture = package_fixture();
    let codecs = CodecRegistry::default();
    let mut req = request(&fixture, "a.lilikan");
    req.story_id = StoryId::from_bytes([7; 16]);
    let refused = |req: &PackageExportRequest| {
        fixture
            .vault
            .prepare_package_export(req, &codecs)
            .err()
            .unwrap()
            .code
    };
    assert_eq!(refused(&req), "notfound.object");
    let mut lost = request(&fixture, "a.lilikan");
    lost.destination = fixture.output.join("missing").join("a.lilikan");
    assert_eq!(refused(&lost), "io.unreadable");
    assert!(fixture.names().is_empty());
}

// Nghiệm thu P-A90: ca 9, số đo cho kho lớn; chạy tay bằng `--ignored --nocapture`.
#[test]
#[ignore = "measurement"]
#[allow(clippy::print_stdout)]
fn measures_a_large_story() {
    let fixture = package_fixture();
    let paragraphs = (0..4_000)
        .map(|index| {
            let words = (0..50)
                .map(|word| format!("chữ{}", (index * 31 + word * 17) % 9_973))
                .collect::<Vec<_>>()
                .join(" ");
            json!({"type": "paragraph", "attrs": {"id": format!("p{index}")},
                   "content": [{"type": "text", "text": words}]})
        })
        .collect::<Vec<_>>();
    for round in 0..100 {
        let mut content = paragraphs.clone();
        content[0]["content"][0]["text"] = format!("Lượt {round}").into();
        save(
            &fixture.vault,
            fixture.context_id,
            fixture.second.doc_id,
            json!({"type": "doc", "content": content}),
        );
    }
    let started = std::time::Instant::now();
    let status = run(prepare(&fixture, &request(&fixture, "a.lilikan"))).unwrap();
    println!("{:?} in {:?}", status.receipt, started.elapsed());
}

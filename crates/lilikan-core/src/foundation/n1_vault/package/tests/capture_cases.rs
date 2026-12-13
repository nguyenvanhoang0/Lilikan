use std::{env, process::Command, thread};

use super::*;

// Nghiệm thu P-A15 ca 1: đủ ảnh và hash ở mốc 41, chỉ ghi vùng tạm.
#[test]
fn c01_capture_story_in_staging() {
    let fixture = Fixture::new();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    assert_eq!(capture(&req, &mut |_| Ok(())).unwrap(), req.stage());
    success(&req.stage(), &fixture);
    let data = open_package(&req.stage()).unwrap();
    assert_eq!(
        data.records
            .iter()
            .filter(|r| r["kind"] == "doc_revision")
            .count(),
        3
    );
    let manifest = load_manifest(&req.stage());
    let content = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["kind"] == "content")
        .unwrap();
    assert_eq!(
        fs::read_to_string(req.stage().join(content["path"].as_str().unwrap()))
            .unwrap()
            .lines()
            .count(),
        1
    );
}

// Nghiệm thu P-A15 ca 2: bảo vệ từ trước khi chụp đến byte cuối và bỏ qua commit 42.
#[test]
fn c02_commit_during_asset_copy() {
    let fixture = Fixture::new();
    fixture.link_images_to_story_head();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let mut before = false;
    let mut chunk_hashes = Vec::new();
    let mut chunk_holds = true;
    let mut finished = 0;
    capture(&req, &mut |phase| {
        match phase {
            Phase::BeforeSnapshot => {
                before = fixture
                    .hashes
                    .iter()
                    .all(|hash| asset_held(&fixture.vault, hash))
            }
            Phase::AssetChunk(hash) => {
                assert!(fixture.hashes.iter().any(|expected| expected == hash));
                chunk_holds &= fixture
                    .hashes
                    .iter()
                    .all(|hash| asset_held(&fixture.vault, hash));
                if chunk_hashes.is_empty() {
                    Fixture::advance(&fixture.vault);
                }
                chunk_hashes.push(hash.to_owned());
            }
            Phase::AfterAsset => {
                finished += 1;
                chunk_holds &= fixture
                    .hashes
                    .iter()
                    .all(|hash| asset_held(&fixture.vault, hash));
            }
            _ => {}
        }
        Ok(())
    })
    .unwrap();
    assert!(chunk_hashes.len() >= 3);
    assert_eq!(finished, 3);
    assert_eq!(
        fixture
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(
                    conn.query_row("SELECT MAX(seq) FROM core_events", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                )
            })
            .unwrap(),
        42
    );
    assert!(
        before && chunk_holds,
        "Asset protection must span the snapshot and copy"
    );
    success(&req.stage(), &fixture);
    let read = open_package(&req.stage()).unwrap();
    let captured_head = read
        .records
        .iter()
        .find(|record| record["kind"] == "doc_head")
        .unwrap();
    assert_eq!(
        captured_head["working_revision_id"],
        Uuid::from_u128(4103).to_string()
    );
    assert!(!read.records.iter().any(|row| row["title"] == "Mốc 42"));
    let current = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT h.working_revision_id,count(a.asset_id) FROM doc_heads h
             JOIN doc_revisions r ON r.revision_id=h.working_revision_id
             JOIN content_assets a ON a.content_key=r.content_key WHERE h.doc_id=?1",
                [Uuid::from_u128(41).as_bytes()],
                |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, i64>(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(current, (Uuid::from_u128(4199), 2));
}

// Nghiệm thu P-A15 ca 3: thao tác ghi ảnh thứ ba lỗi sau hai tệp đã ghi đủ.
#[test]
fn c03_write_failure_after_two_assets() {
    let fixture = Fixture::new();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let mut finished = 0;
    let mut hit = false;
    let error = capture(&req, &mut |phase| {
        if matches!(phase, Phase::AfterAsset) {
            finished += 1;
        }
        if let Phase::BeforeAsset(path) = phase
            && finished == 2
        {
            assert_eq!(
                files(&req.stage())
                    .iter()
                    .filter(|p| p.starts_with("assets/"))
                    .count(),
                2
            );
            fs::create_dir(path).unwrap();
            hit = true;
        }
        Ok(())
    });
    assert!(hit && error.is_err());
    assert_eq!(active_holds(&fixture.vault), 0);
    assert_eq!(generations(&fixture), ["40"]);
    let interrupted = req.stage();
    let job = req.job;
    let fixture = fixture.reopen();
    assert!(open_package(&interrupted).is_err());
    let retry = Capture {
        job,
        ..Capture::new(&fixture, Scope::Story(STORY))
    };
    success(&capture(&retry, &mut |_| Ok(())).unwrap(), &fixture);
}

// Nghiệm thu P-A15 ca 4: nhận hủy tại lô đã đóng, trước khi mở lô kế.
#[test]
fn c04_cancel_at_first_batch() {
    let fixture = Fixture::new();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let mut batches = 0;
    let failure = capture(&req, &mut |phase| {
        if let Phase::AfterBatch(path) = phase {
            batches += 1;
            assert!(fs::metadata(path).unwrap().len() > 0);
            assert_eq!(files(&req.stage()).len(), 1);
            return Err(AppError::new("op.cancelled"));
        }
        Ok(())
    });
    assert_eq!(batches, 1);
    assert_eq!(failure.unwrap_err().code, "op.cancelled");
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(open_package(&req.stage()).is_err());
    let job = req.job;
    let fixture = fixture.reopen();
    let retry = Capture {
        job,
        ..Capture::new(&fixture, Scope::Story(STORY))
    };
    success(&capture(&retry, &mut |_| Ok(())).unwrap(), &fixture);
}

// Nghiệm thu P-A15 ca 9: ảnh nguồn mất byte, chi tiết chứa đúng hash.
#[test]
fn c09_missing_source_hash_is_reported() {
    let fixture = Fixture::new();
    let hash = &fixture.hashes[1];
    fs::remove_file(
        fixture
            .vault
            .directory()
            .join("assets")
            .join(&hash[..2])
            .join(hash),
    )
    .unwrap();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let error = capture(&req, &mut |_| Ok(())).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(open_package(&req.stage()).is_err());
    assert!(error.detail.unwrap().contains(hash));
    assert!(!req.stage().exists());
}

// Nghiệm thu P-A15 ca 10: codec Wiki xuất dữ liệu dù tính năng đang tắt.
#[test]
fn c10_wiki_codec_is_independent_of_enablement() {
    let fixture = Fixture::new();
    fixture.add_wiki();
    let mut req = Capture::new(&fixture, Scope::Story(STORY));
    req.wiki = true;
    let path = capture(&req, &mut |_| Ok(())).unwrap();
    let records = fs::read_to_string(path.join("records/modules/wiki/000001.jsonl")).unwrap();
    assert_eq!(records.lines().count(), 12);
    assert_eq!(
        load_manifest(&path)["module_codecs"]["wiki"],
        "records/modules/wiki"
    );
}

// Nghiệm thu P-A15 ca 12: hồi quy, xanh trên mã cũ tại biên khóa P-A09.
#[test]
fn c12_second_process_is_locked() {
    const WORKSPACE: &str = "LILIKAN_A15_LOCK_WORKSPACE";
    if let Some(path) = env::var_os(WORKSPACE) {
        assert_eq!(Vault::open(path).err().unwrap().code, "vault.locked");
        return;
    }
    let fixture = Fixture::new();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let mut child_ran = false;
    let result = capture(&req, &mut |phase| {
        if matches!(phase, Phase::BeforeSnapshot) {
            let module = module_path!().split_once("::").unwrap().1;
            let test = format!("{module}::c12_second_process_is_locked");
            let child = Command::new(env::current_exe().unwrap())
                .args(["--exact", &test])
                .env(WORKSPACE, fixture.vault.directory())
                .output()
                .unwrap();
            let output = String::from_utf8_lossy(&child.stdout);
            assert!(
                child.status.success() && output.contains("1 passed"),
                "{output}"
            );
            child_ran = true;
        }
        Ok(())
    });
    assert!(result.unwrap().is_dir() && child_ran);
    assert_eq!(generations(&fixture), ["40"]);
}

// Nghiệm thu P-A15 ca 13: commit thật xen giữa hai lần đọc phạm vi trong một snapshot.
#[test]
fn c13_all_library_has_one_snapshot() {
    let fixture = Fixture::new();
    let req = Capture::new(&fixture, Scope::Library);
    let mut observed = Vec::new();
    let path = capture(&req, &mut |phase| {
        if let Phase::AfterScope(scope) = phase {
            observed.push(scope);
            if observed.len() == 1 {
                thread::scope(|s| s.spawn(|| Fixture::advance(&fixture.vault)).join().unwrap());
            }
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(observed, [fixture::LIBRARY, STORY, fixture::OTHER]);
    assert_eq!(
        fixture
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(
                    conn.query_row("SELECT MAX(seq) FROM core_events", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                )
            })
            .unwrap(),
        42
    );
    let opened = open_package(&path).unwrap();
    let titles: Vec<_> = opened
        .records
        .iter()
        .filter(|r| r["kind"] == "doc")
        .map(|r| &r["title"])
        .collect();
    assert_eq!(titles.len(), 3);
    assert!(
        !titles.iter().any(|title| **title == "Mốc 42"),
        "{titles:?}"
    );
    assert_eq!(
        opened
            .records
            .iter()
            .filter(|r| r["kind"] == "story")
            .count(),
        2
    );
    success(&path, &fixture);
}

// Nghiệm thu P-A15 ca 14: nháp có Doc, mốc và blob, không kéo dữ liệu Truyện.
#[test]
fn c14_draft_package_excludes_stories() {
    let fixture = Fixture::new();
    let req = Capture::new(&fixture, Scope::LibraryItem(DRAFT));
    let path = capture(&req, &mut |_| Ok(())).unwrap();
    let opened = open_package(&path).unwrap();
    assert!(!opened.records.iter().any(|r| r["kind"] == "story"));
    assert!(
        opened
            .records
            .iter()
            .any(|r| r["kind"] == "doc" && r["id"] == DRAFT.to_string())
    );
    assert_eq!(
        opened
            .records
            .iter()
            .filter(|r| r["kind"] == "doc_revision")
            .count(),
        3
    );
    assert!(files(&path).iter().any(|file| file.starts_with("content/")));
}

// Nghiệm thu P-A15 ca kề 4: đường gọi công khai kiểm hủy sau khi ghi lô đầu.
#[test]
fn cancellation_callback_stops_before_second_batch() {
    let fixture = Fixture::new();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let stage = req.stage();
    let mut reached = false;
    let result = super::super::capture_package(
        &fixture.vault,
        &CaptureRequest {
            destination: &fixture.destination,
            job_id: req.job,
            scope: req.scope,
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || {
            let paths = files(&stage);
            if paths.is_empty() {
                return false;
            }
            assert_eq!(paths.len(), 1);
            reached = true;
            true
        },
    );
    assert!(reached);
    assert_eq!(result.err().unwrap().code, "op.cancelled");
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(!stage.exists());
}

// Nghiệm thu P-A15 ca kề 14: liên kết ngược của Truyện khác không kéo vị trí riêng vào gói.
#[test]
fn story_excludes_reverse_placements_from_another_scope() {
    use rusqlite::params;

    let fixture = Fixture::new();
    let story_doc = Uuid::from_u128(41);
    let other_context = Uuid::from_u128(21);
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO doc_placements VALUES (?1,?2,?3,NULL,'a')",
                params![
                    other_context.as_bytes(),
                    story_doc.as_bytes(),
                    fixture::OTHER.as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let result = open_package(&capture(&req, &mut |_| Ok(())).unwrap()).unwrap();
    let positions: Vec<_> = result
        .records
        .iter()
        .filter(|r| r["kind"] == "doc_placement")
        .collect();
    assert_eq!(positions.len(), 1);
    assert_eq!(positions[0]["doc_id"], story_doc.to_string());
    assert_ne!(positions[0]["context_id"], other_context.to_string());
}

// Nghiệm thu P-A15 ca kề 10: mục mô-đun được chọn cần codec mới chụp đủ.
#[test]
fn missing_codec_cannot_silently_drop_selected_module_objects() {
    let fixture = Fixture::new();
    fixture.add_wiki();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let error = capture(&req, &mut |_| Ok(())).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(
        error
            .detail
            .unwrap()
            .contains("Missing module exchange record")
    );
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(!req.stage().exists());
}

// Nghiệm thu P-A24: phiên bản hiện hành và lịch sử giữ siêu dữ liệu của đúng hash.
#[test]
fn captures_asset_version_metadata() {
    use crate::foundation::n1_vault::assets::AssetInput;
    use rusqlite::params;

    let fixture = Fixture::new();
    let id = Uuid::from_u128(301);
    let png = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/hop-dong/mau-bo-tep/goi-truyen/assets/d3/d3f71b3bc10f9c97954f448e565def1c1424392ad2a9254a74b744da18490feb"
    ));
    let jpeg = include_bytes!("asset-version.jpg");
    let blobs = [(&png[..], "image/png", 8), (&jpeg[..], "image/jpeg", 26)];
    let mut hashes = Vec::new();
    for (index, (bytes, mime, first_seen)) in blobs.into_iter().enumerate() {
        fixture.clock.set_utc_ms(first_seen);
        let staged = fixture
            .vault
            .stage_asset(
                bytes,
                AssetInput {
                    byte_size: bytes.len() as u64,
                    mime_type: mime,
                    sha256: None,
                },
                |_, _| Ok(()),
            )
            .unwrap();
        hashes.push(fixture.vault.write(DbFile::Workspace, |tx| {
            let image = fixture.vault.publish_asset(tx, staged)?;
            if index == 0 {
                tx.execute("UPDATE asset_items SET created_utc_ms=10 WHERE asset_id=?1", [id.as_bytes()])?;
                tx.execute(
                    "UPDATE asset_versions SET sha256=?2,created_utc_ms=10 WHERE asset_id=?1 AND ver=1",
                    params![id.as_bytes(), image.sha256],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO asset_versions (asset_id,ver,sha256,created_utc_ms)
                     VALUES (?1,2,?2,30), (?1,3,?2,40)",
                    params![id.as_bytes(), image.sha256],
                )?;
                tx.execute("UPDATE asset_items SET current_ver=3 WHERE asset_id=?1", [id.as_bytes()])?;
            }
            Ok(image.sha256)
        }).unwrap());
    }
    assert_ne!(hashes[0], hashes[1]);

    let req = Capture::new(&fixture, Scope::Story(STORY));
    let path = capture(&req, &mut |_| Ok(())).unwrap();
    let package = open_package(&path).unwrap();
    let id = id.to_string();
    let current = package
        .records
        .iter()
        .find(|r| r["kind"] == "asset" && r["id"] == id)
        .unwrap();
    assert_eq!(current["created_utc_ms"], 10);
    assert_eq!(current["version_created_utc_ms"], 40);
    assert_eq!(current["ver"], 3);
    assert_eq!(current["sha256"], hashes[1]);
    assert_eq!(current["mime"], "image/jpeg");
    assert_eq!(current["first_seen_utc_ms"], 26);
    for (version, source, created) in [(1, 0, 10), (2, 1, 30)] {
        let previous = package
            .records
            .iter()
            .find(|r| r["kind"] == "asset_version" && r["asset_id"] == id && r["ver"] == version)
            .unwrap();
        assert_eq!(previous["created_utc_ms"], created);
        assert_eq!(previous["sha256"], hashes[source]);
        assert_eq!(previous["mime"], blobs[source].1);
        assert_eq!(previous["first_seen_utc_ms"], blobs[source].2);
    }
    let manifest = load_manifest(&path);
    let entries = manifest["files"].as_array().unwrap();
    for (hash, (source, _, _)) in hashes.iter().zip(blobs) {
        let mut matches = entries
            .iter()
            .filter(|r| r["kind"] == "asset" && r["sha256"] == *hash);
        let file = matches.next().unwrap();
        assert!(matches.next().is_none());
        let bytes = fs::read(path.join(file["path"].as_str().unwrap())).unwrap();
        assert_eq!(bytes, source);
        assert_eq!(&format!("{:x}", Sha256::digest(&bytes)), hash);
    }

    let repeated = capture(
        &Capture::new(&fixture, Scope::Story(STORY)),
        &mut |_| Ok(()),
    )
    .unwrap();
    let batches: Vec<_> = files(&path)
        .into_iter()
        .filter(|p| p.ends_with(".jsonl"))
        .collect();
    assert!(!batches.is_empty());
    for batch in batches {
        assert_eq!(
            fs::read(path.join(&batch)).unwrap(),
            fs::read(repeated.join(&batch)).unwrap()
        );
    }
}

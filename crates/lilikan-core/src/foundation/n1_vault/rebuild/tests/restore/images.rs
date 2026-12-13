use std::{fs, path::Path, sync::Arc};

use rusqlite::params;
use uuid::Uuid;

use super::{
    D03, RestoreFixture, fixture_codecs, library::capture, package_fixture::rewrite_records,
    vault_backup_restore,
};
use crate::{
    common::clock::TestClock,
    foundation::n1_vault::{
        assets::AssetInput,
        object_registry::create_object,
        opening::vault_open_with_clock,
        rebuild::tests::{library_scope, workspace_request},
        storage::{DbFile, Vault},
    },
};

const PNG_PATH: &str =
    "goi-truyen/assets/d3/d3f71b3bc10f9c97954f448e565def1c1424392ad2a9254a74b744da18490feb";
const JPEG: &[u8] = include_bytes!("../../../package/tests/asset-version.jpg");

struct PackageData {
    fixture: RestoreFixture,
    asset: Uuid,
    hashes: [String; 2],
}

fn captured_images(reuse_png: bool) -> PackageData {
    let mut fixture = RestoreFixture::new("goi-truyen");
    let folder = fixture.root.folder("original");
    let snapshots = fixture.root.folder("snapshots");
    let clock = Arc::new(TestClock::new(8));
    let (source, _) = vault_open_with_clock(
        workspace_request(&fixture.root.0, "original-workspace", Some(&folder)),
        clock.clone(),
    )
    .unwrap();
    let asset = Uuid::new_v4();
    let png = fs::read(Path::new(D03).join(PNG_PATH)).unwrap();
    let scope = library_scope(&source);
    let first = source
        .stage_asset(&png[..], image(&png, "image/png"), |_, _| Ok(()))
        .unwrap();
    let first_hash = source.write(DbFile::Workspace, |tx| {
        let binary = source.publish_asset(tx, first)?;
        create_object(tx, asset, "asset", Some(scope), 10)?;
        tx.execute(
            "INSERT INTO asset_items (asset_id, owner_scope_id, display_name, created_utc_ms)
             VALUES (?1, ?2, 'Ảnh', 10)",
            params![asset.as_bytes(), scope.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO asset_versions (asset_id, ver, sha256, created_utc_ms) VALUES (?1, 1, ?2, 10)",
            params![asset.as_bytes(), binary.sha256],
        )?;
        Ok(binary.sha256)
    }).unwrap();

    clock.set_utc_ms(29);
    let (bytes, mime) = if reuse_png {
        (&png[..], "image/png")
    } else {
        (JPEG, "image/jpeg")
    };
    let second = source
        .stage_asset(bytes, image(bytes, mime), |_, _| Ok(()))
        .unwrap();
    let second_hash = source.write(DbFile::Workspace, |tx| {
        let binary = source.publish_asset(tx, second)?;
        tx.execute(
            "INSERT INTO asset_versions (asset_id, ver, sha256, created_utc_ms) VALUES (?1, 2, ?2, 30)",
            params![asset.as_bytes(), binary.sha256],
        )?;
        tx.execute("UPDATE asset_items SET current_ver = 2 WHERE asset_id = ?1", [asset.as_bytes()])?;
        Ok(binary.sha256)
    }).unwrap();
    fixture.source = capture(&source, &snapshots);
    PackageData {
        fixture,
        asset,
        hashes: [first_hash, second_hash],
    }
}

fn image<'a>(bytes: &[u8], mime_type: &'a str) -> AssetInput<'a> {
    AssetInput {
        byte_size: bytes.len() as u64,
        mime_type,
        sha256: None,
    }
}

fn omit_package_metadata(
    input: &PackageData,
    keep_version_time: bool,
    keep_old_mime: bool,
    keep_first_seen: bool,
) {
    rewrite_records(&input.fixture.source, |row| {
        let kind = row["kind"].as_str().unwrap();
        let omit_time = kind == "asset" && !keep_version_time;
        let omit_mime = kind == "asset_version" && !keep_old_mime;
        let omit_first_seen = matches!(kind, "asset" | "asset_version") && !keep_first_seen;
        let fields = row.as_object_mut().unwrap();
        if omit_time {
            fields.remove("version_created_utc_ms");
        }
        if omit_mime {
            fields.remove("mime");
        }
        if omit_first_seen {
            fields.remove("first_seen_utc_ms");
        }
    });
}

fn assert_restored_images(vault: &Vault, input: &PackageData, first_seen: [i64; 2]) {
    let rows = vault
        .read(DbFile::Workspace, |db| {
            let mut select = db.prepare(
                "SELECT i.current_ver, i.created_utc_ms, v.ver, v.created_utc_ms,
                    a.sha256, a.mime_type, a.first_seen_utc_ms
             FROM asset_items i JOIN asset_versions v USING (asset_id)
             JOIN asset_objects a USING (sha256)
             WHERE i.asset_id = ?1 ORDER BY v.ver",
            )?;
            let query = select.query_map([input.asset.as_bytes()], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                ))
            })?;
            Ok(query.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap();
    assert_eq!(
        rows,
        vec![
            (
                2,
                10,
                1,
                10,
                input.hashes[0].clone(),
                "image/png".to_owned(),
                first_seen[0]
            ),
            (
                2,
                10,
                2,
                30,
                input.hashes[1].clone(),
                "image/jpeg".to_owned(),
                first_seen[1]
            ),
        ]
    );
    for hash in &input.hashes {
        let rel = Path::new("assets").join(&hash[..2]).join(hash);
        assert_eq!(
            fs::read(vault.directory().join(&rel)).unwrap(),
            fs::read(input.fixture.source.join(&rel)).unwrap()
        );
    }
}

// Nghiệm thu P-A17 và P-A24. Nhánh đầu dựng trực tiếp gói từ bộ chụp
// thật. Nhánh lùi của gói cũ chỉ bỏ giờ thấy đầu rồi tạo lại checksum.
#[test]
fn restores_image_version_times_and_mime_from_their_own_hashes() {
    for first_seen in [true, false] {
        let input = captured_images(false);
        if !first_seen {
            omit_package_metadata(&input, true, true, false);
        }
        let result = vault_backup_restore(
            &input.fixture.request(),
            &fixture_codecs(),
            &input.fixture.registry(),
        )
        .unwrap();
        assert_restored_images(
            &input.fixture.registry().opened(result.vault_id),
            &input,
            if first_seen { [8, 29] } else { [10, 30] },
        );
    }
}

#[test]
fn rejects_incomplete_image_version_metadata_without_publishing() {
    for (version_time, old_mime) in [(false, true), (true, false)] {
        let input = captured_images(false);
        omit_package_metadata(&input, version_time, old_mime, false);
        let before = fs::read(input.fixture.source.join("manifest.json")).unwrap();
        let error = vault_backup_restore(
            &input.fixture.request(),
            &fixture_codecs(),
            &input.fixture.registry(),
        )
        .unwrap_err();
        assert_eq!(error.code, "io.unreadable");
        let detail = error.detail.unwrap();
        if version_time {
            assert!(detail.contains(&input.hashes[0]), "{detail}");
        } else {
            assert!(
                detail.contains(&input.asset.to_string()) && detail.contains("version 2"),
                "{detail}"
            );
        }
        assert_eq!(input.fixture.registry().registered(), 0);
        assert!(!input.fixture.stage().exists());
        assert_eq!(
            fs::read(input.fixture.source.join("manifest.json")).unwrap(),
            before
        );
    }
}

// Gói cũ thiếu giờ thấy đầu dùng giờ thấp nhất trong các phiên bản cùng
// hash. MIME có thể nằm ở bản ghi hiện hành, với một hàng byte duy nhất.
#[test]
fn uses_the_earliest_version_time_and_one_asset_object_for_a_shared_hash() {
    let input = captured_images(true);
    assert_eq!(input.hashes[0], input.hashes[1]);
    omit_package_metadata(&input, true, false, false);
    let result = vault_backup_restore(
        &input.fixture.request(),
        &fixture_codecs(),
        &input.fixture.registry(),
    )
    .unwrap();
    let vault = input.fixture.registry().opened(result.vault_id);
    vault
        .read(DbFile::Workspace, |db| {
            let (hashes, versions, first, mime): (i64, i64, i64, String) = db.query_row(
                "SELECT (SELECT count(*) FROM asset_objects),
                    (SELECT count(*) FROM asset_versions),
                    first_seen_utc_ms, mime_type FROM asset_objects",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )?;
            assert_eq!(
                (hashes, versions, first, mime.as_str()),
                (1, 2, 10, "image/png")
            );
            Ok(())
        })
        .unwrap();
}

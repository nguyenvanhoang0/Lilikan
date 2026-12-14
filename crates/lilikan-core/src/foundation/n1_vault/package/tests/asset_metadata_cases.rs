use super::*;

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

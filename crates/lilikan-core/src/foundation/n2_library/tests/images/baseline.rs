//! Đo đường P-A06 trước khi nối ba ca dùng N2.
use super::*;
use std::cell::Cell;

const PORTRAIT: &[u8] = include_bytes!("portrait.jpg");
const PNG: &[u8] = include_bytes!("alpha.png");
const WEBP: &[u8] = include_bytes!("alpha.webp");
const GIF: &[u8] = include_bytes!("motion.gif");

fn publish(root: &TestVault, data: &[u8], mime: &str, rollback: bool) -> Result<String, AppError> {
    let v = root.vault();
    let staged = v.stage_asset(
        data,
        AssetInput {
            byte_size: data.len() as u64,
            mime_type: mime,
            sha256: None,
        },
        |_, _| Ok(()),
    )?;
    v.write(DbFile::Workspace, |tx| {
        let obj = v.publish_asset(tx, staged)?;
        assert_eq!(fs::read(asset_path(root, &obj.sha256)).unwrap(), data);
        if rollback {
            return Err(AppError::new("op.cancelled"));
        }
        Ok(obj.sha256)
    })
}
fn rows(root: &TestVault, hash: &str) -> Vec<[u8; 16]> {
    root.vault().read(DbFile::Workspace,|db|{
 let mut q=db.prepare("SELECT i.asset_id FROM asset_items i JOIN asset_versions v USING(asset_id) WHERE v.sha256=?")?;
 Ok(q.query_map([hash],|r|r.get(0))?.collect::<Result<Vec<_>,_>>()?)
 }).unwrap()
}
fn stored(data: &[u8], mime: &str) -> Vec<u8> {
    let root = TestVault::new();
    let hash = publish(&root, data, mime, false).unwrap();
    let mut bytes = vec![];
    root.vault()
        .read_asset(&hash)
        .unwrap()
        .1
        .read_to_end(&mut bytes)
        .unwrap();
    assert_eq!(bytes, fs::read(asset_path(&root, &hash)).unwrap());
    bytes
}
#[test]
fn case1_private_metadata() {
    let bytes = stored(PORTRAIT, "image/jpeg");
    assert!(!bytes.windows(4).any(|s| s == b"Exif"));
}
#[test]
fn case3_rotated_dimensions() {
    let bytes = stored(PORTRAIT, "image/jpeg");
    let sof = bytes.windows(2).position(|s| s == [255, 192]).unwrap();
    assert_eq!(&bytes[sof + 5..sof + 9], &[0, 32, 0, 16]);
}
#[test]
fn case4_private_metadata() {
    let leaked = [(PNG, "image/png"), (WEBP, "image/webp"), (GIF, "image/gif")]
        .into_iter()
        .filter_map(|(data, mime)| {
            stored(data, mime)
                .windows(11)
                .any(|s| s == b"private-xmp")
                .then_some(mime)
        })
        .collect::<Vec<_>>();
    assert!(leaked.is_empty(), "{leaked:?}");
}
#[test]
fn case5_invalid_sources() {
    let root = TestVault::new();
    let results = [&b"not a png"[..], &PNG[..PNG.len() / 2]]
        .map(|b| publish(&root, b, "image/png", false).err().map(|e| e.code));
    assert_eq!(
        results,
        [Some("input.invalid".into()), Some("input.invalid".into())]
    );
}
#[test]
fn case6_preflight() {
    let root = TestVault::new();
    let v = root.vault();
    let n = 20 * 1024 * 1024 + 1;
    let mut source = std::io::repeat(0).take(n);
    let result = v.stage_asset(
        &mut source,
        AssetInput {
            byte_size: n,
            mime_type: "image/png",
            sha256: None,
        },
        |_, _| Ok(()),
    );
    let reached = Cell::new(false);
    let bytes = include_bytes!("oversized.png");
    let header = v.stage_asset(
        &bytes[..],
        AssetInput {
            byte_size: bytes.len() as u64,
            mime_type: "image/png",
            sha256: None,
        },
        |_, _| {
            reached.set(true);
            Ok(())
        },
    );
    assert_eq!(
        (
            n - source.limit(),
            reached.get(),
            result.is_err(),
            header.is_err()
        ),
        (0, false, true, true)
    );
}
#[test]
fn case7_retry_after_rollback() {
    let root = TestVault::new();
    assert_eq!(
        publish(&root, PNG, "image/png", true).unwrap_err().code,
        "op.cancelled"
    );
    root.vault()
        .read(DbFile::Workspace, |db| {
            for table in ["asset_objects", "objects", "asset_items", "asset_versions"] {
                assert_eq!(
                    db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                        .get::<_, i64>(0))?,
                    0,
                    "{table}"
                );
            }
            Ok(())
        })
        .unwrap();
    let hash = publish(&root, PNG, "image/png", false).unwrap();
    assert_eq!(rows(&root, &hash).len(), 1);
}
#[test]
fn case2_duplicate() {
    let root = TestVault::new();
    let hash = publish(&root, PNG, "image/png", false).unwrap();
    assert_eq!(publish(&root, PNG, "image/png", false).unwrap(), hash);
    assert_eq!(rows(&root, &hash).len(), 1);
}

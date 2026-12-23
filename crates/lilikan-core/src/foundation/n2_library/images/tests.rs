//! Nghiệm thu P-A50 qua ca dùng và tệp đã công bố.
use super::super::{
    library_scope_id,
    tests::{TestVault, story},
};
use super::*;
use image::{AnimationDecoder, ImageDecoder, ImageReader, codecs::gif::GifDecoder};
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    fs,
    io::{Cursor, Read},
};
const JPG: &[u8] = include_bytes!("../tests/images/portrait.jpg");
const PNG: &[u8] = include_bytes!("../tests/images/alpha.png");
const WEBP: &[u8] = include_bytes!("../tests/images/alpha.webp");
const GIF: &[u8] = include_bytes!("../tests/images/motion.gif");

fn setup(data: &[u8]) -> (TestVault, LibImageImportReq, StoryId) {
    let root = TestVault::new();
    let v = root.vault();
    let id = story(v);
    let scope_id = library_scope_id(v).unwrap().unwrap().0;
    let file = root.1.join("cau-ben-gio.jpg");
    fs::write(&file, data).unwrap();
    (
        root,
        LibImageImportReq {
            op_id: OpId::new(),
            scope_id,
            path: file.display().to_string(),
            display_name: None,
        },
        id,
    )
}
fn list(v: &Vault) -> LibImageListRes {
    lib_image_list(v, Default::default()).unwrap()
}
fn path(root: &TestVault, hash: &str) -> std::path::PathBuf {
    root.1.join("assets").join(&hash[..2]).join(hash)
}
fn stored(data: &[u8], mime: &str) -> Vec<u8> {
    let (root, req, _) = setup(data);
    let v = root.vault();
    let result = lib_image_import(v, req.clone(), 10).unwrap();
    let item = result.image;
    assert_eq!(item.display_name, "cau-ben-gio");
    assert_eq!(item.asset_id, req.op_id.0);
    assert_eq!(item.mime, mime);
    assert_eq!(list(v).images[0].asset_id, item.asset_id);
    let mut read = lib_image_read(
        v,
        LibImageReadReq {
            asset_id: item.asset_id,
        },
    )
    .unwrap();
    assert_eq!(read.mime, mime);
    let mut bytes = vec![];
    read.bytes.read_to_end(&mut bytes).unwrap();
    assert_eq!(item.byte_size, bytes.len() as i64);
    let hash = format!("{:x}", Sha256::digest(&bytes));
    assert_eq!(bytes, fs::read(path(&root, &hash)).unwrap());
    for key in [
        b"private-xmp".as_slice(),
        b"private-exif",
        b"Exif",
        b"eXIf",
        b"XMP DataXMP",
    ] {
        assert!(!bytes.windows(key.len()).any(|w| w == key));
    }
    let mut decoder = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .unwrap()
        .into_decoder()
        .unwrap();
    assert_eq!(
        decoder.dimensions(),
        (item.width.unwrap(), item.height.unwrap())
    );
    assert!(decoder.exif_metadata().unwrap().is_none());
    assert!(decoder.xmp_metadata().unwrap().is_none());
    drop(decoder);
    assert_eq!(
        Sha256::digest(fs::read(req.path).unwrap()),
        Sha256::digest(data)
    );
    bytes
}
// Nghiệm thu P-A50 ca 1, 3 và 4. Góc đỏ trên trái xoay sang trên phải.
#[test]
fn strips_private_data_after_rotation() {
    for (src, mime) in [
        (JPG, "image/jpeg"),
        (PNG, "image/png"),
        (WEBP, "image/webp"),
    ] {
        let bytes = stored(src, mime);
        let img = image::load_from_memory(&bytes).unwrap().into_rgba8();
        assert_eq!(img.dimensions(), (16, 32), "{mime}");
        let p = img.get_pixel(13, 2);
        assert!(p[0] > 200 && p[1] < 50, "{mime} {p:?}");
        if mime != "image/jpeg" {
            assert_eq!(img.get_pixel(1, 30)[3], 0);
        }
    }
}
// Nghiệm thu P-A50 ca 4. Đối chiếu cả ảnh ghép sau xử lý khung trước.
#[test]
fn preserves_animation() {
    let bytes = stored(GIF, "image/gif");
    let frames = |src: &[u8]| {
        GifDecoder::new(Cursor::new(src))
            .unwrap()
            .into_frames()
            .map(|f| {
                let f = f.unwrap();
                (f.delay().numer_denom_ms(), f.into_buffer())
            })
            .collect::<Vec<_>>()
    };
    let actual = frames(&bytes);
    assert_eq!(actual.len(), 3);
    assert_eq!(actual, frames(GIF));
    assert!(
        bytes
            .windows(16)
            .any(|w| w == b"NETSCAPE2.0\x03\x01\x03\x00\x00")
    );
    assert_eq!(
        bytes
            .windows(4)
            .filter(|w| w[..3] == [33, 249, 4])
            .map(|w| w[3] >> 2)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
}
// Nghiệm thu P-A50 ca 2 và 8.
#[test]
fn separates_replay_from_dedup_and_filters_pages() {
    let (root, mut req, story) = setup(PNG);
    let v = root.vault();
    let first = lib_image_import(v, req.clone(), 10).unwrap();
    assert!(!first.reused);
    let replay = lib_image_import(v, req.clone(), 11).unwrap();
    assert_eq!(replay.image.asset_id, first.image.asset_id);
    assert!(!replay.reused);
    assert_eq!(list(v).total, 1);
    req.op_id = OpId::new();
    let other = lib_image_import(v, req.clone(), 12).unwrap();
    assert!(other.reused);
    assert_eq!(other.image.asset_id, first.image.asset_id);
    assert_eq!(list(v).total, 1);
    req.op_id = OpId::new();
    req.scope_id = story.0;
    req.display_name = Some("Gió".into());
    assert!(!lib_image_import(v, req.clone(), 13).unwrap().reused);
    assert_eq!(list(v).total, 1);
    let mut page = LibImageListReq {
        story_id: Some(story),
        limit: Some(1),
        ..Default::default()
    };
    let filtered = lib_image_list(
        v,
        LibImageListReq {
            name_filter: Some("GIÓ".into()),
            ..page
        },
    )
    .unwrap();
    assert_eq!(filtered.total, 1);
    assert_eq!(filtered.images[0].asset_id, req.op_id.0);
    page.offset = Some(1);
    let res = lib_image_list(v, page).unwrap();
    assert_eq!(res.total, 2);
    assert_eq!(res.images[0].asset_id, first.image.asset_id);
    assert_eq!(fs::read(req.path).unwrap(), PNG);
}
// Nghiệm thu P-A50 ca 5.
#[test]
fn invalid_sources_leave_no_staging() {
    for src in [&b"text"[..], &PNG[..PNG.len() / 2]] {
        let (root, mut req, _) = setup(src);
        req.path.push_str(".png");
        fs::write(&req.path, src).unwrap();
        let e = lib_image_import(root.vault(), req, 10).unwrap_err();
        assert_eq!(e.code, "input.invalid");
        let f = e.fields.unwrap();
        assert_eq!(f[0].field, "file");
        assert_eq!(f[0].reason_key, "unsupported_image");
        assert_eq!(list(root.vault()).total, 0);
        let dir = root.1.join("assets");
        assert!(!dir.exists() || fs::read_dir(dir).unwrap().next().is_none());
    }
}
// Nghiệm thu P-A50 ca 6.
#[test]
fn rejects_before_copy_or_decode() {
    use normalize::{MAX_BYTES, MAX_EDGE, read};
    let mut input = Cursor::new(PNG);
    let seen = Cell::new(false);
    let mark = || seen.set(true);
    assert_eq!(
        read(&mut input, MAX_BYTES + 1, mark).err().unwrap().code,
        "input.too_large"
    );
    assert_eq!(input.position(), 0);
    let huge = include_bytes!("../tests/images/oversized.png");
    assert_eq!(
        read(&huge[..], huge.len() as u64, mark).err().unwrap().code,
        "input.too_large"
    );
    assert!(!seen.get());
    let mut bytes = Cursor::new(Vec::new());
    image::GrayImage::new(MAX_EDGE, 1)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    let len = bytes.position();
    bytes.set_position(0);
    assert_eq!(read(bytes, len, mark).unwrap().width, MAX_EDGE);
    assert!(seen.get());
    let mut full = JPG.to_vec();
    full.resize(MAX_BYTES as usize, 0);
    assert!(read(full.as_slice(), MAX_BYTES, mark).is_ok());
}
// Nghiệm thu P-A50 ca 7 và 10.
#[test]
fn rolls_back_after_publication_then_detects_missing_bytes() {
    let (root, req, _) = setup(PNG);
    let v = root.vault();
    let mut hash = String::new();
    let err = import(v, req.clone(), 10, |_, h| {
        let bytes = fs::read(path(&root, h)).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(&bytes)), h);
        image::load_from_memory(&bytes).unwrap();
        hash = h.into();
        Err(AppError::new("op.cancelled"))
    })
    .unwrap_err();
    assert_eq!(err.code, "op.cancelled");
    v.read(DbFile::Workspace, |db| {
        for table in ["objects", "asset_versions", "asset_items", "asset_objects"] {
            let predicate = if table == "objects" {
                " WHERE kind='asset'"
            } else {
                ""
            };
            assert_eq!(
                db.query_row(
                    &format!("SELECT count(*) FROM {table}{predicate}"),
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
        }
        Ok(())
    })
    .unwrap();
    let asset_id = lib_image_import(v, req, 11).unwrap().image.asset_id;
    assert_eq!(list(v).total, 1);
    fs::remove_file(path(&root, &hash)).unwrap();
    assert_eq!(
        lib_image_read(v, LibImageReadReq { asset_id })
            .unwrap_err()
            .code,
        "io.unreadable"
    );
}

// Nghiệm thu P-A50 vòng 1 A. Kết quả thuộc lượt nhập, không thuộc đường dẫn.
#[test]
fn review_reused_reply_survives_source_change() {
    let (root, mut req, _) = setup(PNG);
    let v = root.vault();
    let first = lib_image_import(v, req.clone(), 10).unwrap();
    req.op_id = OpId::new();
    let check = |r: LibImageImportRes| {
        assert_eq!(r.image.asset_id, first.image.asset_id);
        assert!(r.reused);
        assert_eq!(list(v).total, 1);
    };
    check(lib_image_import(v, req.clone(), 11).unwrap());
    fs::write(&req.path, JPG).unwrap();
    check(lib_image_import(v, req.clone(), 12).unwrap());
    fs::remove_file(&req.path).unwrap();
    check(lib_image_import(v, req.clone(), 13).unwrap());
    fs::write(&req.path, JPG).unwrap();
    req.op_id = OpId::new();
    let new = lib_image_import(v, req.clone(), 14).unwrap();
    assert!(!new.reused);
    assert_eq!(new.image.asset_id, req.op_id.0);
    assert_eq!(list(v).total, 2);
    fs::remove_file(&req.path).unwrap();
    let replay = lib_image_import(v, req, 15).unwrap();
    assert!(!replay.reused);
    assert_eq!(replay.image.asset_id, new.image.asset_id);
}

fn rejected(data: &[u8]) {
    let (root, req, _) = setup(data);
    let e = lib_image_import(root.vault(), req, 10).unwrap_err();
    assert_eq!(e.code, "input.invalid");
    let f = e.fields.unwrap();
    assert_eq!(f[0].field, "file");
    assert_eq!(f[0].reason_key, "unsupported_image");
    assert_eq!(list(root.vault()).total, 0);
    let dir = root.1.join("assets");
    assert!(!dir.exists() || fs::read_dir(dir).unwrap().next().is_none());
}
// Nghiệm thu P-A50 vòng 1 B. Dấu kết thúc trong chú thích không kết thúc ảnh chính.
#[test]
fn review_jpeg_main_scan() {
    let mut bytes = JPG.to_vec();
    bytes.splice(2..2, [255, 254, 0, 4, 255, 217]);
    stored(&bytes, "image/jpeg");
    rejected(&bytes[..bytes.len() - 10]);
    rejected(&bytes[..bytes.len() - 1]);
}
// Nghiệm thu P-A50 vòng 1 C. Kiểm cả kích thước RIFF và khối cuối.
#[test]
fn review_webp_extents() {
    stored(WEBP, "image/webp");
    rejected(&WEBP[..248]);
    rejected(&WEBP[..257]);
    let mut short = WEBP[..248].to_vec();
    short[4..8].copy_from_slice(&240u32.to_le_bytes());
    rejected(&short);
}
fn named(names: &[&str]) -> TestVault {
    let (root, mut req, _) = setup(PNG);
    for (n, name) in names.iter().enumerate() {
        image::GrayImage::new(1, n as u32 + 1)
            .save_with_format(&req.path, image::ImageFormat::Png)
            .unwrap();
        req.op_id = OpId::new();
        req.display_name = Some(name.to_string());
        lib_image_import(root.vault(), req.clone(), n as i64 + 10).unwrap();
    }
    root
}
// Nghiệm thu P-A50 ca 11.
#[test]
fn review_default_page() {
    let root = named(&["Gió"; 31]);
    let page = |offset, limit| {
        lib_image_list(
            root.vault(),
            LibImageListReq {
                offset,
                limit,
                name_filter: Some("ió".into()),
                ..Default::default()
            },
        )
        .unwrap()
    };
    let a = page(None, None);
    let b = page(Some(24), None);
    assert_eq!(
        (a.total, b.total, a.images.len(), b.images.len()),
        (31, 31, 24, 7)
    );
    let ids = a
        .images
        .iter()
        .chain(&b.images)
        .map(|i| i.asset_id)
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(ids.len(), 31);
    assert_eq!(page(None, Some(30)).images.len(), 30);
}
// Nghiệm thu P-A50 ca 12.
#[test]
fn review_canonical_names() {
    let root = named(&["Gió", "Gio\u{301}", "Giò", "Gio"]);
    let names = |s: &str| {
        lib_image_list(
            root.vault(),
            LibImageListReq {
                name_filter: Some(s.into()),
                ..Default::default()
            },
        )
        .unwrap()
        .images
        .into_iter()
        .map(|i| i.display_name)
        .collect::<Vec<_>>()
    };
    for s in ["gió", "gio\u{301}"] {
        assert_eq!(names(s), ["Gio\u{301}", "Gió"]);
    }
    assert_eq!(names("gio"), ["Gio"]);
}

// Nghiệm thu P-A50 vòng 1 A. Không phát lại kết quả đã rollback.
#[test]
fn review_reuse_rollback_forgets_reply() {
    let (root, mut req, _) = setup(PNG);
    let v = root.vault();
    lib_image_import(v, req.clone(), 10).unwrap();
    req.op_id = OpId::new();
    let e = import(v, req.clone(), 11, |_, _| {
        Err(AppError::new("op.cancelled"))
    })
    .unwrap_err();
    assert_eq!(e.code, "op.cancelled");
    fs::write(&req.path, JPG).unwrap();
    let r = lib_image_import(v, req.clone(), 12).unwrap();
    assert!(!r.reused);
    assert_eq!(r.image.asset_id, req.op_id.0);
}

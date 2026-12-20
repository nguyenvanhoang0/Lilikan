//! Nghiệm thu P-A28: gói ZIP đọc theo luồng qua cùng bộ kiểm của gói thư mục.
//! Mẫu do bộ thử tự sinh, vài KiB; trần thử thay cho trần thật.

use std::io::{Cursor, Write};

use ::zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::*;

type Entries = Vec<(String, Vec<u8>)>;
type Mutation<'a> = (&'a str, &'a dyn Fn(&Path));

const LOCAL: &[u8] = b"PK\x03\x04";
const CENTRAL: &[u8] = b"PK\x01\x02";
const UTF8_FLAG: u16 = 1 << 11;

fn limits(bytes: u64, files: u64, ratio: u64) -> Limits {
    Limits {
        bytes,
        files,
        version: 2,
        ratio,
    }
}

fn open_limits() -> Limits {
    limits(u64::MAX, u64::MAX, u64::MAX)
}

// manifest.json trước, rồi các tệp theo thứ tự kê khai.
fn package_entries(package: &Path) -> Entries {
    let mut entries = vec![(
        "manifest.json".to_owned(),
        fs::read(package.join("manifest.json")).unwrap(),
    )];
    for file in manifest(package)["files"].as_array().unwrap() {
        let path = file["path"].as_str().unwrap().to_owned();
        if let Ok(bytes) = fs::read(package.join(&path)) {
            entries.push((path, bytes));
        }
    }
    entries
}

fn build_zip(entries: &Entries, large_file: bool, comment: usize) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(large_file);
    for (name, bytes) in entries {
        if name.ends_with('/') {
            writer.add_directory(name.as_str(), options).unwrap();
        } else {
            writer.start_file(name.as_str(), options).unwrap();
            writer.write_all(bytes).unwrap();
        }
    }
    if large_file {
        // Khối mở rộng rỗng buộc crate ghi bản ghi cuối ZIP64 cho mẫu nhỏ.
        writer.set_raw_zip64_extensible_data_sector(Box::new([]));
    }
    writer.set_comment("c".repeat(comment)).unwrap();
    writer.finish().unwrap().into_inner()
}

pub(super) fn archive_package(fixture: &Fixture, path: &Path) -> PathBuf {
    write_zip(
        fixture,
        "modules.zip",
        &build_zip(&package_entries(path), false, 0),
    )
}

fn write_zip(fixture: &Fixture, name: &str, bytes: &[u8]) -> PathBuf {
    let path = fixture.root.join(name);
    fs::write(&path, bytes).unwrap();
    path
}

// Ảnh chụp tên ở gốc thử và trong kho, để thấy không có vùng tạm mới.
fn listing(fixture: &Fixture) -> Vec<String> {
    let mut names = Vec::new();
    for directory in [fixture.root.clone(), fixture.root.join("vault")] {
        for entry in fs::read_dir(directory).unwrap() {
            names.push(entry.unwrap().path().display().to_string());
        }
    }
    names.sort();
    names
}

fn probed(
    fixture: &Fixture,
    source: &Path,
    limits: Limits,
) -> (Result<ImportPreview, AppError>, ZipProbe) {
    let mut probe = ZipProbe::default();
    let before = listing(fixture);
    let result = fixture.preview(|vault| {
        preview_source(
            vault,
            source,
            &CodecRegistry::default(),
            &RestoreCodecRegistry::default(),
            limits,
            &mut probe,
        )
    });
    assert_eq!(listing(fixture), before);
    (result, probe)
}

fn assert_limit(result: Result<ImportPreview, AppError>, path: &str) {
    let error = result.unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    let detail: Value = serde_json::from_str(error.detail.as_deref().unwrap()).unwrap();
    assert_eq!(detail["reason"], "limit");
    assert_eq!(detail["path"], path);
}

// Vị trí đầu mục cục bộ và đầu mục trung tâm của một tên trong ZIP không ZIP64.
fn headers(bytes: &[u8], name: &[u8]) -> (usize, usize) {
    let find = |signature: &[u8], name_length: usize, name_start: usize| {
        (0..bytes.len() - name_start)
            .find(|&at| {
                bytes[at..].starts_with(signature)
                    && u16::from_le_bytes([bytes[at + name_length], bytes[at + name_length + 1]])
                        as usize
                        == name.len()
                    && bytes[at + name_start..].starts_with(name)
            })
            .unwrap()
    };
    (find(LOCAL, 26, 30), find(CENTRAL, 28, 46))
}

fn read_u16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

// Sửa cùng một trường ở cả hai đầu mục: (độ dời cục bộ, độ dời trung tâm).
fn patch(bytes: &mut [u8], name: &[u8], offsets: (usize, usize), value: &[u8]) {
    let (local, central) = headers(bytes, name);
    bytes[local + offsets.0..][..value.len()].copy_from_slice(value);
    bytes[central + offsets.1..][..value.len()].copy_from_slice(value);
}

const FLAGS: (usize, usize) = (6, 8);
const METHOD: (usize, usize) = (8, 10);
const UNCOMPRESSED: (usize, usize) = (22, 24);

fn central_flags(bytes: &[u8], name: &[u8]) -> u16 {
    read_u16(bytes, headers(bytes, name).1 + FLAGS.1)
}

fn package_with_asset(fixture: &Fixture) -> PathBuf {
    let package = fixture.package();
    let image = b"image bytes";
    let hash = format!("{:x}", Sha256::digest(image));
    rewrite(
        &package,
        &format!("assets/{}/{hash}", &hash[..2]),
        "asset",
        image,
    );
    package
}

// Nghiệm thu P-A28 ca 1: ZIP sạch và thư mục cùng nội dung cho cùng bản xem trước;
// lỗi gói (thiếu ảnh, hash sai, phiên bản mới, bảng mã cũ) cho cùng mã.
#[test]
fn c01_clean_zip_matches_directory_preview_and_errors() {
    let fixture = Fixture::new();
    let package = package_with_asset(&fixture);
    let archive = write_zip(
        &fixture,
        "clean.zip",
        &build_zip(&package_entries(&package), false, 0),
    );
    let directory = basic_preview(&fixture, &package).unwrap();
    let (zipped, probe) = probed(&fixture, &archive, open_limits());
    assert_eq!(format!("{:?}", zipped.unwrap()), format!("{directory:?}"));
    assert_eq!(probe.listed, 3);
    assert!(probe.opens >= 3, "{probe:?}");

    let core = fs::read(package.join(CORE)).unwrap();
    let asset = manifest(&package)["files"][1]["path"]
        .as_str()
        .unwrap()
        .to_owned();
    let mutations: [Mutation<'_>; 4] = [
        ("missing asset", &|dir| {
            fs::remove_file(dir.join(&asset)).unwrap();
        }),
        ("hash mismatch", &|dir| {
            let mut changed = core.clone();
            changed[0] = b' ';
            fs::write(dir.join(CORE), changed).unwrap();
        }),
        ("newer format", &|dir| {
            let mut header = manifest(dir);
            header["format_version"] = json!(3);
            write_manifest(dir, &header);
        }),
        ("legacy encoding", &|dir| {
            write_title(dir, b"Ti\xd5ng Vi\xd6t")
        }),
    ];
    for (index, (label, mutate)) in mutations.into_iter().enumerate() {
        let package = fixture.root.join(format!("case-{index}"));
        fs::create_dir(&package).unwrap();
        for (name, bytes) in package_entries(&fixture.root.join("package")) {
            let path = package.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        mutate(&package);
        let archive = write_zip(
            &fixture,
            &format!("case-{index}.zip"),
            &build_zip(&package_entries(&package), false, 0),
        );
        let expected = basic_preview(&fixture, &package).unwrap_err();
        let (actual, _) = probed(&fixture, &archive, open_limits());
        let actual = actual.unwrap_err();
        assert_eq!(actual.code, expected.code, "{label}: {actual:?}");
        if label == "missing asset" {
            assert!(actual.detail.unwrap().contains(&asset), "{label}");
        }
    }
}

// Nghiệm thu P-A28 ca 2: mỗi loại tên bị bộ kiểm đường dẫn của P-A18 từ chối,
// cùng kết quả như gói thư mục, chưa mở mục nào; ZIP sạch làm đối chứng.
#[test]
fn c02_invalid_entry_names_fail_like_directory_before_any_open() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let clean = package_entries(&package);
    let control = write_zip(&fixture, "control.zip", &build_zip(&clean, false, 0));
    assert!(probed(&fixture, &control, open_limits()).0.is_ok());
    let original = manifest(&package);
    for (index, name) in [
        "/outside",
        "assets//x",
        "assets/../../x",
        "assets/x ",
        "assets/a\u{1}b",
        "assets\\x",
        "C:/x",
        "assets/CON.txt",
        "assets/LPT\u{b9}",
        "assets/CONIN$",
    ]
    .into_iter()
    .enumerate()
    {
        let mut header = original.clone();
        header["files"][0]["path"] = json!(name);
        write_manifest(&package, &header);
        let expected = basic_preview(&fixture, &package).unwrap_err();
        let mut entries = package_entries(&package);
        entries.push((name.to_owned(), clean[1].1.clone()));
        let archive = write_zip(
            &fixture,
            &format!("name-{index}.zip"),
            &build_zip(&entries, false, 0),
        );
        let (actual, probe) = probed(&fixture, &archive, open_limits());
        let actual = actual.unwrap_err();
        assert_eq!(
            (actual.code.as_str(), actual.detail.as_deref()),
            (expected.code.as_str(), expected.detail.as_deref()),
            "{name:?}"
        );
        assert_eq!(probe.opens, 0, "{name:?}");
    }
}

// Nghiệm thu P-A28 ca 3: ZIP thật khai kích thước giải nén 1 byte cho lô lõi ở cả
// hai đầu mục; trần tính trên byte thực đọc, vượt thì dừng ở byte trần cộng một.
#[test]
fn c03_declared_size_is_ignored_and_cap_stops_at_next_byte() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let mut bytes = build_zip(&package_entries(&package), false, 0);
    patch(
        &mut bytes,
        CORE.as_bytes(),
        UNCOMPRESSED,
        &1u32.to_le_bytes(),
    );
    let (local, central) = headers(&bytes, CORE.as_bytes());
    assert_eq!(read_u16(&bytes, local + UNCOMPRESSED.0), 1);
    assert_eq!(read_u16(&bytes, central + UNCOMPRESSED.1), 1);
    let archive = write_zip(&fixture, "lying.zip", &bytes);
    let real = fs::metadata(package.join("manifest.json")).unwrap().len()
        + fs::metadata(package.join(CORE)).unwrap().len();

    let (result, probe) = probed(&fixture, &archive, limits(real, u64::MAX, u64::MAX));
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(probe.bytes_read, real);

    let (result, probe) = probed(&fixture, &archive, limits(real - 1, u64::MAX, u64::MAX));
    assert_limit(result, CORE);
    assert_eq!(probe.bytes_read, real);
}

// Nghiệm thu P-A28 ca 4: tỷ lệ thử r, kích thước ZIP chỉnh bằng chú thích lưu trữ
// để byte thực đọc đúng bằng r lần kích thước tệp, rồi ngắn hơn một byte.
#[test]
fn c04_ratio_cap_passes_at_the_limit_and_stops_above() {
    let fixture = Fixture::new();
    let package = fixture.package();
    write_title(&package, "a".repeat(4000).as_bytes());
    let entries = package_entries(&package);
    let real = entries
        .iter()
        .map(|(_, bytes)| bytes.len() as u64)
        .sum::<u64>();
    let base = build_zip(&entries, false, 0).len() as u64;
    let ratio = (2..=20)
        .rev()
        .find(|ratio| real % ratio == 0 && real / ratio > base)
        .unwrap();
    let padding = (real / ratio - base) as usize;
    let exact = write_zip(&fixture, "exact.zip", &build_zip(&entries, false, padding));
    assert_eq!(fs::metadata(&exact).unwrap().len() * ratio, real);
    let (result, probe) = probed(&fixture, &exact, limits(u64::MAX, u64::MAX, ratio));
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(probe.bytes_read, real);

    let above = write_zip(
        &fixture,
        "above.zip",
        &build_zip(&entries, false, padding - 1),
    );
    let (result, probe) = probed(&fixture, &above, limits(u64::MAX, u64::MAX, ratio));
    assert_limit(result, CORE);
    assert_eq!(probe.bytes_read, real - ratio + 1);
}

// Nghiệm thu P-A28 ca 5 (vòng 1, Chặn 4): ba mục gồm một thư mục tường minh. Đúng trần
// thì qua; trần trừ một dừng khi liệt kê thư mục trung tâm, trước khi crate lập chỉ mục
// và chưa mở mục nào. Cùng kết quả với bản ghi cuối ZIP64.
#[test]
fn c05_entry_cap_stops_before_indexing_and_any_open() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let mut entries = package_entries(&package);
    entries.insert(1, ("records/core/".to_owned(), Vec::new()));
    for large_file in [false, true] {
        let bytes = build_zip(&entries, large_file, 0);
        assert_eq!(bytes.windows(4).any(|w| w == b"PK\x06\x06"), large_file);
        let archive = write_zip(&fixture, &format!("count-{large_file}.zip"), &bytes);
        let (result, probe) = probed(&fixture, &archive, limits(u64::MAX, 3, u64::MAX));
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(probe.indexed, 3);
        let (result, probe) = probed(&fixture, &archive, limits(u64::MAX, 2, u64::MAX));
        assert_limit(result, "manifest.json");
        assert_eq!(probe, ZipProbe::default());
    }
}

// Nghiệm thu P-A28 ca 6: mẫu tự kiểm có bản ghi cuối ZIP64, xem trước như ca 1.
#[test]
fn c06_zip64_records_pass_with_the_same_preview() {
    let fixture = Fixture::new();
    let package = package_with_asset(&fixture);
    let bytes = build_zip(&package_entries(&package), true, 0);
    assert!(bytes.windows(4).any(|window| window == b"PK\x06\x06"));
    let archive = write_zip(&fixture, "zip64.zip", &bytes);
    let directory = basic_preview(&fixture, &package).unwrap();
    let (zipped, _) = probed(&fixture, &archive, open_limits());
    assert_eq!(format!("{:?}", zipped.unwrap()), format!("{directory:?}"));
}

// Nghiệm thu P-A28 ca 7: tên byte cao không cờ UTF-8 bị từ chối khi duyệt, kể cả khi
// byte là UTF-8 hợp lệ; tên NFC và NFD có cờ qua lượt duyệt và giữ nguyên byte.
#[test]
fn c07_names_need_the_utf8_flag_and_keep_their_bytes() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let nfc = "readable/Ti\u{1ebf}ng.md";
    let nfd = "readable/Tie\u{302}\u{301}ng.md";
    let unflagged = "readable/caf\u{e9}.md";
    for (index, name) in [nfc, nfd, unflagged].into_iter().enumerate() {
        let mut entries = package_entries(&package);
        entries.push((name.to_owned(), b"x".to_vec()));
        let mut bytes = build_zip(&entries, false, 0);
        assert_ne!(central_flags(&bytes, name.as_bytes()) & UTF8_FLAG, 0);
        if name == unflagged {
            let flags = central_flags(&bytes, name.as_bytes()) & !UTF8_FLAG;
            patch(&mut bytes, name.as_bytes(), FLAGS, &flags.to_le_bytes());
            assert_eq!(central_flags(&bytes, name.as_bytes()) & UTF8_FLAG, 0);
        }
        let archive = write_zip(&fixture, &format!("names-{index}.zip"), &bytes);
        let (result, probe) = probed(&fixture, &archive, open_limits());
        let error = result.unwrap_err();
        let detail = error.detail.unwrap();
        assert_eq!(error.code, "io.unreadable");
        if name == unflagged {
            assert!(detail.contains("UTF-8"), "{detail}");
            assert_eq!((probe.listed, probe.opens), (3, 0));
        } else {
            // Lượt duyệt đã qua; bộ đọc chung báo đúng byte tên chưa kê khai.
            assert_eq!(detail, format!("{name}: File is not declared in manifest"));
            assert_eq!(probe.listed, 3);
        }
    }
}

// Nghiệm thu P-A28 ca 8: mục mã hóa và phương pháp nén lạ dừng khi duyệt tới mục đó,
// chưa mở nội dung nào.
#[test]
fn c08_encrypted_or_unknown_method_stops_at_listing() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let clean = build_zip(&package_entries(&package), false, 0);
    let flags = central_flags(&clean, CORE.as_bytes()) | 1;
    for (index, (field, value)) in [(FLAGS, flags), (METHOD, 12)].into_iter().enumerate() {
        let mut bytes = clean.clone();
        patch(&mut bytes, CORE.as_bytes(), field, &value.to_le_bytes());
        let (_, central) = headers(&bytes, CORE.as_bytes());
        assert_eq!(read_u16(&bytes, central + field.1), value);
        let archive = write_zip(&fixture, &format!("method-{index}.zip"), &bytes);
        let (result, probe) = probed(&fixture, &archive, open_limits());
        let error = result.unwrap_err();
        assert_eq!(error.code, "io.unreadable");
        assert!(error.detail.unwrap().contains(CORE));
        assert_eq!((probe.listed, probe.opens), (2, 0));
    }
}

// Ca kề bên (câu hỏi TL ở #252): hai mục chỉ khác hoa thường bị từ chối khi duyệt.
#[test]
fn duplicate_names_ignoring_case_stop_at_listing() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let mut entries = package_entries(&package);
    entries.push((CORE.to_uppercase(), entries[1].1.clone()));
    let archive = write_zip(&fixture, "twins.zip", &build_zip(&entries, false, 0));
    let (result, probe) = probed(&fixture, &archive, open_limits());
    let error = result.unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    let detail = error.detail.unwrap();
    // Vòng 1, Chặn 2: nêu cả hai tên gốc của cặp xung đột.
    assert!(detail.contains("Duplicate"), "{detail}");
    assert!(detail.contains(CORE), "{detail}");
    assert!(detail.contains(&CORE.to_uppercase()), "{detail}");
    assert_eq!((probe.indexed, probe.opens), (0, 0));
}

// Vòng 2, Chặn: hai mục trùng hệt tên. Crate gộp tên trùng trong chỉ mục, nên lượt
// duyệt trên danh sách thô phải nêu cả hai lần xuất hiện trước khi crate lập chỉ mục.
#[test]
fn exact_duplicate_names_stop_at_listing_before_indexing() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let mut entries = package_entries(&package);
    let twin = CORE.replace("000001", "000002");
    entries.push((twin.clone(), entries[1].1.clone()));
    let mut bytes = build_zip(&entries, false, 0);
    // Cùng độ dài tên: chép đè tên mục thứ hai ở đầu mục cục bộ và trung tâm.
    let (local, central) = headers(&bytes, twin.as_bytes());
    for at in [local + 30, central + 46] {
        bytes[at..at + CORE.len()].copy_from_slice(CORE.as_bytes());
    }
    let named = |signature: &[u8], start: usize| {
        (0..bytes.len() - start - CORE.len())
            .filter(|&at| {
                bytes[at..].starts_with(signature)
                    && bytes[at + start..].starts_with(CORE.as_bytes())
            })
            .count()
    };
    assert_eq!((named(LOCAL, 30), named(CENTRAL, 46)), (2, 2));
    let archive = write_zip(&fixture, "exact-twins.zip", &bytes);
    let (result, probe) = probed(&fixture, &archive, open_limits());
    let error = result.unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert_eq!(
        error.detail.as_deref(),
        Some(format!("{CORE}: Duplicate ZIP entry name; conflicts with {CORE}").as_str())
    );
    assert_eq!((probe.indexed, probe.listed, probe.opens), (0, 3, 0));
}

// Vòng 1, Chặn 1 (quyết định TL §2): thư mục tường minh chỉ hợp lệ khi là cha của tệp
// kê khai; thư mục hay tệp thừa bị từ chối sau manifest, trước khi mở nội dung khác.
#[test]
fn explicit_directories_must_be_parents_of_declared_files() {
    let fixture = Fixture::new();
    let package = fixture.package();
    for (index, (extra, rejected)) in [
        ("records/core/", false),
        ("records/", false),
        ("notes/", true),
        ("records/core/000001.jsonl/", true),
        ("notes.txt", true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut entries = package_entries(&package);
        entries.push((extra.to_owned(), b"x".to_vec()));
        let archive = write_zip(
            &fixture,
            &format!("dirs-{index}.zip"),
            &build_zip(&entries, false, 0),
        );
        let (result, probe) = probed(&fixture, &archive, open_limits());
        if rejected {
            let error = result.unwrap_err();
            assert_eq!(error.code, "io.unreadable", "{extra}");
            let detail = error.detail.unwrap();
            assert!(detail.starts_with(&format!("{extra}: ")), "{detail}");
            assert_eq!(probe.opens, 1, "{extra}");
        } else {
            assert!(result.is_ok(), "{extra}: {result:?}");
        }
    }
}

// Vòng 1, Nên sửa: tên thư mục không hợp lệ được báo nguyên văn, kể cả dấu `/` cuối.
#[test]
fn invalid_directory_entry_is_reported_with_its_slash() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let mut entries = package_entries(&package);
    entries.push(("notes. /".to_owned(), Vec::new()));
    let archive = write_zip(&fixture, "bad-dir.zip", &build_zip(&entries, false, 0));
    let (result, probe) = probed(&fixture, &archive, open_limits());
    let detail = result.unwrap_err().detail.unwrap();
    assert!(detail.starts_with("notes. /: "), "{detail}");
    assert_eq!(probe.opens, 0);
}

// Vòng 1, Chặn 3: lượt dò bảng mã cũ đọc lại lô và tính vào trần. Hết trần trong lượt
// đó thì giữ lỗi `limit`; đủ trần thì vẫn `io.legacy_encoding`.
#[test]
fn legacy_scan_keeps_the_limit_error() {
    let fixture = Fixture::new();
    let package = fixture.package();
    write_title(&package, b"Ti\xd5ng Vi\xd6t");
    let mut batch = fs::read(package.join(CORE)).unwrap();
    for index in 0..400 {
        batch.extend_from_slice(
            format!("{{\"codec_version\":1,\"kind\":\"filler\",\"n\":{index}}}\n").as_bytes(),
        );
    }
    rewrite(&package, CORE, "records", &batch);
    assert!(batch.len() > 8192);
    assert_eq!(
        basic_preview(&fixture, &package).unwrap_err().code,
        "io.legacy_encoding"
    );
    let archive = write_zip(
        &fixture,
        "legacy.zip",
        &build_zip(&package_entries(&package), false, 0),
    );
    let (result, probe) = probed(&fixture, &archive, open_limits());
    assert_eq!(result.unwrap_err().code, "io.legacy_encoding");
    let total = probe.bytes_read;
    let manifest = fs::metadata(package.join("manifest.json")).unwrap().len();
    // Lượt đầu dừng ở lỗi UTF-8 trước khi hết lô; lượt dò đọc lại cả lô.
    assert!(total > manifest + batch.len() as u64);
    let (result, probe) = probed(&fixture, &archive, limits(total, u64::MAX, u64::MAX));
    assert_eq!(result.unwrap_err().code, "io.legacy_encoding");
    assert_eq!(probe.bytes_read, total);
    let (result, probe) = probed(&fixture, &archive, limits(total - 1, u64::MAX, u64::MAX));
    assert_limit(result, CORE);
    assert_eq!(probe.bytes_read, total);
}

mod staging;

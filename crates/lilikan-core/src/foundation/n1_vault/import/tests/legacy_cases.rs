use super::*;
use crate::foundation::n2_library::create_chapter_fixture;

const TCVN3_FIRST: &[u8] = b"Ti\xd5ng";
const TCVN3_SECOND: &[u8] = b"Vi\xd6t";
const VNI_FIRST: &[u8] = b"Tie\xe1ng";
const VNI_SECOND: &[u8] = b"Vie\xe4t";

fn package_with_chapter_titles(
    fixture: &Fixture,
    titles: [&[u8]; 2],
    split_batch: bool,
) -> PathBuf {
    let vault = fixture.vault();
    let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    for now in [2, 3] {
        create_chapter_fixture(
            vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: story,
                context_id: None,
                volume_id: None,
            },
            now,
        )
        .unwrap();
    }
    let request = CaptureRequest {
        destination: &fixture.root,
        job_id: Uuid::new_v4(),
        scope: PackageScope::Story(story.0),
        history: HistoryPolicy::Full,
        policy_version: 1,
        config_version: 1,
    };
    let package = capture_package(vault, &request, &CodecRegistry::default(), || false)
        .unwrap()
        .directory;
    let records = fs::read_to_string(package.join(CORE)).unwrap();
    let mut first_batch = Vec::new();
    let mut second_batch = Vec::new();
    let mut chapters = 0;
    for line in records.split_inclusive('\n') {
        let mut record: Value = serde_json::from_str(line).unwrap();
        if record["kind"] != "chapter" {
            first_batch.extend_from_slice(line.as_bytes());
            continue;
        }
        record["title"] = json!("");
        let line = record.to_string();
        let (before, after) = line.split_once("\"title\":\"\"").unwrap();
        let batch = if split_batch && chapters == 1 {
            &mut second_batch
        } else {
            &mut first_batch
        };
        batch.extend_from_slice(before.as_bytes());
        batch.extend_from_slice(b"\"title\":\"");
        batch.extend_from_slice(titles[chapters]);
        batch.push(b'"');
        batch.extend_from_slice(after.as_bytes());
        batch.push(b'\n');
        chapters += 1;
    }
    assert_eq!(chapters, titles.len());
    rewrite(&package, CORE, "records", &first_batch);
    if split_batch {
        let next_batch = "records/core/000002.jsonl";
        rewrite(&package, next_batch, "records", &second_batch);
    }
    package
}

fn assert_preview_error(fixture: &Fixture, package: &Path, code: &str) {
    assert_eq!(basic_preview(fixture, package).unwrap_err().code, code);
}

// Nghiệm thu P-A18 ca 8: hai tiêu đề TCVN3 ở hai dòng cùng lô.
#[test]
fn c08_detects_tcvn3_across_lines_in_one_batch() {
    let fixture = Fixture::new();
    let package = package_with_chapter_titles(&fixture, [TCVN3_FIRST, TCVN3_SECOND], false);
    assert_preview_error(&fixture, &package, "io.legacy_encoding");
}

// Nghiệm thu P-A18 ca 8: hai tiêu đề VNI-Windows ở hai dòng cùng lô.
#[test]
fn c08_detects_vni_across_lines_in_one_batch() {
    let fixture = Fixture::new();
    let package = package_with_chapter_titles(&fixture, [VNI_FIRST, VNI_SECOND], false);
    assert_preview_error(&fixture, &package, "io.legacy_encoding");
}

// Nghiệm thu P-A18 ca 9: hồi quy, lô chỉ có một từ mang dấu hiệu.
#[test]
fn c09_one_legacy_word_is_insufficient() {
    let fixture = Fixture::new();
    let package = package_with_chapter_titles(&fixture, [TCVN3_FIRST, b"ok"], false);
    assert_preview_error(&fixture, &package, "io.unreadable");
}

// Nghiệm thu P-A18 ca 10: hồi quy, mỗi lô chỉ có một từ mang dấu hiệu.
#[test]
fn c10_words_in_separate_batches_do_not_combine() {
    let fixture = Fixture::new();
    let package = package_with_chapter_titles(&fixture, [TCVN3_FIRST, TCVN3_SECOND], true);
    assert_preview_error(&fixture, &package, "io.unreadable");
}

// Nghiệm thu P-A18 ca 11: hồi quy, mỗi từ chỉ khớp một bảng mã khác nhau.
#[test]
fn c11_words_in_different_encodings_do_not_combine() {
    let fixture = Fixture::new();
    let package = package_with_chapter_titles(&fixture, [TCVN3_FIRST, b"ca\xe0n"], false);
    assert_preview_error(&fixture, &package, "io.unreadable");
}

// Nghiệm thu P-A18 ca 12: hồi quy, từ thứ hai chưa đủ khi SHA-256 sai.
#[test]
fn c12_requires_matching_sha256_after_both_words() {
    let fixture = Fixture::new();
    let package = package_with_chapter_titles(&fixture, [TCVN3_FIRST, TCVN3_SECOND], false);
    let mut header = manifest(&package);
    let entry = header["files"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|entry| entry["path"] == CORE)
        .unwrap();
    entry["sha256"] = json!("0".repeat(64));
    write_manifest(&package, &header);
    assert_preview_error(&fixture, &package, "io.unreadable");
}

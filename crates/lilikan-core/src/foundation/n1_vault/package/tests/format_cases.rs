use super::*;

// Nghiệm thu P-A15 ca 5: ba lô theo cận số dòng, kê khai từng lô.
#[test]
fn c05_batches_by_record_count() {
    let fixture = Fixture::new();
    let sizes = write_batch_fixture(
        &fixture.destination,
        (0..1025).map(|n| json!({"n": n})).collect(),
    );
    assert_eq!(sizes, [512, 512, 1]);
}

// Nghiệm thu P-A15 ca 6: cận byte cắt cả lô thường và tách riêng bản ghi quá cận.
#[test]
fn c06_batches_by_byte_size() {
    let fixture = Fixture::new();
    let mib = 1024 * 1024;
    let sizes = write_batch_fixture(
        &fixture.destination,
        [9, 9, 20, 1]
            .map(|n| json!({"s": "a".repeat(n * mib)}))
            .into(),
    );
    assert_eq!(sizes, [1, 1, 1, 1]);
}

// Nghiệm thu P-A15 ca 7: mọi byte và mọi trường manifest ổn định ngoài UUID và giờ.
#[test]
fn c07_repeat_is_byte_stable() {
    let fixture = Fixture::new();
    let first = capture(
        &Capture::new(&fixture, Scope::Story(STORY)),
        &mut |_| Ok(()),
    )
    .unwrap();
    fixture.clock.set_utc_ms(200);
    let second = capture(
        &Capture::new(&fixture, Scope::Story(STORY)),
        &mut |_| Ok(()),
    )
    .unwrap();
    let (mut left, mut right) = (load_manifest(&first), load_manifest(&second));
    for field in ["package_id", "created_utc_ms"] {
        let a = left.as_object_mut().unwrap().remove(field).unwrap();
        let b = right.as_object_mut().unwrap().remove(field).unwrap();
        assert_ne!(a, b);
    }
    assert_eq!(left, right);
    let paths = files(&first);
    assert_eq!(paths, files(&second));
    for prefix in ["assets/", "records/", "content/"] {
        assert!(paths.iter().any(|p| p.starts_with(prefix)));
    }
    for path in paths.into_iter().filter(|path| path != "manifest.json") {
        assert_eq!(
            fs::read(first.join(&path)).unwrap(),
            fs::read(second.join(&path)).unwrap()
        );
    }
}

fn sample(directory: &Path, codec: bool) -> (PathBuf, PathBuf) {
    let record = "records/core/000001.jsonl";
    let asset_hash = format!("{:x}", Sha256::digest(b"image"));
    let asset = format!("assets/{}/{asset_hash}", &asset_hash[..2]);
    let core = format!(
        "{{\"codec_version\":1,\"kind\":\"scope\",\"scope_id\":\"{STORY}\",\"scope_kind\":\"story\"}}\n{{\"codec_version\":1,\"id\":\"{STORY}\",\"kind\":\"story\",\"title\":\"Test\"}}\n"
    );
    let mut entries = Vec::new();
    for (path, kind, bytes, module) in [
        (record, "records", core.as_bytes(), None),
        (&asset, "asset", &b"image"[..], None),
    ]
    .into_iter()
    .chain(codec.then_some((
        "records/modules/xyz/000001.jsonl",
        "records",
        &b"{\"codec_version\":1,\"kind\":\"xyz_value\"}\n"[..],
        Some("xyz"),
    ))) {
        let full = directory.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, bytes).unwrap();
        let mut entry = json!({"path":path,"kind":kind,"bytes":bytes.len(),"sha256":format!("{:x}",Sha256::digest(bytes))});
        if let Some(module) = module {
            entry["codec"] = json!(module);
        }
        entries.push(entry);
    }
    fs::write(
        directory.join("manifest.json"),
        serde_json::to_vec(&json!({
            "format_version":2,"min_reader_format_version":2,"package_id":Uuid::new_v4(),
            "kind":"story","scope":{"kind":"story","id":STORY},
            "created_utc_ms":1,"snapshot_commit_seq":41,"policy_version":1,"config_version":1,
            "history_level":"full","external_endpoints":[],
            "module_codecs":if codec { json!({"xyz":"records/modules/xyz"}) } else { json!({}) },
            "files":entries,
        }))
        .unwrap(),
    )
    .unwrap();
    (directory.join(record), directory.join(asset))
}

// Nghiệm thu P-A15 ca 8: JSON còn hợp lệ sau sửa byte, hoặc ảnh kê khai đã mất.
#[test]
fn c08_reader_rejects_tampered_batch_and_missing_asset() {
    let fixture = Fixture::new();
    let (record, asset) = sample(&fixture.destination, false);
    let original = fs::read_to_string(&record).unwrap();
    fs::write(&record, original.replace("Test", "Rest")).unwrap();
    let tampered = open_package(&fixture.destination);
    fs::write(&record, original).unwrap();
    fs::remove_file(&asset).unwrap();
    let absent = open_package(&fixture.destination);
    for (result, path) in [(tampered, record), (absent, asset)] {
        let detail = result.unwrap_err().detail.unwrap();
        let relative = path
            .strip_prefix(&fixture.destination)
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/");
        assert!(detail.contains(&relative), "{detail}");
    }
}

// Nghiệm thu P-A15 ca 11: đọc phần đã biết, giữ kê khai codec chưa hỗ trợ.
#[test]
fn c11_unknown_codec_preserves_known_records() {
    let fixture = Fixture::new();
    sample(&fixture.destination, true);
    let opened = open_package(&fixture.destination).unwrap();
    assert!(opened.records.iter().any(|r| r["kind"] == "story"));
    assert!(!opened.records.iter().any(|r| r["kind"] == "xyz_value"));
    assert_eq!(opened.unsupported, ["xyz"]);
    assert_eq!(
        load_manifest(&fixture.destination)["module_codecs"]["xyz"],
        "records/modules/xyz"
    );
}

// Nghiệm thu P-A15 ca kề 8: cập nhật hash lô vẫn không che được đầu Doc bị thiếu.
#[test]
fn reader_rejects_a_rehashed_batch_with_a_missing_head() {
    let fixture = Fixture::new();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let path = capture(&req, &mut |_| Ok(())).unwrap();
    let mut manifest = load_manifest(&path);
    let entry = manifest["files"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|entry| {
            entry["path"]
                .as_str()
                .unwrap()
                .starts_with("records/documents/")
        })
        .unwrap();
    let record_path = path.join(entry["path"].as_str().unwrap());
    let original = fs::read_to_string(&record_path).unwrap();
    let rewritten = original
        .lines()
        .filter(|line| serde_json::from_str::<Value>(line).unwrap()["kind"] != "doc_head")
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_ne!(rewritten, original);
    fs::write(record_path, rewritten.as_bytes()).unwrap();
    entry["bytes"] = json!(rewritten.len());
    entry["sha256"] = json!(format!("{:x}", Sha256::digest(rewritten.as_bytes())));
    fs::write(
        path.join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    let error = open_package(&path).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains("Missing required head"));
}

// Nghiệm thu P-A15 B4: dữ liệu mồ côi có hash tệp đúng vẫn bị từ chối.
#[test]
fn review_merged_d03_rejects_unreferenced_content_at_its_batch() {
    let fixture = Fixture::new();
    let base =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/phat-trien/hop-dong/mau-bo-tep");
    let src = base.join("goi-truyen");
    let root = fixture.destination.join("d03");
    for relative in files(&src) {
        let target = root.join(&relative);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(src.join(relative), target).unwrap();
    }
    assert!(open_package(&root).is_ok());
    let path = "content/000001.jsonl";
    let mut manifest = load_manifest(&root);
    let entry = manifest["files"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|entry| entry["path"] == path)
        .unwrap();
    let mut bytes = fs::read(root.join(path)).unwrap();
    let orphan = fs::read(base.join("hong/dong-noi-dung-thua").join(path)).unwrap();
    let added = orphan
        .split_inclusive(|b| *b == b'\n')
        .find(|row| {
            let record: Value = serde_json::from_slice(row).unwrap();
            record["content_key"]
                == "1:859a7a4851f7472bee63c548ee4b08a3a37cdfa842591312900059423a668ad4"
        })
        .unwrap();
    bytes.extend_from_slice(added);
    fs::write(root.join(path), &bytes).unwrap();
    entry["bytes"] = json!(bytes.len());
    entry["sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    let error = open_package(&root).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().starts_with(path));

    let good = fs::read(src.join(path)).unwrap();
    let boundary = good.iter().position(|byte| *byte == b'\n').unwrap();
    let (missing, tail) = good.split_at(boundary);
    let rest = &tail[1..];
    let missing: Value = serde_json::from_slice(missing).unwrap();
    let mut manifest = load_manifest(&root);
    let entry = manifest["files"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|entry| entry["path"] == path)
        .unwrap();
    fs::write(root.join(path), rest).unwrap();
    entry["bytes"] = json!(rest.len());
    entry["sha256"] = json!(format!("{:x}", Sha256::digest(rest)));
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    let error = open_package(&root).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    let detail = error.detail.unwrap();
    assert!(detail.contains("Missing required content"));
    assert!(detail.contains(missing["content_key"].as_str().unwrap()));
}

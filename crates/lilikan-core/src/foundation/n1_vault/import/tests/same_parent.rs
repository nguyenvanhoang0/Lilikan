use super::*;
use crate::foundation::n1_vault::{assets::AssetInput, object_registry::create_object};

impl Package {
    fn recapture(&mut self) {
        let mut writers = CodecRegistry::default();
        writers.register(&self.codec).unwrap();
        self.path = capture(&self.source, self.codec.records[0].source_id, &writers);
    }

    fn with_nested(declared: bool) -> Self {
        let mut package = Self::new();
        package.codec.declare_nested = declared;
        for child in &mut package.codec.records {
            child.revisions = vec![
                RevisionRef {
                    doc_id: child.doc_id
                };
                2
            ];
        }
        package.recapture();
        package
    }

    fn matching_target(&self) -> Fixture {
        let (target, _) = self.target(false, false);
        self.apply(&target, Uuid::new_v4(), None).unwrap();
        self.codec.loads.lock().unwrap().clear();
        self.codec.verifies.lock().unwrap().clear();
        target
    }

    fn preview(&self, target: &Fixture) -> Result<ImportPreview, AppError> {
        let mut writers = CodecRegistry::default();
        writers.register(&self.codec).unwrap();
        target.preview(|vault| vault_import_preview(vault, &self.path, &writers, &self.readers()))
    }

    fn change_one_child(&self, target: &Fixture) {
        target
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE test_sources SET note='Local' WHERE id=?1",
                    [self.codec.records[0].id.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }

    fn conflicted_parent(&self, target: &Fixture) -> Uuid {
        let preview = self.preview(target).unwrap();
        let matched = preview
            .matches
            .iter()
            .find(|item| item.id == self.doc.doc_id.0 && item.kind == "doc")
            .unwrap();
        assert!(!matched.can_reuse);
        let error = matched
            .conflict
            .as_ref()
            .expect("missing child conflict on the parent");
        assert_eq!(error.code, "conflict.state");
        assert!(
            error
                .fields
                .as_ref()
                .unwrap()
                .iter()
                .any(|field| field.reason_key == "child_records")
        );
        matched.id
    }
}

fn local_rows_with_extra(package: &Package, target: &Fixture) -> Vec<Child> {
    let mut extra = package.codec.records[0].clone();
    extra.id = Uuid::new_v4();
    target
        .vault()
        .write(DbFile::Workspace, |tx| Ok(insert_child(tx, &extra)?))
        .unwrap();
    rows(target)
}

// Nghiệm thu P-A46 ca 1: các con trong gói khớp, giữ cả con chỉ có ở máy.
#[test]
fn reuses_matching_children_without_loading() {
    let package = Package::new();
    let target = package.matching_target();
    let before = local_rows_with_extra(&package, &target);
    assert!(
        package
            .preview(&target)
            .unwrap()
            .matches
            .iter()
            .all(|matched| matched.conflict.is_none())
    );
    let job = Uuid::new_v4();
    package.apply(&target, job, None).unwrap();
    assert_eq!(rows(&target), before);
    assert!(package.codec.loads.lock().unwrap().is_empty());
    for child in &package.codec.records {
        assert!(items(&target, job).contains(&(
            format!("test_sources:test_source:{}", child.id),
            "reuse".to_owned(),
            Some(*child.id.as_bytes()),
        )));
    }
}

// Nghiệm thu P-A46 ca 2a: hồi quy, một con trong gói đã bị xóa khỏi kho.
#[test]
fn reports_a_deleted_incoming_child_as_a_parent_conflict() {
    let package = Package::new();
    let target = package.matching_target();
    let deleted = package.codec.records[0].id;
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            let count = tx.execute("DELETE FROM test_sources WHERE id=?1", [deleted.as_bytes()])?;
            assert_eq!(count, 1);
            Ok(())
        })
        .unwrap();
    let remaining = rows(&target);
    assert_eq!(remaining, [package.codec.records[1].clone()]);
    assert_eq!(package.conflicted_parent(&target), package.doc.doc_id.0);

    let job = Uuid::new_v4();
    let error = package.apply(&target, job, None).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.fields.unwrap()[0].reason_key, "child_records");
    assert!(items(&target, job).is_empty());
    assert!(package.codec.loads.lock().unwrap().is_empty());
    assert_eq!(rows(&target), remaining);
}

fn add_independent_rows(package: &mut Package) -> (Uuid, Uuid, String) {
    let source = package.source.vault();
    let story = package.codec.records[0].source_id;
    let chapter = lib_chapter_create(
        source,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(story),
            context_id: None,
            volume_id: None,
        },
        25,
    )
    .unwrap()
    .chapter_id
    .0;
    let bytes = b"image for the fresh import";
    let staged = source
        .stage_asset(
            bytes.as_slice(),
            AssetInput {
                byte_size: bytes.len() as u64,
                mime_type: "image/png",
                sha256: None,
            },
            |_, _| Ok(()),
        )
        .unwrap();
    let asset = Uuid::new_v4();
    let hash = source
        .write(DbFile::Workspace, |tx| {
            let image = source.publish_asset(tx, staged)?;
            create_object(tx, asset, "asset", Some(story), 25)?;
            tx.execute(
                "INSERT INTO asset_items (asset_id, owner_scope_id, display_name, created_utc_ms)
                    VALUES (?1, ?2, 'Ảnh', 25)",
                params![asset.as_bytes(), story.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO asset_versions (asset_id, ver, sha256, created_utc_ms)
                    VALUES (?1, 1, ?2, 25)",
                params![asset.as_bytes(), image.sha256],
            )?;
            Ok(image.sha256)
        })
        .unwrap();
    package.recapture();
    (chapter, asset, hash)
}

// Nghiệm thu P-A46 ca 2: thay đổi sau xem trước phải chặn lô đầu và ảnh.
#[test]
fn rechecks_previously_matching_children_before_any_import_write() {
    let mut package = Package::new();
    let target = package.matching_target();
    let (chapter, asset, hash) = add_independent_rows(&mut package);
    assert!(
        manifest(&package.path)["files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|file| file["kind"] == "asset" && file["sha256"] == hash)
    );
    assert!(
        package
            .preview(&target)
            .unwrap()
            .matches
            .iter()
            .all(|matched| matched.conflict.is_none())
    );
    let asset_path = target
        .vault()
        .directory()
        .join("assets")
        .join(&hash[..2])
        .join(&hash);
    assert!(!asset_path.exists());
    package.change_one_child(&target);
    let before = rows(&target);
    let job = Uuid::new_v4();
    let result = package.apply(&target, job, None);
    assert_eq!(rows(&target), before);
    let writes = (
        target.vault().read_object(chapter).unwrap().is_some(),
        target.vault().read_object(asset).unwrap().is_some(),
        asset_path.exists(),
        !items(&target, job).is_empty(),
    );
    assert_eq!(writes, (false, false, false, false));
    assert_eq!(result.unwrap_err().code, "conflict.state");
    package.conflicted_parent(&target);
}

fn accept_cross_version(package: &Package) -> Fixture {
    let (mut target, local) = package.target(true, false);
    let job = Uuid::new_v4();
    let result = package
        .apply(&target, job, Some(ImportDecision::TakeIncoming))
        .unwrap();
    assert_parent_result(package, &result, "take_incoming");
    reopen(&mut target);
    package.assert_incoming(&target, &local);
    package.codec.loads.lock().unwrap().clear();
    target
}

// Nghiệm thu P-A46 R1: sau khi mở lại, chỉ phiên bản làm việc đi theo đầu đã nhận.
#[test]
fn cross_version_reuses_children_after_reopen() {
    let package = Package::with_cross_version();
    let target = accept_cross_version(&package);
    let before = rows(&target);
    let previous_head = head(&target, package.doc);
    let count = revision_count(&target, package.doc);
    assert!(
        package
            .preview(&target)
            .unwrap()
            .matches
            .iter()
            .all(|matched| matched.conflict.is_none())
    );
    let result = package.apply(&target, Uuid::new_v4(), None).unwrap();
    assert_parent_result(&package, &result, "reuse");
    assert!(package.codec.loads.lock().unwrap().is_empty());
    assert_eq!(rows(&target), before);
    assert_eq!(head(&target, package.doc), previous_head);
    assert_eq!(revision_count(&target, package.doc), count);
}

// Nghiệm thu P-A46 R2: xem trước sạch rồi con đổi, hai biên dùng cùng biên nhận.
#[test]
fn cross_version_reports_a_changed_child_in_preview_and_apply() {
    let mut package = Package::with_cross_version();
    let (chapter, asset, hash) = add_independent_rows(&mut package);
    let target = accept_cross_version(&package);
    assert!(
        package
            .preview(&target)
            .unwrap()
            .matches
            .iter()
            .all(|matched| matched.conflict.is_none())
    );
    package.change_one_child(&target);
    let previous_head = head(&target, package.doc);
    let children = rows(&target);
    let chapter_before = target.vault().read_object(chapter).unwrap();
    let asset_before = target.vault().read_object(asset).unwrap();
    let asset_path = target
        .vault()
        .directory()
        .join("assets")
        .join(&hash[..2])
        .join(&hash);
    let image_before = fs::read(&asset_path).unwrap();
    let job = Uuid::new_v4();
    let error = package.apply(&target, job, None).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.fields.unwrap()[0].reason_key, "child_records");
    assert!(items(&target, job).is_empty());
    assert!(package.codec.loads.lock().unwrap().is_empty());
    assert_eq!(rows(&target), children);
    assert_eq!(head(&target, package.doc), previous_head);
    assert_eq!(target.vault().read_object(chapter).unwrap(), chapter_before);
    assert_eq!(target.vault().read_object(asset).unwrap(), asset_before);
    assert_eq!(fs::read(asset_path).unwrap(), image_before);
    assert_eq!(package.conflicted_parent(&target), package.doc.doc_id.0);
}

fn assert_no_cross_version_reuse(package: &Package, target: &Fixture) {
    let previous_head = head(target, package.doc);
    let children = rows(target);
    assert!(
        package
            .preview(target)
            .unwrap()
            .matches
            .iter()
            .all(|matched| {
                matched.conflict.as_ref().is_none_or(|error| {
                    error.fields.as_ref().is_none_or(|fields| {
                        fields
                            .iter()
                            .all(|field| field.reason_key != "child_records")
                    })
                })
            })
    );
    let result = package.apply(target, Uuid::new_v4(), None).unwrap();
    assert_parent_result(package, &result, "conflict.state");
    assert!(package.codec.loads.lock().unwrap().is_empty());
    assert_eq!(rows(target), children);
    assert_eq!(head(target, package.doc), previous_head);
}

// Nghiệm thu P-A46 R2, ca kề hồi quy: cùng chữ nhưng đã chuyển sang đầu khác.
#[test]
fn cross_version_ignores_a_receipt_for_an_old_destination_head() {
    let package = Package::with_cross_version();
    let target = accept_cross_version(&package);
    let accepted = head(&target, package.doc);
    edit(&target, package.doc, "Another local revision");
    edit(&target, package.doc, "Version two");
    let current = head(&target, package.doc);
    assert_ne!(accepted.0, current.0);
    assert_eq!(accepted.1, current.1);
    assert_no_cross_version_reuse(&package, &target);
}

// Nghiệm thu P-A46 R2, ca kề hồi quy: cùng chữ chưa đủ khi ID hoặc kê khai gói đổi.
#[test]
fn cross_version_ignores_a_receipt_for_a_different_manifest() {
    let mut package = Package::with_cross_version();
    let target = accept_cross_version(&package);
    let original_id = manifest(&package.path)["package_id"].clone();
    package.recapture();
    let mut header = manifest(&package.path);
    assert_ne!(header["package_id"], original_id);
    assert_no_cross_version_reuse(&package, &target);
    header["package_id"] = original_id;
    header["created_utc_ms"] = json!(header["created_utc_ms"].as_i64().unwrap() + 1);
    write_manifest(&package.path, &header);
    assert_no_cross_version_reuse(&package, &target);
}

// Nghiệm thu P-A46 ca 3: lấy gói cho cha thay cả nhóm dù chỉ một con khác.
#[test]
fn takes_the_whole_group_from_a_preview_decision() {
    let package = Package::new();
    let target = package.matching_target();
    package.change_one_child(&target);
    let original = local_rows_with_extra(&package, &target);
    let parent = package.conflicted_parent(&target);
    let result = receive(
        &target,
        &package.path,
        Uuid::new_v4(),
        &package.readers(),
        &ImportRequest {
            decisions: [(parent, ImportDecision::TakeIncoming)].into(),
            ..Default::default()
        },
    )
    .unwrap();
    let loads = package.codec.loads.lock().unwrap();
    assert_eq!(loads.iter().map(Vec::len).collect::<Vec<_>>(), [2]);
    let actual = rows(&target);
    for child in &package.codec.records {
        assert!(actual.contains(child));
    }
    let mut extra = original
        .into_iter()
        .find(|row| {
            !package
                .codec
                .records
                .iter()
                .any(|record| record.id == row.id)
        })
        .unwrap();
    extra.active = false;
    assert!(
        actual.contains(&extra),
        "codec did not receive the parent context"
    );
    assert_parent_result(&package, &result, "take_incoming");
}

// Nghiệm thu P-A46 ca 4: giữ nhóm bản máy khi chọn cha từ xem trước.
#[test]
fn keeps_the_whole_group_from_a_preview_decision() {
    let package = Package::new();
    let target = package.matching_target();
    package.change_one_child(&target);
    let before = rows(&target);
    let parent = package.conflicted_parent(&target);
    let result = receive(
        &target,
        &package.path,
        Uuid::new_v4(),
        &package.readers(),
        &ImportRequest {
            decisions: [(parent, ImportDecision::KeepLocal)].into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(rows(&target), before);
    assert!(package.codec.loads.lock().unwrap().is_empty());
    assert_parent_result(&package, &result, "keep_local");
}

fn assert_copy_refs(package: &Package, target: &Fixture, nested: bool) {
    let original = package.doc.doc_id.0;
    let copied: Vec<_> = rows(target)
        .into_iter()
        .filter(|child| child.doc_id != original)
        .collect();
    assert_eq!(copied.len(), 2);
    for child in copied {
        let expected = if nested { child.doc_id } else { original };
        assert_eq!(child.revisions, vec![RevisionRef { doc_id: expected }; 2]);
        assert_eq!(child.note, original.to_string());
    }
}

// Nghiệm thu P-A46 ca 5: tiếp tục đúng việc sau commit lô con.
#[test]
fn copies_nested_references_and_replays_after_the_child_commit() {
    let package = Package::with_nested(true);
    let (mut target, _) = package.target(true, false);
    let job = Uuid::new_v4();
    let cancel = Arc::new(AtomicBool::new(false));
    *package.codec.cancel_after_verify.lock().unwrap() = Some(Arc::clone(&cancel));
    let codecs = package.readers();
    let staged = stage_import_package(target.vault(), &package.path, job, &codecs).unwrap();
    let aborted = vault_import_with_cancel(
        target.vault(),
        staged,
        &codecs,
        &package.request(Some(ImportDecision::Copy)),
        &cancel,
    )
    .unwrap_err();
    assert_eq!(aborted.code, "op.cancelled");
    reopen(&mut target);
    let committed = items(&target, job);
    let copied = rows(&target);
    assert_eq!(
        committed
            .iter()
            .filter(|(key, result, target)| key.starts_with("test_sources:")
                && result == "copy"
                && target.is_some())
            .count(),
        2
    );
    let result = package
        .apply(&target, job, Some(ImportDecision::Copy))
        .unwrap();
    assert_parent_result(&package, &result, "copy");
    assert_eq!(items(&target, job), committed);
    assert_eq!(rows(&target), copied);
    assert_eq!(package.codec.loads.lock().unwrap().len(), 1);
    assert_copy_refs(&package, &target, true);
}

fn replace_nested_target(package: &Package, id: Uuid) {
    let mut header = manifest(&package.path);
    let file = header["files"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|file| file["codec"] == "test_sources")
        .unwrap();
    let path = package.path.join(file["path"].as_str().unwrap());
    let bytes = fs::read_to_string(&path).unwrap();
    let mut rows: Vec<Value> = bytes
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    rows[0]["revisions"][0]["doc_id"] = json!(id);
    let mut data = Vec::new();
    for row in rows {
        serde_json::to_writer(&mut data, &row).unwrap();
        data.push(b'\n');
    }
    file["bytes"] = json!(data.len());
    file["sha256"] = json!(format!("{:x}", Sha256::digest(&data)));
    fs::write(path, data).unwrap();
    write_manifest(&package.path, &header);
}

fn check_invalid_reference(wrong_kind: bool) {
    let package = Package::with_nested(true);
    let id = if wrong_kind {
        package.codec.records[0].source_id
    } else {
        Uuid::new_v4()
    };
    replace_nested_target(&package, id);
    let (target, _) = package.target(false, false);
    let preview_error = package.preview(&target).err().map(|error| error.code);
    let job = Uuid::new_v4();
    let staging_error =
        stage_import_package(target.vault(), &package.path, job, &package.readers())
            .err()
            .map(|error| error.code);
    let published = target
        .vault()
        .directory()
        .join(format!(".tmp-{job}"))
        .exists();
    assert_eq!(
        (
            preview_error.as_deref(),
            staging_error.as_deref(),
            published
        ),
        (Some("io.unreadable"), Some("io.unreadable"), false)
    );
}

// Nghiệm thu P-A46 ca 6: đích không tồn tại.
#[test]
fn rejects_missing_nested_reference_before_staging() {
    check_invalid_reference(false);
}

// Nghiệm thu P-A46 ca 6: UUID có trong gói nhưng sai loại.
#[test]
fn rejects_wrong_kind_nested_reference_before_staging() {
    check_invalid_reference(true);
}

// Nghiệm thu P-A46 ca 7: hồi quy, xanh trên mã cũ. Chỉ trường cấp đầu được khai.
#[test]
fn copies_top_level_reference_and_preserves_undeclared_nested_values() {
    let package = Package::with_nested(false);
    let (target, _) = package.target(true, false);
    package
        .apply(&target, Uuid::new_v4(), Some(ImportDecision::Copy))
        .unwrap();
    assert_copy_refs(&package, &target, false);
}
// Nghiệm thu P-A64 ca 4: đầu Doc đổi, một câu hỏi cho Chương.
#[test]
fn preview_changed_text() {
    let package = Package::new();
    let (target, _) = package.target(true, false);
    let p = package.preview(&target).unwrap();
    let chapter = p.items.iter().find(|i| i.kind == "chapter").unwrap();
    assert!(chapter.local_utc_ms.is_some() && chapter.incoming_utc_ms.is_some());
    assert!(!p.items.iter().any(|i| i.kind == "doc"));
}

use super::*;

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

fn add_module_object(fixture: &Fixture, id: Uuid, kind: &str, owner_part: &str) {
    use rusqlite::params;

    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects (object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
                 VALUES (?1,?2,?3,?4,1,1)",
                params![id.as_bytes(), kind, owner_part, STORY.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
}

struct PartialWikiCodec {
    skipped: Uuid,
}

impl PackageCodec for PartialWikiCodec {
    fn name(&self) -> &str {
        "m02_wiki"
    }

    fn capture(
        &self,
        conn: &rusqlite::Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut statement = conn.prepare(
            "SELECT profile_id,owner_scope_id,title FROM wiki_profiles JOIN objects ON object_id=profile_id
             ORDER BY profile_id",
        )?;
        let mut records = Vec::new();
        for row in statement.query_map([], |row| {
            Ok((
                Uuid::from_bytes(row.get(0)?),
                Uuid::from_bytes(row.get(1)?),
                row.get::<_, String>(2)?,
            ))
        })? {
            let (id, scope, title) = row?;
            if id != self.skipped
                && (selection.contains_scope(scope) || selection.contains_object(id))
            {
                records.push(json!({
                    "kind": "wiki_profile",
                    "codec_version": 1,
                    "id": id,
                    "owner_scope_id": scope,
                    "title": title,
                }));
            }
        }
        Ok(ModuleRecords {
            records,
            ..ModuleRecords::default()
        })
    }
}

fn capture_with_codecs(req: &Capture<'_>, codecs: &CodecRegistry<'_>) -> Result<PathBuf, AppError> {
    let result = super::super::capture(
        &req.fixture.vault,
        &CaptureRequest {
            job_id: req.job,
            destination: &req.fixture.destination,
            config_version: 1,
            policy_version: 1,
            scope: req.scope,
            history: HistoryPolicy::Full,
        },
        codecs,
        &mut |_| Ok(()),
    )?;
    Ok(result.directory)
}

// Nghiệm thu P-A40: Truyện có ý tưởng mà M1 chưa có codec trả về một mục fields[].
#[test]
fn missing_codec_reports_single_module_field() {
    use crate::common::error::FieldError;

    let fixture = Fixture::new();
    add_module_object(&fixture, Uuid::from_u128(501), "idea", "m01_idea");
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let error = capture(&req, &mut |_| Ok(())).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(!error.retry);
    assert!(
        error
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("Missing module exchange record"))
    );
    assert_eq!(
        error.fields,
        Some(vec![FieldError {
            field: "m01_idea".to_owned(),
            reason_key: "missing_codec".to_owned(),
        }])
    );
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(!req.stage().exists());
}

// Nghiệm thu P-A40: thiếu codec ở hai mô-đun sắp theo tên dù ID của m02_wiki nhỏ hơn m01_idea.
#[test]
fn missing_codecs_are_sorted_by_module_name() {
    use crate::common::error::FieldError;

    let fixture = Fixture::new();
    add_module_object(&fixture, Uuid::from_u128(400), "wiki_profile", "m02_wiki");
    add_module_object(&fixture, Uuid::from_u128(500), "idea", "m01_idea");
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let error = capture(&req, &mut |_| Ok(())).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(!error.retry);
    assert!(
        error
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("Missing module exchange record"))
    );
    assert_eq!(
        error.fields,
        Some(vec![
            FieldError {
                field: "m01_idea".to_owned(),
                reason_key: "missing_codec".to_owned(),
            },
            FieldError {
                field: "m02_wiki".to_owned(),
                reason_key: "missing_codec".to_owned(),
            },
        ])
    );
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(!req.stage().exists());
}

// Nghiệm thu P-A40: một mô-đun có nhiều đối tượng thiếu codec chỉ trả một mục fields[].
#[test]
fn missing_codec_with_multiple_objects_reports_module_once() {
    use crate::common::error::FieldError;

    let fixture = Fixture::new();
    fixture.add_wiki();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let error = capture(&req, &mut |_| Ok(())).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert_eq!(
        error.fields,
        Some(vec![FieldError {
            field: "m02_wiki".to_owned(),
            reason_key: "missing_codec".to_owned(),
        }])
    );
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(!req.stage().exists());
}

// Nghiệm thu P-A40: codec đã đăng ký nhưng capture bỏ sót đối tượng trả reason_key = missing_record.
#[test]
fn registered_codec_dropping_object_reports_missing_record() {
    use crate::common::error::FieldError;

    let fixture = Fixture::new();
    fixture.add_wiki();
    let dropped = Uuid::from_u128(401);
    let codec = PartialWikiCodec { skipped: dropped };
    let mut codecs = CodecRegistry::default();
    codecs.register(&codec).unwrap();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let error = capture_with_codecs(&req, &codecs).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(!error.retry);
    assert!(error.detail.as_deref().is_some_and(|detail| {
        detail.contains("Missing module exchange record") && detail.contains(&dropped.to_string())
    }));
    assert_eq!(
        error.fields,
        Some(vec![FieldError {
            field: "m02_wiki".to_owned(),
            reason_key: "missing_record".to_owned(),
        }])
    );
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(!req.stage().exists());
}

// Nghiệm thu P-A40 (ca kề): kết hợp một mô-đun thiếu codec và một mô-đun bỏ sót đối tượng, sắp theo tên.
#[test]
fn missing_codec_and_missing_record_are_combined_and_sorted() {
    use crate::common::error::FieldError;

    let fixture = Fixture::new();
    fixture.add_wiki();
    add_module_object(&fixture, Uuid::from_u128(500), "idea", "m01_idea");
    let codec = PartialWikiCodec {
        skipped: Uuid::from_u128(401),
    };
    let mut codecs = CodecRegistry::default();
    codecs.register(&codec).unwrap();
    let req = Capture::new(&fixture, Scope::Story(STORY));
    let error = capture_with_codecs(&req, &codecs).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(!error.retry);
    assert!(
        error
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("Missing module exchange record"))
    );
    assert_eq!(
        error.fields,
        Some(vec![
            FieldError {
                field: "m01_idea".to_owned(),
                reason_key: "missing_codec".to_owned(),
            },
            FieldError {
                field: "m02_wiki".to_owned(),
                reason_key: "missing_record".to_owned(),
            },
        ])
    );
    assert_eq!(active_holds(&fixture.vault), 0);
    assert!(!req.stage().exists());
}

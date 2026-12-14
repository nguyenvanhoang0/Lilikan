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

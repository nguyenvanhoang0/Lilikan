use super::*;

fn stories(vault: &Vault) -> Vec<(String, Option<String>, Vec<String>)> {
    let contexts: Vec<ContextId> = vault
        .read(DbFile::Workspace, |db| {
            Ok(db
                .prepare(
                    "SELECT c.context_id FROM contexts c JOIN stories s ON s.story_id = c.scope_id
                     WHERE c.context_kind = 'main'",
                )?
                .query_map([], |row| row.get(0).map(ContextId::from_bytes))?
                .collect::<Result<_, _>>()?)
        })
        .unwrap();
    contexts
        .into_iter()
        .map(|context_id| {
            let req = commands::PubStoryProgressGetReq { context_id };
            let mut page = commands::pub_story_progress_get(vault, req).unwrap();
            let chapter = page.chapters.remove(0);
            let tag = vault
                .read(DbFile::Workspace, |db| {
                    Ok(db.query_row(
                        "SELECT language_tag FROM docs WHERE doc_id = ?1",
                        [chapter.doc_id.unwrap().to_bytes()],
                        |row| row.get(0),
                    )?)
                })
                .unwrap();
            let recorded = page.records.into_iter().map(|r| r.language_tag).collect();
            (tag, chapter.stage, recorded)
        })
        .collect()
}

// Nghiệm thu P-G24 ca 8: ngôn ngữ mới, mốc và lần đăng đi theo phục hồi và Sao chép; nhập lại gói cũ
// giữ ngôn ngữ của máy này. Mục khóa vì khác ngôn ngữ thuộc P-G28 ca 9.
#[test]
fn language_travels_and_an_old_package_keeps_the_local_one() {
    let (f, t, ch, r) = sample();
    let scope = f.scope(ch, t, "vi");
    f.confirm(scope, "edited", r);
    record_publication(&f.vault, scope, &[r], 20).unwrap();
    let (old_dir, new_dir) = (TempDir::new(), TempDir::new());
    let old = export(&f, &old_dir);
    f.change_language(r.doc_id, "en");
    let expected = (
        "en".to_owned(),
        Some("edited".to_owned()),
        vec!["vi".to_owned()],
    );
    let new = export(&f, &new_dir);
    assert_eq!(
        stories(&restore_with_pub(&new, &new_dir.0)),
        std::slice::from_ref(&expected)
    );

    import_with_pub(&f.vault, &old, &ImportRequest::default()).unwrap();
    assert_eq!(stories(&f.vault), std::slice::from_ref(&expected));

    let copy = ImportRequest {
        decisions: [(f.story_id.0, ImportDecision::Copy)].into(),
        ..Default::default()
    };
    import_with_pub(&f.vault, &new, &copy).unwrap();
    assert_eq!(stories(&f.vault), [expected.clone(), expected]);
}

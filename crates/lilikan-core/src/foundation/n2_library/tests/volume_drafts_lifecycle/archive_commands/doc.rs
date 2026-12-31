// Nghiệm thu P-G30: đọc mục ở Lưu trữ không đổi kho, dòng đầu đọc theo lô.
use super::*;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

fn read(v: &Vault, id: Uuid) -> Result<VaultArchiveDocGetRes, AppError> {
    vault_archive_doc_get(
        v,
        VaultArchiveDocGetReq {
            object_id: id,
            doc_id: None,
            revision_id: None,
        },
    )
}

// Ca 1, 9 và Bất biến 1: đi cùng Quyển, kho chỉ đọc, không đổi dòng nào trong kho.
#[test]
fn reading_changes_nothing_even_in_a_read_only_vault() {
    let mut t = TestVault::new();
    let v = t.vault();
    let (s, c, b, d) = setup(v);
    save_draft_with_resume(v, c, DocId(d), "Nước ròng, bến vắng");
    let h = chapter(v, s, Some(b));
    group(v, s, b);
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO vault_capabilities(capability_key,owner_part,format_version,need_to_write,
              first_app_version,added_utc_ms) VALUES ('test.unknown','test',1,1,'9.0.0',1)",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    let v = t.reopen();
    assert!(v.is_read_only());
    let before = table_snapshot(v);
    let draft = read(v, d).unwrap();
    assert_eq!((draft.title.as_str(), draft.word_count), ("Cửa sông", 4));
    assert_eq!(draft.context_id, c);
    assert_eq!(read(v, h.0).unwrap().word_count, 0);
    assert_eq!(read(v, b.0).unwrap_err().code, "input.invalid");
    assert_eq!(list(v, json!({"limit":24})).items.len(), 3);
    assert_eq!(table_snapshot(v), before);
}

// Ca 5: 3.000 nháp chưa có tên, số câu SQL của một trang không theo số mục.
#[test]
fn first_lines_are_read_in_one_batch() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, _, _) = setup(v);
    let source = create_draft(v, c, None, "");
    save_draft_with_resume(v, c, source, "Lan ra bến");
    v.write(DbFile::Workspace, |tx| {
        for _ in 0..3000 {
            let id = archived_object(tx, s, "doc")?;
            let version = Uuid::new_v4();
            let revision = Uuid::new_v4();
            crate::foundation::n1_vault::object_registry::create_object(
                tx, version, "doc_version", Some(s.0), 1,
            )?;
            for sql in [
                "INSERT INTO docs(doc_id,title,doc_kind,language_tag,count_rule,created_utc_ms,updated_utc_ms)
                  SELECT ?1,'',doc_kind,language_tag,count_rule,1,1 FROM docs WHERE doc_id=?4 AND ?2 IS NOT ?3",
                "INSERT INTO doc_versions(version_id,doc_id,version_no,created_utc_ms)
                  SELECT ?2,?1,1,1 WHERE ?3 IS NOT ?4",
                "INSERT INTO doc_revisions(revision_id,doc_id,version_id,context_id,content_key,save_kind,saved_utc_ms)
                  SELECT ?3,?1,?2,h.context_id,r.content_key,'manual',1 FROM doc_heads h
                  JOIN doc_revisions r ON r.revision_id=h.working_revision_id WHERE h.doc_id=?4",
                "INSERT INTO doc_version_tips(context_id,doc_id,version_id,revision_id)
                  SELECT context_id,?1,?2,?3 FROM doc_heads WHERE doc_id=?4",
                "INSERT INTO doc_heads(context_id,doc_id,main_version_id,working_revision_id)
                  SELECT context_id,?1,?2,?3 FROM doc_heads WHERE doc_id=?4",
            ] {
                tx.execute(
                    sql,
                    params![id.as_bytes(), version.as_bytes(), revision.as_bytes(), source.to_bytes()],
                )?;
            }
        }
        Ok(())
    })
    .unwrap();
    let count = |limit: usize| {
        v.read(DbFile::Workspace, |conn| {
            let n = Arc::new(AtomicUsize::new(0));
            let calls = n.clone();
            conn.authorizer(Some(move |ctx: AuthContext<'_>| {
                if matches!(ctx.action, AuthAction::Select) {
                    calls.fetch_add(1, Ordering::Relaxed);
                }
                Authorization::Allow
            }))?;
            let page = crate::foundation::n2_library::archive_list::read_page(
                conn,
                serde_json::from_value(json!({"limit":limit})).unwrap(),
                &[],
            );
            conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)?;
            let items = page?.items;
            assert_eq!(items.len(), limit);
            for item in items {
                assert_eq!(item.first_line.as_deref(), Some("Lan ra bến"));
            }
            Ok(n.load(Ordering::Relaxed))
        })
        .unwrap()
    };
    let one = count(1);
    assert!(one > 0);
    assert_eq!(one, count(200));
}

// Bất biến 5 của P-A74: nội dung một mục hỏng thì chỉ mục đó trống dòng đầu, hàng vẫn có.
#[test]
fn one_broken_blob_hides_only_its_own_line() {
    let t = TestVault::new();
    let v = t.vault();
    let (_, c, _, _) = setup(v);
    let [broken, whole] = ["Mưa lớn", "Nắng lên"].map(|text| {
        let d = create_draft(v, c, None, "");
        save_draft_with_resume(v, c, d, text);
        save(v, d.0).unwrap();
        d
    });
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE content_blobs SET payload=x'00',stored_bytes=1 WHERE content_key=
              (SELECT r.content_key FROM doc_heads h JOIN doc_revisions r
               ON r.revision_id=h.working_revision_id WHERE h.doc_id=?1)",
            [broken.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    let rows = list(v, json!({"limit":24})).items;
    let line = |d: DocId| {
        rows.iter()
            .find(|r| r.object_id == d.0)
            .unwrap()
            .first_line
            .clone()
    };
    assert_eq!(line(broken), None);
    assert_eq!(line(whole).as_deref(), Some("Nắng lên"));
    assert_eq!(read(v, broken.0).unwrap_err().code, "db.integrity");
}

// Ca 1, bản dịch: mục chỉ có Chương thì mở bản thảo chính, kèm bản dịch để đọc bằng `doc_id`.
#[test]
fn a_translation_is_listed_after_the_main_doc_and_can_be_read() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, _, _) = setup(v);
    let h = chapter(v, s, None);
    let translation = create_draft(v, c, None, "The river");
    save_draft_with_resume(v, c, translation, "Low tide at the landing");
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "DELETE FROM doc_placements WHERE doc_id=?1",
            [translation.to_bytes()],
        )?;
        // Đứng trước bản chính theo `position`, để thứ tự chỉ có thể đến từ vai trò.
        tx.execute(
            "INSERT INTO chapter_docs(context_id,chapter_id,doc_id,role_code,position)
             VALUES (?1,?2,?3,'translation',-1)",
            params![c.to_bytes(), h.to_bytes(), translation.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    save(v, h.0).unwrap();
    let main = read(v, h.0).unwrap();
    let roles: Vec<_> = main.docs.iter().map(|d| d.role_code.as_deref()).collect();
    assert_eq!(roles, [Some("main"), Some("translation")]);
    assert_eq!(main.doc_id, main.docs[0].doc_id);
    let other = vault_archive_doc_get(
        v,
        VaultArchiveDocGetReq {
            object_id: h.0,
            doc_id: Some(translation),
            revision_id: None,
        },
    )
    .unwrap();
    assert_eq!((other.doc_id, other.word_count), (translation, 5));
    assert_eq!(other.docs[1].title, "The river");
}

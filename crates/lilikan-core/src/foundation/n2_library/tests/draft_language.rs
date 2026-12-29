//! Nghiệm thu P-A59 tại điểm nối N2, N3 và cấu hình N6.
use super::*;
use crate::{
    common::id::{ContextId, DocId},
    foundation::n3_editor::{DocKind, DocTarget, EdDocCreateReq, Editor},
};

fn set(v: &Vault, kind: &str, id: Uuid, value: Value) {
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT OR REPLACE INTO scope_settings
             (target_id, target_kind, setting_key, value, updated_utc_ms)
             VALUES (?1,?2,'lang.default',?3,2)",
            params![id.as_bytes(), kind, value.to_string()],
        )?;
        Ok(())
    })
    .unwrap()
}

fn library(v: &Vault) -> (Uuid, ContextId) {
    v.write(DbFile::Workspace, |tx| {
        super::super::storage::ensure_library_scope(tx, 1)?;
        Ok(tx.query_row(
            "SELECT scope_id,context_id FROM contexts WHERE context_kind='library'",
            [],
            |r| {
                Ok((
                    Uuid::from_bytes(r.get(0)?),
                    ContextId::from_bytes(r.get(1)?),
                ))
            },
        )?)
    })
    .unwrap()
}

fn request(context_id: ContextId, volume_id: Option<VolumeId>) -> EdDocCreateReq {
    EdDocCreateReq {
        op_id: OpId::new(),
        context_id,
        volume_id,
        title: "Bến Gió".into(),
        doc_kind: DocKind::Prose,
        language_tag: String::new(),
    }
}

fn language(v: &Vault, id: DocId) -> String {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT language_tag FROM docs WHERE doc_id=?1",
            [id.to_bytes()],
            |r| r.get(0),
        )?)
    })
    .unwrap()
}

fn context(v: &Vault, story_id: StoryId) -> ContextId {
    lib_story_get(v, LibStoryGetReq { story_id })
        .unwrap()
        .context_id
}

// Nghiệm thu P-A59: ba lớp riêng và bản chụp lúc tạo Truyện.
#[test]
fn drafts_use_received_defaults_and_local_overrides() {
    let t = TestVault::new();
    let v = t.vault();
    let (lib, lc) = library(v);
    set(v, "library", lib, json!("fr"));
    let s = story(v);
    let c = context(v, s);
    let vol = volume(v, s);
    let editor = Editor::new(v.clone());
    let create =
        |ctx, place| language(v, editor.ed_doc_create(request(ctx, place)).unwrap().doc_id);
    let before = create(c, None);
    set(v, "library", lib, json!("en"));
    let after = create(c, None);
    set(v, "library", lib, json!("fr"));
    set(v, "story", s.0, json!("en"));
    set(v, "volume", vol.0, json!("vi"));
    let tags = [
        before,
        after,
        create(lc, None),
        create(c, None),
        create(c, Some(vol)),
    ];
    assert_eq!(tags, ["fr", "fr", "fr", "en", "vi"]);
}

// Nghiệm thu P-C33 dòng 7 (P-A59): ca trên để Quyển ở `vi`, trùng mặc định danh mục,
// nên lớp Quyển bị bỏ qua mà vẫn xanh. Ở đây mỗi mức một ngôn ngữ khác `vi`.
#[test]
fn draft_takes_the_volume_language_over_story_and_library() {
    let t = TestVault::new();
    let v = t.vault();
    let (lib, _) = library(v);
    let s = story(v);
    let vol = volume(v, s);
    set(v, "library", lib, json!("fr"));
    set(v, "story", s.0, json!("en"));
    set(v, "volume", vol.0, json!("de"));
    let draft = Editor::new(v.clone())
        .ed_doc_create(request(context(v, s), Some(vol)))
        .unwrap();
    assert_eq!(language(v, draft.doc_id), "de");
}

// Nghiệm thu P-A59: Quyển lưu chuỗi trống, cả hai loại Doc về mặc định danh mục.
#[test]
fn empty_setting_falls_back_for_chapter_and_draft() {
    let t = TestVault::new();
    let v = t.vault();
    let story_id = story(v);
    let context_id = context(v, story_id);
    let vol = volume(v, story_id);
    set(v, "story", story_id.0, json!("en"));
    set(v, "volume", vol.0, json!(""));
    let draft = Editor::new(v.clone())
        .ed_doc_create(request(context_id, Some(vol)))
        .unwrap();
    let chapter = lib_chapter_create(
        v,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id: Some(vol),
        },
        3,
    )
    .unwrap();
    assert_eq!(
        [language(v, draft.doc_id), language(v, chapter.doc_id)],
        ["vi", "vi"]
    );
}

// Nghiệm thu P-A59: mở lại và gửi lại trước khi đọc thiết lập, kể cả khi hỏng.
#[test]
fn replay_and_reuse_keep_original_language() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let c = context(v, s);
    let editor = Editor::new(v.clone());
    let op_id = OpId::new();
    let blank = |op_id| EdDocCreateReq {
        op_id,
        title: String::new(),
        ..request(c, None)
    };
    set(v, "story", s.0, json!("fr"));
    let id = editor.ed_doc_create(blank(op_id)).unwrap().doc_id;
    for value in [json!("en"), json!(false)] {
        set(v, "story", s.0, value);
        assert_eq!(editor.ed_doc_create(blank(op_id)).unwrap().doc_id, id);
        for tag in ["", "vi"] {
            let reused = editor
                .ed_doc_create(EdDocCreateReq {
                    language_tag: tag.into(),
                    ..blank(OpId::new())
                })
                .unwrap();
            assert!(reused.reused);
            assert_eq!(reused.doc_id, id);
        }
    }
    assert_eq!(language(v, id), "fr");
    assert_eq!(
        editor.ed_doc_create(request(c, None)).unwrap_err().code,
        "db.integrity"
    );
}

// Nghiệm thu P-A59: hồi quy, xanh trên mã cũ. Thẻ chỉ định và lỗi vị trí có ưu tiên.
#[test]
fn explicit_tag_and_invalid_placement_take_precedence() {
    let t = TestVault::new();
    let v = t.vault();
    let (lib, lc) = library(v);
    let s = story(v);
    let vol = volume(v, s);
    let editor = Editor::new(v.clone());
    let doc = editor
        .ed_doc_create(EdDocCreateReq {
            language_tag: "en".into(),
            ..request(lc, None)
        })
        .unwrap();
    assert_eq!(language(v, doc.doc_id), "en");
    set(v, "library", lib, json!(false));
    let err = editor.ed_doc_create(request(lc, Some(vol))).unwrap_err();
    assert_eq!(err.code, "input.invalid");
    assert_eq!(err.fields.unwrap()[0].field, "volume_id");
}

// Nghiệm thu P-A59: Quyển 2 chứa cả Chương lẫn bản thảo, hai gốc không có Quyển.
#[test]
fn draft_and_chapter_resolve_their_own_volume() {
    let t = TestVault::new();
    let v = t.vault();
    let story_id = story(v);
    let c = context(v, story_id);
    let first = volume(v, story_id);
    chapter(v, story_id, Some(first));
    let volume_id = Some(volume(v, story_id));
    assert_ne!(volume_id, Some(first));
    let editor = Editor::new(v.clone());
    let scope = |context_id, doc_id| {
        editor
            .doc_scope(DocTarget { context_id, doc_id })
            .unwrap()
            .volume_id
    };
    let draft = |ctx, place| {
        scope(
            ctx,
            editor.ed_doc_create(request(ctx, place)).unwrap().doc_id,
        )
    };
    let chapter = lib_chapter_create(
        v,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id,
        },
        3,
    )
    .unwrap();
    assert_eq!(scope(c, chapter.doc_id), volume_id);
    assert_eq!(draft(c, None), None);
    assert_eq!(draft(library(v).1, None), None);
    assert_eq!(draft(c, volume_id), volume_id);
}

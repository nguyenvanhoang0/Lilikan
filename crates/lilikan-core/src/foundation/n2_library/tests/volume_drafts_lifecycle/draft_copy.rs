//! Nghiệm thu P-G44: sao chép Bản thảo, dấu nguồn, hoàn tác lượt sao. Mã cũ chưa có các lệnh này.
use std::{collections::BTreeSet, num::NonZeroUsize};

use super::{
    archive_commands::{back, save},
    *,
};
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::{
        n2_library::{
            DraftChapterHook, DraftDestination, DraftMove, DraftSort, LeftBehind,
            LibDocOriginGetReq, LibDraftCopyReq, LibDraftCopyRes, LibDraftCopyUndoReq,
            LibDraftsMoveReq, lib_doc_origin_get, lib_draft_copy, lib_draft_copy_undo,
            lib_drafts_move,
        },
        n3_editor::{EdDocLanguageSetReq, EdDocRenameReq, is_empty_body_doc},
        n4_versions::{VerCreateReq, prune_history, ver_create},
    },
};

pub(super) struct Desk {
    pub test: TestVault,
    pub story: StoryId,
    pub context: ContextId,
    pub library: ContextId,
    pub volume: VolumeId,
}

impl Desk {
    pub fn new() -> Self {
        let test = TestVault::new();
        let v = test.vault();
        let story = story(v);
        let volume = volume(v, story);
        // Quyển trống thì lần tạo sau mở lại chính nó, nên đặt sẵn một Chương.
        chapter(v, story, Some(volume));
        Self {
            story,
            context: main_context(v, story),
            library: library_context(v),
            volume,
            test,
        }
    }

    pub fn v(&self) -> &Vault {
        self.test.vault()
    }

    pub fn editor(&self) -> Editor {
        Editor::new(self.v().clone())
    }

    pub fn order(&self, volume: Option<VolumeId>) -> Vec<DocId> {
        let req = LibDraftListReq {
            context_id: self.context,
            volume_id: volume,
            offset: None,
            limit: Some(500),
            sort: Some(DraftSort::Manual),
        };
        let listed = lib_draft_list(self.v(), req).unwrap().drafts;
        listed.into_iter().map(|draft| draft.doc_id).collect()
    }

    pub fn execute(&self, sql: &str, params: impl rusqlite::Params) {
        self.v()
            .write(DbFile::Workspace, |tx| Ok(tx.execute(sql, params)?))
            .unwrap();
    }

    /// Mở lại kho như một bản app cũ: chỉ đọc.
    pub fn make_read_only(&mut self) {
        self.execute(
            "INSERT INTO vault_capabilities VALUES ('future.testing', 'future', 1, 0, 1, 'future', 1)",
            [],
        );
        assert!(self.test.reopen().is_read_only());
    }

    fn to(&self, story_id: StoryId, volume_id: Option<VolumeId>) -> DraftDestination {
        DraftDestination {
            story_id: Some(story_id),
            volume_id,
        }
    }

    fn copy(&self, doc: DocId, to: DraftDestination) -> Result<LibDraftCopyRes, AppError> {
        copy_as(self.v(), &request(doc, to))
    }

    fn undo(&self, copy: DocId) -> Result<(), AppError> {
        undo(&self.editor(), OpId::new(), copy)
    }

    /// Lượt bị từ chối để nguyên mọi bảng. Trả mã và các lý do.
    pub fn refused<T: std::fmt::Debug>(
        &self,
        run: impl FnOnce() -> Result<T, AppError>,
    ) -> (String, Vec<String>) {
        let before = every_table(self.v());
        let error = run().unwrap_err();
        assert_eq!(every_table(self.v()), before);
        let fields = error.fields.unwrap_or_default();
        (
            error.code,
            fields.into_iter().map(|field| field.reason_key).collect(),
        )
    }
}

pub(super) fn state(reasons: &[&str]) -> (String, Vec<String>) {
    (
        "conflict.state".into(),
        reasons.iter().map(|reason| (*reason).into()).collect(),
    )
}

/// Việc tác giả làm trên một bản thảo.
type Act = fn(&Desk, DocId);

type Rows = Vec<(String, Vec<Vec<rusqlite::types::Value>>)>;

/// Mọi hàng của mọi bảng trong kho.
pub(super) fn every_table(vault: &Vault) -> Rows {
    vault
        .read(DbFile::Workspace, |db| {
            let names = db
                .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name")?
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            names
                .into_iter()
                .map(|name| {
                    let rows = select(db, &format!("SELECT * FROM \"{name}\""), [])?;
                    Ok((name, rows))
                })
                .collect()
        })
        .unwrap()
}

fn select(
    db: &rusqlite::Connection,
    sql: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<Vec<rusqlite::types::Value>>, AppError> {
    let mut stmt = db.prepare(sql)?;
    let width = stmt.column_count();
    Ok(stmt
        .query_map(params, |row| (0..width).map(|at| row.get(at)).collect())?
        .collect::<Result<_, _>>()?)
}

/// Mọi hàng của một tài liệu: sổ đối tượng, tên, phiên bản, mốc, đầu, ghi chú, neo.
fn everything_of(vault: &Vault, doc: DocId) -> Vec<Vec<Vec<rusqlite::types::Value>>> {
    vault
        .read(DbFile::Workspace, |db| {
            [
                "objects WHERE object_id = ?1 OR object_id IN
                     (SELECT version_id FROM doc_versions WHERE doc_id = ?1)",
                "docs WHERE doc_id = ?1",
                "doc_versions WHERE doc_id = ?1",
                "doc_revisions WHERE doc_id = ?1",
                "doc_heads WHERE doc_id = ?1",
                "doc_version_tips WHERE doc_id = ?1",
                "doc_pins WHERE revision_id IN (SELECT revision_id FROM doc_revisions WHERE doc_id = ?1)",
                "doc_notes WHERE doc_id = ?1",
                "text_anchors WHERE doc_id = ?1",
                "chapter_docs WHERE doc_id = ?1",
            ]
            .iter()
            .map(|from| select(db, &format!("SELECT * FROM {from}"), [doc.to_bytes()]))
            .collect()
        })
        .unwrap()
}

fn request(doc_id: DocId, to: DraftDestination) -> LibDraftCopyReq {
    LibDraftCopyReq {
        op_id: OpId::new(),
        doc_id,
        title: None,
        to,
    }
}

fn copy_as(vault: &Vault, req: &LibDraftCopyReq) -> Result<LibDraftCopyRes, AppError> {
    // Tài liệu có sẵn mang giờ thật, nên bản sao phải ở sau giờ đó.
    lib_draft_copy(vault, req.clone(), 4_000_000_000_000, &[], &[])
}

fn undo(editor: &Editor, op_id: OpId, copy: DocId) -> Result<(), AppError> {
    let req = LibDraftCopyUndoReq {
        op_id,
        target_op_id: OpId(copy.0),
    };
    lib_draft_copy_undo(editor, req, 30, &[]).map(|_| ())
}

fn rich_text() -> Value {
    json!({ "type": "doc", "content": [
        { "type": "heading", "attrs": { "id": "h1", "level": 2 },
          "content": [{ "type": "text", "text": "Ngoại truyện" }] },
        { "type": "paragraph", "attrs": { "id": "p1" }, "content": [
            { "type": "text", "text": "Gió " },
            { "type": "text", "text": "chướng", "marks": [{ "type": "italic" }] },
            { "type": "hardBreak" },
            { "type": "text", "text": "về." }] },
        { "type": "sceneBreak" },
        { "type": "paragraph", "attrs": { "id": "p2" }, "content": [
            { "type": "text", "text": "Hạnh đợi." }] }
    ]})
}

fn write(vault: &Vault, target: DocTarget, content: Value) -> Uuid {
    let editor = Editor::new(vault.clone());
    let edit_token = editor.acquire_edit_rights(target, "viet").unwrap();
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "viet".into(),
            workspace_key: None,
            is_main_pane: false,
        })
        .unwrap();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "viet".into(),
            edit_token,
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Manual,
            content,
        })
        .unwrap()
        .revision_id
}

/// ID của các đoạn, và cây còn lại khi bỏ ID.
fn split_ids(mut content: Value) -> (Vec<String>, Value) {
    let mut ids = Vec::new();
    for block in content["content"].as_array_mut().unwrap() {
        if let Some(id) = block.pointer_mut("/attrs/id") {
            ids.push(id.take().as_str().unwrap().to_owned());
        }
    }
    (ids, content)
}

fn count(vault: &Vault, table: &str, doc: DocId) -> i64 {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                &format!("SELECT count(*) FROM {table} WHERE doc_id = ?1"),
                [doc.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

fn lifecycle(vault: &Vault, id: Uuid) -> String {
    vault.read_object(id).unwrap().unwrap().lifecycle
}

// Ca 1, bất biến 1, 2: bốn nơi nhận. Đủ định dạng và dấu cảnh, đoạn có ID mới, bản gốc nguyên từng hàng.
#[test]
fn case_01_copies_to_every_kind_of_place() {
    let mut d = Desk::new();
    let source = create_draft(d.v(), d.context, Some(d.volume), "Mùa gió chướng");
    let target = DocTarget {
        context_id: d.context,
        doc_id: source,
    };
    write(d.v(), target, rich_text());
    let other = story(d.v());
    create_draft(d.v(), main_context(d.v(), other), None, "Có sẵn");
    create_draft(d.v(), d.library, None, "Có sẵn");
    let before = everything_of(d.v(), source);
    let (ids, text) = split_ids(read_doc_text(d.v(), d.context, source));

    let places = [
        d.to(other, None),
        d.to(d.story, Some(d.volume)),
        d.to(d.story, None),
        DraftDestination::default(),
    ];
    for to in places {
        let mut req = request(source, to);
        req.title = Some("Mùa gió chướng (bản sao)".into());
        let copied = copy_as(d.v(), &req).unwrap();
        assert_eq!(copied.doc_id.0, req.op_id.0);
        assert_eq!(copied.left_behind, LeftBehind::default());
        d.test.reopen();
        // Đứng đầu: theo thứ tự tự xếp ở Truyện, theo «Sửa gần nhất» ở Thư viện.
        let listed = lib_draft_list(
            d.v(),
            LibDraftListReq {
                context_id: copied.context_id,
                volume_id: to.volume_id,
                offset: None,
                limit: None,
                sort: to.story_id.map(|_| DraftSort::Manual),
            },
        )
        .unwrap()
        .drafts;
        assert!(to.volume_id.is_some() || to == d.to(d.story, None) || listed.len() > 1);
        assert_eq!(listed[0].doc_id, copied.doc_id);
        assert_eq!(listed[0].title, "Mùa gió chướng (bản sao)");
        let (new_ids, new_text) = split_ids(read_doc_text(d.v(), copied.context_id, copied.doc_id));
        assert_eq!(new_text, text);
        assert_eq!(new_ids.len(), ids.len());
        let distinct: BTreeSet<_> = new_ids.iter().chain(&ids).collect();
        assert_eq!(distinct.len(), ids.len() * 2);
        assert_eq!(everything_of(d.v(), source), before);

        // Sửa bên nào chỉ đổi bên đó.
        let copy = DocTarget {
            context_id: copied.context_id,
            doc_id: copied.doc_id,
        };
        save_draft_with_resume(d.v(), copy.context_id, copy.doc_id, "Viết tiếp ở bản sao");
        assert_eq!(everything_of(d.v(), source), before);
    }
}

// Ca 1, kề bên: bản sao đứng trước cả bản chưa từng xếp, và sau bản ở Lưu trữ đứng đầu dãy cũng được.
#[test]
fn case_01_leads_drafts_that_were_never_placed() {
    let d = Desk::new();
    for title in ["Một", "Hai", "Ba"] {
        create_draft(d.v(), d.context, None, title);
    }
    let mut expected = d.order(None);
    let copied = d.copy(expected[1], d.to(d.story, None)).unwrap().doc_id;
    expected.insert(0, copied);
    assert_eq!(d.order(None), expected);

    archive_separate(d.v(), copied, 21);
    let second = d.copy(expected[1], d.to(d.story, None)).unwrap().doc_id;
    assert_eq!(d.order(None)[0], second);
    // Mọi bản của chỗ chứa đều ở Lưu trữ thì bản sao ở đầu dãy.
    let alone = create_draft(d.v(), d.context, Some(d.volume), "Một mình");
    archive_separate(d.v(), alone, 22);
    let lead = d
        .copy(second, d.to(d.story, Some(d.volume)))
        .unwrap()
        .doc_id;
    back(d.v(), alone.0).unwrap();
    assert_eq!(d.order(Some(d.volume)), [lead, alone]);
}

// Ca 1b: nháp tiếng Anh sang Truyện tiếng Việt vẫn là tiếng Anh.
#[test]
fn case_01b_keeps_the_language_of_the_source() {
    let d = Desk::new();
    let source = create_draft(d.v(), d.library, None, "Windmill");
    d.execute(
        "UPDATE docs SET language_tag = 'en' WHERE doc_id = ?1",
        [source.to_bytes()],
    );
    let copied = d.copy(source, d.to(d.story, None)).unwrap();
    let opened = d
        .editor()
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: DocTarget {
                context_id: copied.context_id,
                doc_id: copied.doc_id,
            },
            pane_id: "doc".into(),
            workspace_key: None,
            is_main_pane: false,
        })
        .unwrap();
    assert_eq!(opened.language_tag, "en");
}

// Ca 2: ba phiên bản, hơn 40 mốc; chỉ lấy chữ của phiên bản đang viết, một phiên bản, một mốc. Ca 5b của N5:
// bài đã viết thì tìm được, bài trắng thì vẫn là bài trắng.
#[test]
fn case_02_takes_only_the_text_being_written() {
    let d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Ba bản");
    let target = DocTarget {
        context_id: d.context,
        doc_id: source,
    };
    let text = |n: usize| {
        json!({ "type": "doc", "content": [{ "type": "paragraph",
        "attrs": { "id": "p1" }, "content": [{ "type": "text", "text": format!("Lần {n}") }] }] })
    };
    let mut tip = Uuid::nil();
    for round in 0..3 {
        for n in 0..14 {
            tip = write(d.v(), target, text(round * 14 + n));
        }
        if round < 2 {
            let req = VerCreateReq {
                op_id: OpId::new(),
                context_id: d.context,
                doc_id: source,
                expected_rev: tip,
                source_revision_id: None,
                label: None,
            };
            ver_create(d.v(), req, 10).unwrap();
        }
    }
    assert!(count(d.v(), "doc_revisions", source) > 40);
    let before = everything_of(d.v(), source);
    let copied = d.copy(source, d.to(d.story, None)).unwrap().doc_id;
    assert_eq!(count(d.v(), "doc_versions", copied), 1);
    assert_eq!(count(d.v(), "doc_revisions", copied), 1);
    assert_eq!(
        read_doc_text(d.v(), d.context, copied)["content"][0]["content"][0]["text"],
        "Lần 41"
    );
    assert_eq!(everything_of(d.v(), source), before);
    let origin = lib_doc_origin_get(d.v(), LibDocOriginGetReq { doc_id: copied })
        .unwrap()
        .origin
        .unwrap();
    assert_eq!(origin.revision_id, Some(tip));

    let written = |doc: DocId| {
        d.v()
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT h.last_content_write_utc_ms IS NOT NULL, r.is_content_write
                     FROM doc_heads h JOIN doc_revisions r ON r.revision_id = h.working_revision_id
                     WHERE h.doc_id = ?1",
                    [doc.to_bytes()],
                    |row| Ok((row.get::<_, bool>(0)?, row.get::<_, bool>(1)?)),
                )?)
            })
            .unwrap()
    };
    assert_eq!(written(copied), (true, true));
    let blank = create_draft(d.v(), d.context, None, "");
    let blank_copy = d.copy(blank, d.to(d.story, None)).unwrap().doc_id;
    assert_eq!(written(blank_copy), (false, false));
    assert!(
        d.v()
            .read(DbFile::Workspace, |db| is_empty_body_doc(db, blank_copy))
            .unwrap()
    );
}

// Ca 3, phần của nền: ghi chú không đi theo và được đếm. Liên kết tên, cảnh, ý ở bộ thử của adapter.
#[test]
fn case_03_counts_notes_left_behind() {
    let d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Có ghi chú");
    for _ in 0..3 {
        note(&d, source);
    }
    let copied = d.copy(source, d.to(d.story, None)).unwrap();
    assert_eq!(copied.left_behind.notes, 3);
    assert_eq!(count(d.v(), "doc_notes", copied.doc_id), 0);
    assert_eq!(count(d.v(), "doc_notes", source), 3);
}

fn note(d: &Desk, doc: DocId) {
    d.execute(
        "INSERT INTO doc_notes (note_id, doc_id, context_id, body, created_utc_ms, updated_utc_ms)
         VALUES (?1, ?2, ?3, 'Nhớ sửa', 5, 5)",
        params![
            Uuid::new_v4().as_bytes(),
            doc.to_bytes(),
            d.context.to_bytes()
        ],
    );
}

// Ca 5: Doc chính của Chương sao thành bản thảo mang tên Chương, Chương không đổi.
#[test]
fn case_05_copies_the_manuscript_of_a_chapter() {
    let d = Desk::new();
    let created = chapter(d.v(), d.story, Some(d.volume));
    d.execute(
        "UPDATE chapters SET title = 'Bến cũ' WHERE chapter_id = ?1",
        [created.to_bytes()],
    );
    let before = chapters(d.v(), d.story, None);
    let doc = before.last().unwrap().doc_id.unwrap();
    save_draft_with_resume(d.v(), d.context, doc, "Nước lên");
    let rows = everything_of(d.v(), doc);
    let copied = d.copy(doc, d.to(d.story, Some(d.volume))).unwrap().doc_id;
    assert_eq!(d.order(Some(d.volume)), [copied]);
    let listed = list_drafts(d.v(), d.context, Some(d.volume));
    assert_eq!(
        (listed[0].title.as_str(), listed[0].first_line.as_str()),
        ("Bến cũ", "Nước lên")
    );
    assert_eq!(chapters(d.v(), d.story, None), before);
    assert_eq!(everything_of(d.v(), doc), rows);
}

// Ca 5, kề bên: bài gốc ở Lưu trữ, tự nó hay theo Chương, Quyển, Truyện, thì dấu nguồn còn tên mà không có chỗ
// mở; lấy lại thì mở được. Chương ở Lưu trữ để nguyên trạng thái của tài liệu, nên phải xét cả Chương.
#[test]
fn case_05_an_archived_source_cannot_be_opened() {
    let d = Desk::new();
    let origin = |copied| {
        lib_doc_origin_get(d.v(), LibDocOriginGetReq { doc_id: copied })
            .unwrap()
            .origin
            .unwrap()
    };
    let shelf = volume(d.v(), d.story);
    let draft = create_draft(d.v(), d.context, None, "Bản thảo");
    let on_shelf = create_draft(d.v(), d.context, Some(shelf), "Trong Quyển");
    let chapter_id = chapter(d.v(), d.story, None);
    let in_shelf = chapter(d.v(), d.story, Some(shelf));
    let listed = chapters(d.v(), d.story, None);
    let manuscript = |id| {
        let found = listed.iter().find(|chapter| chapter.chapter_id == id);
        found.unwrap().doc_id.unwrap()
    };
    let (body, body_in_shelf) = (manuscript(chapter_id), manuscript(in_shelf));
    let copies: Vec<_> = [draft, body, on_shelf, body_in_shelf]
        .map(|source| {
            let copied = d.copy(source, DraftDestination::default()).unwrap();
            (source, copied.doc_id)
        })
        .into();
    let opens = || -> Vec<bool> {
        copies
            .iter()
            .map(|&(source, copied)| {
                let found = origin(copied);
                assert!(found.revision_id.is_some());
                found
                    .target
                    .inspect(|target| assert_eq!(target.doc_id, source))
                    .is_some()
            })
            .collect()
    };
    assert_eq!(opens(), [true; 4]);
    save(d.v(), draft.0).unwrap();
    assert_eq!(opens(), [false, true, true, true]);
    save(d.v(), chapter_id.0).unwrap();
    assert_eq!(opens(), [false, false, true, true]);
    super::archive_commands::group(d.v(), d.story, shelf);
    assert_eq!(opens(), [false; 4]);
    back(d.v(), draft.0).unwrap();
    back(d.v(), chapter_id.0).unwrap();
    assert_eq!(opens(), [true, true, false, false]);
    save(d.v(), d.story.0).unwrap();
    assert_eq!(opens(), [false; 4]);
}

struct IsTranslation(DocId);

impl DraftChapterHook for IsTranslation {
    fn is_translation(
        &self,
        _: &Transaction<'_>,
        _: ContextId,
        doc: DocId,
    ) -> Result<bool, AppError> {
        Ok(doc == self.0)
    }

    fn apply(
        &self,
        _: &Transaction<'_>,
        _: &crate::foundation::n2_library::DraftBecameChapter,
    ) -> Result<Vec<crate::foundation::n2_library::JoinedTranslation>, AppError> {
        Ok(vec![])
    }
}

// Ca 6: gốc hay nơi nhận ở Lưu trữ, gốc là bản dịch, đích sai. Không lượt nào ghi gì.
#[test]
fn case_06_refuses_archived_and_translated_sources() {
    let d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Bài gốc");
    let here = d.to(d.story, None);
    let archived = state(&["archived"]);

    save(d.v(), source.0).unwrap();
    assert_eq!(d.refused(|| d.copy(source, here)), archived);
    back(d.v(), source.0).unwrap();

    let gone = story(d.v());
    let inside = create_draft(
        d.v(),
        main_context(d.v(), gone),
        None,
        "Trong Truyện đã cất",
    );
    save(d.v(), gone.0).unwrap();
    assert_eq!(d.refused(|| d.copy(inside, here)), archived);
    assert_eq!(d.refused(|| d.copy(source, d.to(gone, None))), archived);

    let shelf = volume(d.v(), d.story);
    create_draft(d.v(), d.context, Some(shelf), "Giữ Quyển");
    super::archive_commands::group(d.v(), d.story, shelf);
    assert_eq!(
        d.refused(|| d.copy(source, d.to(d.story, Some(shelf)))),
        archived
    );

    let translated = d.refused(|| {
        lib_draft_copy(
            d.v(),
            request(source, here),
            20,
            &[&IsTranslation(source)],
            &[],
        )
    });
    assert_eq!(translated, state(&["translation"]));

    let invalid = ("input.invalid".to_owned(), vec!["invalid".to_owned()]);
    let no_story = DraftDestination {
        story_id: None,
        volume_id: Some(d.volume),
    };
    assert_eq!(d.refused(|| d.copy(source, no_story)), invalid);
    let other = story(d.v());
    assert_eq!(
        d.refused(|| d.copy(source, d.to(other, Some(d.volume)))),
        invalid
    );
    let missing = d.refused(|| d.copy(DocId(Uuid::new_v4()), here));
    assert_eq!(missing, ("notfound.object".into(), vec![]));
}

// Ca 7: gửi lại cùng mã thì một bản sao, kể cả sau khi mở lại kho; khác yêu cầu thì từ chối.
#[test]
fn case_07_replays_the_same_request_only() {
    let mut d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Một lần");
    note(&d, source);
    let req = request(source, d.to(d.story, None));
    let first = copy_as(d.v(), &req).unwrap();
    // Số mục không đi cùng là của lúc sao.
    note(&d, source);
    d.test.reopen();
    let rows = every_table(d.v());
    assert_eq!(copy_as(d.v(), &req).unwrap(), first);
    assert_eq!(every_table(d.v()), rows);

    let other = create_draft(d.v(), d.context, None, "Bài khác");
    for changed in [
        LibDraftCopyReq {
            to: d.to(d.story, Some(d.volume)),
            ..req.clone()
        },
        LibDraftCopyReq {
            to: DraftDestination::default(),
            ..req.clone()
        },
        LibDraftCopyReq {
            title: Some("Tên khác".into()),
            ..req.clone()
        },
        LibDraftCopyReq {
            doc_id: other,
            ..req.clone()
        },
        // Mã đã dùng làm ID của một tài liệu tạo bằng lệnh khác.
        LibDraftCopyReq {
            op_id: OpId(other.0),
            ..req.clone()
        },
    ] {
        assert_eq!(d.refused(|| copy_as(d.v(), &changed)), state(&[]));
    }
    d.undo(first.doc_id).unwrap();
    assert_eq!(d.refused(|| copy_as(d.v(), &req)), state(&[]));
}

// Ca 8: còn y như lúc tạo thì bỏ hẳn, cả ở Thư viện; gửi lại không ghi thêm; lượt khác thì từ chối.
#[test]
fn case_08_undo_removes_an_untouched_copy() {
    let mut d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Bài gốc");
    save_draft_with_resume(d.v(), d.context, source, "Nước lên");
    let rows = everything_of(d.v(), source);
    for to in [d.to(d.story, None), DraftDestination::default()] {
        let listed = |d: &Desk| {
            (
                list_drafts(d.v(), d.context, None).len(),
                list_drafts(d.v(), d.library, None).len(),
            )
        };
        let before = listed(&d);
        let copied = d.copy(source, to).unwrap().doc_id;
        assert_ne!(listed(&d), before);
        let op = OpId::new();
        undo(&d.editor(), op, copied).unwrap();
        d.test.reopen();
        assert_eq!(listed(&d), before);
        assert_eq!(lifecycle(d.v(), copied.0), "purged_stub");
        assert_eq!(count(d.v(), "doc_origins", copied), 0);
        assert_eq!(count(d.v(), "doc_placements", copied), 0);
        assert_eq!(everything_of(d.v(), source), rows);

        let after = every_table(d.v());
        undo(&d.editor(), op, copied).unwrap();
        assert_eq!(every_table(d.v()), after);
        assert_eq!(d.refused(|| d.undo(copied)), state(&[]));
        assert_eq!(d.refused(|| undo(&d.editor(), op, source)), state(&[]));
    }
    // Mã không phải lượt sao.
    assert_eq!(d.refused(|| d.undo(source)), state(&[]));
}

// Ca 8: mỗi thay đổi ở bản sao giữ nó lại, với đúng lý do, và không đổi hàng nào.
#[test]
fn case_08_undo_keeps_a_copy_that_was_used() {
    let cases: [(&str, &[&str], Act); 15] = [
        ("viết thêm", &["edited"], |d, copy| {
            save_draft_with_resume(d.v(), d.context, copy, "Chữ mới");
        }),
        ("tạo phiên bản", &["edited"], |d, copy| {
            let tip = d
                .v()
                .read(DbFile::Workspace, |db| {
                    Ok(db.query_row(
                        "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
                        [copy.to_bytes()],
                        |row| row.get(0).map(Uuid::from_bytes),
                    )?)
                })
                .unwrap();
            let req = VerCreateReq {
                op_id: OpId::new(),
                context_id: d.context,
                doc_id: copy,
                expected_rev: tip,
                source_revision_id: None,
                label: None,
            };
            ver_create(d.v(), req, 21).unwrap();
        }),
        ("đặt tên phiên bản", &["edited"], |d, copy| {
            d.execute(
                "UPDATE doc_versions SET label = 'Bản nháp' WHERE doc_id = ?1",
                [copy.to_bytes()],
            );
        }),
        ("bản cứu", &["edited"], |d, copy| {
            d.execute(
                "INSERT INTO local_rescue_buffers (workspace_key, pane_id, doc_id, context_id,
                                                   base_revision_id, content, saved_utc_ms)
                 SELECT 'main-1', 'draft', doc_id, context_id, working_revision_id, '{}', 9
                 FROM doc_heads WHERE doc_id = ?1",
                [copy.to_bytes()],
            );
        }),
        ("đổi ngôn ngữ", &["edited"], |d, copy| {
            let req = EdDocLanguageSetReq {
                op_id: OpId::new(),
                context_id: d.context,
                doc_id: copy,
                language_tag: "en".into(),
            };
            d.editor().ed_doc_language_set(req, &[]).unwrap();
        }),
        ("đổi tên", &["renamed"], |d, copy| {
            let req = EdDocRenameReq {
                op_id: OpId::new(),
                context_id: d.context,
                doc_id: copy,
                title: "Tên mới".into(),
            };
            d.editor().ed_doc_rename(req).unwrap();
        }),
        ("dời trong Truyện", &["moved"], |d, copy| {
            let req = LibDraftsMoveReq {
                op_id: OpId::new(),
                from_context_id: d.context,
                story_id: d.story,
                volume_id: Some(d.volume),
                moves: vec![DraftMove {
                    doc_id: copy,
                    before_doc_id: None,
                }],
            };
            lib_drafts_move(&d.editor(), req, 21, &[]).unwrap();
        }),
        ("tạo Chương", &["moved", "renamed"], |d, copy| {
            let req = LibDraftToChapterReq {
                op_id: OpId::new(),
                context_id: d.context,
                doc_id: copy,
                volume_id: None,
                after_chapter_id: None,
            };
            lib_draft_to_chapter(d.v(), req, 21).unwrap();
        }),
        ("lưu trữ", &["archived"], |d, copy| {
            save(d.v(), copy.0).unwrap()
        }),
        ("ghi chú", &["referenced"], note),
        ("neo", &["referenced"], |d, copy| {
            read_anchor(d.v(), d.context, copy);
        }),
        (
            "bỏ qua gợi ý kiểm tra",
            &["referenced"],
            |d, copy| {
                d.execute(
                "INSERT INTO check_dismissals VALUES (?1, ?2, 'doc', ?3, 'repeat:gió', '[]', 'gió', '', 6)",
                params![
                    Uuid::new_v4().as_bytes(),
                    d.context.to_bytes(),
                    copy.to_bytes()
                ],
            );
            },
        ),
        ("việc cần xử lý", &["referenced"], |d, copy| {
            d.execute(
                "INSERT INTO review_queue (item_id, scope_id, source_part, item_kind, dedupe_key,
                                           target_id, target_kind, created_utc_ms)
                 VALUES (?1, ?2, 'n2', 'k', 'd', ?3, 'doc', 6)",
                params![
                    Uuid::new_v4().as_bytes(),
                    d.story.to_bytes(),
                    copy.to_bytes()
                ],
            );
        }),
        ("dữ liệu mô-đun", &["referenced"], |d, copy| {
            d.execute(
                "INSERT INTO wiki_suggestion_marks (context_id, doc_id, suggestion_key, mark)
                 VALUES (?1, ?2, 'k', 'later')",
                params![d.context.to_bytes(), copy.to_bytes()],
            );
        }),
        ("nhiều lý do", &["renamed", "referenced"], |d, copy| {
            note(d, copy);
            d.execute(
                "UPDATE docs SET title = 'Khác' WHERE doc_id = ?1",
                [copy.to_bytes()],
            );
        }),
    ];
    for (name, reasons, change) in cases {
        let d = Desk::new();
        let source = create_draft(d.v(), d.context, None, "Bài gốc");
        save_draft_with_resume(d.v(), d.context, source, "Nước lên");
        let copied = d.copy(source, d.to(d.story, None)).unwrap().doc_id;
        change(&d, copied);
        assert_eq!(d.refused(|| d.undo(copied)), state(reasons), "{name}");
    }
}

// Ca 8: khung khác đang mở bản sao để viết thì chữ chưa lưu còn ở khung, nên từ chối.
#[test]
fn case_08_undo_waits_for_the_pane_that_is_writing() {
    let d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Bài gốc");
    let copied = d.copy(source, d.to(d.story, None)).unwrap();
    let editor = d.editor();
    let target = DocTarget {
        context_id: copied.context_id,
        doc_id: copied.doc_id,
    };
    let token = editor.acquire_edit_rights(target, "chinh").unwrap();
    let refused = d.refused(|| undo(&editor, OpId::new(), copied.doc_id));
    assert_eq!(refused, ("conflict.edit_rights".into(), vec![]));
    editor.release_edit_rights(token).unwrap();
    undo(&editor, OpId::new(), copied.doc_id).unwrap();
}

// Ca 8, kề bên: cấp lại khóa cho chỗ chứa không phải là dời bản sao, và hoàn tác Chương của bản sao cũng vậy.
#[test]
fn case_08_undo_survives_renewed_keys() {
    let d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Bài gốc");
    create_draft(d.v(), d.context, None, "Kề bên");
    let copied = d.copy(source, d.to(d.story, None)).unwrap().doc_id;
    // Hai bản trùng khóa buộc lượt kế cấp lại khóa cho cả chỗ chứa.
    let key = draft_placement(d.v(), d.context, copied).unwrap().1;
    d.execute(
        "UPDATE doc_placements SET sort_key = ?1 WHERE doc_id = ?2",
        params![key, source.to_bytes()],
    );
    let second = d.copy(source, d.to(d.story, None)).unwrap().doc_id;
    assert_ne!(draft_placement(d.v(), d.context, copied).unwrap().1, key);
    d.undo(copied).unwrap();
    d.undo(second).unwrap();
}

// Ca 13: ngắt trước khi ghi xong, ở cả hai chiều, thì như chưa làm; kho chỉ đọc thì từ chối.
#[test]
fn case_13_interrupted_or_read_only_changes_nothing() {
    let d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Bài gốc");
    let stopped = |point, run: &dyn Fn() -> Result<(), AppError>| {
        let before = every_table(d.v());
        let (result, _) = with_breakpoints(&[(point, NonZeroUsize::MIN)], run).unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), point));
        assert_eq!(every_table(d.v()), before);
    };
    stopped("n2.draft_copy.before_commit", &|| {
        d.copy(source, d.to(d.story, None)).map(|_| ())
    });
    let copied = d.copy(source, d.to(d.story, None)).unwrap().doc_id;
    stopped("n2.draft_copy_undo.before_commit", &|| d.undo(copied));

    let mut d = d;
    d.make_read_only();
    let read_only = ("vault.read_only".to_owned(), vec![]);
    assert_eq!(d.refused(|| d.copy(source, d.to(d.story, None))), read_only);
    assert_eq!(d.refused(|| d.undo(copied)), read_only);
}

// Ca 14: sao lưu rồi phục hồi giữ bản sao và dấu nguồn; bản sao đã hoàn tác không sống lại.
#[test]
fn case_14_backup_keeps_the_origin_and_drops_an_undone_copy() {
    let test = TestVault::new();
    let (restored, (context, copied, undone, origin, text)) = restore_from_files(&test, |v| {
        let story = story(v);
        let context = main_context(v, story);
        let source = create_draft(v, context, None, "Bài gốc");
        save_draft_with_resume(v, context, source, "Nước lên");
        let to = DraftDestination {
            story_id: Some(story),
            volume_id: None,
        };
        let copied = copy_as(v, &request(source, to)).unwrap().doc_id;
        let undone = copy_as(v, &request(source, to)).unwrap().doc_id;
        undo(&Editor::new(v.clone()), OpId::new(), undone).unwrap();
        let origin = lib_doc_origin_get(v, LibDocOriginGetReq { doc_id: copied }).unwrap();
        let text = read_doc_text(v, context, copied);
        (context, copied, undone, origin, text)
    });
    assert!(origin.origin.as_ref().unwrap().target.is_some());
    assert_eq!(
        lib_doc_origin_get(&restored, LibDocOriginGetReq { doc_id: copied }).unwrap(),
        origin
    );
    assert_eq!(read_doc_text(&restored, context, copied), text);
    assert_eq!(list_drafts(&restored, context, None).len(), 2);
    assert!(
        restored
            .read_object(undone.0)
            .unwrap()
            .is_none_or(|object| object.lifecycle == "purged_stub")
    );
}

// Ca 16: dấu nguồn không giữ mốc của bản gốc; mốc đã dọn thì dấu nguồn thôi nêu mốc, bài gốc vẫn mở được.
#[test]
fn case_16_pruning_the_source_ignores_copies() {
    let d = Desk::new();
    let source = create_draft(d.v(), d.context, None, "Bài gốc");
    save_draft_with_resume(d.v(), d.context, source, "Cũ");
    // Chỉ mốc tự lưu mới được dọn.
    d.execute("DROP TRIGGER doc_revisions_immutable", []);
    d.execute(
        "UPDATE doc_revisions SET save_kind = 'auto', saved_utc_ms = 1 WHERE doc_id = ?1",
        [source.to_bytes()],
    );
    let copied = d.copy(source, d.to(d.story, None)).unwrap().doc_id;
    for n in 0..3 {
        save_draft_with_resume(d.v(), d.context, source, &format!("Mới {n}"));
    }
    d.execute(
        "UPDATE doc_revisions SET save_kind = 'auto', saved_utc_ms = 2 WHERE doc_id = ?1",
        [source.to_bytes()],
    );
    let origin = || {
        lib_doc_origin_get(d.v(), LibDocOriginGetReq { doc_id: copied })
            .unwrap()
            .origin
            .unwrap()
    };
    assert!(origin().revision_id.is_some());
    let before = count(d.v(), "doc_revisions", source);
    let text = read_doc_text(d.v(), d.context, copied);
    prune_history(d.v(), 400 * 24 * 3_600_000).unwrap();
    assert!(count(d.v(), "doc_revisions", source) < before);
    let after = origin();
    assert_eq!(after.revision_id, None);
    assert_eq!(after.target.unwrap().doc_id, source);
    assert_eq!(read_doc_text(d.v(), d.context, copied), text);
}

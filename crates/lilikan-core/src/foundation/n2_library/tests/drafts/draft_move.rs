//! Nghiệm thu P-A52, trừ ca 8 và 11 (gói) ở bộ thử nhập của N1.

use std::{num::NonZeroUsize, sync::mpsc, thread, time::Duration};

use rusqlite::{Connection, types::Value as SqlValue};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        error::AppError,
    },
    foundation::{n3_editor::anchor, n4_versions::*},
};

const WORKSPACE: &str = "main-1";

struct Case {
    /// Hủy trước `test`: Windows không xóa được thư mục khi `Editor` còn giữ kho mở.
    /// `None` chỉ trong lúc mở lại kho.
    editor: Option<Editor>,
    test: TestVault,
    source: DocTarget,
    story: StoryId,
    context: ContextId,
    volume: VolumeId,
    /// Tám mốc theo thứ tự ghi, mốc đầu là bản trắng.
    revisions: Vec<Uuid>,
    version: Uuid,
}

impl Case {
    /// Ca ở Mục tiêu: tám mốc, ghim ở mốc 4, Quyển 2 đã có một bản thảo.
    fn new() -> Self {
        let test = TestVault::new();
        let v = test.vault();
        let story = story(v);
        let context = lib_story_get(v, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        volume(v, story);
        let volume = volume(v, story);
        draft(v, context, Some(volume), "Bến cũ", DocKind::Prose);
        let library = library(v);
        let source = DocTarget {
            context_id: library,
            doc_id: draft(v, library, None, "Cảnh đoàn tụ", DocKind::Prose),
        };
        let editor = Editor::new(v.clone());
        let open = open(&editor, source);
        let mut revisions = vec![open.revision_id];
        for number in 2..=8 {
            let expected = *revisions.last().unwrap();
            revisions.push(write(&editor, source, expected, &format!("Bản {number}")));
        }
        v.write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO doc_pins (revision_id, reason_code, reason_part, pinned_utc_ms)
                 VALUES (?1, 'author_pin', 'n4', 5)",
                [revisions[3].as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO doc_checkpoints
                    (checkpoint_id, doc_id, revision_id, checkpoint_kind, created_utc_ms)
                 VALUES (?1, ?2, ?3, 'session_end', 5)",
                params![
                    Uuid::new_v4().as_bytes(),
                    source.doc_id.to_bytes(),
                    revisions[3].as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
        Self {
            editor: Some(editor),
            source,
            story,
            context,
            volume,
            revisions,
            version: open.version_id,
            test,
        }
    }

    fn v(&self) -> &Vault {
        self.test.vault()
    }

    fn editor(&self) -> &Editor {
        self.editor.as_ref().unwrap()
    }

    /// Bỏ `Editor` cũ trước, nếu không `Vault::open` trả lại đúng kho đang mở.
    fn reopen(&mut self) {
        self.editor = None;
        self.editor = Some(Editor::new(self.test.reopen().clone()));
    }

    fn target(&self) -> DocTarget {
        DocTarget {
            context_id: self.context,
            ..self.source
        }
    }

    fn req(&self) -> LibDraftMoveReq {
        LibDraftMoveReq {
            op_id: OpId::new(),
            doc_id: self.source.doc_id,
            from_context_id: self.source.context_id,
            story_id: self.story,
            volume_id: Some(self.volume),
        }
    }

    fn move_draft(&self) -> LibDraftMoveReq {
        let req = self.req();
        let res = lib_draft_move(self.editor(), req, 20, &[]).unwrap();
        assert_eq!(res.context_id, self.context);
        req
    }

    /// Lượt bị từ chối phải giữ nguyên từng dòng của mọi bảng.
    fn rejects(&self, req: LibDraftMoveReq, code: &str) -> AppError {
        let before = dump(self.v());
        let error = lib_draft_move(self.editor(), req, 30, &[]).unwrap_err();
        assert_eq!(error.code, code, "{error:?}");
        assert_eq!(dump(self.v()), before);
        error
    }

    fn list(&self, target: DocTarget) -> VerListRes {
        ver_list(
            self.v(),
            VerListReq {
                context_id: target.context_id,
                doc_id: target.doc_id,
            },
        )
        .unwrap()
    }

    fn resume_at(&self, scope: ResumeScope, revision_id: Uuid) {
        self.editor()
            .ed_resume_set(EdResumeSetReq {
                op_id: OpId::new(),
                workspace_key: WORKSPACE.into(),
                scope,
                point: ResumePoint {
                    target: self.source,
                    version_id: self.version,
                    revision_id,
                    caret: Some(json!({"paragraph_id": "p5", "offset": 3})),
                    scroll_ratio: None,
                },
            })
            .unwrap();
    }

    fn resume(&self, scope: ResumeScope) -> EdResumeGetRes {
        self.editor()
            .ed_resume_get(EdResumeGetReq {
                workspace_key: WORKSPACE.into(),
                scope,
            })
            .unwrap()
    }
}

fn open(editor: &Editor, target: DocTarget) -> EdDocOpenRes {
    editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "draft".into(),
            workspace_key: Some(WORKSPACE.into()),
            is_main_pane: true,
        })
        .unwrap()
}

fn save_as(
    editor: &Editor,
    target: DocTarget,
    expected_rev: Uuid,
    text: &str,
    save_kind: SaveKind,
) -> Uuid {
    let edit_token = editor.acquire_edit_rights(target, "draft").unwrap();
    let paragraphs: Vec<_> = (1..=5)
        .map(|n| {
            json!({"type": "paragraph", "attrs": {"id": format!("p{n}")},
                   "content": [{"type": "text", "text": format!("{text} đoạn {n}")}]})
        })
        .collect();
    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "draft".into(),
            edit_token,
            expected_rev,
            save_kind,
            content: json!({"type": "doc", "content": paragraphs}),
        })
        .unwrap();
    editor.release_edit_rights(edit_token).unwrap();
    saved.revision_id
}

fn write(editor: &Editor, target: DocTarget, expected_rev: Uuid, text: &str) -> Uuid {
    save_as(editor, target, expected_rev, text, SaveKind::Manual)
}

fn dump(v: &Vault) -> Vec<String> {
    v.read(DbFile::Workspace, |db| {
        let tables = db
            .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name")?
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let mut rows = Vec::new();
        for table in tables {
            let mut stmt = db.prepare(&format!("SELECT * FROM \"{table}\""))?;
            let columns = stmt.column_count();
            let mut found = stmt.query([])?;
            while let Some(row) = found.next()? {
                let values = (0..columns)
                    .map(|index| row.get::<_, SqlValue>(index))
                    .collect::<Result<Vec<_>, _>>()?;
                rows.push(format!("{table}: {values:?}"));
            }
        }
        rows.sort();
        Ok(rows)
    })
    .unwrap()
}

fn count(v: &Vault, sql: &str) -> i64 {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(sql, [], |row| row.get(0))?)
    })
    .unwrap()
}

// Nghiệm thu P-A52 ca 1: rời Thư viện, vào cuối Quyển 2, đủ lịch sử, mở lại đúng đoạn 5.
#[test]
fn moves_draft_with_history_and_resume_after_reopen() {
    let mut case = Case::new();
    let last = case.revisions[7];
    case.resume_at(ResumeScope::Doc(case.source), last);
    case.resume_at(ResumeScope::Space, last);
    let before = case.list(case.source);
    assert_eq!(before.revisions.len(), 8);
    assert_eq!(before.checkpoints.len(), 1);
    case.move_draft();

    case.reopen();
    let v = case.v();
    assert!(list(v, case.source.context_id, None).is_empty());
    let drafts = list(v, case.context, Some(case.volume));
    assert_eq!(drafts.len(), 2);
    let moved = drafts
        .iter()
        .find(|draft| draft.doc_id == case.source.doc_id)
        .unwrap();
    assert_eq!(moved.title, "Cảnh đoàn tụ");
    assert_eq!(moved.first_line, "Bản 8 đoạn 1");
    assert_eq!(case.list(case.target()), before);
    v.read(DbFile::Workspace, |db| {
        let is_last: bool = db.query_row(
            "SELECT doc_id = ?1 FROM doc_placements WHERE volume_id = ?2
             ORDER BY sort_key DESC LIMIT 1",
            params![case.source.doc_id.to_bytes(), case.volume.to_bytes()],
            |row| row.get(0),
        )?;
        assert!(is_last);
        // Bất biến 1–3: một đầu, revision giữ ngữ cảnh cũ, Doc và phiên bản cùng đổi chủ.
        let (heads, old_revisions, pins, foreign): (i64, i64, i64, i64) = db.query_row(
            "SELECT (SELECT count(*) FROM doc_heads WHERE doc_id = ?1),
                    (SELECT count(*) FROM doc_revisions WHERE doc_id = ?1 AND context_id = ?2),
                    (SELECT count(*) FROM doc_pins WHERE revision_id = ?3),
                    (SELECT count(*) FROM objects WHERE owner_scope_id <> ?4 AND object_id IN
                        (SELECT ?1 UNION SELECT version_id FROM doc_versions WHERE doc_id = ?1))",
            params![
                case.source.doc_id.to_bytes(),
                case.source.context_id.to_bytes(),
                case.revisions[3].as_bytes(),
                case.story.to_bytes()
            ],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
        assert_eq!((heads, old_revisions, pins, foreign), (1, 8, 1, 0));
        Ok(())
    })
    .unwrap();
    for scope in [ResumeScope::Doc(case.target()), ResumeScope::Space] {
        let resume = case.resume(scope);
        let point = resume.point.unwrap();
        assert_eq!(point.target, case.target());
        assert_eq!(point.revision_id, last);
        assert_eq!(point.caret.unwrap()["paragraph_id"], "p5");
        assert!(!resume.resume_relocated);
        assert_eq!(resume.recent[0].target, case.target());
    }
    assert!(
        case.editor()
            .acquire_edit_rights(case.source, "draft")
            .is_err()
    );
}

// Nghiệm thu P-A52 ca 1: để trống Quyển thì bản thảo nằm trực tiếp ở cuối Truyện.
#[test]
fn moves_draft_to_story_without_volume() {
    let case = Case::new();
    let req = LibDraftMoveReq {
        volume_id: None,
        ..case.req()
    };
    lib_draft_move(case.editor(), req, 20, &[]).unwrap();
    lib_draft_move(case.editor(), req, 21, &[]).unwrap();
    let drafts = list(case.v(), case.context, None);
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].doc_id, case.source.doc_id);
}

// Quyết định TL 23/12 cho P-A52: Truyện khác ngôn ngữ vẫn nhận, Doc giữ ngôn ngữ của mình.
#[test]
fn keeps_draft_language_in_a_story_with_another_language() {
    let mut case = Case::new();
    case.v()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
                 VALUES (?1, 'story', 'lang.default', json_quote('en'), 2)",
                [case.story.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    // Chương tạo mới lấy ngôn ngữ của Truyện, nên thiết lập trên có hiệu lực ở đích.
    let native = lib_chapter_create(
        case.v(),
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: case.story,
            context_id: None,
            volume_id: Some(case.volume),
        },
        3,
    )
    .unwrap();
    case.move_draft();
    case.reopen();
    let language = |doc_id: DocId| -> String {
        case.v()
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT language_tag FROM docs WHERE doc_id = ?1",
                    [doc_id.to_bytes()],
                    |row| row.get(0),
                )?)
            })
            .unwrap()
    };
    assert_eq!(language(native.doc_id), "en");
    assert_eq!(language(case.source.doc_id), "vi");
}

// Nghiệm thu P-A52 bất biến 4: neo, căn cứ, ghi chú, khung và việc Cần xử lý đi theo Doc.
#[test]
fn moves_foundation_rows_that_follow_the_context() {
    let case = Case::new();
    let range = |revision_id| anchor::AnchorRange {
        revision_id,
        start: anchor::Boundary {
            paragraph_id: "p5".into(),
            offset: 0,
        },
        end: anchor::Boundary {
            paragraph_id: "p5".into(),
            offset: 3,
        },
    };
    let old_context = case.source.context_id.to_bytes();
    let doc = case.source.doc_id.to_bytes();
    let anchor_id = case
        .v()
        .write(DbFile::Workspace, |tx| {
            let id = anchor::create(tx, case.source, "note", "n3", &range(case.revisions[6]), 6)?;
            tx.execute(
                "INSERT INTO doc_notes (note_id, doc_id, context_id, anchor_id, body,
                                        created_utc_ms, updated_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, 'Sửa đoạn này', 6, 6)",
                params![Uuid::new_v4().as_bytes(), doc, old_context, id.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO check_dismissals VALUES (?1, ?2, 'here', ?3, 'repeat:gió', '[\"p5\"]', 'gió', '', 6)",
                params![Uuid::new_v4().as_bytes(), old_context, doc],
            )?;
            tx.execute(
                "INSERT INTO relation_evidence (evidence_id, context_id, link_object_id, link_kind,
                                                anchor_id, binding_no, basis_role, created_utc_ms)
                 VALUES (?1, ?2, ?3, 'doc', ?4, 1, 'source', 6)",
                params![Uuid::new_v4().as_bytes(), old_context, doc, id.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO review_queue (item_id, scope_id, context_id, source_part, item_kind,
                                           dedupe_key, target_id, target_kind, created_utc_ms)
                 SELECT ?1, scope_id, context_id, 'n3', 'anchor', 'x', ?2, 'doc', 6
                 FROM contexts WHERE context_id = ?3",
                params![Uuid::new_v4().as_bytes(), doc, old_context],
            )?;
            Ok(id)
        })
        .unwrap();
    case.move_draft();
    case.v()
        .read(DbFile::Workspace, |db| {
            for table in [
                "text_anchors",
                "doc_notes",
                "check_dismissals",
                "relation_evidence",
                "review_queue",
                "local_panes",
                "local_doc_opens",
            ] {
                let (old, new): (i64, i64) = db.query_row(
                    &format!(
                        "SELECT count(*) FILTER (WHERE context_id = ?1),
                                count(*) FILTER (WHERE context_id = ?2) FROM {table}"
                    ),
                    params![old_context, case.context.to_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                assert_eq!((old, new), (0, 1), "{table}");
            }
            Ok(())
        })
        .unwrap();
    // Neo gắn lại được cả vào mốc có từ trước khi dời.
    case.v()
        .write(DbFile::Workspace, |tx| {
            anchor::relink(
                tx,
                anchor_id,
                "n3",
                &range(case.revisions[7]),
                anchor::Attachment::Relinked,
                21,
            )
        })
        .unwrap();
}

// Nghiệm thu P-A52 ca 2: ngắt ngay trước commit thì mọi bảng còn như cũ sau khi mở lại.
#[test]
fn interruption_before_commit_keeps_library_draft() {
    let mut case = Case::new();
    let before = dump(case.v());
    let name = "n2.draft_move.before_commit";
    let (result, _) = with_breakpoints(&[(name, NonZeroUsize::MIN)], || {
        lib_draft_move(case.editor(), case.req(), 20, &[])
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), name));
    case.reopen();
    assert_eq!(dump(case.v()), before);
    assert_eq!(case.list(case.source).revisions.len(), 8);
    case.move_draft();
}

// Nghiệm thu P-A52 ca 3: gửi lại trả cùng kết quả, kể cả khi Doc đang mở để viết ở chỗ mới.
#[test]
fn replays_the_same_move_once() {
    let case = Case::new();
    let req = case.move_draft();
    case.editor()
        .acquire_edit_rights(case.target(), "draft")
        .unwrap();
    let before = dump(case.v());
    let retry = lib_draft_move(case.editor(), req, 21, &[]).unwrap();
    assert_eq!(retry.context_id, case.context);
    assert_eq!(dump(case.v()), before);
    assert_eq!(
        count(
            case.v(),
            "SELECT count(*) FROM core_events WHERE event_kind = 'structure.moved'"
        ),
        1
    );
}

// Nghiệm thu P-A52 ca 4: khung đang giữ quyền sửa thì không dời; trả quyền rồi thì dời được.
#[test]
fn rejects_move_while_a_pane_can_edit() {
    let case = Case::new();
    let token = case
        .editor()
        .acquire_edit_rights(case.source, "other")
        .unwrap();
    case.rejects(case.req(), "conflict.edit_rights");
    case.editor().release_edit_rights(token).unwrap();
    case.move_draft();
}

// Nghiệm thu P-A52 ca 4: khóa quyền giữ suốt giao dịch, khung khác chỉ được xét sau khi commit.
#[test]
fn holds_edit_rights_until_the_move_commits() {
    let case = Case::new();
    let (send, receive) = mpsc::channel();
    thread::scope(|scope| {
        case.editor()
            .with_draft_move(case.source.doc_id, |_, is_editing| {
                assert!(!is_editing);
                scope.spawn(|| {
                    let result = case.editor().acquire_edit_rights(case.source, "other");
                    send.send(result.is_ok()).unwrap();
                });
                assert!(receive.recv_timeout(Duration::from_millis(200)).is_err());
                Ok(())
            })
            .unwrap();
        assert!(receive.recv().unwrap());
    });
}

// Nghiệm thu P-A52 ca 5 và Hợp đồng: sai đích hoặc sai nguồn thì nêu đúng trường.
#[test]
fn rejects_wrong_destination_or_source() {
    let case = Case::new();
    let v = case.v();
    let other = story(v);
    let elsewhere = volume(v, other);
    let in_story = draft(v, case.context, None, "Đã ở Truyện", DocKind::Prose);
    let material = draft(
        v,
        case.source.context_id,
        None,
        "Tư liệu",
        DocKind::Material,
    );
    let req = case.req();
    for (bad, field) in [
        (
            LibDraftMoveReq {
                volume_id: Some(elsewhere),
                ..req
            },
            "volume_id",
        ),
        (
            LibDraftMoveReq {
                from_context_id: case.context,
                doc_id: in_story,
                ..req
            },
            "from_context_id",
        ),
        (
            LibDraftMoveReq {
                doc_id: in_story,
                ..req
            },
            "from_context_id",
        ),
        (
            LibDraftMoveReq {
                doc_id: material,
                ..req
            },
            "doc_id",
        ),
    ] {
        let error = case.rejects(bad, "input.invalid");
        assert_eq!(error.fields.unwrap()[0].field, field);
    }
    v.write(DbFile::Workspace, |tx| {
        super::super::empty_items::archive_item(tx, other.0)
    })
    .unwrap();
    case.rejects(
        LibDraftMoveReq {
            story_id: other,
            volume_id: None,
            ..req
        },
        "notfound.archived",
    );
}

// Nghiệm thu P-A52 ca 6: khôi phục mốc cũ ghi revision mới ở Truyện.
#[test]
fn restores_a_revision_from_before_the_move() {
    let case = Case::new();
    case.move_draft();
    let target = case.target();
    let written = write(case.editor(), target, case.revisions[7], "Bản 9");
    let restored = ver_restore(
        case.editor(),
        VerRestoreReq {
            op_id: OpId::new(),
            context_id: target.context_id,
            doc_id: target.doc_id,
            expected_rev: written,
            source_revision_id: case.revisions[3],
        },
        22,
    )
    .unwrap();
    let opened = open(case.editor(), target);
    assert_eq!(opened.revision_id, restored.revision_id);
    assert_eq!(
        opened.content["content"][0]["content"][0]["text"],
        "Bản 4 đoạn 1"
    );
    assert_eq!(case.list(target).revisions.len(), 10);
    case.v()
        .read(DbFile::Workspace, |db| {
            let context: [u8; 16] = db.query_row(
                "SELECT context_id FROM doc_revisions WHERE revision_id = ?1",
                [restored.revision_id.as_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(context, case.context.to_bytes());
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A52 ca 7: so được mốc trước khi dời với mốc ghi sau khi dời.
#[test]
fn compares_revisions_across_the_move() {
    let case = Case::new();
    case.move_draft();
    let target = case.target();
    let written = write(case.editor(), target, case.revisions[7], "Bản 9");
    let compared = ver_compare(
        case.v(),
        VerCompareReq {
            context_id: target.context_id,
            doc_id: target.doc_id,
            before_revision_id: case.revisions[2],
            after_revision_id: written,
        },
    )
    .unwrap();
    assert_eq!(compared.changed.len(), 5);
}

// Nghiệm thu P-A52 bất biến 2: chốt phiên không đổi chữ và chọn lại bản chính tự động vẫn dùng
// được mốc ghi trước khi dời.
#[test]
fn session_end_and_auto_main_use_moved_history() {
    let case = Case::new();
    case.move_draft();
    let target = case.target();
    let closed = save_as(
        case.editor(),
        target,
        case.revisions[7],
        "Bản 8",
        SaveKind::SessionEnd,
    );
    assert_eq!(closed, case.revisions[7]);
    assert_eq!(case.list(target).checkpoints.len(), 2);

    let created = ver_create(
        case.v(),
        VerCreateReq {
            op_id: OpId::new(),
            context_id: target.context_id,
            doc_id: target.doc_id,
            expected_rev: closed,
            source_revision_id: Some(case.revisions[3]),
            label: None,
        },
        23,
    )
    .unwrap();
    let choose = |version_id| {
        ver_set_main(
            case.v(),
            VerSetMainReq {
                op_id: OpId::new(),
                context_id: target.context_id,
                doc_id: target.doc_id,
                expected_rev: case.list(target).working_revision_id,
                version_id,
            },
            24,
        )
        .unwrap()
    };
    choose(Some(created.version_id));
    choose(None);
    assert_eq!(case.list(target).main_version_id, case.version);
}

// Nghiệm thu P-A52 ca 9: chỉ mục bỏ bản ở Thư viện và lập bản ở Truyện ngay sau lượt dời.
#[test]
fn search_follows_the_moved_draft() {
    let case = Case::new();
    let v = case.v();
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO vault_info
             (singleton, vault_id, format_version, created_utc_ms, created_app_version)
             VALUES (1, ?1, 1, 1, ?2)",
            params![Uuid::new_v4().as_bytes(), env!("CARGO_PKG_VERSION")],
        )?;
        Ok(())
    })
    .unwrap();
    let index = SearchIndex::bind(v, SearchProjectors::default()).unwrap();
    let limit = 100.try_into().unwrap();
    let hits = |context_id| {
        search_query(
            v,
            SearchQueryReq {
                scope: SearchScope::Context(context_id),
                query: "đoàn tụ",
                limit,
                doc_kinds: None,
                sources: None,
            },
        )
        .unwrap()
        .hits
        .len()
    };
    let indexed = |context_id: ContextId| {
        v.read(DbFile::Index, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM search_sources WHERE context_id = ?1 AND source_id = ?2",
                params![context_id.to_bytes(), case.source.doc_id.to_bytes()],
                |row| row.get::<_, i64>(0),
            )?)
        })
        .unwrap()
    };
    let (old, new) = (case.source.context_id, case.context);
    update_search_index(&index, limit, 9).unwrap();
    let segments = indexed(old);
    assert!(segments > 1);
    assert_eq!((hits(old), hits(new), indexed(new)), (1, 0, 0));
    case.move_draft();
    update_search_index(&index, limit, 21).unwrap();
    assert_eq!((hits(old), hits(new)), (0, 1));
    assert_eq!((indexed(old), indexed(new)), (0, segments));
}

// Nghiệm thu P-A52 ca 10: Tạo Chương dùng cùng Doc, đủ lịch sử và xuất được mốc trước khi dời.
#[test]
fn creates_chapter_from_moved_draft() {
    let case = Case::new();
    case.move_draft();
    lib_draft_to_chapter(
        case.v(),
        LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id: case.context,
            doc_id: case.source.doc_id,
            volume_id: Some(case.volume),
            after_chapter_id: None,
        },
        30,
    )
    .unwrap();
    let chapters = chapters(case.v(), case.story, None);
    assert_eq!(chapters.len(), 1);
    assert_eq!(chapters[0].doc_id, Some(case.source.doc_id));
    assert_eq!(chapters[0].title, "Cảnh đoàn tụ");
    assert_eq!(case.list(case.target()).revisions.len(), 8);
    let last = case.revisions[7];
    case.v()
        .chapter_markdown(case.context, case.source.doc_id, last)
        .unwrap();
    case.v()
        .write(DbFile::Workspace, |tx| {
            confirm_progress(
                tx,
                &ConfirmProgress {
                    progress_id: None,
                    context_id: case.context,
                    chapter_id: chapters[0].chapter_id,
                    language_tag: "vi",
                    stage_code: "draft_done",
                    doc_id: Some(case.source.doc_id),
                    revision_id: Some(last),
                    now: 31,
                },
            )
        })
        .unwrap();
}

// Nghiệm thu P-A52 ca 12: điểm lưu ở mốc 7 vẫn được dò sang đúng đoạn 5 như trước khi dời.
#[test]
fn keeps_resume_point_on_an_older_revision() {
    let case = Case::new();
    case.resume_at(ResumeScope::Doc(case.source), case.revisions[6]);
    let before = case.resume(ResumeScope::Doc(case.source));
    assert!(before.resume_relocated);
    case.move_draft();
    let after = case.resume(ResumeScope::Doc(case.target()));
    assert!(after.resume_relocated);
    let (before, after) = (before.point.unwrap(), after.point.unwrap());
    assert_eq!(after.target, case.target());
    assert_eq!(after.revision_id, before.revision_id);
    assert_eq!(after.caret.unwrap()["paragraph_id"], "p5");
}

// Nghiệm thu P-A52 ca 13: mã lượt đã dùng không nhận đích, Doc hay thao tác khác.
#[test]
fn rejects_reused_operation_with_another_request() {
    let case = Case::new();
    let v = case.v();
    let other = story(v);
    let second = draft(v, case.source.context_id, None, "Bến mới", DocKind::Prose);
    let first_volume = volume(v, case.story);
    let req = case.move_draft();
    for changed in [
        LibDraftMoveReq {
            story_id: other,
            volume_id: None,
            ..req
        },
        LibDraftMoveReq {
            volume_id: Some(first_volume),
            ..req
        },
        LibDraftMoveReq {
            volume_id: None,
            ..req
        },
        LibDraftMoveReq {
            doc_id: second,
            ..req
        },
        // op_id của lượt tạo Doc.
        LibDraftMoveReq {
            op_id: OpId(second.0),
            doc_id: second,
            ..req
        },
    ] {
        case.rejects(changed, "conflict.state");
    }
}

// Nghiệm thu P-A52 ca 14: bản cứu còn đó mà không ai giữ quyền thì phải xử lý trước.
#[test]
fn rejects_move_with_unresolved_rescue_buffer() {
    let case = Case::new();
    case.v()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO local_rescue_buffers (workspace_key, pane_id, doc_id, context_id,
                                                   base_revision_id, content, saved_utc_ms)
                 VALUES ('main-1', 'draft', ?1, ?2, ?3, '{}', 9)",
                params![
                    case.source.doc_id.to_bytes(),
                    case.source.context_id.to_bytes(),
                    case.revisions[7].as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    case.rejects(case.req(), "conflict.state");
}

// Nghiệm thu P-A52 ca 15: hồi quy. Doc khác và nhánh khác không thấy revision Thư viện của Doc.
#[test]
fn hides_moved_history_from_other_docs_and_branches() {
    let case = Case::new();
    let v = case.v();
    let story_draft = draft(v, case.context, None, "Khác", DocKind::Prose);
    let library_draft = draft(v, case.source.context_id, None, "Khác", DocKind::Prose);
    case.move_draft();
    let branch = ContextId(Uuid::new_v4());
    v.write(DbFile::Workspace, |tx| {
        crate::foundation::n1_vault::object_registry::create_object(
            tx,
            branch.0,
            "context",
            Some(case.story.0),
            25,
        )?;
        let ids = params![branch.to_bytes(), case.context.to_bytes()];
        tx.execute(
            "INSERT INTO contexts (context_id, scope_id, parent_context_id, context_kind, created_utc_ms)
             SELECT ?1, scope_id, context_id, 'branch', 25 FROM contexts WHERE context_id = ?2",
            ids,
        )?;
        tx.execute(
            "INSERT INTO doc_version_tips (context_id, doc_id, version_id, revision_id)
             SELECT ?1, doc_id, version_id, revision_id FROM doc_version_tips WHERE context_id = ?2",
            ids,
        )?;
        tx.execute(
            "INSERT INTO doc_heads (context_id, doc_id, main_version_id, working_revision_id)
             SELECT ?1, doc_id, main_version_id, working_revision_id
             FROM doc_heads WHERE context_id = ?2",
            ids,
        )?;
        Ok(())
    })
    .unwrap();
    let in_branch = DocTarget {
        context_id: branch,
        ..case.source
    };
    assert!(case.list(in_branch).revisions.is_empty());
    for (context_id, doc_id) in [
        (branch, case.source.doc_id),
        (case.context, story_draft),
        (case.source.context_id, library_draft),
        (case.source.context_id, case.source.doc_id),
    ] {
        let error = ver_compare(
            v,
            VerCompareReq {
                context_id,
                doc_id,
                before_revision_id: case.revisions[2],
                after_revision_id: case.revisions[7],
            },
        )
        .unwrap_err();
        assert_eq!(error.code, "notfound.object");
    }
    for (context_id, doc_id) in [
        (branch, case.source.doc_id),
        (case.context, story_draft),
        (case.source.context_id, library_draft),
    ] {
        assert!(revision_content_at(v, context_id, doc_id, case.revisions[2]).is_err());
    }
    assert!(revision_content_at(v, case.context, case.source.doc_id, case.revisions[2]).is_ok());
    // Doc còn ở Thư viện không mở lịch sử của mình cho Truyện.
    assert_eq!(
        case.list(DocTarget {
            context_id: case.context,
            doc_id: story_draft
        })
        .revisions
        .len(),
        1
    );
}

fn revision_content_at(
    v: &Vault,
    context_id: ContextId,
    doc_id: DocId,
    revision_id: Uuid,
) -> Result<Value, AppError> {
    v.read(DbFile::Workspace, |db| {
        revision_content(db, context_id, doc_id, revision_id)
    })
}

// Nghiệm thu P-A52 ca 16: dữ liệu mô-đun gắn Doc hoặc neo của Doc ở Thư viện chặn lượt dời.
#[test]
fn rejects_move_while_module_data_remains() {
    let case = Case::new();
    let doc = case.source.doc_id.to_bytes();
    let library = case.source.context_id.to_bytes();
    let anchor_id = case
        .v()
        .write(DbFile::Workspace, |tx| {
            let edge = |offset| anchor::Boundary {
                paragraph_id: "p1".into(),
                offset,
            };
            let range = anchor::AnchorRange {
                revision_id: case.revisions[7],
                start: edge(0),
                end: edge(3),
            };
            anchor::create(tx, case.source, "mention", "m02_wiki", &range, 6)
        })
        .unwrap();
    // Dựng dòng mô-đun bằng kết nối riêng không bật khóa ngoại, để khỏi tạo cả hồ sơ Wiki.
    let raw = Connection::open(case.test.1.join("workspace.sqlite3")).unwrap();
    raw.pragma_update(None, "foreign_keys", false).unwrap();
    raw.execute(
        "INSERT INTO wiki_text_links (link_id, profile_id, context_id, anchor_id, binding_no,
                                      confirm_code, created_utc_ms)
         VALUES (?1, ?1, ?2, ?3, 1, 'confirmed', 7)",
        params![Uuid::new_v4().as_bytes(), library, anchor_id.as_bytes()],
    )
    .unwrap();
    let error = case.rejects(case.req(), "conflict.state");
    assert_eq!(error.fields.unwrap()[0].field, "m02_wiki");
    raw.execute("DELETE FROM wiki_text_links", []).unwrap();
    let mark = |context: [u8; 16]| {
        raw.execute(
            "INSERT INTO wiki_suggestion_marks (context_id, doc_id, suggestion_key, mark)
             VALUES (?1, ?2, 'k', 'later')",
            params![context, doc],
        )
        .unwrap()
    };
    mark(library);
    let error = case.rejects(case.req(), "conflict.state");
    assert!(error.detail.unwrap().contains("m02_wiki"));
    raw.execute("DELETE FROM wiki_suggestion_marks", [])
        .unwrap();
    // Dòng ở ngữ cảnh khác không thuộc Bản thảo của Thư viện nên không chặn.
    mark(case.context.to_bytes());
    case.move_draft();
}

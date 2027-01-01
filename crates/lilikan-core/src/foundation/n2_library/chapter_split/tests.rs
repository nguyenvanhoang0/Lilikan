// Nghiệm thu P-A99, phần nền: chỗ đứng của Chương sau, gửi lại, ngắt giữa chừng, nhãn mốc. Dữ liệu của mô-đun
// thật ở `crates/lilikan-core/tests/chapter_split.rs`.
use std::num::NonZeroUsize;

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::VolumeId,
    },
    foundation::{
        n2_library::{
            LifecycleReq, archive_chapter, lib_chapter_create,
            tests::{TestVault, story, volume},
        },
        n3_editor::anchor,
        n4_versions::{BeforeSplitInfo, VerListReq, VerRestoreReq, ver_list, ver_restore},
    },
};

struct Case {
    /// Hủy trước `test`: Windows không xóa được thư mục khi `Editor` còn giữ kho mở.
    editor: Editor,
    test: TestVault,
    story: StoryId,
    context: ContextId,
}

fn blocks(texts: &[(&str, &str)]) -> Value {
    let blocks: Vec<_> = texts
        .iter()
        .map(|(id, text)| {
            json!({"type": "paragraph", "attrs": {"id": id},
                   "content": [{"type": "text", "text": text}]})
        })
        .collect();
    json!({"type": "doc", "content": blocks})
}

const TEXT: [(&str, &str); 3] = [("a", "Mưa lớn."), ("b", "Hạnh chờ ghe."), ("c", "Ghe về.")];

impl Case {
    fn new() -> Self {
        let test = TestVault::new();
        let story = story(test.vault());
        let context = test
            .vault()
            .read(DbFile::Workspace, |db| story_context(db, story, None))
            .unwrap();
        Self {
            editor: Editor::new(test.vault().clone()),
            test,
            story,
            context,
        }
    }

    fn vault(&self) -> &Vault {
        self.test.vault()
    }

    fn write<T>(&self, write: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>) -> T {
        self.vault().write(DbFile::Workspace, write).unwrap()
    }

    fn rev(&self, doc_id: DocId) -> Uuid {
        self.vault()
            .read(DbFile::Workspace, |db| {
                Ok(read_working_revision(db, self.context, doc_id)?.revision_id)
            })
            .unwrap()
    }

    fn target(&self, doc_id: DocId) -> DocTarget {
        DocTarget {
            context_id: self.context,
            doc_id,
        }
    }

    fn save(&self, doc_id: DocId, content: Value) {
        let expected = self.rev(doc_id);
        self.write(|tx| write_moved_text(tx, self.target(doc_id), expected, content, 2));
    }

    fn chapter(&self, volume_id: Option<VolumeId>) -> TextPlace {
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: self.story,
            volume_id,
            context_id: None,
        };
        let made = lib_chapter_create(self.vault(), req, 1).unwrap();
        self.save(made.doc_id, blocks(&TEXT));
        TextPlace {
            chapter_id: made.chapter_id,
            doc_id: made.doc_id,
        }
    }

    fn request(&self, place: TextPlace) -> LibChapterSplitReq {
        LibChapterSplitReq {
            op_id: OpId::new(),
            point: ChapterSplitPoint {
                context_id: self.context,
                doc_id: place.doc_id,
                expected_rev: self.rev(place.doc_id),
                paragraph_id: "b".into(),
                offset: 5,
            },
        }
    }

    fn split(&self, req: &LibChapterSplitReq) -> Result<LibChapterSplitRes, AppError> {
        lib_chapter_split(&self.editor, req, 50, &[], &[])
    }

    fn undo(&self, split_op_id: OpId) -> Result<LibChapterSplitUndoRes, AppError> {
        let req = LibChapterSplitUndoReq {
            op_id: OpId::new(),
            split_op_id,
        };
        lib_chapter_split_undo(&self.editor, req, 60, &[], &[])
    }

    fn chapters(&self) -> Vec<Chapter> {
        self.vault()
            .read(DbFile::Workspace, |db| read_chapters(db, self.context))
            .unwrap()
    }

    fn labels(&self, doc_id: DocId) -> Vec<BeforeSplitInfo> {
        let req = VerListReq {
            context_id: self.context,
            doc_id,
        };
        ver_list(self.vault(), req).unwrap().before_splits
    }

    /// Mọi hàng của kho, để chứng minh lượt bị từ chối hay ngắt không ghi gì.
    fn dump(&self) -> Vec<String> {
        self.vault()
            .read(DbFile::Workspace, |db| {
                let tables = db
                    .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name")?
                    .query_map([], |row| row.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                let mut rows = Vec::new();
                for table in tables {
                    let mut query = db.prepare(&format!("SELECT * FROM \"{table}\""))?;
                    let width = query.column_count();
                    let mut found = query.query([])?;
                    while let Some(row) = found.next()? {
                        let cells = (0..width)
                            .map(|n| row.get::<_, rusqlite::types::Value>(n))
                            .collect::<Result<Vec<_>, _>>()?;
                        rows.push(format!("{table} {cells:?}"));
                    }
                }
                Ok(rows)
            })
            .unwrap()
    }

    /// Một ghi chú gắn chữ «ghe» ở nửa sau.
    fn note(&self, place: TextPlace) {
        let at = |offset| Boundary {
            paragraph_id: "b".into(),
            offset,
        };
        let range = anchor::AnchorRange {
            revision_id: self.rev(place.doc_id),
            start: at(9),
            end: at(12),
        };
        self.write(|tx| {
            let id = anchor::create(tx, self.target(place.doc_id), "note", "n3", &range, 3)?;
            tx.execute(
                "INSERT INTO doc_notes (note_id, doc_id, context_id, anchor_id, body, created_utc_ms,
                     updated_utc_ms) VALUES (?1, ?2, ?3, ?1, 'xem', 1, 1)",
                params![id.as_bytes(), place.doc_id.to_bytes(), self.context.to_bytes()],
            )?;
            Ok(())
        });
    }
}

// Ca 10: cùng Quyển, cùng loại, ngay sau Chương đầu; ngoài Quyển, ngoại truyện, Chương cuối Truyện.
#[test]
fn the_new_chapter_stands_right_after_the_first() {
    let case = Case::new();
    let volume = volume(case.vault(), case.story);
    let places = [
        case.chapter(Some(volume)),
        case.chapter(Some(volume)),
        case.chapter(None),
        case.chapter(None),
    ];
    case.write(|tx| {
        tx.execute(
            "INSERT INTO chapter_kinds (story_id, kind_id, name, counts_in_order, numbering)
             VALUES (?1, 'side', 'Ngoại truyện', 0, 'own_seq')",
            [case.story.to_bytes()],
        )?;
        tx.execute(
            "UPDATE chapters SET kind_id = 'side' WHERE chapter_id = ?1",
            [places[2].chapter_id.to_bytes()],
        )?;
        Ok(())
    });
    for place in places {
        let before = case.chapters();
        let index = before
            .iter()
            .position(|chapter| chapter.chapter_id == place.chapter_id)
            .unwrap();
        let req = case.request(place);
        let preview = lib_chapter_split_preview(
            case.vault(),
            &LibChapterSplitPreviewReq {
                point: req.point.clone(),
            },
            &[],
        )
        .unwrap();
        let res = case.split(&req).unwrap();
        let after = case.chapters();
        let mut order: Vec<_> = before.iter().map(|chapter| chapter.chapter_id).collect();
        order.insert(index + 1, res.second_chapter_id);
        assert!(after.iter().map(|chapter| chapter.chapter_id).eq(order));
        let (first, second) = (&after[index], &after[index + 1]);
        assert_eq!(
            (&second.volume_id, &second.kind_id, second.title.as_str()),
            (&first.volume_id, &first.kind_id, "")
        );
        assert_eq!(second.chapter_no, first.chapter_no.map(|number| number + 1));
        // Số Chương đổi số mà bản xem trước báo đúng bằng số Chương thật sự đổi.
        let renumbered = before
            .iter()
            .filter(|old| {
                after
                    .iter()
                    .any(|new| new.chapter_id == old.chapter_id && new.chapter_no != old.chapter_no)
            })
            .count();
        assert_eq!(preview.renumbered_count, i64::try_from(renumbered).unwrap());
    }
}

// Ca 7, 8 và chỗ chia không dùng được: không ghi gì.
#[test]
fn rejects_bad_points_without_writing() {
    let case = Case::new();
    let place = case.chapter(None);
    let good = case.request(place);
    let before = case.dump();
    let changed = |edit: fn(&mut ChapterSplitPoint)| {
        let mut req = good.clone();
        edit(&mut req.point);
        let preview = LibChapterSplitPreviewReq {
            point: req.point.clone(),
        };
        let preview = lib_chapter_split_preview(case.vault(), &preview, &[]).unwrap_err();
        let split = case.split(&req).unwrap_err();
        assert_eq!(preview.code, split.code);
        split.code
    };
    assert_eq!(
        changed(|p| p.expected_rev = Uuid::new_v4()),
        "conflict.stale"
    );
    assert_eq!(changed(|p| p.offset = 99), "input.invalid");
    assert_eq!(
        changed(|p| (p.paragraph_id, p.offset) = ("a".into(), 0)),
        "input.invalid"
    );
    assert_eq!(
        changed(|p| (p.paragraph_id, p.offset) = ("c".into(), 7)),
        "input.invalid"
    );
    assert_eq!(
        changed(|p| p.doc_id = DocId(Uuid::new_v4())),
        "notfound.object"
    );
    assert_eq!(case.dump(), before);
}

// Quyết định TL 1/1: chỉ chia được bản chính của Chương. Bản dịch, phần ghép và bản thảo độc lập bị từ chối nêu
// trường, không ghi gì; bản chính nằm cạnh bản dịch vẫn chia được và bản dịch ở lại Chương đầu.
#[test]
fn refuses_docs_that_are_not_the_main_text_of_a_chapter() {
    let case = Case::new();
    let place = case.chapter(None);
    let linked = |role: Option<&str>| {
        let create = EdDocCreateReq {
            op_id: OpId::new(),
            context_id: case.context,
            volume_id: None,
            title: String::new(),
            doc_kind: DocKind::Prose,
            language_tag: "en".into(),
        };
        let doc_id = case.write(|tx| {
            let doc_id = create_doc(tx, create)?.doc_id;
            match role {
                Some(role) => tx.execute(
                    "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code, position)
                     VALUES (?1, ?2, ?3, ?4, 1)",
                    params![
                        case.context.to_bytes(),
                        place.chapter_id.to_bytes(),
                        doc_id.to_bytes(),
                        role
                    ],
                )?,
                None => tx.execute(
                    "INSERT INTO doc_placements (context_id, doc_id, scope_id, sort_key)
                     VALUES (?1, ?2, ?3, 'a')",
                    params![
                        case.context.to_bytes(),
                        doc_id.to_bytes(),
                        case.story.to_bytes()
                    ],
                )?,
            };
            Ok(doc_id)
        });
        case.save(doc_id, blocks(&TEXT));
        TextPlace { doc_id, ..place }
    };
    let others = [Some("translation"), Some("part"), None].map(|role| (role, linked(role)));
    let before = case.dump();
    for (role, other) in others {
        let req = case.request(other);
        let preview = LibChapterSplitPreviewReq {
            point: req.point.clone(),
        };
        let preview = lib_chapter_split_preview(case.vault(), &preview, &[]).unwrap_err();
        for error in [preview, case.split(&req).unwrap_err()] {
            let fields: Vec<_> = error.fields.into_iter().flatten().collect();
            assert_eq!(error.code, "input.invalid", "{role:?}");
            assert_eq!(fields.len(), 1, "{role:?}");
            assert_eq!(fields[0].field, "doc_id", "{role:?}");
        }
    }
    assert_eq!(case.dump(), before);

    let req = case.request(place);
    case.split(&req).unwrap();
    let (_, translated) = others[0];
    let home = case
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT chapter_id FROM chapter_docs WHERE doc_id = ?1",
                [translated.doc_id.to_bytes()],
                |row| row.get(0).map(ChapterId::from_bytes),
            )?)
        })
        .unwrap();
    assert_eq!(home, place.chapter_id);
}

// Khung đang giữ quyền sửa, hay còn bản cứu: phải chốt trước, nếu không lượt lưu sau ghi lại cả bài cũ.
#[test]
fn waits_for_the_pane_that_is_writing() {
    let case = Case::new();
    let place = case.chapter(None);
    let req = case.request(place);
    let target = case.target(place.doc_id);
    let token = case.editor.acquire_edit_rights(target, "main").unwrap();
    assert_eq!(case.split(&req).unwrap_err().code, "conflict.edit_rights");
    case.editor.release_edit_rights(token).unwrap();
    let res = case.split(&req).unwrap();
    let second = case.target(res.second_doc_id);
    let token = case.editor.acquire_edit_rights(second, "main").unwrap();
    assert_eq!(
        case.undo(req.op_id).unwrap_err().code,
        "conflict.edit_rights"
    );
    case.editor.release_edit_rights(token).unwrap();
    case.write(|tx| {
        tx.execute(
            "INSERT INTO local_rescue_buffers (workspace_key, pane_id, doc_id, context_id,
                 base_revision_id, content, saved_utc_ms) VALUES ('w', 'main', ?1, ?2, ?3, '{}', 1)",
            params![
                second.doc_id.to_bytes(),
                second.context_id.to_bytes(),
                res.second_revision_id.as_bytes()
            ],
        )?;
        Ok(())
    });
    assert_eq!(case.undo(req.op_id).unwrap_err().code, "conflict.state");
}

// Ca 11: ngắt ở từng chỗ, của lượt chia và lượt hoàn tác, thì như chưa làm gì; làm lại thì xong.
#[test]
fn an_interruption_anywhere_leaves_nothing_behind() {
    let case = Case::new();
    let place = case.chapter(None);
    case.note(place);
    let req = case.request(place);
    let before = case.dump();
    for (name, visit) in [
        ("n2.split.after_second_doc", 1),
        ("n3.transfer.after_anchor", 1),
        ("n2.split.after_anchors", 1),
        ("n2.split.after_part", 1),
        ("n2.split.after_part", 2),
        ("n2.split.after_part", 3),
        ("n2.split.before_commit", 1),
    ] {
        let at = NonZeroUsize::new(visit).unwrap();
        let (result, _) = with_breakpoints(&[(name, at)], || case.split(&req)).unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), name), "{name}");
        assert_eq!(case.dump(), before, "{name} {visit}");
    }
    case.split(&req).unwrap();
    let before = case.dump();
    for (name, visit) in [
        ("n2.split_undo.after_part", 1),
        ("n2.split_undo.after_part", 3),
        ("n2.split_undo.before_commit", 1),
    ] {
        let at = NonZeroUsize::new(visit).unwrap();
        let (result, _) = with_breakpoints(&[(name, at)], || case.undo(req.op_id)).unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), name), "{name}");
        assert_eq!(case.dump(), before, "{name} {visit}");
    }
    case.undo(req.op_id).unwrap();
}

// Ca 12: gửi lại trả đúng hai Chương đã có, không ghi thêm, kể cả sau khi bản văn đã đổi.
#[test]
fn replays_the_split_and_its_undo_once() {
    let case = Case::new();
    let place = case.chapter(None);
    let req = case.request(place);
    let res = case.split(&req).unwrap();
    let after = case.dump();
    assert_eq!(case.split(&req).unwrap(), res);
    let mut other = req.clone();
    other.point.offset = 4;
    assert_eq!(case.split(&other).unwrap_err().code, "conflict.state");
    assert_eq!(case.dump(), after);

    let undo = LibChapterSplitUndoReq {
        op_id: OpId::new(),
        split_op_id: req.op_id,
    };
    let run = |undo| lib_chapter_split_undo(&case.editor, undo, 60, &[], &[]);
    let undone = run(undo).unwrap();
    let after = case.dump();
    assert_eq!(run(undo).unwrap(), undone);
    assert_eq!(case.undo(req.op_id).unwrap_err().code, "conflict.state");
    assert_eq!(case.undo(undo.op_id).unwrap_err().code, "conflict.state");
    assert_eq!(case.undo(OpId::new()).unwrap_err().code, "conflict.state");
    assert_eq!(case.dump(), after);
    assert_eq!(case.chapters().len(), 1);
}

// Ca 17, 17b: mốc trước lúc chia mang nhãn kèm Chương sau, khôi phục được, và nhãn đi theo số phận Chương sau.
#[test]
fn the_revision_before_the_split_is_labelled_and_restorable() {
    let case = Case::new();
    let place = case.chapter(None);
    let req = case.request(place);
    let res = case.split(&req).unwrap();
    let label = |is_archived| BeforeSplitInfo {
        revision_id: req.point.expected_rev,
        chapter_id: res.second_chapter_id,
        is_archived,
    };
    assert_eq!(case.labels(place.doc_id), [label(false)]);
    assert_eq!(case.labels(res.second_doc_id), []);
    let restored = ver_restore(
        &case.editor,
        VerRestoreReq {
            op_id: OpId::new(),
            context_id: case.context,
            doc_id: place.doc_id,
            expected_rev: res.first_revision_id,
            source_revision_id: req.point.expected_rev,
        },
        55,
    )
    .unwrap();
    assert_eq!(case.rev(place.doc_id), restored.revision_id);
    let content = case
        .vault()
        .read(DbFile::Workspace, |db| {
            read_before(db, case.target(place.doc_id), restored.revision_id)
        })
        .unwrap();
    assert_eq!(content, blocks(&TEXT));
    archive_chapter(
        case.vault(),
        LifecycleReq {
            op_id: OpId::new(),
            story_id: case.story,
            context_id: None,
            id: res.second_chapter_id,
        },
        56,
        &[],
    )
    .unwrap();
    assert_eq!(case.labels(place.doc_id), [label(true)]);
    case.write(|tx| {
        tx.execute(
            "UPDATE objects SET lifecycle = 'purged_stub', archive_op_id = NULL WHERE object_id = ?1",
            [res.second_chapter_id.to_bytes()],
        )?;
        Ok(())
    });
    assert_eq!(case.labels(place.doc_id), []);
}

#[test]
fn undo_removes_the_label_and_the_new_chapter() {
    let case = Case::new();
    let place = case.chapter(None);
    let req = case.request(place);
    let res = case.split(&req).unwrap();
    case.undo(req.op_id).unwrap();
    assert_eq!(case.labels(place.doc_id), []);
    let states = case
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok([res.second_chapter_id.0, res.second_doc_id.0]
                .map(|id| read_object(db, id).unwrap().unwrap().lifecycle))
        })
        .unwrap();
    assert_eq!(states, ["purged_stub", "purged_stub"]);
}

// Bất biến 1: dọn lịch sử không bỏ mốc trước lúc chia.
#[test]
fn pruning_keeps_the_revision_before_the_split() {
    let case = Case::new();
    let place = case.chapter(None);
    let req = case.request(place);
    case.split(&req).unwrap();
    crate::foundation::n4_versions::prune_history(case.vault(), 400 * 86_400_000).unwrap();
    assert_eq!(case.labels(place.doc_id).len(), 1);
    case.undo(req.op_id).unwrap();
}

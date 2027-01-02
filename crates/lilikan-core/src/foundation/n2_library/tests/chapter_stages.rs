use std::{sync::Arc, sync::atomic::AtomicUsize, sync::atomic::Ordering, time::Instant};

use rusqlite::hooks::{AuthAction, AuthContext, Authorization};

use super::{
    super::chapter_stages::read_story_stages, empty_items::archive_item, updates::inherited_branch,
    volume::load_workspace_sample, *,
};
use crate::{
    common::{
        UtcMs,
        id::{ContextId, DocId},
    },
    foundation::{
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocLanguageSetReq, EdDocOpenReq, EdDocSaveReq,
            Editor, SaveKind,
        },
        n4_versions::{
            VerCreateReq, VerRestoreReq, VerSetMainReq, ver_create, ver_restore, ver_set_main,
        },
    },
};

pub(super) struct Fixture {
    editor: Editor,
    test: TestVault,
    pub(super) story: StoryId,
    pub(super) context: ContextId,
}

impl Fixture {
    pub(super) fn new() -> Self {
        let test = TestVault::new();
        let v = test.vault();
        let story = story(v);
        let context = lib_story_get(v, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        Self {
            editor: Editor::new(v.clone()),
            story,
            context,
            test,
        }
    }

    pub(super) fn v(&self) -> &Vault {
        self.test.vault()
    }

    pub(super) fn chapter(&self) -> (ChapterId, DocId) {
        let id = chapter(self.v(), self.story, None);
        let listed = chapters(self.v(), self.story, None);
        let doc = listed.iter().find(|c| c.chapter_id == id).unwrap().doc_id;
        (id, doc.unwrap())
    }

    fn target(&self, doc_id: DocId) -> DocTarget {
        DocTarget {
            context_id: self.context,
            doc_id,
        }
    }

    fn working(&self, target: DocTarget) -> Uuid {
        self.editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: "stages".into(),
                is_main_pane: true,
                workspace_key: None,
            })
            .unwrap()
            .revision_id
    }

    pub(super) fn save(&self, doc_id: DocId, text: &str) -> Uuid {
        self.save_in(self.target(doc_id), text)
    }

    fn save_in(&self, target: DocTarget, text: &str) -> Uuid {
        let pane_id = "stages".to_owned();
        let edit_token = self.editor.acquire_edit_rights(target, &pane_id).unwrap();
        let expected_rev = self.working(target);
        let saved = self
            .editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id,
                edit_token,
                expected_rev,
                save_kind: SaveKind::Manual,
                content: json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},
                    "content":[{"type":"text","text":text}]}]}),
            })
            .unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
        saved.revision_id
    }

    fn restore(&self, target: DocTarget, source_revision_id: Uuid) -> Uuid {
        ver_restore(
            &self.editor,
            VerRestoreReq {
                op_id: OpId::new(),
                context_id: target.context_id,
                doc_id: target.doc_id,
                expected_rev: self.working(target),
                source_revision_id,
            },
            50,
        )
        .unwrap()
        .revision_id
    }

    pub(super) fn new_version(&self, doc_id: DocId) -> Uuid {
        ver_create(
            self.v(),
            VerCreateReq {
                op_id: OpId::new(),
                context_id: self.context,
                doc_id,
                expected_rev: self.working(self.target(doc_id)),
                source_revision_id: None,
                label: None,
            },
            60,
        )
        .unwrap()
        .version_id
    }

    pub(super) fn set_main(&self, doc_id: DocId, version_id: Uuid) {
        ver_set_main(
            self.v(),
            VerSetMainReq {
                op_id: OpId::new(),
                context_id: self.context,
                doc_id,
                expected_rev: self.working(self.target(doc_id)),
                version_id: Some(version_id),
            },
            70,
        )
        .unwrap();
    }

    pub(super) fn confirm(
        &self,
        chapter_id: ChapterId,
        stage_code: &str,
        language_tag: &str,
        content: Option<(DocId, Uuid)>,
        now: UtcMs,
    ) -> Uuid {
        self.v()
            .write(DbFile::Workspace, |tx| {
                confirm_progress(
                    tx,
                    &ConfirmProgress {
                        progress_id: None,
                        context_id: self.context,
                        chapter_id,
                        language_tag,
                        stage_code,
                        doc_id: content.map(|c| c.0),
                        revision_id: content.map(|c| c.1),
                        now,
                    },
                )
            })
            .unwrap()
    }

    pub(super) fn read(&self) -> LibChapterStagesGetRes {
        read(self.v(), self.story, None)
    }

    pub(super) fn row(&self, chapter_id: ChapterId) -> ChapterStages {
        let mut rows = self.read().chapters;
        let index = rows.iter().position(|r| r.chapter_id == chapter_id);
        rows.swap_remove(index.expect("chapter row"))
    }

    fn translation(&self, chapter_id: ChapterId, language_tag: &str) {
        let doc_id = self
            .editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: self.context,
                volume_id: None,
                title: String::new(),
                doc_kind: DocKind::Prose,
                language_tag: language_tag.into(),
            })
            .unwrap()
            .doc_id;
        self.v()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code)
                     VALUES (?1, ?2, ?3, 'translation')",
                    params![
                        self.context.to_bytes(),
                        chapter_id.to_bytes(),
                        doc_id.to_bytes()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
    }

    pub(super) fn latest(&self, chapter_id: ChapterId) -> Option<Uuid> {
        let row = self.row(chapter_id);
        assert_eq!(
            row.latest_revision_id.is_some(),
            row.latest_saved_utc_ms.is_some()
        );
        row.latest_revision_id
    }
}

fn read(v: &Vault, story_id: StoryId, context_id: Option<ContextId>) -> LibChapterStagesGetRes {
    story_chapter_stages(
        v,
        LibChapterStagesGetReq {
            story_id,
            context_id,
        },
    )
    .unwrap()
}

fn codes(row: &ChapterStages) -> Vec<&str> {
    row.stages.iter().map(|s| s.stage_code.as_str()).collect()
}

fn single(v: &Vault, context_id: ContextId, row: &ChapterStages) -> Vec<ProgressRow> {
    let Some(language_tag) = row.language_tag.clone() else {
        return Vec::new();
    };
    lib_progress_get(
        v,
        LibProgressGetReq {
            context_id,
            chapter_id: row.chapter_id,
            language_tag,
        },
    )
    .unwrap()
    .stages
}

// Nghiệm thu P-A69 ca 1: Xong nháp ở bản cũ hơn bản lưu mới nhất, thứ tự như đọc lẻ.
#[test]
fn older_confirmed_revision_is_visible_beside_the_latest() {
    let f = Fixture::new();
    let (first, _) = f.chapter();
    let (id, doc) = f.chapter();
    let old = f.save(doc, "Bản cũ");
    f.confirm(id, "draft_done", "vi", Some((doc, old)), 20);
    f.confirm(id, "planned", "vi", None, 21);
    let new = f.save(doc, "Bản mới");

    let res = f.read();
    let order: Vec<_> = res.chapters.iter().map(|r| r.chapter_id).collect();
    assert_eq!(order, [first, id]);
    let row = &res.chapters[1];
    assert_eq!(row.doc_id, Some(doc));
    assert_eq!(row.language_tag.as_deref(), Some("vi"));
    assert_eq!(codes(row), ["planned", "draft_done"]);
    assert_eq!(row.stages[1].revision_id, Some(old));
    assert_eq!(row.latest_revision_id, Some(new));
    let saved = |id: Uuid| -> UtcMs {
        f.v()
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT saved_utc_ms FROM doc_revisions WHERE revision_id = ?1",
                    [id.as_bytes()],
                    |r| r.get(0),
                )?)
            })
            .unwrap()
    };
    assert_eq!(row.latest_saved_utc_ms, Some(saved(new)));
    // Nghiệm thu P-E11: mốc mang giờ lưu của bản nó gắn vào, mốc không gắn bản thì trống.
    assert_eq!(row.stages[0].revision_saved_utc_ms, None);
    assert_eq!(row.stages[1].revision_saved_utc_ms, Some(saved(old)));
}

// Nghiệm thu P-A69 ca 2: Chương chưa có Doc và Chương chưa viết chữ nào vẫn có hàng.
#[test]
fn chapters_without_doc_or_text_keep_their_rows() {
    let f = Fixture::new();
    let (without_doc, doc) = f.chapter();
    let (blank, blank_doc) = f.chapter();
    f.confirm(without_doc, "planned", "vi", None, 20);
    f.confirm(blank, "writing", "vi", None, 21);
    f.v()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM chapter_docs WHERE doc_id = ?1",
                [doc.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        f.row(without_doc),
        ChapterStages {
            chapter_id: without_doc,
            doc_id: None,
            language_tag: None,
            latest_revision_id: None,
            latest_saved_utc_ms: None,
            stages: Vec::new(),
        }
    );
    let row = f.row(blank);
    assert_eq!(row.doc_id, Some(blank_doc));
    assert_eq!(row.language_tag.as_deref(), Some("vi"));
    assert_eq!(codes(&row), ["writing"]);
    assert_eq!(f.latest(blank), None);
}

// Nghiệm thu P-A69 ca 3 và 5: chỉ mốc hiện hành ở ngôn ngữ của Doc chính.
#[test]
fn returns_only_current_stages_in_the_main_language() {
    let f = Fixture::new();
    let (id, doc) = f.chapter();
    let old = f.save(doc, "Một");
    f.confirm(id, "draft_done", "vi", Some((doc, old)), 20);
    let revoked = f.confirm(id, "edited", "vi", Some((doc, old)), 21);
    let new = f.save(doc, "Hai");
    let current = f.confirm(id, "draft_done", "vi", Some((doc, new)), 22);
    // Mốc không gắn Doc chỉ thuộc bản dịch khi Chương có bản dịch đó (P-G24).
    f.translation(id, "en");
    f.confirm(id, "writing", "en", None, 23);
    f.v()
        .write(DbFile::Workspace, |tx| revoke_progress(tx, revoked, 24))
        .unwrap();
    let row = f.row(id);
    assert_eq!(codes(&row), ["draft_done"]);
    assert_eq!(row.stages[0].progress_id, current);
    assert_eq!(row.stages[0].revision_id, Some(new));
}

// Nghiệm thu P-A69 ca 4: Chương và Quyển ở Lưu trữ không có trong danh sách.
#[test]
fn archived_chapters_and_volumes_are_left_out() {
    let f = Fixture::new();
    let v = f.v();
    let book = volume(v, f.story);
    let kept = chapter(v, f.story, None);
    let archived = chapter(v, f.story, None);
    let in_volume = chapter(v, f.story, Some(book));
    assert_eq!(f.read().chapters.len(), 3);
    // Lưu trữ thẳng qua sổ đối tượng để Chương vẫn nằm trong Quyển đã lưu trữ.
    v.write(DbFile::Workspace, |tx| {
        archive_item(tx, archived.0)?;
        archive_item(tx, book.0)
    })
    .unwrap();
    let ids: Vec<_> = f.read().chapters.iter().map(|r| r.chapter_id).collect();
    assert_eq!(ids, [kept]);
    assert!(!ids.contains(&in_volume));
    let listed: Vec<_> = chapters(v, f.story, None)
        .iter()
        .map(|c| c.chapter_id)
        .collect();
    assert_eq!(ids, listed);
}

// Nghiệm thu P-A69 ca 6, 10 và 12: bản mới nhất theo bản chính của nhánh.
#[test]
fn latest_follows_the_main_version() {
    let f = Fixture::new();
    let (id, doc) = f.chapter();
    let first = f.save(doc, "Bản một");
    let v1: Uuid = f
        .v()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT version_id FROM doc_revisions WHERE revision_id = ?1",
                [first.as_bytes()],
                |r| r.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let v2 = f.new_version(doc);
    assert_eq!(f.latest(id), Some(first), "main version is still v1");
    f.set_main(doc, v2);
    // P-K43 ca 3 thay luật để trống của ca 6: bản vừa tạo lấy mốc nó tách ra.
    assert_eq!(f.latest(id), Some(first), "v2 has no content write yet");
    let second = f.save(doc, "Bản hai");
    assert_eq!(f.latest(id), Some(second));
    f.set_main(doc, v1);
    assert_eq!(f.latest(id), Some(first));

    f.v()
        .write(DbFile::Workspace, |tx| archive_item(tx, v1))
        .unwrap();
    let row = f.row(id);
    assert_eq!(row.doc_id, Some(doc));
    assert_eq!(f.latest(id), None);
}

// Nghiệm thu P-A69 ca 10: khôi phục về đúng nội dung đang có, một hay nhiều lần, không đổi gì;
// khôi phục về nội dung khác là một lần ghi mới.
#[test]
fn restoring_the_same_content_keeps_the_latest() {
    let f = Fixture::new();
    let (id, doc) = f.chapter();
    let target = f.target(doc);
    let old = f.save(doc, "Bản cũ");
    let current = f.save(doc, "Bản đang có");
    for _ in 0..2 {
        assert_ne!(f.restore(target, current), current);
        assert_eq!(f.latest(id), Some(current));
    }
    let restored = f.restore(target, old);
    assert_eq!(f.latest(id), Some(restored));
    f.restore(target, old);
    assert_eq!(f.latest(id), Some(restored));
}

// Nghiệm thu P-A69 ca 7: mọi loại Chương của Truyện cùng cách đánh số, xếp theo sort rồi kind_id.
#[test]
fn returns_numbering_of_every_kind() {
    let f = Fixture::new();
    let other = story(f.v());
    f.v()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO chapter_kinds
                     (story_id, kind_id, name, counts_in_order, numbering, sort)
                 VALUES (?1, 'side', 'Ngoại truyện', 0, 'own_seq', 2),
                        (?1, 'note', 'Lời tác giả', 0, 'none', 2),
                        (?1, 'opening', 'Mở đầu', 1, 'none', -1),
                        (?2, 'foreign', 'Truyện khác', 1, 'main_seq', 0)",
                [f.story.to_bytes(), other.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let kinds = f.read().kinds;
    let rows: Vec<_> = kinds
        .iter()
        .map(|k| (k.kind_id.as_str(), k.counts_in_order, k.numbering.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("opening", true, "none"),
            ("main", true, "main_seq"),
            ("note", false, "none"),
            ("side", false, "own_seq"),
        ]
    );
    assert_eq!(kinds[3].name, "Ngoại truyện");
}

// Nghiệm thu P-A69 ca 8: nhánh phụ không mượn mốc của nhánh cha, bản mới nhất đọc theo đầu riêng.
// Lần ghi ở nhánh này không lọt sang nhánh kia dù hai nhánh chung một phiên bản.
#[test]
fn branch_reads_its_own_stages_and_head() {
    let f = Fixture::new();
    let (id, doc) = f.chapter();
    let shared = f.save(doc, "Trước khi rẽ nhánh");
    f.confirm(id, "draft_done", "vi", Some((doc, shared)), 20);
    let branch = inherited_branch(f.v(), f.story, f.context, doc);
    f.v()
        .write(DbFile::Workspace, |tx| {
            for sql in [
                "INSERT INTO chapter_placements (context_id, chapter_id, story_id, volume_id, sort_key)
                 SELECT ?1, chapter_id, story_id, volume_id, sort_key FROM chapter_placements
                 WHERE context_id = ?2",
                "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code, position)
                 SELECT ?1, chapter_id, doc_id, role_code, position FROM chapter_docs
                 WHERE context_id = ?2",
            ] {
                tx.execute(sql, [branch.to_bytes(), f.context.to_bytes()])?;
            }
            Ok(())
        })
        .unwrap();
    let in_branch = || read(f.v(), f.story, Some(branch)).chapters.remove(0);
    assert!(in_branch().stages.is_empty());
    assert_eq!(in_branch().latest_revision_id, Some(shared));

    let in_main = f.save(doc, "Nhánh chính viết tiếp");
    assert_eq!(in_branch().latest_revision_id, Some(shared));
    let target = DocTarget {
        context_id: branch,
        doc_id: doc,
    };
    let written = f.save_in(target, "Nhánh phụ viết riêng");
    assert_eq!(in_branch().latest_revision_id, Some(written));
    assert_eq!(f.latest(id), Some(in_main));

    // Nhánh chính ghi xen vào trước lần khôi phục không đổi nội dung của nhánh phụ.
    let in_main = f.save(doc, "Nhánh chính viết sau nữa");
    f.restore(target, written);
    assert_eq!(in_branch().latest_revision_id, Some(written));
    assert_eq!(f.latest(id), Some(in_main));
}

// Nghiệm thu P-A69 ca 11: bản thảo dời từ Thư viện vẫn có bản mới nhất, cả sau khi khôi phục
// không đổi nội dung ở Truyện.
#[test]
fn moved_library_draft_keeps_its_latest() {
    let f = Fixture::new();
    let library = f
        .v()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |r| r.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap();
    let doc_id = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: library,
            volume_id: None,
            title: "Bản thảo".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let written = f.save_in(
        DocTarget {
            context_id: library,
            doc_id,
        },
        "Viết ở Thư viện",
    );
    lib_draft_move(
        &f.editor,
        LibDraftMoveReq {
            op_id: OpId::new(),
            doc_id,
            from_context_id: library,
            story_id: f.story,
            volume_id: None,
        },
        20,
        &[],
    )
    .unwrap();
    let id = lib_draft_to_chapter(
        f.v(),
        LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id: f.context,
            doc_id,
            volume_id: None,
            after_chapter_id: None,
        },
        21,
    )
    .unwrap()
    .chapter_id;
    assert_eq!(f.latest(id), Some(written));
    f.restore(f.target(doc_id), written);
    assert_eq!(f.latest(id), Some(written));
}

// Nghiệm thu P-A69: Truyện hay nhánh sai trả lỗi như lib_chapter_list.
#[test]
fn wrong_story_or_context_fails_like_the_chapter_list() {
    let f = Fixture::new();
    let other = story(f.v());
    let cases = [
        (StoryId::new(), None, "notfound.object"),
        (f.story, Some(ContextId::new()), "notfound.object"),
        (other, Some(f.context), "input.invalid"),
    ];
    for (story_id, context_id, code) in cases {
        let stages = story_chapter_stages(
            f.v(),
            LibChapterStagesGetReq {
                story_id,
                context_id,
            },
        );
        let list = lib_chapter_list(
            f.v(),
            LibChapterListReq {
                story_id,
                context_id,
                scope: ChapterListScope::Story,
                volume_id: None,
            },
        );
        assert_eq!(stages.unwrap_err().code, code);
        assert_eq!(list.unwrap_err().code, code);
    }
}

// Nghiệm thu P-A69, bất biến 1: toàn bộ kết quả trên kho mẫu bằng đọc lẻ từng Chương.
#[test]
fn sample_vault_matches_single_reads() {
    let test = TestVault::new();
    let v = test.vault();
    load_workspace_sample(v);
    let stories: Vec<StoryId> = v
        .read(DbFile::Workspace, |db| {
            Ok(db
                .prepare("SELECT story_id FROM stories")?
                .query_map([], |r| r.get(0).map(StoryId::from_bytes))?
                .collect::<Result<_, _>>()?)
        })
        .unwrap();
    let mut stage_count = 0;
    for story_id in stories {
        let context = lib_story_get(v, LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let rows = read(v, story_id, None).chapters;
        let listed = chapters(v, story_id, None);
        assert_eq!(
            rows.iter()
                .map(|r| (r.chapter_id, r.doc_id))
                .collect::<Vec<_>>(),
            listed
                .iter()
                .map(|c| (c.chapter_id, c.doc_id))
                .collect::<Vec<_>>()
        );
        for row in &rows {
            assert_eq!(row.stages, single(v, context, row));
            stage_count += row.stages.len();
        }
    }
    assert!(stage_count > 0, "sample must hold confirmed stages");
}

// Nghiệm thu P-A69, bất biến 2 và 4: số câu SELECT không theo số Chương, không câu nào ghi.
#[test]
fn statement_count_does_not_grow_with_chapters() {
    let f = Fixture::new();
    let selects = || {
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        f.v()
            .read(DbFile::Workspace, |conn| {
                conn.authorizer(Some(move |context: AuthContext<'_>| {
                    match context.action {
                        AuthAction::Insert { .. }
                        | AuthAction::Update { .. }
                        | AuthAction::Delete { .. } => return Authorization::Deny,
                        AuthAction::Select => {
                            seen.fetch_add(1, Ordering::Relaxed);
                        }
                        _ => {}
                    }
                    Authorization::Allow
                }))?;
                let result = read_story_stages(
                    conn,
                    LibChapterStagesGetReq {
                        story_id: f.story,
                        context_id: None,
                    },
                );
                conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)?;
                result
            })
            .map(|res| (res.chapters.len(), count.load(Ordering::Relaxed)))
            .unwrap()
    };
    let fill = || {
        let (id, doc) = f.chapter();
        let revision = f.save(doc, "Có chữ");
        f.confirm(id, "draft_done", "vi", Some((doc, revision)), 20);
    };
    fill();
    let (chapters, one) = selects();
    assert_eq!(chapters, 1);
    for _ in 0..7 {
        fill();
    }
    assert_eq!(selects(), (8, one));
}

// Nghiệm thu P-A69 ca 9: 3.000 Chương, mỗi Chương 20 lần xác nhận lại, chạy tay với
// --ignored --nocapture. Dựng kho bằng SQL để số đo chỉ gồm lượt đọc.
#[test]
#[ignore = "3000 chapters, timing only"]
fn reads_3000_chapters_with_20_confirmations_each() {
    let f = Fixture::new();
    let mut last = Vec::new();
    for i in 0..3000 {
        let (id, doc) = {
            let created = create_chapter_fixture(
                f.v(),
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: f.story,
                    volume_id: None,
                    context_id: None,
                },
                i,
            )
            .unwrap();
            (created.chapter_id, created.doc_id)
        };
        last.push((id, f.working(f.target(doc))));
    }
    f.v()
        .write(DbFile::Workspace, |tx| {
            let mut insert = tx.prepare(
                "INSERT INTO work_progress (progress_id, context_id, chapter_id, language_tag,
                     stage_code, doc_id, revision_id, confirmed_utc_ms, revoked_utc_ms)
                 SELECT ?1, ?2, ?3, 'vi', 'draft_done', doc_id, revision_id, ?5, ?6
                 FROM doc_revisions WHERE revision_id = ?4",
            )?;
            for (id, revision) in &last {
                for turn in 0..20_i64 {
                    insert.execute(params![
                        Uuid::new_v4().as_bytes(),
                        f.context.to_bytes(),
                        id.to_bytes(),
                        revision.as_bytes(),
                        turn,
                        (turn < 19).then_some(turn + 1),
                    ])?;
                }
            }
            Ok(())
        })
        .unwrap();
    for _ in 0..3 {
        let clock = Instant::now();
        let res = f.read();
        eprintln!(
            "read {} chapters in {:?}",
            res.chapters.len(),
            clock.elapsed()
        );
        assert!(res.chapters.iter().all(|r| r.stages.len() == 1));
    }
}

// Nghiệm thu P-G24 ca 3b, 4: danh sách Chương vẫn có mốc sau khi Doc chính đổi ngôn ngữ, giống đọc lẻ.
#[test]
fn stages_stay_after_the_main_doc_changes_language() {
    let f = Fixture::new();
    let (id, doc) = f.chapter();
    let revision = f.save(doc, "Bản một");
    f.confirm(id, "draft_done", "vi", Some((doc, revision)), 20);
    f.confirm(id, "edited", "vi", Some((doc, revision)), 21);
    for tag in ["vi-VN", "en"] {
        f.editor
            .ed_doc_language_set(
                EdDocLanguageSetReq {
                    op_id: OpId::new(),
                    context_id: f.context,
                    doc_id: doc,
                    language_tag: tag.into(),
                },
                &[],
            )
            .unwrap();
        let row = f.row(id);
        assert_eq!(row.language_tag.as_deref(), Some(tag));
        assert_eq!(codes(&row), ["draft_done", "edited"], "{tag}");
        assert!(row.stages.iter().all(|stage| stage.language_tag == "vi"));
        assert_eq!(row.stages, single(f.v(), f.context, &row));
    }
}

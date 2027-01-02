//! P-G28: nhận chữ và tên từ gói, vị trí, nhãn và ngôn ngữ giữ như máy này.
use lilikan_core::{
    common::id::ChapterId,
    foundation::{
        n1_vault::import::{ImportItem, ImportPreview},
        n2_library::{
            ConfirmProgress, LibChapterMoveReq, LibChapterUpdateReq, LibVolumeCreateReq,
            confirm_progress, lib_chapter_move, lib_chapter_update, lib_volume_create,
        },
        n3_editor::{DocKind, EdDocCreateReq, EdDocLanguageSetReq, EdDocRenameReq},
    },
};
use serde_json::Value;

use super::*;

#[path = "received_titles/chapter_drafts.rs"]
mod chapter_drafts;
#[path = "leftovers.rs"]
mod leftovers;

const TITLE: &str = "Lá thư gấp tư";
const TAKE: &str = "take_incoming";
const KEEP: &str = "keep_local";

/// Máy xách tay và máy ở nhà cùng bắt đầu từ một gói. Mọi thao tác nhận kho cần sửa.
struct TwoMachines {
    laptop: Fixture,
    home: Fixture,
    story: StoryId,
    chapters: Vec<(Uuid, DocTarget)>,
}

impl TwoMachines {
    fn new(count: usize) -> Self {
        Self::prepared(count, |_, _| {})
    }

    fn prepared(count: usize, prepare: impl FnOnce(&Fixture, &[(Uuid, DocTarget)])) -> Self {
        let laptop = Fixture::new();
        let story = laptop.story();
        let mut chapters = (0..count)
            .map(|i| {
                let created = lib_chapter_create(
                    &laptop.vault,
                    LibChapterCreateReq {
                        op_id: OpId::new(),
                        story_id: story,
                        context_id: None,
                        volume_id: None,
                    },
                    i64::try_from(i).unwrap() + 2,
                )
                .unwrap();
                let context = laptop.read(|db| {
                    db.query_row(
                        "SELECT context_id FROM doc_heads WHERE doc_id = ?1",
                        [created.doc_id.to_bytes()],
                        |row| row.get(0).map(ContextId::from_bytes),
                    )
                });
                let target = DocTarget {
                    context_id: context,
                    doc_id: created.doc_id,
                };
                // Chương còn trống thì lượt tạo sau mở lại chính nó.
                write(&laptop, target, "Chữ lúc đầu");
                (created.chapter_id.0, target)
            })
            .collect::<Vec<_>>();
        // Theo thứ tự kể, không theo thứ tự tạo.
        chapters.sort_by_cached_key(|&(chapter, _)| placement(&laptop, chapter).1);
        prepare(&laptop, &chapters);
        let base = laptop.package(story, &CodecRegistry::default());
        let home = Fixture::from_package(&base).unwrap();
        Self {
            laptop,
            home,
            story,
            chapters,
        }
    }

    fn package(&self) -> PathBuf {
        self.laptop.package(self.story, &CodecRegistry::default())
    }

    fn rename(&self, f: &Fixture, chapter: Uuid, title: &str) {
        lib_chapter_update(
            &f.vault,
            LibChapterUpdateReq {
                op_id: OpId::new(),
                story_id: self.story,
                chapter_id: ChapterId(chapter),
                title: Some(title.into()),
            },
            50,
        )
        .unwrap();
    }

    fn move_chapter(&self, f: &Fixture, index: usize, volume: Option<Uuid>, before: Option<Uuid>) {
        let (chapter, doc) = self.chapters[index];
        lib_chapter_move(
            &f.vault,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: self.story,
                context_id: Some(doc.context_id),
                chapter_id: ChapterId(chapter),
                volume_id: volume.map(lilikan_core::common::id::VolumeId),
                before_chapter_id: before.map(ChapterId),
            },
            60,
        )
        .unwrap();
    }

    fn preview(&self, package: &Path) -> ImportPreview {
        let preview = vault_import_preview(
            &self.home.vault,
            package,
            &CodecRegistry::default(),
            &RestoreCodecRegistry::default(),
        )
        .unwrap();
        // Bất biến 4: mục bị khóa luôn có lý do, mục nhận được thì không.
        for item in &preview.items {
            assert_eq!(
                item.take_incoming_allowed,
                item.take_incoming_blocked.is_none(),
                "{item:?}"
            );
        }
        preview
    }

    fn only_item(&self, package: &Path) -> ImportItem {
        let mut items = self.preview(package).items;
        assert_eq!(items.len(), 1, "{items:?}");
        items.remove(0)
    }

    /// Nhập rồi trả khóa các mục chưa xử lý trong biên nhận.
    fn import(&self, package: &Path, decisions: &[(Uuid, &str)]) -> Vec<String> {
        let receipt = self
            .home
            .import(package, &CodecRegistry::default(), decisions, false)
            .unwrap()
            .status
            .receipt
            .unwrap();
        receipt["unresolved_items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["item_key"].as_str().unwrap().to_owned())
            .collect()
    }

    /// Ca 7: cùng gói thêm một lần nữa thì không có gì mới, dù phần giữ như máy này vẫn khác.
    fn assert_nothing_new(&self, package: &Path) {
        let again = self.preview(package);
        assert_eq!(again.new_count, 0);
        assert!(again.items.is_empty(), "{:?}", again.items);
        let before = state(&self.home);
        assert_eq!(self.import(package, &[]), [""; 0]);
        assert_eq!(state(&self.home), before);
    }
}

fn write(f: &Fixture, doc: DocTarget, text: &str) -> Uuid {
    let editor = Editor::new(f.vault.clone());
    let pane = "received-titles";
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: doc,
            pane_id: pane.into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target: doc,
            pane_id: pane.into(),
            edit_token: editor.acquire_edit_rights(doc, pane).unwrap(),
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Manual,
            content: json!({"type":"doc","content":[
                {"type":"paragraph","content":[{"type":"text","text":text}]}
            ]}),
        })
        .unwrap()
        .revision_id
}

/// Chữ đang viết của một Doc.
fn words(f: &Fixture, doc: DocTarget) -> Value {
    Editor::new(f.vault.clone())
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: doc,
            pane_id: "read".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
        .content["content"][0]["content"][0]["text"]
        .clone()
}

fn chapter_title(f: &Fixture, chapter: Uuid) -> String {
    f.read(|db| {
        db.query_row(
            "SELECT title FROM chapters WHERE chapter_id = ?1",
            [chapter.as_bytes()],
            |row| row.get(0),
        )
    })
}

/// Tên, ngôn ngữ, vị trí, nhãn và đầu đang viết của cả kho.
fn state(f: &Fixture) -> Vec<String> {
    f.read(|db| {
        db.prepare(
            "SELECT 'chapter' || hex(chapter_id) || title || kind_id FROM chapters
             UNION ALL SELECT 'doc' || hex(doc_id) || title || language_tag || count_rule FROM docs
             UNION ALL SELECT 'place' || hex(chapter_id) || coalesce(hex(volume_id), '') || sort_key
                 FROM chapter_placements
             UNION ALL SELECT 'draft' || hex(doc_id) || sort_key FROM doc_placements
             UNION ALL SELECT 'role' || hex(chapter_id) || hex(doc_id) || role_code FROM chapter_docs
             UNION ALL SELECT 'head' || hex(working_revision_id) || hex(main_version_id) FROM doc_heads
             UNION ALL SELECT 'label' || hex(progress_id) || stage_code || coalesce(revoked_utc_ms, '')
                 FROM work_progress
             ORDER BY 1",
        )?
        .query_map([], |row| row.get(0))?
        .collect()
    })
}

fn placement(f: &Fixture, chapter: Uuid) -> (Option<[u8; 16]>, String) {
    f.read(|db| {
        db.query_row(
            "SELECT volume_id, sort_key FROM chapter_placements WHERE chapter_id = ?1",
            [chapter.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    })
}

fn doc_row(f: &Fixture, doc: DocId) -> (String, String) {
    f.read(|db| {
        db.query_row(
            "SELECT title, language_tag FROM docs WHERE doc_id = ?1",
            [doc.to_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    })
}

fn sql(f: &Fixture, statement: &str) {
    f.vault
        .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(statement)?))
        .unwrap();
}

// Nghiệm thu P-G28 ca 1, 7 và Bất biến 3: Chương bắt đầu ở nhà, viết nốt rồi đặt tên ở máy xách tay.
#[test]
fn c01_takes_text_and_title_of_the_same_chapter() {
    let m = TwoMachines::new(1);
    let (chapter, doc) = m.chapters[0];
    let local = write(&m.home, doc, "Mở đầu ở nhà");
    write(&m.laptop, doc, "Viết nốt trên máy xách tay");
    m.rename(&m.laptop, chapter, TITLE);
    let package = m.package();

    let item = m.only_item(&package);
    assert_eq!((item.id, item.title.as_deref()), (chapter, Some(TITLE)));
    assert!(item.take_incoming_allowed);
    assert_eq!(item.kept_local, [""; 0]);
    assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0]);
    assert_eq!(chapter_title(&m.home, chapter), TITLE);
    assert_eq!(words(&m.home, doc), "Viết nốt trên máy xách tay");
    let kept: i64 = m.home.read(|db| {
        db.query_row(
            "SELECT count(*) FROM doc_revisions WHERE revision_id = ?1",
            [local.as_bytes()],
            |row| row.get(0),
        )
    });
    assert_eq!(kept, 1);
    let events: i64 = m.home.read(|db| {
        db.query_row(
            "SELECT count(*) FROM core_events WHERE event_kind = 'structure.updated'
               AND object_kind = 'chapter' AND object_id = ?1",
            [chapter.as_bytes()],
            |row| row.get(0),
        )
    });
    assert_eq!(events, 1);
    m.assert_nothing_new(&package);
}

// Nghiệm thu P-G28 ca 2, 7: chỉ đổi tên ở máy kia, không sinh bản chữ mới.
#[test]
fn c02_takes_a_title_change_alone() {
    let m = TwoMachines::new(1);
    let (chapter, _) = m.chapters[0];
    m.rename(&m.laptop, chapter, TITLE);
    let package = m.package();
    assert!(m.only_item(&package).take_incoming_allowed);
    // Chưa chọn thì tên ở máy còn nguyên và mục được kể lại.
    assert_eq!(
        m.import(&package, &[]),
        [format!("chapter:{{\"chapter_id\":\"{chapter}\"}}")]
    );
    assert_eq!(chapter_title(&m.home, chapter), "");
    let revisions = m.home.number("SELECT count(*) FROM doc_revisions");
    assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0]);
    assert_eq!(chapter_title(&m.home, chapter), TITLE);
    assert_eq!(
        m.home.number("SELECT count(*) FROM doc_revisions"),
        revisions
    );
    m.assert_nothing_new(&package);
}

// Nghiệm thu P-G28 ca 3, 7: viết thêm rồi đưa lên đầu, hay sang Quyển khác.
#[test]
fn c03_keeps_the_local_place_when_taking_text_and_title() {
    for to_volume in [false, true] {
        let mut volume = None;
        let m = TwoMachines::prepared(3, |f, _| {
            let story = f.read(|db| {
                db.query_row("SELECT story_id FROM stories", [], |row| {
                    row.get(0).map(StoryId::from_bytes)
                })
            });
            let req = LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: story,
            };
            volume = Some(lib_volume_create(&f.vault, req, 30).unwrap().volume_id.0);
        });
        let (chapter, doc) = m.chapters[2];
        write(&m.laptop, doc, "Viết thêm");
        m.rename(&m.laptop, chapter, TITLE);
        if to_volume {
            m.move_chapter(&m.laptop, 2, volume, None);
        } else {
            m.move_chapter(&m.laptop, 2, None, Some(m.chapters[0].0));
        }
        let place = placement(&m.home, chapter);
        assert_ne!(placement(&m.laptop, chapter), place);
        let package = m.package();
        let item = m.only_item(&package);
        assert_eq!(item.id, chapter);
        assert!(item.take_incoming_allowed);
        assert_eq!(item.kept_local, ["placement"]);
        assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0]);
        assert_eq!(chapter_title(&m.home, chapter), TITLE);
        assert_eq!(words(&m.home, doc), "Viết thêm");
        assert_eq!(placement(&m.home, chapter), place);
        m.assert_nothing_new(&package);
    }
}

// Nghiệm thu P-G28 Bất biến 2, kề ca 3 (P-A25 ca 3c): chỉ khác chỗ đứng thì không có gì để nhận.
#[test]
fn a_moved_chapter_alone_stays_locked() {
    let m = TwoMachines::new(2);
    m.move_chapter(&m.laptop, 1, None, Some(m.chapters[0].0));
    let package = m.package();
    let item = m.only_item(&package);
    assert_eq!(
        item.take_incoming_blocked.as_deref(),
        Some("chapter_structure")
    );
    assert_eq!(item.kept_local, ["placement"]);
    let before = state(&m.home);
    assert_eq!(m.import(&package, &[(item.id, TAKE)]).len(), 1);
    assert_eq!(m.import(&package, &[(item.id, KEEP)]), [""; 0]);
    assert_eq!(state(&m.home), before);
}

// Nghiệm thu P-G28 ca 4: hai máy cùng đổi tên thì tác giả chọn.
#[test]
fn c04_both_machines_renamed_the_chapter() {
    let m = TwoMachines::new(1);
    let (chapter, _) = m.chapters[0];
    m.rename(&m.laptop, chapter, TITLE);
    m.rename(&m.home, chapter, "Tên ở nhà");
    let package = m.package();
    assert!(m.only_item(&package).take_incoming_allowed);
    assert_eq!(m.import(&package, &[]).len(), 1);
    assert_eq!(chapter_title(&m.home, chapter), "Tên ở nhà");
    assert_eq!(m.import(&package, &[(chapter, KEEP)]), [""; 0]);
    assert_eq!(chapter_title(&m.home, chapter), "Tên ở nhà");
    assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0]);
    assert_eq!(chapter_title(&m.home, chapter), TITLE);
}

/// Doc thứ hai của Chương đầu, tên riêng, dùng cho bản dịch và đổi Doc chính.
fn add_translation(f: &Fixture, chapters: &[(Uuid, DocTarget)]) -> DocTarget {
    let (chapter, main) = chapters[0];
    let doc_id = Editor::new(f.vault.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: main.context_id,
            volume_id: None,
            title: "Letter".into(),
            doc_kind: DocKind::Prose,
            language_tag: "en".into(),
        })
        .unwrap()
        .doc_id;
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM doc_placements WHERE doc_id = ?1",
                [doc_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code, position)
                 VALUES (?1, ?2, ?3, 'translation', 1)",
                params![
                    main.context_id.to_bytes(),
                    chapter.as_bytes(),
                    doc_id.to_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    DocTarget {
        context_id: main.context_id,
        doc_id,
    }
}

// Nghiệm thu P-G28 ca 5: đổi Doc chính, hay Doc sang Chương khác ở máy kia thì vẫn khóa, có lý do,
// và lượt nhập giữ nguyên máy này.
#[test]
fn c05_moved_documents_stay_locked_with_a_reason() {
    let swap = "UPDATE chapter_docs SET role_code = CASE role_code
                    WHEN 'main' THEN 'translation' ELSE 'main' END
                WHERE chapter_id IN (SELECT chapter_id FROM chapter_docs WHERE position = 1)";
    let merge = "UPDATE chapter_docs SET position = 2, role_code = 'part', chapter_id =
                    (SELECT chapter_id FROM chapter_docs WHERE position = 1)
                 WHERE position = 0 AND chapter_id <>
                    (SELECT chapter_id FROM chapter_docs WHERE position = 1)";
    // Bản dịch là một mục riêng (P-G90 ca 7): đổi vai hai bài thì cả Chương lẫn bài nay là bản dịch đều bị khóa.
    for (change, locked_docs) in [(swap, 1), (merge, 0)] {
        let m = TwoMachines::prepared(2, |f, chapters| {
            add_translation(f, chapters);
        });
        m.rename(&m.laptop, m.chapters[0].0, TITLE);
        write(&m.laptop, m.chapters[0].1, "Viết thêm");
        sql(&m.laptop, change);
        let package = m.package();
        let items = m.preview(&package).items;
        let ids: Vec<_> = items.iter().map(|item| item.id).collect();
        let mut expected = vec![m.chapters[0].0];
        expected.extend((0..locked_docs).map(|_| m.chapters[0].1.doc_id.0));
        assert_eq!(ids, expected);
        for item in &items {
            assert_eq!(item.take_incoming_blocked.as_deref(), Some("doc_moved"));
        }
        let before = state(&m.home);
        assert!(!m.import(&package, &[]).is_empty());
        let keep: Vec<_> = ids.iter().map(|&id| (id, KEEP)).collect();
        assert_eq!(m.import(&package, &keep), [""; 0]);
        for &id in &ids {
            let error = m
                .home
                .import(&package, &CodecRegistry::default(), &[(id, TAKE)], false)
                .unwrap_err();
            assert_eq!(error.code, "conflict.state");
        }
        assert_eq!(state(&m.home), before);
    }
}

// Nghiệm thu P-G28 ca 6: bản thảo và bản dịch đổi tên thì nhận như Chương.
#[test]
fn c06_takes_the_titles_of_drafts_and_translations() {
    let mut docs = None;
    let m = TwoMachines::prepared(1, |f, chapters| {
        let translation = add_translation(f, chapters);
        let draft = Editor::new(f.vault.clone())
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: translation.context_id,
                volume_id: None,
                title: "Nháp".into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        docs = Some((translation, draft));
    });
    let (translation, draft) = docs.unwrap();
    let draft = DocTarget {
        context_id: translation.context_id,
        doc_id: draft,
    };
    write(&m.laptop, draft, "Nháp viết thêm");
    Editor::new(m.laptop.vault.clone())
        .ed_doc_rename(EdDocRenameReq {
            op_id: OpId::new(),
            context_id: draft.context_id,
            doc_id: draft.doc_id,
            title: TITLE.into(),
        })
        .unwrap();
    sql(
        &m.laptop,
        "UPDATE docs SET title = 'The folded letter' WHERE title = 'Letter'",
    );
    let package = m.package();
    let items = m.preview(&package).items;
    let mut ids = items.iter().map(|item| item.id).collect::<Vec<_>>();
    ids.sort_unstable();
    // Chỉ tên của bản dịch đổi nên mục để chọn là bản dịch, không phải Chương của nó (P-G90 ca 7).
    let mut expected = vec![translation.doc_id.0, draft.doc_id.0];
    expected.sort_unstable();
    assert_eq!(ids, expected);
    assert!(items.iter().all(|item| item.take_incoming_allowed));
    let take = ids.iter().map(|&id| (id, TAKE)).collect::<Vec<_>>();
    assert_eq!(m.import(&package, &take), [""; 0]);
    assert_eq!(doc_row(&m.home, draft.doc_id).0, TITLE);
    assert_eq!(words(&m.home, draft), "Nháp viết thêm");
    assert_eq!(doc_row(&m.home, translation.doc_id).0, "The folded letter");
    for doc in [draft, translation] {
        let events: i64 = m.home.read(|db| {
            db.query_row(
                "SELECT count(*) FROM core_events
                 WHERE event_kind = 'doc.renamed' AND object_id = ?1",
                [doc.doc_id.to_bytes()],
                |row| row.get(0),
            )
        });
        assert_eq!(events, 1);
    }
    m.assert_nothing_new(&package);
}

// Nghiệm thu P-G28 ca 8: chọn Nhận cho tất cả thì mục bị khóa giữ nguyên trọn vẹn và được kể lại.
#[test]
fn c08_taking_everything_leaves_locked_items_whole() {
    let m = TwoMachines::new(2);
    for (index, &(chapter, doc)) in m.chapters.iter().enumerate() {
        write(&m.laptop, doc, "Viết thêm");
        m.rename(&m.laptop, chapter, &format!("Tên {index}"));
    }
    let (locked, locked_doc) = m.chapters[1];
    m.laptop
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapters SET created_utc_ms = 1 WHERE chapter_id = ?1",
                [locked.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let head = m.home.read(|db| {
        db.query_row(
            "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
            [locked_doc.doc_id.to_bytes()],
            |row| row.get::<_, [u8; 16]>(0),
        )
    });
    let package = m.package();
    let items = m.preview(&package).items;
    assert_eq!(
        items
            .iter()
            .map(|item| (item.id, item.take_incoming_blocked.as_deref()))
            .collect::<Vec<_>>(),
        [(m.chapters[0].0, None), (locked, Some("chapter_structure"))]
    );
    let left = m.import(&package, &[(m.chapters[0].0, TAKE), (locked, TAKE)]);
    assert!(
        left.iter().any(|key| key.contains(&locked.to_string())),
        "{left:?}"
    );
    assert!(
        left.iter()
            .all(|key| !key.contains(&m.chapters[0].0.to_string())),
        "{left:?}"
    );
    assert_eq!(chapter_title(&m.home, m.chapters[0].0), "Tên 0");
    assert_eq!(chapter_title(&m.home, locked), "");
    let after = m.home.read(|db| {
        db.query_row(
            "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
            [locked_doc.doc_id.to_bytes()],
            |row| row.get::<_, [u8; 16]>(0),
        )
    });
    assert_eq!(after, head);
}

fn set_language(f: &Fixture, doc: DocTarget, tag: &str) {
    Editor::new(f.vault.clone())
        .ed_doc_language_set(
            EdDocLanguageSetReq {
                op_id: OpId::new(),
                context_id: doc.context_id,
                doc_id: doc.doc_id,
                language_tag: tag.into(),
            },
            &[],
        )
        .unwrap();
}

// Nghiệm thu P-G28 ca 9, 7: đổi ngôn ngữ ở một máy, viết thêm và đặt tên ở máy kia.
#[test]
fn c09_keeps_the_local_language_when_taking_text_and_title() {
    for at_home in [true, false] {
        let m = TwoMachines::new(1);
        let (chapter, doc) = m.chapters[0];
        set_language(if at_home { &m.home } else { &m.laptop }, doc, "en");
        let language = doc_row(&m.home, doc.doc_id).1;
        write(&m.laptop, doc, "Viết thêm");
        m.rename(&m.laptop, chapter, TITLE);
        let package = m.package();
        let item = m.only_item(&package);
        assert!(item.take_incoming_allowed);
        assert_eq!(item.kept_local, ["language"]);
        assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0]);
        assert_eq!(chapter_title(&m.home, chapter), TITLE);
        assert_eq!(words(&m.home, doc), "Viết thêm");
        assert_eq!(doc_row(&m.home, doc.doc_id).1, language);
        m.assert_nothing_new(&package);
    }
}

// Nghiệm thu P-G28 Bất biến 1, kề ca 9 (P-G24 ca 8): chỉ khác ngôn ngữ thì không khóa.
#[test]
fn a_language_change_alone_does_not_lock_the_chapter() {
    for choice in [KEEP, TAKE] {
        let m = TwoMachines::new(1);
        let (chapter, doc) = m.chapters[0];
        let package = m.package();
        set_language(&m.home, doc, "en");
        let item = m.only_item(&package);
        assert!(item.take_incoming_allowed);
        assert_eq!(item.kept_local, ["language"]);
        assert_eq!(m.import(&package, &[(chapter, choice)]), [""; 0]);
        assert_eq!(doc_row(&m.home, doc.doc_id).1, "en");
        m.assert_nothing_new(&package);
    }
}

// Nghiệm thu P-G28 Bất biến 1: nhãn tiến độ giữ như máy này khi nhận chữ và tên.
#[test]
fn labels_stay_local_when_taking_text_and_title() {
    let label = |f: &Fixture, (chapter, doc): (Uuid, DocTarget), stage: &str, now: i64| {
        f.vault
            .write(DbFile::Workspace, |tx| {
                confirm_progress(
                    tx,
                    &ConfirmProgress {
                        progress_id: None,
                        context_id: doc.context_id,
                        chapter_id: ChapterId(chapter),
                        language_tag: "vi",
                        stage_code: stage,
                        doc_id: None,
                        revision_id: None,
                        now,
                    },
                )
            })
            .unwrap();
    };
    let m = TwoMachines::prepared(1, |f, chapters| label(f, chapters[0], "writing", 20));
    let (chapter, doc) = m.chapters[0];
    write(&m.laptop, doc, "Viết thêm");
    m.rename(&m.laptop, chapter, TITLE);
    // Xác nhận lại cùng mốc thu hồi hàng cũ và thêm hàng mới; «Dự kiến» là một hàng mới hẳn.
    label(&m.laptop, m.chapters[0], "writing", 40);
    label(&m.laptop, m.chapters[0], "planned", 41);
    let labels = |f: &Fixture| {
        state(f)
            .into_iter()
            .filter(|row| row.starts_with("label"))
            .collect::<Vec<_>>()
    };
    let before = labels(&m.home);
    let package = m.package();
    assert!(m.only_item(&package).take_incoming_allowed);
    assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0]);
    assert_eq!(chapter_title(&m.home, chapter), TITLE);
    assert_eq!(labels(&m.home), before);
    m.assert_nothing_new(&package);
}

// Nghiệm thu P-G28 Bất biến 1, ca 7: máy kia tạo phiên bản hay chọn bản chính rồi đổi tên; nhận tên, bản chính
// giữ như máy này.
#[test]
fn the_main_version_stays_local_when_taking_a_title() {
    use lilikan_core::foundation::n4_versions::{VerCreateReq, ver_create};
    for (new_version, text) in [(true, false), (false, false), (true, true)] {
        let m = TwoMachines::new(1);
        let (chapter, doc) = m.chapters[0];
        let working = head(&m.laptop).0;
        if new_version {
            let req = VerCreateReq {
                op_id: OpId::new(),
                context_id: doc.context_id,
                doc_id: doc.doc_id,
                expected_rev: working,
                source_revision_id: None,
                label: None,
            };
            ver_create(&m.laptop.vault, req, 40).unwrap();
            if text {
                write(&m.laptop, doc, "Viết ở phiên bản mới");
            }
        } else {
            pin_main_version(&m.laptop, doc);
        }
        m.rename(&m.laptop, chapter, TITLE);
        let package = m.package();
        assert!(m.only_item(&package).take_incoming_allowed);
        let before = main_version(&m.home);
        assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0]);
        assert_eq!(chapter_title(&m.home, chapter), TITLE);
        assert_eq!(main_version(&m.home), before);
        if text {
            assert_eq!(words(&m.home, doc), "Viết ở phiên bản mới");
        }
        m.assert_nothing_new(&package);
    }
}

/// Chọn phiên bản đang viết làm bản chính, không theo tự động nữa.
fn pin_main_version(f: &Fixture, doc: DocTarget) {
    use lilikan_core::foundation::n4_versions::{VerSetMainReq, ver_set_main};
    let (working, version, _) = head(f);
    let req = VerSetMainReq {
        op_id: OpId::new(),
        context_id: doc.context_id,
        doc_id: doc.doc_id,
        expected_rev: working,
        version_id: Some(version),
    };
    ver_set_main(&f.vault, req, 40).unwrap();
}

fn main_version(f: &Fixture) -> (Vec<u8>, bool) {
    f.read(|db| {
        db.query_row(
            "SELECT main_version_id, main_auto FROM doc_heads",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    })
}

// Nghiệm thu P-G28 ca 7, Bất biến 1: hai máy khác bản chính mà máy kia viết thêm. Đã nhận chữ thì nhập lại
// cùng gói không hỏi về bản chính nữa, dù chọn bản chính ở máy nào, trước hay sau khi viết.
#[test]
fn taking_text_settles_a_different_main_version() {
    use lilikan_core::foundation::n4_versions::{VerCreateReq, ver_create};
    for at_home in [false, true] {
        for (new_version, pin_last) in [(false, false), (true, false), (true, true)] {
            for renamed in [true, false] {
                let case = format!("{at_home} {new_version} {pin_last} {renamed}");
                let m = TwoMachines::new(1);
                let (chapter, doc) = m.chapters[0];
                let pinned = if at_home { &m.home } else { &m.laptop };
                if !pin_last {
                    pin_main_version(pinned, doc);
                }
                if new_version {
                    let req = VerCreateReq {
                        op_id: OpId::new(),
                        context_id: doc.context_id,
                        doc_id: doc.doc_id,
                        expected_rev: head(&m.laptop).0,
                        source_revision_id: None,
                        label: None,
                    };
                    ver_create(&m.laptop.vault, req, 41).unwrap();
                }
                write(&m.laptop, doc, "Viết thêm");
                if pin_last {
                    pin_main_version(pinned, doc);
                }
                if renamed {
                    m.rename(&m.laptop, chapter, TITLE);
                }
                let package = m.package();
                assert!(m.only_item(&package).take_incoming_allowed, "{case}");
                let before = main_version(&m.home);
                assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0], "{case}");
                assert_eq!(words(&m.home, doc), "Viết thêm", "{case}");
                assert_eq!(main_version(&m.home), before, "{case}");
                m.assert_nothing_new(&package);
                // Chọn Nhận thêm lần nữa cũng không còn gì để làm.
                let settled = state(&m.home);
                assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0], "{case}");
                assert_eq!(state(&m.home), settled, "{case}");
            }
        }
    }
}

// Kề P-G28 ca 7: nhận chữ xong máy này mới chọn bản chính thì cũng không hỏi lại; viết chữ khác thì vẫn hỏi.
#[test]
fn pinning_the_main_version_after_taking_text_asks_nothing() {
    let m = TwoMachines::new(1);
    let (chapter, doc) = m.chapters[0];
    write(&m.laptop, doc, "Viết thêm");
    let package = m.package();
    assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0]);
    pin_main_version(&m.home, doc);
    m.assert_nothing_new(&package);
    write(&m.home, doc, "Sửa ở nhà");
    assert!(m.only_item(&package).take_incoming_allowed);
    assert!(!m.import(&package, &[]).is_empty());
}

// Kề P-G28 ca 3, 6: bản thảo đã thành Chương ở nhà. Chữ viết thêm vẫn nhận được; tên và vị trí theo Chương ở
// nhà, không ghi vào tên của Doc. Trước đây bản thảo trong Quyển mà không đổi chữ làm gãy cả lượt nhập.
#[test]
fn a_draft_that_became_a_chapter_at_home_takes_only_text() {
    use lilikan_core::foundation::n2_library::{LibDraftToChapterReq, lib_draft_to_chapter};
    for (in_volume, text) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut draft = None;
        let m = TwoMachines::prepared(1, |f, chapters| {
            let context_id = chapters[0].1.context_id;
            let volume_id = in_volume.then(|| {
                let story_id = f.read(|db| {
                    db.query_row("SELECT story_id FROM stories", [], |row| {
                        row.get(0).map(StoryId::from_bytes)
                    })
                });
                let op_id = OpId::new();
                lib_volume_create(&f.vault, LibVolumeCreateReq { op_id, story_id }, 30)
                    .unwrap()
                    .volume_id
            });
            let created = Editor::new(f.vault.clone())
                .ed_doc_create(EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id,
                    volume_id,
                    title: "Nháp".into(),
                    doc_kind: DocKind::Prose,
                    language_tag: "vi".into(),
                })
                .unwrap();
            let target = DocTarget {
                context_id,
                doc_id: created.doc_id,
            };
            write(f, target, "Chữ của nháp");
            draft = Some(target);
        });
        let draft = draft.unwrap();
        if text {
            write(&m.laptop, draft, "Viết thêm vào nháp");
        }
        let package = m.package();
        let req = LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id: draft.context_id,
            doc_id: draft.doc_id,
            volume_id: None,
            after_chapter_id: None,
        };
        lib_draft_to_chapter(&m.home.vault, req, 70).unwrap();
        let item = m.only_item(&package);
        assert_eq!(
            (item.id, item.kept_local),
            (draft.doc_id.0, vec!["placement".into()])
        );
        assert_eq!(
            item.take_incoming_blocked.as_deref(),
            (!text).then_some("chapter_structure")
        );
        let before = state(&m.home);
        assert!(!m.import(&package, &[]).is_empty());
        assert_eq!(m.import(&package, &[(item.id, KEEP)]), [""; 0]);
        assert_eq!(state(&m.home), before);
        if text {
            assert_eq!(m.import(&package, &[(item.id, TAKE)]), [""; 0]);
            assert_eq!(words(&m.home, draft), "Viết thêm vào nháp");
            assert_eq!(doc_row(&m.home, draft.doc_id).0, "");
            assert_eq!(chapter_title(&m.home, m.chapters[0].0), "");
        }
        m.assert_nothing_new(&package);
    }
}

// Nghiệm thu P-G28 Bất biến 1, ca 7 (Quyết định TL 31/12, câu 2): Chương trong gói chưa đặt tên mà ở nhà đã đặt.
// Tên trống không phải một lựa chọn: nhận chữ, giữ tên ở nhà; chỉ khác có vậy thì không có gì để hỏi.
#[test]
fn an_untitled_chapter_in_the_package_keeps_the_local_title() {
    // `cleared`: Chương đã có tên từ đầu, máy kia xóa đi.
    for (text, cleared) in [(true, false), (false, false), (true, true), (false, true)] {
        let case = format!("{text} {cleared}");
        let m = if cleared {
            TwoMachines::prepared(1, |f, chapters| {
                sql(f, "UPDATE chapters SET title = 'Tên ở nhà'");
                assert_eq!(chapter_title(f, chapters[0].0), "Tên ở nhà");
            })
        } else {
            TwoMachines::new(1)
        };
        let (chapter, doc) = m.chapters[0];
        if cleared {
            m.rename(&m.laptop, chapter, "");
        } else {
            m.rename(&m.home, chapter, "Tên ở nhà");
        }
        if text {
            write(&m.laptop, doc, "Viết thêm");
        }
        let package = m.package();
        if text {
            let item = m.only_item(&package);
            assert!(item.take_incoming_allowed, "{case}");
            assert_eq!(item.kept_local, [""; 0], "{case}");
            // Chưa chọn thì chỉ kể phần chữ, không kể tên.
            let left = m.import(&package, &[]);
            assert!(!left.is_empty(), "{case}");
            assert!(
                left.iter().all(|key| !key.starts_with("chapter:")),
                "{case} {left:?}"
            );
            assert_eq!(m.import(&package, &[(chapter, TAKE)]), [""; 0], "{case}");
            assert_eq!(words(&m.home, doc), "Viết thêm", "{case}");
        }
        assert_eq!(chapter_title(&m.home, chapter), "Tên ở nhà", "{case}");
        m.assert_nothing_new(&package);
        assert_eq!(chapter_title(&m.home, chapter), "Tên ở nhà", "{case}");
    }
}

// Kề ca trên, ca 3: gói chưa có tên và chỉ khác chỗ đứng thì mục khóa như Chương chỉ dời chỗ, không mở ra vì tên.
#[test]
fn an_untitled_moved_chapter_stays_locked() {
    let m = TwoMachines::new(2);
    let (chapter, _) = m.chapters[1];
    m.move_chapter(&m.laptop, 1, None, Some(m.chapters[0].0));
    m.rename(&m.home, chapter, "Tên ở nhà");
    let package = m.package();
    let item = m.only_item(&package);
    assert_eq!(
        item.take_incoming_blocked.as_deref(),
        Some("chapter_structure")
    );
    assert_eq!(item.kept_local, ["placement"]);
    let before = state(&m.home);
    assert_eq!(m.import(&package, &[(chapter, TAKE)]).len(), 1);
    assert_eq!(state(&m.home), before);
}

// Kề ca trên, ca 6, 9: bản thảo chưa đặt tên trong gói. Tên nằm cùng hàng với ngôn ngữ nên thử cả hai.
#[test]
fn an_untitled_draft_in_the_package_keeps_the_local_title() {
    for (text, language) in [(true, false), (false, false), (true, true), (false, true)] {
        let case = format!("{text} {language}");
        let mut draft = None;
        let m = TwoMachines::prepared(1, |f, chapters| {
            let context_id = chapters[0].1.context_id;
            let created = Editor::new(f.vault.clone())
                .ed_doc_create(EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id,
                    volume_id: None,
                    title: String::new(),
                    doc_kind: DocKind::Prose,
                    language_tag: "vi".into(),
                })
                .unwrap();
            let target = DocTarget {
                context_id,
                doc_id: created.doc_id,
            };
            write(f, target, "Chữ của nháp");
            draft = Some(target);
        });
        let draft = draft.unwrap();
        Editor::new(m.home.vault.clone())
            .ed_doc_rename(EdDocRenameReq {
                op_id: OpId::new(),
                context_id: draft.context_id,
                doc_id: draft.doc_id,
                title: "Tên ở nhà".into(),
            })
            .unwrap();
        if language {
            set_language(&m.home, draft, "en");
        }
        if text {
            write(&m.laptop, draft, "Nháp viết thêm");
        }
        let package = m.package();
        let row = doc_row(&m.home, draft.doc_id);
        assert_eq!(row.0, "Tên ở nhà");
        if text || language {
            let item = m.only_item(&package);
            assert_eq!(item.id, draft.doc_id.0, "{case}");
            assert!(item.take_incoming_allowed, "{case}");
            let kept: &[&str] = if language { &["language"] } else { &[] };
            assert_eq!(item.kept_local, kept, "{case}");
            assert_eq!(m.import(&package, &[(item.id, TAKE)]), [""; 0], "{case}");
        }
        if text {
            assert_eq!(words(&m.home, draft), "Nháp viết thêm", "{case}");
        }
        m.assert_nothing_new(&package);
        assert_eq!(doc_row(&m.home, draft.doc_id), row, "{case}");
    }
}

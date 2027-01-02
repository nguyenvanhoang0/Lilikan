//! Nghiệm thu P-A62: 18 ca Bảng ca và ca hồi quy thứ tự so (TL mục 4).
use super::*;
use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
use crate::foundation::{
    n1_vault::import::{vault_import_preview, vault_import_with_cancel},
    n3_editor::{
        DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
        anchor::{AnchorRange, Boundary},
    },
};
use crate::modules::m04_tl::parts::{PartKey, Problem, Role, relink, report, unlink};
use std::num::NonZeroUsize;
use std::sync::atomic::AtomicBool;

mod taken;

const PANE: &str = "main";
const BASE: &str = "Hạnh đặt kiếm xuống bàn.";
const INSERTED: &str = "Sáng ấy, Hạnh đặt kiếm xuống bàn.";
/// Xóa hết chữ của cảnh; đoạn còn lại có chữ khác để gắn tay.
const LOST_EDIT: &[(&str, &str)] = &[("p0", "Mở đầu."), ("p1", "Hạnh xuống bàn đặt bút.")];
/// Cắt đoạn của cảnh rồi dán hai lần.
const AMBIGUOUS_EDIT: &[(&str, &str)] = &[("p0", "Mở đầu."), ("p8", BASE), ("p9", BASE)];

fn doc_json(paragraphs: &[(&str, &str)]) -> Value {
    json!({
        "type": "doc",
        "content": paragraphs.iter().map(|(id, text)| json!({
            "type": "paragraph",
            "attrs": { "id": id },
            "content": [{ "type": "text", "text": text }]
        })).collect::<Vec<_>>()
    })
}

fn para_range(rev: Uuid, para: &str, start: i64, end: i64) -> AnchorRange {
    AnchorRange {
        revision_id: rev,
        start: Boundary {
            paragraph_id: para.into(),
            offset: start,
        },
        end: Boundary {
            paragraph_id: para.into(),
            offset: end,
        },
    }
}

fn make_editor(vault: &Vault) -> Editor {
    Editor::new_with_anchor_hooks(vault.clone(), vec![Box::new(TimelineAnchorSave)])
}

fn save_text(editor: &Editor, target: DocTarget, paragraphs: &[(&str, &str)]) -> Uuid {
    let token = editor.acquire_edit_rights(target, PANE).unwrap();
    let open = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap();
    let rev = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.into(),
            edit_token: token,
            expected_rev: open.revision_id,
            save_kind: SaveKind::Manual,
            content: doc_json(paragraphs),
        })
        .unwrap()
        .revision_id;
    editor.release_edit_rights(token).unwrap();
    rev
}

fn place_in_chapter(c: &Case, chapter: Uuid, doc_id: Uuid) {
    c.write(|tx| {
        tx.execute(
            "DELETE FROM doc_placements WHERE context_id=?1 AND doc_id=?2",
            params![c.f.context.to_bytes(), doc_id.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO chapter_docs(context_id, chapter_id, doc_id, role_code)
             VALUES(?1, ?2, ?3, 'part')",
            params![
                c.f.context.to_bytes(),
                chapter.as_bytes(),
                doc_id.as_bytes()
            ],
        )?;
        Ok(())
    });
}

fn create_prose_doc(editor: &Editor, context_id: ContextId, text: &str) -> (DocTarget, Uuid) {
    let doc_id = editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "Chương 1".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let target = DocTarget { doc_id, context_id };
    let rev = save_text(editor, target, &[("p1", text)]);
    (target, rev)
}

struct Setup {
    c: Case,
    chapter: Uuid,
    target: DocTarget,
    scene: Uuid,
    part: Uuid,
    anchor_a: Uuid,
    anchor_b: Uuid,
    mention: Option<Uuid>,
    package: PathBuf,
    dest: Vault,
    dest_editor: Editor,
}

impl Setup {
    fn new(with_scene_mention: bool, with_open_issue: bool, chapter_mention_only: bool) -> Self {
        Self::new_with_scope(
            false,
            with_scene_mention,
            with_open_issue,
            chapter_mention_only,
        )
    }

    fn new_with_scope(
        is_library: bool,
        with_scene_mention: bool,
        with_open_issue: bool,
        chapter_mention_only: bool,
    ) -> Self {
        let c = Case::new();
        let chapter = c.f.chapter(None).0;
        let editor = make_editor(&c.f.vault);
        let doc_id = editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: c.f.context,
                volume_id: None,
                title: "Chương 1".into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        let target = DocTarget {
            doc_id,
            context_id: c.f.context,
        };
        let rev = save_text(&editor, target, &[("p0", "Mở đầu."), ("p1", BASE)]);
        place_in_chapter(&c, chapter, target.doc_id.0);
        let scene = c.f.scene(c.key, "Cảnh kiểm");
        let part = Uuid::new_v4();
        // UTF-16: "Hạnh " = 5, "đặt kiếm" = 8 (5..13), p0 "Mở đầu." = 0..7
        let (anchor_a, anchor_b, mention) = c.write(|tx| {
            let a = anchor::create(
                tx,
                target,
                "scene_prose",
                "m04_tl",
                &para_range(rev, "p1", 5, 13),
                NOW,
            )?;
            let b = anchor::create(
                tx,
                target,
                "outline",
                "m04_tl",
                &para_range(rev, "p0", 0, 7),
                NOW,
            )?;
            if !chapter_mention_only {
                tx.execute(
                    "INSERT INTO tl_scene_parts(context_id, scene_part_id, scene_id, part_order,
                     description, prose_anchor_id, prose_binding_no, outline_anchor_id,
                     outline_binding_no) VALUES(?1, ?2, ?3, 1, 'd', ?4, 1, ?5, 1)",
                    params![
                        c.f.context.to_bytes(),
                        part.as_bytes(),
                        scene.as_bytes(),
                        a.as_bytes(),
                        b.as_bytes()
                    ],
                )?;
                if with_open_issue {
                    report(
                        tx,
                        PartKey {
                            context_id: c.f.context,
                            part_id: part,
                        },
                        Role::Prose,
                        Problem::Lost,
                        NOW,
                    )?;
                }
            }
            let mention = if chapter_mention_only {
                let mid = Uuid::new_v4();
                tx.execute(
                    "INSERT INTO tl_mentions(mention_id, context_id, subject_id, subject_kind,
                     mention_code, chapter_id, anchor_id, binding_no)
                     VALUES(?1, ?2, ?3, 'tl_scene', 'present', ?4, ?5, 1)",
                    params![
                        mid.as_bytes(),
                        c.f.context.to_bytes(),
                        scene.as_bytes(),
                        chapter.as_bytes(),
                        a.as_bytes()
                    ],
                )?;
                Some(mid)
            } else if with_scene_mention {
                let mid = Uuid::new_v4();
                tx.execute(
                    "INSERT INTO tl_mentions(mention_id, context_id, subject_id, subject_kind,
                     mention_code, scene_id, scene_part_id, anchor_id, binding_no)
                     VALUES(?1, ?2, ?3, 'tl_scene', 'present', ?3, ?4, ?5, 1)",
                    params![
                        mid.as_bytes(),
                        c.f.context.to_bytes(),
                        scene.as_bytes(),
                        part.as_bytes(),
                        a.as_bytes()
                    ],
                )?;
                Some(mid)
            } else {
                None
            };
            Ok((a, b, mention))
        });
        let package = if is_library {
            let mut codecs = CodecRegistry::default();
            codecs.register(&TimelineCodec).unwrap();
            capture_package(
                &c.f.vault,
                &CaptureRequest {
                    destination: &c.dir.0,
                    job_id: Uuid::new_v4(),
                    scope: PackageScope::Library,
                    history: HistoryPolicy::Full,
                    policy_version: 1,
                    config_version: 1,
                },
                &codecs,
                || false,
            )
            .unwrap()
            .directory
        } else {
            c.package()
        };
        let dest = if is_library {
            let vault_id: Uuid =
                c.f.vault
                    .read(DbFile::Workspace, |db| {
                        Ok(Uuid::from_bytes(db.query_row(
                            "SELECT vault_id FROM vault_info WHERE singleton = 1",
                            [],
                            |r| r.get(0),
                        )?))
                    })
                    .unwrap();
            let folder = c.dir.0.join(Uuid::new_v4().to_string());
            fs::create_dir(&folder).unwrap();
            let dest = Destination(folder.join("workspace"), vault_id);
            vault_backup_restore(
                &RestoreVaultRequest {
                    job_id: Uuid::new_v4(),
                    package_directory: &package,
                    vault_folder: &folder,
                    staging_root: &c.dir.0.join(Uuid::new_v4().to_string()),
                },
                &readers(),
                &dest,
            )
            .unwrap();
            Vault::open(&dest.0).unwrap()
        } else {
            c.restore(&package).unwrap()
        };
        let dest_editor = make_editor(&dest);
        Self {
            c,
            chapter,
            target,
            scene,
            part,
            anchor_a,
            anchor_b,
            mention,
            package,
            dest,
            dest_editor,
        }
    }

    fn part_key(&self) -> PartKey {
        PartKey {
            context_id: self.c.f.context,
            part_id: self.part,
        }
    }

    fn save(&self, paragraphs: &[(&str, &str)]) -> Uuid {
        save_text(&self.dest_editor, self.target, paragraphs)
    }

    fn decisions(&self, explicit: bool) -> [(Uuid, ImportDecision); 1] {
        [(
            if explicit {
                self.target.doc_id.0
            } else {
                self.chapter
            },
            ImportDecision::KeepLocal,
        )]
    }

    fn preview(&self) -> crate::foundation::n1_vault::import::ImportPreview {
        let mut codecs = CodecRegistry::default();
        codecs.register(&TimelineCodec).unwrap();
        vault_import_preview(&self.dest, &self.package, &codecs, &readers()).unwrap()
    }
}

fn snapshot(v: &Vault) -> Vec<(String, Vec<Vec<String>>)> {
    let tables = [
        "tl_timelines",
        "tl_scene_types",
        "tl_lanes",
        "tl_arcs",
        "tl_scenes",
        "tl_arc_members",
        "tl_scene_parts",
        "tl_mentions",
        "tl_anchor_issues",
        "anchor_revisions",
        "review_queue",
    ];
    v.read(DbFile::Workspace, |db| {
        let mut out = Vec::new();
        for table in tables {
            let mut stmt = db.prepare(&format!("SELECT * FROM {table}"))?;
            let cols = stmt.column_count();
            let mut rows = stmt
                .query_map([], |r| {
                    (0..cols)
                        .map(|i| Ok(format!("{:?}", r.get::<_, rusqlite::types::Value>(i)?)))
                        .collect::<rusqlite::Result<Vec<_>>>()
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows.sort();
            out.push((table.to_owned(), rows));
        }
        Ok(out)
    })
    .unwrap()
}

fn assert_keep_unchanged(s: &Setup, explicit: bool) {
    let before = snapshot(&s.dest);
    import(&s.dest, &s.package, &s.decisions(explicit));
    assert_eq!(snapshot(&s.dest), before, "explicit={explicit}");
}

fn assert_conflict_unchanged(s: &Setup, explicit: bool) {
    let before = snapshot(&s.dest);
    let err =
        round_one::apply(&s.dest, &s.package, Uuid::new_v4(), &s.decisions(explicit)).unwrap_err();
    assert_eq!(err.code, "conflict.state", "explicit={explicit}: {err:?}");
    assert_eq!(snapshot(&s.dest), before, "explicit={explicit}");
}

// Ca 1: chèn chữ trước vùng neo, neo sang lần gắn 2 (cả gói Truyện và gói Thư viện).
#[test]
fn case_01_insert_before_anchor() {
    for is_library in [false, true] {
        for explicit in [false, true] {
            let s = Setup::new_with_scope(is_library, false, false, false);
            s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
            assert_eq!(
                count(
                    &s.dest,
                    "SELECT prose_binding_no FROM tl_scene_parts LIMIT 1"
                ),
                2
            );
            assert_keep_unchanged(&s, explicit);
        }
    }
}

// Ca 2: xóa hết chữ của vùng (lost) và dán hai lần (ambiguous), kèm gói Thư viện và kiểm việc dư khác vai không được bỏ qua.
#[test]
fn case_02_lost_and_ambiguous() {
    for is_library in [false, true] {
        for (explicit, edit, code) in [
            (false, LOST_EDIT, "lost"),
            (true, LOST_EDIT, "lost"),
            (false, AMBIGUOUS_EDIT, "ambiguous"),
            (true, AMBIGUOUS_EDIT, "ambiguous"),
        ] {
            let s = Setup::new_with_scope(is_library, false, false, false);
            s.save(edit);
            let actual: String = s
                .dest
                .read(DbFile::Workspace, |db| {
                    Ok(db.query_row("SELECT issue_code FROM tl_anchor_issues", [], |r| r.get(0))?)
                })
                .unwrap();
            assert_eq!(actual, code, "is_library={is_library} explicit={explicit}");
            assert_keep_unchanged(&s, explicit);
        }
    }
    // Phần có hai vai ở hai Doc, chỉ giữ một Doc: việc dư của vai ở Doc không giữ vẫn xung đột.
    let c = Case::new();
    let chapter = c.f.chapter(None).0;
    let editor = make_editor(&c.f.vault);
    let (doc_kept, rev_kept) = create_prose_doc(&editor, c.f.context, BASE);
    let (doc_other, rev_other) = create_prose_doc(&editor, c.f.context, BASE);
    place_in_chapter(&c, chapter, doc_kept.doc_id.0);
    place_in_chapter(&c, chapter, doc_other.doc_id.0);
    let scene = c.f.scene(c.key, "Hai Doc");
    let part = Uuid::new_v4();
    c.write(|tx| {
        let a = anchor::create(
            tx,
            doc_kept,
            "scene_prose",
            "m04_tl",
            &para_range(rev_kept, "p1", 5, 13),
            NOW,
        )?;
        let b = anchor::create(
            tx,
            doc_other,
            "outline",
            "m04_tl",
            &para_range(rev_other, "p1", 5, 13),
            NOW,
        )?;
        tx.execute(
            "INSERT INTO tl_scene_parts(context_id, scene_part_id, scene_id, part_order,
             prose_anchor_id, prose_binding_no, outline_anchor_id, outline_binding_no)
             VALUES(?1, ?2, ?3, 1, ?4, 1, ?5, 1)",
            params![
                c.f.context.to_bytes(),
                part.as_bytes(),
                scene.as_bytes(),
                a.as_bytes(),
                b.as_bytes()
            ],
        )?;
        Ok(())
    });
    let package = c.package();
    let dest = c.restore(&package).unwrap();
    let dest_editor = make_editor(&dest);
    save_text(
        &dest_editor,
        doc_kept,
        &[("p0", "Mở đầu."), ("p1", INSERTED)],
    );
    dest.write(DbFile::Workspace, |tx| {
        report(
            tx,
            PartKey {
                context_id: c.f.context,
                part_id: part,
            },
            Role::Outline,
            Problem::Lost,
            NOW,
        )?;
        Ok(())
    })
    .unwrap();
    let err = round_one::apply(
        &dest,
        &package,
        Uuid::new_v4(),
        &[(doc_kept.doc_id.0, ImportDecision::KeepLocal)],
    )
    .unwrap_err();
    assert_eq!(err.code, "conflict.state");
}

// Ca 3: xóa cả đoạn chữ chứa neo.
#[test]
fn case_03_delete_paragraph() {
    for explicit in [false, true] {
        let s = Setup::new(false, false, false);
        s.save(&[("p0", "Mở đầu."), ("p2", "Đoạn khác.")]);
        assert_eq!(
            count(
                &s.dest,
                "SELECT count(*) FROM tl_anchor_issues WHERE issue_code='lost'"
            ),
            1
        );
        assert_keep_unchanged(&s, explicit);
    }
}

// Ca 4: ca 1–3 kèm hàng Có mặt cùng neo, và biến thể dời Có mặt sang lần gắn 2.
#[test]
fn case_04_scene_mention_with_cases_1_to_3() {
    for explicit in [false, true] {
        let inserted: &[_] = &[("p0", "Mở đầu."), ("p1", INSERTED)];
        let removed: &[_] = &[("p0", "Mở đầu."), ("p2", "Đoạn khác.")];
        for (edit, bump_mention) in [
            (inserted, false),
            (inserted, true),
            (LOST_EDIT, false),
            (AMBIGUOUS_EDIT, false),
            (removed, false),
        ] {
            let s = Setup::new(true, false, false);
            s.save(edit);
            if bump_mention {
                s.dest
                    .write(DbFile::Workspace, |tx| {
                        tx.execute(
                            "UPDATE tl_mentions SET binding_no=2 WHERE mention_id=?1",
                            [s.mention.unwrap().as_bytes()],
                        )?;
                        Ok(())
                    })
                    .unwrap();
            }
            assert_keep_unchanged(&s, explicit);
        }
    }
}

// Ca 5: hàng Có mặt gắn thẳng Chương, cảnh không có Phần neo vào Doc này, Truyện chưa có quyết định.
#[test]
fn case_05_chapter_mention_reaches_child_groups() {
    for explicit in [false, true] {
        let s = Setup::new(false, false, true);
        let rev = s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
        s.dest
            .write(DbFile::Workspace, |tx| {
                anchor::relink(
                    tx,
                    s.anchor_a,
                    "m04_tl",
                    &para_range(rev, "p1", 14, 22),
                    anchor::Attachment::Relinked,
                    NOW,
                )?;
                tx.execute(
                    "UPDATE tl_mentions SET binding_no=2 WHERE mention_id=?1",
                    [s.mention.unwrap().as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        assert_keep_unchanged(&s, explicit);
    }
}

// Ca 6: hồi quy — đổi Phần hoặc Có mặt sang neo khác vẫn conflict.state.
#[test]
fn case_06_repoint_to_other_anchor() {
    for explicit in [false, true] {
        for is_mention in [false, true] {
            let s = Setup::new(is_mention, false, false);
            s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
            s.dest
                .write(DbFile::Workspace, |tx| {
                    if is_mention {
                        tx.execute(
                            "UPDATE tl_mentions SET anchor_id=?1, binding_no=1 WHERE mention_id=?2",
                            params![s.anchor_b.as_bytes(), s.mention.unwrap().as_bytes()],
                        )?;
                    } else {
                        tx.execute(
                            "UPDATE tl_scene_parts SET prose_anchor_id=?1, prose_binding_no=1
                             WHERE scene_part_id=?2",
                            params![s.anchor_b.as_bytes(), s.part.as_bytes()],
                        )?;
                    }
                    Ok(())
                })
                .unwrap();
            assert_conflict_unchanged(&s, explicit);
        }
    }
}

// Ca 7: hồi quy — bỏ neo khi máy còn lần gắn dùng được vẫn conflict.state.
#[test]
fn case_07_unlink_with_live_revision() {
    for explicit in [false, true] {
        for is_mention in [false, true] {
            let s = Setup::new(is_mention, false, false);
            s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
            s.dest
                .write(DbFile::Workspace, |tx| {
                    if is_mention {
                        tx.execute(
                            "UPDATE tl_mentions SET anchor_id=NULL, binding_no=NULL
                             WHERE mention_id=?1",
                            [s.mention.unwrap().as_bytes()],
                        )?;
                    } else {
                        unlink(tx, s.part_key(), Role::Prose, NOW)?;
                    }
                    Ok(())
                })
                .unwrap();
            assert_conflict_unchanged(&s, explicit);
        }
    }
}

// Ca 8: hồi quy — đổi thêm tên cảnh, chủ thể hoặc loại Có mặt vẫn conflict.state.
#[test]
fn case_08_real_edit_alongside_insert() {
    for explicit in [false, true] {
        for edit in ["title", "subject", "kind"] {
            let s = Setup::new(true, false, false);
            s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
            s.dest
                .write(DbFile::Workspace, |tx| {
                    match edit {
                        "title" => tx.execute(
                            "UPDATE tl_scenes SET title='Sửa tên' WHERE scene_id=?1",
                            [s.scene.as_bytes()],
                        )?,
                        "subject" => tx.execute(
                            "UPDATE tl_mentions SET subject_id=?1 WHERE mention_id=?2",
                            params![s.c.scene.as_bytes(), s.mention.unwrap().as_bytes()],
                        )?,
                        _ => tx.execute(
                            "UPDATE tl_mentions SET mention_code='mentioned' WHERE mention_id=?1",
                            [s.mention.unwrap().as_bytes()],
                        )?,
                    };
                    Ok(())
                })
                .unwrap();
            assert_conflict_unchanged(&s, explicit);
        }
    }
}

// Ca 9: không còn lần gắn dùng được, cảnh trống neo, việc đã xóa hoặc trỏ cảnh khác.
#[test]
fn case_09_no_live_revision_empty_without_trace() {
    for explicit in [false, true] {
        for delete_review in [false, true] {
            let s = Setup::new(true, false, false);
            s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
            s.dest
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "UPDATE anchor_revisions SET attachment_code='lost' WHERE anchor_id=?1",
                        [s.anchor_a.as_bytes()],
                    )?;
                    tx.execute(
                        "UPDATE tl_scene_parts SET prose_anchor_id=NULL, prose_binding_no=NULL
                         WHERE scene_part_id=?1",
                        [s.part.as_bytes()],
                    )?;
                    tx.execute(
                        "UPDATE tl_mentions SET anchor_id=NULL, binding_no=NULL
                         WHERE mention_id=?1",
                        [s.mention.unwrap().as_bytes()],
                    )?;
                    if delete_review {
                        tx.execute("DELETE FROM review_queue", [])?;
                    } else {
                        tx.execute(
                            "UPDATE review_queue SET target_id=?1",
                            [s.c.scene.as_bytes()],
                        )?;
                    }
                    Ok(())
                })
                .unwrap();
            assert_keep_unchanged(&s, explicit);
        }
    }
}

// Ca 10: hồi quy — Lấy bản gói giữ xung đột như trước.
#[test]
fn case_10_take_incoming() {
    let s = Setup::new(false, false, false);
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    let err = round_one::apply(
        &s.dest,
        &s.package,
        Uuid::new_v4(),
        &[(s.target.doc_id.0, ImportDecision::TakeIncoming)],
    )
    .unwrap_err();
    assert_eq!(err.code, "conflict.state");
}

// Ca 11: hồi quy — chỉ gắn lại neo ở máy, không sửa chữ Doc.
#[test]
fn case_11_relink_without_doc_edit() {
    let s = Setup::new(false, false, false);
    let rev: Uuid = s
        .dest
        .read(DbFile::Workspace, |db| {
            Ok(Uuid::from_bytes(db.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE doc_id=?1",
                [s.target.doc_id.0.as_bytes()],
                |r| r.get(0),
            )?))
        })
        .unwrap();
    s.dest
        .write(DbFile::Workspace, |tx| {
            relink(
                tx,
                s.part_key(),
                Role::Prose,
                &para_range(rev, "p1", 0, 4),
                NOW,
            )?;
            Ok(())
        })
        .unwrap();
    assert_conflict_unchanged(&s, true);
}

// Ca 12: ngắt sau lô lõi bền, chạy lại cùng job_id, kiểm dòng hiển thị, việc và biên nhận.
#[test]
fn case_12_interrupt_after_core_batch_and_resume() {
    let s = Setup::new(false, false, false);
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    let before = snapshot(&s.dest);
    let job = Uuid::new_v4();
    let r = readers();
    let staged = stage_import_package(&s.dest, &s.package, job, &r).unwrap();
    let req = ImportRequest {
        decisions: s.decisions(true).into_iter().collect(),
        allow_partial: false,
    };
    let point = "import.after_batch_commit";
    let hit = NonZeroUsize::new(1).unwrap();
    let (res, _) = with_breakpoints(&[(point, hit)], || {
        vault_import_with_cancel(&s.dest, staged, &r, &req, &AtomicBool::new(false))
    })
    .unwrap();
    assert!(is_breakpoint(&res.unwrap_err(), point));
    let durable_count: i64 = s
        .dest
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM op_item_results WHERE job_id=?1",
                [job.as_bytes()],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert!(
        durable_count > 0,
        "expected durable core batch receipts before resume, got {durable_count}"
    );
    let staged_resume = stage_import_package(&s.dest, &s.package, job, &r).unwrap();
    let first = vault_import(&s.dest, staged_resume, &r, &req).unwrap();
    assert_eq!(snapshot(&s.dest), before);
    let receipts = s
        .dest
        .read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare(
                "SELECT item_key, result FROM op_item_results WHERE job_id=?1 ORDER BY item_key",
            )?;
            Ok(stmt
                .query_map([job.as_bytes()], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?)
        })
        .unwrap();
    assert!(!receipts.is_empty());
    let uninterrupted_job = Uuid::new_v4();
    let uninterrupted_staged =
        stage_import_package(&s.dest, &s.package, uninterrupted_job, &r).unwrap();
    let second = vault_import(&s.dest, uninterrupted_staged, &r, &req).unwrap();
    assert_eq!(first.status, second.status);
    let uninterrupted_receipts = s
        .dest
        .read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare(
                "SELECT item_key, result FROM op_item_results WHERE job_id=?1 ORDER BY item_key",
            )?;
            Ok(stmt
                .query_map([uninterrupted_job.as_bytes()], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?)
        })
        .unwrap();
    assert_eq!(receipts, uninterrupted_receipts);
    assert_eq!(snapshot(&s.dest), before);
}

// Ca 13: xem trước ở ca 1 có xung đột kèm ID Doc ở settled_by_keeping.
#[test]
fn case_13_preview_case_1() {
    let s = Setup::new(false, false, false);
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    let before = snapshot(&s.dest);
    let preview = s.preview();
    // Nghiệm thu P-A64 ca 12.
    let scene = preview.items.iter().find(|i| i.id == s.scene).unwrap();
    assert_eq!(scene.settled_by_keeping, [s.target.doc_id.0]);
    assert!(
        preview
            .items
            .iter()
            .any(|i| i.kind == "chapter" && i.take_incoming_allowed)
    );
    let entry = preview
        .matches
        .iter()
        .find(|m| m.id == s.scene)
        .expect("scene match");
    assert_eq!(
        entry.conflict.as_ref().map(|e| e.code.as_str()),
        Some("conflict.state")
    );
    assert_eq!(entry.settled_by_keeping, vec![s.target.doc_id.0]);
    assert_eq!(snapshot(&s.dest), before);
}

// Ca 14: xem trước ở ca 8 có xung đột và settled_by_keeping trống.
#[test]
fn case_14_preview_case_8() {
    let s = Setup::new(false, false, false);
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    s.dest
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE tl_scenes SET title='Sửa tên' WHERE scene_id=?1",
                [s.scene.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let before = snapshot(&s.dest);
    let preview = s.preview();
    let entry = preview
        .matches
        .iter()
        .find(|m| m.id == s.scene)
        .expect("scene match");
    assert_eq!(
        entry.conflict.as_ref().map(|e| e.code.as_str()),
        Some("conflict.state")
    );
    assert!(entry.settled_by_keeping.is_empty());
    assert_eq!(snapshot(&s.dest), before);
}

// Ca 15 (TL mục 2): sửa thẳng từ lần 1 thành mất neo, rồi tác giả gắn lại tay cùng neo.
#[test]
fn case_15_lost_then_manual_relink_same_anchor() {
    for explicit in [false, true] {
        let s = Setup::new(false, false, false);
        let rev = s.save(LOST_EDIT);
        s.dest
            .write(DbFile::Workspace, |tx| {
                relink(
                    tx,
                    s.part_key(),
                    Role::Prose,
                    &para_range(rev, "p1", 15, 22),
                    NOW,
                )?;
                Ok(())
            })
            .unwrap();
        assert_keep_unchanged(&s, explicit);
    }
}

// Ca 16: hồi quy — neo mất thẳng từ lần 1 (lần 1 vẫn khác 'lost'), rồi tác giả gỡ neo.
#[test]
fn case_16_lost_then_unlink() {
    for explicit in [false, true] {
        let s = Setup::new(false, false, false);
        s.save(LOST_EDIT);
        s.dest
            .write(DbFile::Workspace, |tx| {
                unlink(tx, s.part_key(), Role::Prose, NOW)?;
                Ok(())
            })
            .unwrap();
        assert_conflict_unchanged(&s, explicit);
    }
}

// Ca 17: gói có việc Cần gắn lại đang mở, máy gắn lại xong rồi sửa Doc.
#[test]
fn case_17_packaged_open_issue_resolved_then_doc_edited() {
    for explicit in [false, true] {
        let s = Setup::new(false, true, false);
        let rev_base: Uuid = s
            .dest
            .read(DbFile::Workspace, |db| {
                Ok(Uuid::from_bytes(db.query_row(
                    "SELECT working_revision_id FROM doc_heads WHERE doc_id=?1",
                    [s.target.doc_id.0.as_bytes()],
                    |r| r.get(0),
                )?))
            })
            .unwrap();
        s.dest
            .write(DbFile::Workspace, |tx| {
                relink(
                    tx,
                    s.part_key(),
                    Role::Prose,
                    &para_range(rev_base, "p1", 5, 13),
                    NOW + 10,
                )?;
                Ok(())
            })
            .unwrap();
        s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
        assert_keep_unchanged(&s, explicit);
    }
    // Chỉ bỏ qua resolution_code và resolved_utc_ms; đổi issue_code vẫn xung đột.
    let s = Setup::new(false, true, false);
    s.dest
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE tl_anchor_issues SET issue_code='ambiguous'", [])?;
            Ok(())
        })
        .unwrap();
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    assert_conflict_unchanged(&s, true);
}

// Ca 18: hồi quy — sau ca 9 (còn dấu vết review_queue), xem trước khi chưa chọn quyết định không xung đột.
#[test]
fn case_18_preview_after_case_9_no_decision() {
    let s = Setup::new(true, false, false);
    let anchor_a = s.anchor_a;
    let scene = s.scene;
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    s.dest
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE anchor_revisions SET attachment_code='lost' WHERE anchor_id=?1",
                [anchor_a.as_bytes()],
            )?;
            tx.execute(
                "UPDATE tl_scene_parts SET prose_anchor_id=NULL, prose_binding_no=NULL
                 WHERE scene_part_id=?1",
                [s.part.as_bytes()],
            )?;
            tx.execute(
                "UPDATE tl_mentions SET anchor_id=NULL, binding_no=NULL WHERE mention_id=?1",
                [s.mention.unwrap().as_bytes()],
            )?;
            crate::foundation::n2_library::review::enqueue_anchor_relink(
                tx,
                s.c.f.story.0,
                s.c.f.context,
                anchor_a,
                scene,
                NOW,
            )?;
            Ok(())
        })
        .unwrap();
    let preview = s.preview();
    let entry = preview
        .matches
        .iter()
        .find(|m| m.id == s.scene)
        .expect("scene match");
    assert!(entry.conflict.is_none(), "{entry:?}");
}

// Hồi quy TL mục 4: phép so cũ đã cho qua (trống neo kèm review_queue và việc dư khác binding_no)
// thì chọn Giữ Doc vẫn giữ là giống, không sinh xung đột mới.
#[test]
fn tl_rule_4_empty_anchor_with_review_stays_same_when_keeping_doc() {
    let s = Setup::new(false, false, false);
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    s.dest
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE tl_scene_parts SET prose_anchor_id=NULL, prose_binding_no=NULL
                 WHERE scene_part_id=?1",
                [s.part.as_bytes()],
            )?;
            crate::foundation::n2_library::review::enqueue_anchor_relink(
                tx,
                s.c.f.story.0,
                s.c.f.context,
                s.anchor_a,
                s.scene,
                NOW,
            )?;
            Ok(())
        })
        .unwrap();
    let preview = s.preview();
    let entry = preview.matches.iter().find(|m| m.id == s.scene).unwrap();
    assert!(entry.conflict.is_none(), "{entry:?}");
    assert_keep_unchanged(&s, true);
}

// Nghiệm thu P-M76 ca 5. Hai Phần dùng chung neo, còn một rồi về không.
#[test]
fn incoming_shared_anchor() {
    let s = Setup::new(false, false, false);
    s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
    s.dest.write(DbFile::Workspace,|tx|{
 tx.execute("UPDATE anchor_revisions SET attachment_code='lost' WHERE anchor_id=?1",[s.anchor_a.as_bytes()])?;
 tx.execute("INSERT INTO tl_scene_parts(context_id,scene_part_id,scene_id,part_order,prose_anchor_id,prose_binding_no)
 SELECT context_id,randomblob(16),scene_id,2,prose_anchor_id,prose_binding_no FROM tl_scene_parts",[])?;
 crate::foundation::n2_library::review::enqueue_anchor_relink(tx,s.c.f.story.0,s.c.f.context,s.anchor_a,s.scene,NOW)?;
 Ok(())
 }).unwrap();
    let decisions = [
        (s.chapter, ImportDecision::KeepLocal),
        (s.scene, ImportDecision::TakeIncoming),
    ];
    import(&s.dest, &s.package, &decisions);
    assert_eq!(
        count(
            &s.dest,
            "SELECT count(*) FROM tl_scene_parts WHERE prose_anchor_id IS NULL AND description='d'"
        ),
        1
    );
    assert_eq!(
        count(
            &s.dest,
            "SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink' AND state='open'"
        ),
        1
    );
    s.c.write(|tx| Ok(tx.execute("DELETE FROM tl_scene_parts", [])?));
    import(&s.dest, &s.c.package(), &decisions);
    assert_eq!(count(&s.dest, "SELECT count(*) FROM tl_scene_parts"), 0);
    assert_eq!(
        count(
            &s.dest,
            "SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink' AND state='done' AND resolved_utc_ms IS NOT NULL"
        ),
        1
    );
}

// Nghiệm thu P-M76 vòng 1. Mỗi lần xem việc đều mở lại kho từ đĩa.
struct RelinkCase {
    s: Setup,
    root: PathBuf,
}
impl RelinkCase {
    fn new() -> Self {
        let mut s = Setup::new(false, false, false);
        let root = s.c.dir.0.join(Uuid::new_v4().to_string());
        s.dest = s.c.restore_at(&s.package, &root).unwrap();
        s.dest_editor = make_editor(&s.dest);
        s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
        s.dest
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE anchor_revisions SET attachment_code='lost' WHERE anchor_id=?1",
                    [s.anchor_a.as_bytes()],
                )?;
                tx.execute("UPDATE tl_scene_parts SET description='local'", [])?;
                Ok(())
            })
            .unwrap();
        Self { s, root }
    }
    fn apply(&mut self, p: &Path, scene: Uuid) {
        import(
            &self.s.dest,
            p,
            &[
                (self.s.chapter, ImportDecision::KeepLocal),
                (scene, ImportDecision::TakeIncoming),
            ],
        );
        // Nhả cả hai tay cầm kho đích trước khi mở lại.
        let replacement = self.s.c.f.vault.clone();
        self.s.dest_editor = make_editor(&replacement);
        self.s.dest = replacement;
        self.s.dest = Vault::open(self.root.join("workspace")).unwrap();
        self.s.dest_editor = make_editor(&self.s.dest);
    }
    fn check(&self, target: Uuid, state: &str) -> Uuid {
        let v = &self.s.dest;
        assert_eq!(
            count(
                v,
                "SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink'"
            ),
            1
        );
        v.read(DbFile::Workspace, |db| {
            let (item, scene, status, closed) = db.query_row(
                "SELECT item_id,target_id,state,resolved_utc_ms IS NOT NULL FROM review_queue
 WHERE source_part='m04_tl' AND dedupe_key=?1",
                [format!("anchor:{}", self.s.anchor_a)],
                |r| {
                    Ok((
                        Uuid::from_bytes(r.get(0)?),
                        Uuid::from_bytes(r.get(1)?),
                        r.get::<_, String>(2)?,
                        r.get::<_, bool>(3)?,
                    ))
                },
            )?;
            assert_eq!(
                (scene, status.as_str(), closed),
                (target, state, state == "done")
            );
            Ok(item)
        })
        .unwrap()
    }
    fn remove(&mut self, scene: Uuid) {
        self.s.c.write(|tx| {
            Ok(tx.execute(
                "DELETE FROM tl_scene_parts WHERE scene_id=?1",
                [scene.as_bytes()],
            )?)
        });
        self.apply(&self.s.c.package(), scene);
    }
}

// A. S rồi T mất cùng một neo. T nằm ngoài lô thay S.
#[test]
fn review_relink_survivor() {
    for remove_target in [true, false] {
        let mut t = RelinkCase::new();
        let s = t.s.scene;
        let other = t.s.c.scene;
        t.apply(&t.s.package.clone(), s);
        let item = t.check(s, "open");
        t.s.c.write(|tx| {
            Ok(tx.execute(
                "INSERT INTO tl_scene_parts(context_id,scene_id,scene_part_id,part_order,
             description,prose_anchor_id,prose_binding_no)
             SELECT context_id,?1,randomblob(16),1,'other',prose_anchor_id,prose_binding_no
             FROM tl_scene_parts WHERE scene_id=?2",
                params![other.as_bytes(), s.as_bytes()],
            )?)
        });
        t.apply(&t.s.c.package(), other);
        assert_eq!(t.check(s, "open"), item);
        assert_eq!(
            count(
                &t.s.dest,
                "SELECT count(*) FROM tl_scene_parts WHERE prose_anchor_id IS NULL AND prose_binding_no IS NULL"
            ),
            2
        );
        assert_eq!(count(&t.s.dest, "SELECT count(*) FROM tl_anchor_issues"), 0);
        let (first, last) = if remove_target {
            (s, other)
        } else {
            (other, s)
        };
        t.remove(first);
        assert_eq!(t.check(last, "open"), item);
        t.remove(last);
        assert_eq!(t.check(last, "done"), item);
    }
}

// B. Một lần gắn hợp lệ không phải là việc còn vướng.
#[test]
fn review_relink_healthy() {
    let mut t = RelinkCase::new();
    let scene = t.s.scene;
    let p = t.s.package.clone();
    t.apply(&p, scene);
    let item = t.check(scene, "open");
    t.s.dest
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE anchor_revisions SET attachment_code='exact'
             WHERE anchor_id=?1 AND binding_no=1",
                [t.s.anchor_a.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    // Thay mô tả để N1 thực sự nạp lại Phần thay vì dùng dấu vết của lần trước.
    t.s.c
        .write(|tx| Ok(tx.execute("UPDATE tl_scene_parts SET description='fixed'", [])?));
    t.apply(&t.s.c.package(), scene);
    assert_eq!(
        count(
            &t.s.dest,
            "SELECT count(*) FROM tl_scene_parts WHERE prose_binding_no=1 AND description='fixed'"
        ),
        1
    );
    assert_eq!(
        count(
            &t.s.dest,
            "SELECT count(*) FROM tl_anchor_issues WHERE resolved_utc_ms IS NULL"
        ),
        0
    );
    assert_eq!(t.check(scene, "done"), item);
}

// C. Gỡ Phần rồi nhập lại bản cũ làm mất neo lần nữa, dùng lại đúng việc.
#[test]
fn review_relink_reopen() {
    let mut t = RelinkCase::new();
    let scene = t.s.scene;
    let p = t.s.package.clone();
    t.apply(&p, scene);
    let item = t.check(scene, "open");
    t.remove(scene);
    assert_eq!(t.check(scene, "done"), item);
    t.apply(&p, scene);
    assert_eq!(t.check(scene, "open"), item);
    t.apply(&p, scene);
    assert_eq!(t.check(scene, "open"), item);

    // Hậu kiểm đúng dữ liệu vừa nạp, chỉ khác trạng thái việc.
    let row = read(&p)
        .unwrap()
        .records
        .into_iter()
        .find(|v| v["kind"] == "tl_scene" && v["id"] == json!(scene))
        .unwrap();
    t.s.dest
        .write(DbFile::Workspace, |tx| {
            let rows = [row];
            TimelineCodec.verify(tx, &rows)?;
            crate::foundation::n2_library::review::close_anchor_relink(tx, t.s.anchor_a, NOW)?;
            assert_eq!(
                TimelineCodec.verify(tx, &rows).unwrap_err().code,
                "io.unreadable"
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn a64_scene_settled_by_keeping_chapter() {
    for omitted in [None, Some("chapter"), Some("tl_scene")] {
        let s = Setup::new(false, false, false);
        s.save(&[("p0", "Mở đầu."), ("p1", INSERTED)]);
        let preview = s.preview();
        assert_eq!(preview.items.len(), 2);
        let scene = preview
            .items
            .iter()
            .find(|item| item.id == s.scene)
            .unwrap();
        assert_eq!(scene.settled_by_keeping, [s.target.doc_id.0]);
        let choices: Vec<_> = preview
            .items
            .iter()
            .filter(|item| Some(item.kind.as_str()) != omitted)
            .map(|item| (item.id, ImportDecision::KeepLocal))
            .collect();
        assert_eq!(choices.len(), 2 - usize::from(omitted.is_some()));
        let job = Uuid::new_v4();
        super::round_one::apply(&s.dest, &s.package, job, &choices).unwrap();
        let receipt = s.dest.job_status(job).unwrap().receipt.unwrap();
        let pending = receipt["unresolved_items"].as_array().unwrap();
        if omitted == Some("chapter") {
            let key = format!(
                "doc_head:{}",
                json!({"context_id":s.target.context_id.0,"doc_id":s.target.doc_id.0})
            );
            assert!(pending.iter().any(|i| i["item_key"] == key), "{pending:?}");
        } else {
            assert!(pending.is_empty(), "{pending:?}");
        }
    }
}

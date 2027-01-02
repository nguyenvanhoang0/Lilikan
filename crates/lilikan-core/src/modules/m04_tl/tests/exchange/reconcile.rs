use super::*;
// Nghiệm thu P-M35 ca 9–9d. Gói đầu tạo kho đích trước khi cảnh thứ hai xuất hiện.
fn reconcile(mode: &str) {
    reconcile_choice(mode, false)
}
fn reconcile_choice(mode: &str, explicit: bool) {
    reconcile_choice_with(mode, explicit, false)
}
fn reconcile_choice_with(mode: &str, explicit: bool, unkept_edit: bool) {
    let both = mode.starts_with("both");
    let change_source = mode.strip_prefix("both_");
    let edit = mode.strip_prefix("edit_");
    let mode = if edit.is_some() { "missing" } else { mode };
    let close = mode.starts_with("done_");
    let mode = mode.strip_prefix("done_").unwrap_or(mode);
    let empty = matches!(mode, "lost" | "lost_equal" | "missing");
    let has_mention = both || empty || mode == "mention";
    let c = Case::new();
    let (t, _, rev) = parts::doc(&c.f, c.f.context);
    let chapter = c.f.chapter(None);
    c.write(|tx| {
        tx.execute(
            "DELETE FROM doc_placements WHERE context_id=?1 AND doc_id=?2",
            params![c.f.context.to_bytes(), t.doc_id.to_bytes()],
        )?;
        tx.execute(
            "INSERT INTO chapter_docs(context_id, chapter_id, doc_id, role_code) VALUES(?1,
             ?2, ?3, 'part')",
            params![
                c.f.context.to_bytes(),
                chapter.to_bytes(),
                t.doc_id.to_bytes()
            ],
        )?;
        Ok(())
    });
    let create =
        |role| c.write(|tx| anchor::create(tx, t, role, "m04_tl", &parts::region(rev, 0, 4), NOW));
    let b = create("outline");
    let existing = (mode != "missing").then(|| create("prose"));
    let dest = c.roundtrip();
    let a = existing.unwrap_or_else(|| create("prose"));
    if both {
        dest.write(DbFile::Workspace, |tx| {
            for n in [2, 3] {
                assert_eq!(
                    anchor::relink(
                        tx,
                        a,
                        "m04_tl",
                        &parts::region(rev, n, n + 4),
                        anchor::Attachment::Relinked,
                        NOW
                    )?,
                    n
                );
            }
            Ok(())
        })
        .unwrap();
    }
    let scene = c.f.scene(c.key, "incoming");
    let mention = Uuid::new_v4();
    let part = Uuid::new_v4();
    c.write(|tx| {
        let binding = anchor::relink(
            tx,
            a,
            "m04_tl",
            &parts::region(rev, 2, 6),
            anchor::Attachment::Relinked,
            NOW,
        )?;
        tx.execute(
            "INSERT INTO tl_scene_parts(context_id, scene_part_id, scene_id, part_order,
      description, prose_anchor_id, prose_binding_no, outline_anchor_id,
      outline_binding_no) VALUES(?1, ?2, ?3, 1, 'keep', ?4, ?5, ?6, 1)",
            params![
                c.f.context.to_bytes(),
                part.as_bytes(),
                scene.as_bytes(),
                a.as_bytes(),
                binding,
                b.as_bytes()
            ],
        )?;
        if has_mention {
            tx.execute(
                "INSERT INTO tl_mentions(mention_id,context_id,subject_id,subject_kind,
                mention_code,scene_id,anchor_id,binding_no)
                VALUES(?1,?2,?3,'tl_scene','present',?3,?4,?5)",
                params![
                    mention.as_bytes(),
                    c.f.context.to_bytes(),
                    scene.as_bytes(),
                    a.as_bytes(),
                    binding
                ],
            )?;
        }
        Ok(())
    });
    use crate::foundation::n3_editor::{EdDocOpenReq, EdDocSaveReq, Editor, SaveKind};
    let e = Editor::new(dest.clone());
    let pane = "local";
    let open = e
        .ed_doc_open(EdDocOpenReq {
            target: t,
            pane_id: pane.into(),
            is_main_pane: false,
            workspace_key: None,
            continue_writing: false,
        })
        .unwrap();
    let token = e.acquire_edit_rights(t, pane).unwrap();
    e.ed_doc_save(EdDocSaveReq {
        op_id: OpId::new(),
        target: t,
        pane_id: pane.into(),
        edit_token: token,
        expected_rev: open.revision_id,
        save_kind: SaveKind::Manual,
        content: json!({
            "type":"doc",
            "content":[{"type":"paragraph","attrs":{"id":"p"},
                "content":[{"type":"text","text":"local content"}]}]
        }),
    })
    .unwrap();
    e.release_edit_rights(token).unwrap();
    dest.write(DbFile::Workspace, |tx| {
        if mode=="lost_equal"{
            tx.execute("UPDATE text_anchors SET current_binding_no=2 WHERE anchor_id=?1",[a.as_bytes()])?;
            tx.execute("UPDATE anchor_revisions SET attachment_code='lost',binding_no=2 WHERE anchor_id=?1",[a.as_bytes()])?;
        }
        if mode == "lost" {
            tx.execute(
                "UPDATE anchor_revisions SET attachment_code='lost' WHERE anchor_id=?1",
                [a.as_bytes()],
            )?;
        }
        Ok(())
    })
    .unwrap();
    let p = c.package();
    let decisions = [
        (
            if explicit { t.doc_id.0 } else { chapter.0 },
            ImportDecision::KeepLocal,
        ),
        (c.f.story.0, ImportDecision::KeepLocal),
    ];
    let rounds = if both { 3 } else { 2 };
    for i in 0..rounds {
        if i == 1
            && let Some(change) = change_source
        {
            let sql = match change {
                "binding" => "UPDATE tl_mentions SET binding_no=2 WHERE scene_id=?1",
                "unlink" => {
                    "UPDATE tl_mentions SET anchor_id=NULL,binding_no=NULL WHERE scene_id=?1"
                }
                "kind" => "UPDATE tl_mentions SET mention_code='mentioned' WHERE scene_id=?1",
                "part" => "UPDATE tl_scene_parts SET prose_binding_no=2 WHERE scene_id=?1",
                _ => unreachable!(),
            };
            dest.write(DbFile::Workspace, |tx| {
                assert_eq!(tx.execute(sql, [scene.as_bytes()])?, 1);
                Ok(())
            })
            .unwrap();
            let snapshot = || {
                dest.write(DbFile::Workspace, |tx| {
                    Ok(tx.query_row(
                        "SELECT count(*),hex(mention_id),mention_code,hex(anchor_id),binding_no,
                    hex(p.scene_part_id),hex(prose_anchor_id),prose_binding_no,
                    (SELECT count(*) FROM tl_anchor_issues),(SELECT count(*) FROM review_queue)
                    FROM tl_mentions m JOIN tl_scene_parts p USING(context_id,scene_id)
                    WHERE m.scene_id=?1",
                        [scene.as_bytes()],
                        |r| {
                            (0..10)
                                .map(|i| r.get::<_, rusqlite::types::Value>(i))
                                .collect::<rusqlite::Result<Vec<_>>>()
                        },
                    )?)
                })
                .unwrap()
            };
            let before = snapshot();
            if matches!(change, "binding" | "part") && !unkept_edit {
                // Quyết định TL · P-A62: khi Doc được giữ, khác số lần gắn của cùng neo không phải khác nhau.
                import(&dest, &p, &decisions);
                assert_eq!(before, snapshot());
            } else {
                let target_decisions = if unkept_edit {
                    [
                        (
                            if explicit { t.doc_id.0 } else { chapter.0 },
                            ImportDecision::TakeIncoming,
                        ),
                        (c.f.story.0, ImportDecision::KeepLocal),
                    ]
                } else {
                    decisions
                };
                let err =
                    round_one::apply(&dest, &p, Uuid::new_v4(), &target_decisions).unwrap_err();
                assert_eq!(err.code, "conflict.state");
                if unkept_edit {
                    assert!(
                        err.detail
                            .as_deref()
                            .unwrap_or("")
                            .contains("Module record differs"),
                        "unexpected detail: {:?}",
                        err.detail
                    );
                }
                assert_eq!(before, snapshot());
            }
            return;
        }
        if i == 1
            && let Some(change) = edit
        {
            let (sql, target) = match change {
                "subject" => ("UPDATE tl_mentions SET subject_id=?1", c.scene),
                "part" => ("UPDATE tl_mentions SET scene_part_id=?1", part),
                "anchor" => ("UPDATE tl_mentions SET anchor_id=?1,binding_no=1", b),
                "trace" => (
                    "UPDATE review_queue SET target_id=?1 WHERE item_kind='anchor_relink'",
                    c.scene,
                ),
                _ => unreachable!(),
            };
            dest.write(DbFile::Workspace, |tx| {
                assert_eq!(tx.execute(sql, [target.as_bytes()])?, 1);
                Ok(())
            })
            .unwrap();
            let snapshot = || {
                dest.write(DbFile::Workspace, |tx| {
                    Ok(tx.query_row(
                        "SELECT group_concat(hex(mention_id)||hex(subject_id)||hex(scene_part_id)||
                    hex(anchor_id)||quote(binding_no)||hex(item_id)||hex(target_id)||state)
                    FROM tl_mentions CROSS JOIN review_queue WHERE item_kind='anchor_relink'",
                        [],
                        |r| r.get::<_, String>(0),
                    )?)
                })
                .unwrap()
            };
            let before = snapshot();
            if change == "trace" {
                import(&dest, &p, &decisions);
                assert_eq!(before, snapshot());
            } else {
                let err = round_one::apply(&dest, &p, Uuid::new_v4(), &decisions).unwrap_err();
                assert_eq!(err.code, "conflict.state");
                assert_eq!(before, snapshot());
            }
            return;
        }
        import(&dest, &p, &decisions);
        dest.write(DbFile::Workspace, |tx| {
            let list = crate::modules::m04_tl::parts::list(tx, c.f.context, scene)?;
            assert_eq!(list.len(), 1);
            assert_eq!(list[0].description.as_deref(), Some("keep"));
            assert_eq!(list[0].outline, Some((b, 1)));
            // P-A86 ca 6b: số của gói là 2, cảnh theo lần gắn hiện hành của máy là 3.
            let expected = if both {3} else {1};
            assert_eq!(list[0].prose, (!empty).then_some((a, expected)));
            if has_mention {
                let mut stmt = tx.prepare(
                    "SELECT mention_id,anchor_id,binding_no FROM tl_mentions WHERE scene_id=?1",
                )?;
                let mut rows = stmt.query([scene.as_bytes()])?;
                let row = rows.next()?.unwrap();
                assert_eq!(row.get::<_, [u8; 16]>(0)?, mention.into_bytes());
                assert_eq!(
                    row.get::<_, Option<[u8; 16]>>(1)?,
                    (!empty).then_some(a.into_bytes())
                );
                assert_eq!(row.get::<_, Option<i64>>(2)?, (!empty).then_some(expected));
                assert!(rows.next()?.is_none());
            }
            if both {
                assert_eq!(tx.query_row("SELECT count(*) FROM anchor_revisions WHERE anchor_id=?1 AND binding_no IN (2,3) AND attachment_code<>'lost'",[a.as_bytes()],|r|r.get::<_,i64>(0))?,2);
                assert_eq!(tx.query_row("SELECT count(*) FROM tl_anchor_issues",[],|r|r.get::<_,i64>(0))?,0);
            } else if empty {
                let state = if !close || i == 0 { "open" } else { "done" };
                let reviews = tx.query_row(
                    "SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink'
                     AND dedupe_key=?1 AND target_id=?2 AND state=?3",
                    params![format!("anchor:{a}"), scene.as_bytes(), state],
                    |r| r.get::<_, i64>(0),
                )?;
                assert_eq!(reviews, 1);
                assert_eq!(
                    tx.query_row("SELECT count(*) FROM tl_anchor_issues", [], |r| r
                        .get::<_, i64>(0))?,
                    0
                );
                assert_eq!(
                    tx.query_row(
                        "SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink'",
                        [],
                        |r| r.get::<_, i64>(0)
                    )?,
                    1
                );
                if close && i == 0 {
                    tx.execute(
                        "UPDATE review_queue SET state='done', resolved_utc_ms=9
                            WHERE item_kind='anchor_relink'",
                        [],
                    )?;
                }
            } else {
                let issues = tx.query_row(
                    "SELECT count(*) FROM tl_anchor_issues WHERE original_anchor_id=?1
                     AND original_binding_no=1 AND scene_part_id=?2 AND anchor_role='prose'
                     AND issue_code='lost' AND (resolved_utc_ms IS NOT NULL)=?3",
                    params![a.as_bytes(), part.as_bytes(), mode == "resolved" && i == 1],
                    |r| r.get::<_, i64>(0),
                )?;
                assert_eq!(issues, 1);
                let lost = tx.query_row(
                    "SELECT count(*) FROM anchor_revisions
                     WHERE attachment_code='lost' AND anchor_id=?1",
                    [a.as_bytes()],
                    |r| r.get::<_, i64>(0),
                )?;
                assert_eq!(lost, 1);
                if mode == "resolved" && i == 0 {
                    tx.execute(
                        "UPDATE tl_anchor_issues SET resolution_code='unlink',
                                resolved_utc_ms=9",
                        [],
                    )?;
                }
            }
            Ok(())
        })
        .unwrap();
        if mode == "once" {
            break;
        }
    }
    if mode == "mention" {
        // Chỉnh liên kết Phần, rồi hoàn tác và đổi sang neo khác cùng Doc.
        for (sql, target) in [
            (
                "UPDATE tl_mentions SET scene_part_id=?2 WHERE mention_id=?1",
                part,
            ),
            (
                "UPDATE tl_mentions SET scene_part_id=NULL,anchor_id=?2 WHERE mention_id=?1",
                b,
            ),
        ] {
            dest.write(DbFile::Workspace, |tx| {
                assert_eq!(
                    tx.execute(sql, params![mention.as_bytes(), target.as_bytes()])?,
                    1
                );
                Ok(())
            })
            .unwrap();
            assert_eq!(
                round_one::apply(&dest, &p, Uuid::new_v4(), &decisions)
                    .unwrap_err()
                    .code,
                "conflict.state"
            );
        }
    }
}
#[test]
fn retry_scene_mention() {
    for explicit in [false, true] {
        reconcile_choice("mention", explicit);
    }
}
#[test]
fn kept_doc() {
    reconcile("once")
}
#[test]
fn absent_anchor() {
    reconcile("missing")
}
#[test]
fn lost_only() {
    reconcile("lost")
}
#[test]
fn repeat_import() {
    reconcile("again")
}
#[test]
fn resolved_issue() {
    reconcile("resolved")
}

// Nghiệm thu P-M35 ca 9b kề. Cùng số không chứng minh lần gắn còn dùng được.
#[test]
fn lost_same_number() {
    reconcile("lost_equal")
}

// P-M35 C. Quyết định giữ cũng có thể đặt trực tiếp trên Doc.
#[test]
fn explicit_keep_local() {
    for mode in ["once", "missing", "lost"] {
        reconcile_choice(mode, true)
    }
}

#[test]
fn explicit_lost_same_number() {
    reconcile_choice("lost_equal", true)
}
#[test]
fn closed_mention_review() {
    for explicit in [false, true] {
        for mode in ["done_missing", "done_lost", "done_lost_equal"] {
            reconcile_choice(mode, explicit);
        }
    }
}

#[test]
fn empty_mention_requires_trace_and_unchanged_fields() {
    for explicit in [false, true] {
        for mode in ["edit_subject", "edit_part", "edit_anchor", "edit_trace"] {
            reconcile_choice(mode, explicit);
        }
    }
}

// 9k–9l. Cả hai lần gắn đều còn dùng được trên Doc máy.
#[test]
fn source_pair_chapter() {
    reconcile_choice("both", false)
}
#[test]
fn source_pair_doc() {
    reconcile_choice("both", true)
}
#[test]
fn source_pair_edits() {
    for explicit in [false, true] {
        for mode in ["both_binding", "both_unlink", "both_kind", "both_part"] {
            reconcile_choice(mode, explicit);
        }
    }
}

// Quyết định TL · P-A62: giữ phép kiểm conflict.state cũ cho both_binding và both_part khi không giữ Doc.
#[test]
fn source_pair_edits_unkept_doc() {
    for explicit in [false, true] {
        for mode in ["both_binding", "both_part"] {
            reconcile_choice_with(mode, explicit, true);
        }
    }
}

//! Nghiệm thu P-M21 trên giao dịch Workspace thật.
use super::super::parts::*;
use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n3_editor::{
        anchor::{self, AnchorRange, Attachment, Boundary},
        *,
    },
};
use Role::*;
use rusqlite::{Transaction, params};
use serde_json::json;
use std::num::NonZeroUsize;

fn at(offset: i64) -> Boundary {
    Boundary {
        paragraph_id: "p".into(),
        offset,
    }
}

pub(super) fn region(revision_id: Uuid, a: i64, b: i64) -> AnchorRange {
    AnchorRange {
        revision_id,
        start: at(a),
        end: at(b),
    }
}

pub(super) fn doc(f: &Fixture, context_id: ContextId) -> (DocTarget, Uuid, Uuid) {
    let e = Editor::new(f.vault.clone());
    let doc_id = e
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "Bản văn".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let target = DocTarget { doc_id, context_id };
    let pane_id = "pane".to_string();
    let edit_token = e.acquire_edit_rights(target, &pane_id).unwrap();
    let initial = e
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: pane_id.clone(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    let save = |expected_rev, n| {
        e.ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: pane_id.clone(),
            edit_token,
            expected_rev,
            save_kind: SaveKind::Auto,
            content: json!({
                "type":"doc","content":[
                    {"type":"paragraph","attrs":{"id":"p"},
                     "content":[{"type":"text","text":"🌳".repeat(n)}]},
                    {"type":"paragraph","attrs":{"id":"a"},
                     "content":[{"type":"text","text":"abc"}]}
                ]
            }),
        })
        .unwrap()
        .revision_id
    };
    let old = save(initial, 121);
    let current = save(old, 120);
    e.release_edit_rights(edit_token).unwrap();
    (target, old, current)
}
struct Case {
    f: Fixture,
    scene: Uuid,
    part: PartKey,
    target: DocTarget,
    rev: Uuid,
    old: Uuid,
    arc: Uuid,
}
impl Case {
    fn new() -> Self {
        Self::with_prose_role("prose")
    }

    fn with_prose_role(prose_role: &str) -> Self {
        let f = Fixture::new();
        let key = f.timeline();
        let scene = f.scene(key, "31");
        let arc = create_arc(&f.vault, f.context, OpId::new(), "A", None, NOW).unwrap();
        add_arc_member(
            &f.vault,
            f.context,
            arc,
            OpId::new(),
            ArcTarget::Scene(scene),
        )
        .unwrap();
        let (target, old, rev) = doc(&f, f.context);
        let part = PartKey {
            context_id: f.context,
            part_id: Uuid::new_v4(),
        };
        f.vault
            .write(DbFile::Workspace, |tx| {
                let a =
                    anchor::create(tx, target, prose_role, "m04_tl", &region(rev, 0, 120), NOW)?;
                let o = anchor::create(tx, target, "outline", "m04_tl", &region(rev, 12, 40), NOW)?;
                tx.execute(
                    "INSERT INTO tl_scene_parts(context_id, scene_id, scene_part_id, part_order)
            VALUES(?1, ?2, ?3, 1)",
                    params![
                        f.context.to_bytes(),
                        scene.as_bytes(),
                        Uuid::new_v4().as_bytes()
                    ],
                )?;
                tx.execute(
                    "INSERT INTO tl_scene_parts(context_id, scene_id, scene_part_id, part_order,
            prose_anchor_id, prose_binding_no, outline_anchor_id,
            outline_binding_no, description) VALUES(?1, ?2, ?3, 2, ?4, 1, ?5, 1,
            'note')",
                    params![
                        f.context.to_bytes(),
                        scene.as_bytes(),
                        part.part_id.as_bytes(),
                        a.as_bytes(),
                        o.as_bytes()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
        Self {
            f,
            scene,
            part,
            target,
            rev,
            old,
            arc,
        }
    }
    fn run<T>(&self, op: impl FnOnce(&Transaction) -> T) -> T {
        self.f
            .vault
            .write(DbFile::Workspace, |tx| Ok(op(tx)))
            .unwrap()
    }
    fn read(&self) -> Vec<ScenePart> {
        self.run(|tx| list(tx, self.f.context, self.scene).unwrap())
    }
    fn mention(&self, rev: Uuid, a: i64, b: i64) -> Uuid {
        self.run(|tx| {
            let id = Uuid::new_v4();
            let anchor =
                anchor::create(tx, self.target, "prose", "m04_tl", &region(rev, a, b), NOW)
                    .unwrap();
            tx.execute(
                "INSERT INTO tl_mentions(mention_id, context_id, subject_id, subject_kind,
            mention_code, scene_id, scene_part_id, anchor_id, binding_no)
            VALUES(?1, ?2, ?3, 'tl_scene', 'present', ?3, ?4, ?5, 1)",
                params![
                    id.as_bytes(),
                    self.f.context.to_bytes(),
                    self.scene.as_bytes(),
                    self.part.part_id.as_bytes(),
                    anchor.as_bytes()
                ],
            )
            .unwrap();
            id
        })
    }
    fn check(&self, id: Uuid, scene: Uuid, part: Option<PartKey>) {
        self.run(|tx| {
            let pair: ([u8; 16], Option<[u8; 16]>) = tx
                .query_row(
                    "SELECT scene_id, scene_part_id FROM tl_mentions
                 WHERE mention_id=?1 AND anchor_id IS NOT NULL AND binding_no=1",
                    [id.as_bytes()],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap();
            assert_eq!(
                pair,
                (*scene.as_bytes(), part.map(|k| *k.part_id.as_bytes()))
            )
        })
    }
    fn lost(&self) -> Uuid {
        self.run(|tx| report(tx, self.part, Prose, Problem::Lost, NOW).unwrap())
    }
    fn split(&self, n: i64, new: Option<NewScene>) -> Result<PartKey, AppError> {
        self.run(|tx| split(tx, self.part, Prose, at(n), new, NOW))
    }
    fn counts(&self) -> (i64, i64, i64) {
        self.run(|tx| {
            tx.query_row(
                "SELECT (SELECT count(*) FROM text_anchors), (SELECT count(*) FROM
            anchor_revisions), (SELECT count(*) FROM tl_anchor_issues)",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap()
        })
    }
    fn check_arc(&self) {
        assert_eq!(member_count(&self.f.vault, self.arc), 1);
        self.run(|tx| {
            let scene: [u8; 16] = tx
                .query_row(
                    "SELECT scene_id FROM tl_arc_members WHERE arc_id=?1",
                    [self.arc.as_bytes()],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(scene, *self.scene.as_bytes());
        })
    }
    fn halves(&self, right: PartKey, scene: Uuid, original: &ScenePart) {
        let left = &self.read()[1];
        assert_eq!(left.key, self.part);
        assert_eq!(left.outline, original.outline);
        assert_eq!(left.description, original.description);
        self.run(|tx| {
            let rows = list(tx, self.f.context, scene).unwrap();
            let second = rows.iter().find(|p| p.key == right).unwrap();
            assert_ne!(right, self.part);
            assert!(second.description.is_none() && second.outline.is_none());
            for (p, a, b) in [(original, 0, 120), (left, 0, 60), (second, 60, 120)] {
                let (id, no) = p.prose.unwrap();
                assert_eq!(no, 1);
                assert_eq!(
                    anchor::read_binding(tx, id, no).unwrap().unwrap().range,
                    region(self.rev, a, b)
                );
            }
            assert_ne!(original.prose, left.prose);
            assert_ne!(left.prose, second.prose);
        });
        self.check_arc()
    }
}

// Nghiệm thu P-M21: 1.
#[test]
fn adds_ordered_bindings() {
    let c = Case::new();
    let scene = c.f.scene(c.f.timeline(), "other");
    c.run(|tx| {
        for (role, a, b) in [(Outline, 12, 40), (Prose, 0, 120)] {
            append(
                tx,
                c.f.context,
                scene,
                None,
                Some((role, c.target, region(c.rev, a, b))),
                NOW,
            )
            .unwrap();
        }
        let rows = list(tx, c.f.context, scene).unwrap();
        assert_eq!(rows.len(), 2);
        for (p, link, a, b) in [
            (&rows[0], rows[0].outline, 12, 40),
            (&rows[1], rows[1].prose, 0, 120),
        ] {
            let (id, no) = link.unwrap();
            assert_eq!(no, 1);
            let binding = anchor::read_binding(tx, id, no).unwrap().unwrap();
            assert_eq!(binding.range, region(c.rev, a, b));
            assert_eq!(binding.owner_part, "m04_tl");
            assert_eq!(p.order, if a == 12 { 1 } else { 2 });
        }
    });
}

// Nghiệm thu P-M21: 2.
#[test]
fn rejects_foreign_context() {
    let c = Case::new();
    let (_, other) = create_story(&c.f.vault);
    let (target, _, rev) = doc(&c.f, other);
    let before = c.counts();
    c.run(|tx| {
        assert_eq!(
            append(
                tx,
                c.f.context,
                c.scene,
                None,
                Some((Prose, target, region(rev, 0, 1))),
                NOW
            )
            .unwrap_err()
            .code,
            "input.invalid"
        )
    });
    assert_eq!(before, c.counts());
    assert_eq!(c.read().len(), 2);
}

// Nghiệm thu P-M21: 3. Bên gọi nuốt lỗi rồi commit.
#[test]
fn split_rolls_back_before_caller_commit() {
    let c = Case::new();
    let id = c.mention(c.rev, 80, 90);
    let old = c.read();
    let before = c.counts();
    let point = "m4.split.before_part";
    let (error, hits) = with_breakpoints(&[(point, NonZeroUsize::MIN)], || {
        c.split(60, None).unwrap_err()
    })
    .unwrap();
    assert!(is_breakpoint(&error, point));
    assert_eq!(hits[point], 1);
    assert_eq!(hits["n3.anchor.before_current_binding"], 2);
    assert_eq!(before, c.counts());
    assert_eq!(old, c.read());
    c.run(|tx| {
        let (id, n) = old[1].prose.unwrap();
        let b = anchor::read_current(tx, id).unwrap().unwrap();
        assert_eq!(b.binding_no, n);
        assert_eq!(b.range, region(c.rev, 0, 120));
    });
    c.check(id, c.scene, Some(c.part));
    c.check_arc();
}

// Nghiệm thu P-M21: 4.
#[test]
fn moves_boundary_to_new_scene() {
    let c = Case::new();
    let before = c.read();
    let id = c.mention(c.rev, 60, 70);
    let op_id = OpId::new();
    let new = NewScene {
        op_id,
        title: "32",
        position: at_end(Some(c.f.volume())),
    };
    let right = c.split(60, Some(new)).unwrap();
    assert_eq!(c.read().len(), 2);
    c.halves(right, op_id.0, &before[1]);
    c.check(id, op_id.0, Some(right));
}

// Nghiệm thu P-M21: 5.
#[test]
fn repeats_one_issue() {
    let c = Case::new();
    let before = c.read();
    let id = c.lost();
    let counts = c.counts();
    assert_eq!(id, c.lost());
    c.run(|tx| {
        assert_eq!(
            report(tx, c.part, Prose, Problem::Ambiguous, NOW).unwrap(),
            id
        );
        assert!(
            tx.prepare(
                "SELECT 1 FROM tl_anchor_issues WHERE issue_id=?1 AND issue_code='lost' AND
            original_binding_no=1 AND resolution_code IS NULL"
            )
            .unwrap()
            .exists([id.as_bytes()])
            .unwrap()
        );
        let b = anchor::read_current(tx, before[1].prose.unwrap().0)
            .unwrap()
            .unwrap();
        assert_eq!((b.binding_no, b.attachment), (2, Attachment::Lost));
    });
    assert_eq!(counts, c.counts());
    assert_eq!(counts.2, 1);
    assert_eq!(before, c.read());
}

fn resolved(c: &Case, id: Uuid, code: &str) {
    c.run(|tx| {
        assert!(
            tx.prepare(
                "SELECT 1 FROM tl_anchor_issues WHERE issue_id=?1 AND resolution_code=?2 AND
            resolved_utc_ms IS NOT NULL"
            )
            .unwrap()
            .exists(params![id.as_bytes(), code])
            .unwrap()
        )
    });
}

// Nghiệm thu P-M21: 6.
#[test]
fn relinks_manually() {
    let c = Case::new();
    let issue = c.lost();
    let id = c.read()[1].prose.unwrap().0;
    c.run(|tx| {
        relink(tx, c.part, Prose, &region(c.rev, 1, 100), NOW).unwrap();
        assert_eq!(
            anchor::read_current(tx, id).unwrap().unwrap().attachment,
            Attachment::Relinked
        );
        assert!(anchor::read_binding(tx, id, 1).unwrap().is_some());
    });
    assert_eq!(c.read()[1].prose, Some((id, 3)));
    resolved(&c, issue, "relinked");
}

// Nghiệm thu P-M21: 7.
#[test]
fn unlinks_without_erasing_description() {
    let c = Case::new();
    let issue = c.lost();
    let old = c.read()[1].prose.unwrap().0;
    c.run(|tx| {
        unlink(tx, c.part, Prose, NOW).unwrap();
        assert!(anchor::read_binding(tx, old, 1).unwrap().is_some());
    });
    let p = &c.read()[1];
    assert!(p.prose.is_none());
    assert_eq!(p.description.as_deref(), Some("note"));
    resolved(&c, issue, "unlinked");
}

// Nghiệm thu P-M21: 8.
#[test]
fn disabled_allows_external_reports() {
    let c = Case::new();
    let old = c.read();
    set_feature(&c.f.vault, ScopeTarget::Story(c.f.story), false);
    assert_eq!(c.split(60, None).unwrap_err().code, "module.off");
    assert_eq!(old, c.read());
    assert_eq!(c.lost(), c.lost());
    assert_eq!(c.counts().2, 1);
}

// Nghiệm thu P-M21: 9.
#[test]
fn removes_middle_promotes_mention() {
    let c = Case::new();
    let id = c.mention(c.rev, 1, 2);
    c.lost();
    c.run(|tx| {
        unlink(tx, c.part, Prose, NOW).unwrap();
        append(tx, c.f.context, c.scene, None, None, NOW).unwrap();
        remove(tx, c.part).unwrap()
    });
    c.check(id, c.scene, None);
    assert_eq!(c.counts().2, 0);
    assert_eq!(c.read().iter().map(|p| p.order).collect::<Vec<_>>(), [1, 2]);
}

// Nghiệm thu P-M21: 10.
#[test]
fn only_moves_same_revision() {
    let c = Case::new();
    let old = c.read();
    let id = c.mention(c.rev, 80, 90);
    let other = c.mention(c.old, 80, 90);
    let right = c.split(60, None).unwrap();
    c.halves(right, c.scene, &old[1]);
    c.check(id, c.scene, Some(right));
    c.check(other, c.scene, Some(c.part));
}

// Nghiệm thu P-M21: 11.
#[test]
fn blocks_split_with_issue() {
    let c = Case::new();
    c.lost();
    let before = c.counts();
    let old = c.read();
    assert_eq!(c.split(60, None).unwrap_err().code, "conflict.state");
    assert_eq!(before, c.counts());
    assert_eq!(old, c.read());
}

// Nghiệm thu P-M21: 12.
#[test]
fn blocks_delete_with_issue() {
    let c = Case::new();
    c.lost();
    let before = c.counts();
    let old = c.read();
    c.run(|tx| assert_eq!(remove(tx, c.part).unwrap_err().code, "conflict.state"));
    assert_eq!(before, c.counts());
    assert_eq!(old, c.read());
}

// Nghiệm thu P-M21: 13.
#[test]
fn retains_crossing_mention() {
    let c = Case::new();
    let old = c.read();
    let id = c.mention(c.rev, 50, 70);
    let right = c.split(60, None).unwrap();
    c.halves(right, c.scene, &old[1]);
    c.check(id, c.scene, Some(c.part));
}

// Nghiệm thu P-M21: hai biên không được ghi kể cả tạm thời.
#[test]
fn rejects_endpoints_before_write() {
    let c = Case::new();
    c.run(|tx| {
        for n in [0, 120] {
            let changes = tx.total_changes();
            assert_eq!(
                split(tx, c.part, Prose, at(n), None, NOW).unwrap_err().code,
                "input.invalid"
            );
            assert_eq!(changes, tx.total_changes());
        }
    });
}

// Nghiệm thu P-M21: vai còn lại, đổi thứ tự và hai đoạn không theo thứ tự từ điển.
#[test]
fn splits_outline_across_paragraphs() {
    let c = Case::new();
    let mut range = region(c.rev, 12, 3);
    range.end.paragraph_id = "a".into();
    let key = c.run(|tx| {
        append(
            tx,
            c.f.context,
            c.scene,
            Some("outline"),
            Some((Outline, c.target, range)),
            NOW,
        )
        .unwrap()
    });
    c.run(|tx| reorder(tx, key, 1).unwrap());
    let id = c.run(|tx| {
        let mut span = region(c.rev, 0, 2);
        span.start.paragraph_id = "a".into();
        span.end.paragraph_id = "a".into();
        let anchor = anchor::create(tx, c.target, "outline", "m04_tl", &span, NOW).unwrap();
        let id = Uuid::new_v4();
        tx.execute(
            "INSERT INTO tl_mentions(mention_id, context_id, subject_id, subject_kind,
            mention_code, scene_id, scene_part_id, anchor_id, binding_no)
            VALUES(?1, ?2, ?3, 'tl_scene', 'present', ?3, ?4, ?5, 1)",
            params![
                id.as_bytes(),
                c.f.context.to_bytes(),
                c.scene.as_bytes(),
                key.part_id.as_bytes(),
                anchor.as_bytes()
            ],
        )
        .unwrap();
        id
    });
    let right = c.run(|tx| split(tx, key, Outline, at(60), None, NOW).unwrap());
    let parts = c.read();
    assert_eq!(parts[0].key, key);
    assert_eq!(parts[1].key, right);
    assert_eq!(parts[3].key, c.part);
    assert_eq!(parts[0].description.as_deref(), Some("outline"));
    assert!(parts[1].outline.is_some() && parts[1].prose.is_none());
    c.check(id, c.scene, Some(right));
}

// Nghiệm thu P-M21: báo mơ hồ trước, gắn lại rồi mất lần nữa dùng khóa mới.
#[test]
fn issues_follow_each_role_and_last_good_binding() {
    let c = Case::new();
    let original = c.read();
    let first = c.run(|tx| {
        let issue = report(tx, c.part, Outline, Problem::Ambiguous, NOW).unwrap();
        let changes = tx.total_changes();
        assert_eq!(
            report(tx, c.part, Outline, Problem::Lost, NOW).unwrap(),
            issue
        );
        assert_eq!(changes, tx.total_changes());
        let b = anchor::read_current(tx, original[1].outline.unwrap().0)
            .unwrap()
            .unwrap();
        assert_eq!(b.attachment, Attachment::Lost);
        let code: String = tx
            .query_row(
                "SELECT issue_code FROM tl_anchor_issues WHERE issue_id=?1",
                [issue.as_bytes()],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(code, "ambiguous");
        issue
    });
    assert_eq!(c.split(60, None).unwrap_err().code, "conflict.state");
    let prose = c.lost();
    c.run(|tx| relink(tx, c.part, Outline, &region(c.rev, 13, 41), NOW).unwrap());
    resolved(&c, first, "relinked");
    assert_eq!(prose, c.lost());
    c.run(|tx| {
        let next = report(tx, c.part, Outline, Problem::Lost, NOW).unwrap();
        assert_ne!(first, next);
        let n: i64 = tx
            .query_row(
                "SELECT original_binding_no FROM tl_anchor_issues WHERE issue_id=?1",
                [next.as_bytes()],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 3);
    });
}

// Nghiệm thu P-M21: gắn vào phần mô tả rồi tách Dàn ý giữ nguyên Bản văn.
#[test]
fn attaches_both_roles_and_splits_outline() {
    let c = Case::new();
    let key = c.read()[0].key;
    c.run(|tx| {
        for role in [Outline, Prose] {
            attach(tx, key, role, c.target, &region(c.rev, 0, 120), NOW).unwrap();
        }
        assert_eq!(
            attach(tx, key, Prose, c.target, &region(c.rev, 0, 20), NOW)
                .unwrap_err()
                .code,
            "conflict.state"
        );
    });
    let old = c.read();
    let right = c.run(|tx| split(tx, key, Outline, at(60), None, NOW).unwrap());
    let rows = c.read();
    assert_eq!(rows[0].key, key);
    assert_eq!(rows[0].prose, old[0].prose);
    assert_ne!(rows[0].outline, old[0].outline);
    assert_eq!(rows[1].key, right);
    assert!(rows[1].prose.is_none() && rows[1].outline.is_some());
    assert_eq!(rows[2].key, c.part);
}

// Nghiệm thu P-M21 B1: mẫu đã phát hành dùng scene_prose cho neo 0x17.
#[test]
fn review_b1_reports_sample_loss_once() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let sample = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
    ));
    let context = ContextId::from_bytes(0x11_u128.to_be_bytes());
    let scene = Uuid::from_u128(0x26);
    let id = Uuid::from_u128(0x17);
    vault
        .write(DbFile::Workspace, |tx| {
            let (_, body) = sample.split_once("BEGIN;").unwrap();
            tx.execute_batch(body.split_once("COMMIT;").unwrap().0)?;
            let parts = list(tx, context, scene)?;
            let key = parts[0].key;
            assert_eq!(key.part_id, Uuid::from_u128(0x27));
            assert_eq!(parts[0].prose, Some((id, 1)));
            let original = anchor::read_binding(tx, id, 1)?.unwrap();
            assert_eq!(original.anchor_role, "scene_prose");
            let issue = report(tx, key, Prose, Problem::Lost, NOW)?;
            let changes = tx.total_changes();
            assert_eq!(report(tx, key, Prose, Problem::Lost, NOW)?, issue);
            assert_eq!(tx.total_changes(), changes);
            assert_eq!(list(tx, context, scene)?, parts);
            assert_eq!(anchor::read_binding(tx, id, 1)?.unwrap(), original);
            let lost = anchor::read_current(tx, id)?.unwrap();
            assert_eq!((lost.binding_no, lost.attachment), (2, Attachment::Lost));
            assert_eq!(lost.anchor_role, "scene_prose");
            let count: i64 = tx.query_row(
                "SELECT count(*) FROM anchor_revisions WHERE anchor_id=?1",
                [id.as_bytes()],
                |r| r.get(0),
            )?;
            assert_eq!(count, 2);
            let issues: i64 = tx.query_row(
                "SELECT count(*) FROM tl_anchor_issues
            WHERE context_id=?1 AND scene_part_id=?2",
                params![context.to_bytes(), key.part_id.as_bytes()],
                |r| r.get(0),
            )?;
            assert_eq!(issues, 1);
            assert!(
                tx.prepare(
                    "SELECT 1 FROM tl_anchor_issues WHERE issue_id=?1
            AND original_anchor_id=?2 AND original_binding_no=1 AND anchor_role='prose'
            AND issue_code='lost' AND resolved_utc_ms IS NULL"
                )?
                .exists(params![issue.as_bytes(), id.as_bytes()])?
            );
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M21 B1: đóng đúng việc mà không đổi vai đã lưu ở N3.
#[test]
fn review_b1_relinks_scene_prose_without_rewriting_history() {
    let c = Case::with_prose_role("scene_prose");
    let id = c.read()[1].prose.unwrap().0;
    let issue = c.lost();
    let range = region(c.rev, 5, 75);
    c.run(|tx| {
        relink(tx, c.part, Prose, &range, NOW).unwrap();
        let current = anchor::read_current(tx, id).unwrap().unwrap();
        assert_eq!(current.anchor_role, "scene_prose");
        assert_eq!(current.attachment, Attachment::Relinked);
        assert_eq!(current.range, range);
        let first = anchor::read_binding(tx, id, 1).unwrap().unwrap();
        assert_eq!(first.range, region(c.rev, 0, 120));
        assert_eq!(first.anchor_role, "scene_prose");
    });
    resolved(&c, issue, "relinked");
    assert_eq!(c.read()[1].prose, Some((id, 3)));
}

// Nghiệm thu P-M21 B1: ngoại lệ Bản văn không áp dụng cho Dàn ý.
#[test]
fn review_b1_rejects_scene_prose_in_outline_slot() {
    let c = Case::with_prose_role("scene_prose");
    c.run(|tx| {
        tx.execute(
            "UPDATE tl_scene_parts SET outline_anchor_id=prose_anchor_id,
            outline_binding_no=prose_binding_no WHERE context_id=?1 AND scene_part_id=?2",
            params![c.f.context.to_bytes(), c.part.part_id.as_bytes()],
        )
        .unwrap();
        let changes = tx.total_changes();
        assert_eq!(
            report(tx, c.part, Outline, Problem::Lost, NOW)
                .unwrap_err()
                .code,
            "conflict.state"
        );
        assert_eq!(tx.total_changes(), changes);
    });
}

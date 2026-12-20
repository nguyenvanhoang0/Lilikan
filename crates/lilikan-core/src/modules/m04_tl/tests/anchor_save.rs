//! Nghiệm thu P-A47 qua lệnh lưu N3 và giao dịch Workspace thật.

use super::*;
use crate::foundation::n1_vault::object_registry::create_object;
use crate::foundation::n3_editor::{
    DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, EdDocSaveRes, Editor, SaveKind,
    anchor::{
        self, AnchorBinding, AnchorRange, AnchorSaveHook, AnchorSaveNotice, Attachment, Boundary,
    },
};
use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};

const PANE: &str = "main";
const BASE: &[(&str, &str)] = &[("p3", "ABcdEF"), ("p4", "GHI"), ("p5", "khác")];
const REMOVED: &[(&str, &str)] = &[("p4", "GHI"), ("p5", "khác")];

struct SaveFixture {
    fixture: Fixture,
    editor: Editor,
    token: Uuid,
    target: DocTarget,
    initial: Uuid,
    anchor_id: Uuid,
    scene: Uuid,
    timeline: TimelineKey,
    part: Uuid,
}

impl SaveFixture {
    fn new(end: (&str, i64)) -> Self {
        let fixture = Fixture::new();
        let editor = Editor::new(fixture.vault.clone());
        let doc_id = editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: fixture.context,
                volume_id: None,
                title: "Chương thử".into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        let target = DocTarget {
            doc_id,
            context_id: fixture.context,
        };
        let token = editor.acquire_edit_rights(target, PANE).unwrap();
        let blank = editor
            .ed_doc_open(EdDocOpenReq {
                target,
                pane_id: PANE.into(),
                is_main_pane: true,
                workspace_key: None,
            })
            .unwrap()
            .revision_id;
        let initial = editor
            .ed_doc_save(request(target, token, blank, BASE))
            .unwrap()
            .revision_id;
        let timeline = fixture.timeline();
        let scene = fixture.scene(timeline, "Trả kiếm");
        let part = Uuid::new_v4();
        let anchor_id = fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                let anchor = anchor::create(
                    tx,
                    target,
                    "scene_prose",
                    "m04_tl",
                    &range(initial, ("p3", 2), end),
                    NOW,
                )?;
                tx.execute(
                    "INSERT INTO tl_scene_parts
                        (context_id, scene_id, scene_part_id, part_order, prose_anchor_id, prose_binding_no)
                     VALUES (?1, ?2, ?3, 1, ?4, 1)",
                    params![target.context_id.to_bytes(), scene.as_bytes(), part.as_bytes(), anchor.as_bytes()],
                )?;
                Ok(anchor)
            })
            .unwrap();
        Self {
            fixture,
            editor,
            token,
            target,
            initial,
            anchor_id,
            scene,
            timeline,
            part,
        }
    }

    fn request(&self, parent: Uuid, paragraphs: &[(&str, &str)]) -> EdDocSaveReq {
        request(self.target, self.token, parent, paragraphs)
    }

    fn send(&self, req: EdDocSaveReq) -> Result<EdDocSaveRes, AppError> {
        self.editor
            .ed_doc_save_with_hooks(req, &[&TimelineAnchorSave])
    }

    fn save(&self, parent: Uuid, paragraphs: &[(&str, &str)]) -> Uuid {
        self.send(self.request(parent, paragraphs))
            .unwrap()
            .revision_id
    }

    fn read<T>(&self, read: impl FnOnce(&Connection) -> Result<T, AppError>) -> T {
        self.fixture.vault.read(DbFile::Workspace, read).unwrap()
    }

    fn binding(&self, number: i64) -> AnchorBinding {
        self.read(|conn| anchor::read_binding(conn, self.anchor_id, number))
            .unwrap()
    }

    fn current(&self) -> AnchorBinding {
        self.read(|conn| anchor::read_current(conn, self.anchor_id))
            .unwrap()
    }

    fn counts(&self) -> [i64; 4] {
        self.read(counts)
    }
}

fn request(
    target: DocTarget,
    token: Uuid,
    parent: Uuid,
    paragraphs: &[(&str, &str)],
) -> EdDocSaveReq {
    let nodes: Vec<_> = paragraphs
        .iter()
        .map(|(id, text)| {
            json!({
                "type": "paragraph", "attrs": {"id": id},
                "content": [{"type": "text", "text": text}]
            })
        })
        .collect();
    EdDocSaveReq {
        op_id: OpId::new(),
        target,
        pane_id: PANE.into(),
        edit_token: token,
        expected_rev: parent,
        save_kind: SaveKind::Auto,
        content: json!({"type": "doc", "content": nodes}),
    }
}

fn range(revision_id: Uuid, start: (&str, i64), end: (&str, i64)) -> AnchorRange {
    let boundary = |(paragraph_id, offset): (&str, i64)| Boundary {
        paragraph_id: paragraph_id.into(),
        offset,
    };
    AnchorRange {
        revision_id,
        start: boundary(start),
        end: boundary(end),
    }
}

fn counts(conn: &Connection) -> Result<[i64; 4], AppError> {
    Ok(conn.query_row(
        "SELECT (SELECT count(*) FROM anchor_revisions),
                (SELECT count(*) FROM tl_anchor_issues),
                (SELECT count(*) FROM review_queue WHERE item_kind = 'anchor_relink'),
                (SELECT count(*) FROM core_events WHERE event_kind = 'tl.anchor_lost')",
        [],
        |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?]),
    )?)
}

fn assert_loss(f: &SaveFixture, binding_no: i64, problem: &str, affected: &[(Uuid, Uuid)]) {
    let original = f.binding(binding_no);
    let lost = f.current();
    assert_eq!(lost.attachment, Attachment::Lost);
    assert_eq!(lost.binding_no, binding_no + 1);
    assert_eq!(lost.range, original.range);
    assert_eq!(lost.boundary_excerpt, original.boundary_excerpt);
    f.read(|conn| {
        let mut expected_parts: Vec<(Uuid, i64, String)> = affected.iter().map(|(_, part)| (*part, binding_no, problem.into())).collect();
        expected_parts.sort();
        let issues = conn
            .prepare(
                "SELECT scene_part_id, original_binding_no, issue_code FROM tl_anchor_issues
                 WHERE original_anchor_id = ?1 AND anchor_role = 'prose'
                   AND resolved_utc_ms IS NULL ORDER BY scene_part_id",
            )?
            .query_map([f.anchor_id.as_bytes()], |r| Ok((Uuid::from_bytes(r.get(0)?), r.get(1)?, r.get::<_, String>(2)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(issues, expected_parts);
        for (scene, part) in affected {
            let parts = super::super::parts::list(conn, f.target.context_id, *scene)?;
            let part = parts.iter().find(|p| p.key.part_id == *part).unwrap();
            assert_eq!(part.prose, Some((f.anchor_id, binding_no)));
        }
        let mut scenes: Vec<_> = affected.iter().map(|(scene, _)| *scene).collect();
        scenes.sort();
        scenes.dedup();
        let target: (Uuid, String, String, String, Uuid, Uuid) = conn.query_row(
            "SELECT target_id, target_kind, dedupe_key, state, scope_id, context_id FROM review_queue
             WHERE source_part = 'm04_tl' AND item_kind = 'anchor_relink'",
            [],
            |r| Ok((Uuid::from_bytes(r.get(0)?), r.get(1)?, r.get(2)?, r.get(3)?, Uuid::from_bytes(r.get(4)?), Uuid::from_bytes(r.get(5)?))),
        )?;
        assert_eq!(target, (scenes[0], "tl_scene".into(), format!("anchor:{}", f.anchor_id), "open".into(), f.fixture.story.0, f.target.context_id.0));
        let payload: String = conn.query_row(
            "SELECT payload FROM core_events WHERE event_kind = 'tl.anchor_lost'
             AND scope_id = ?1 AND context_id = ?2",
            params![f.fixture.story.to_bytes(), f.target.context_id.to_bytes()],
            |r| r.get(0),
        )?;
        assert_eq!(serde_json::from_str::<Value>(&payload).unwrap(), json!({
            "anchor_id": f.anchor_id, "binding_no": binding_no, "scene_ids": scenes, "problem": problem,
        }));
        Ok(())
    });
}

// Nghiệm thu P-A47 ca 1: hồi quy, xanh trên mã cũ. Chỉ đổi đoạn ngoài vùng neo.
#[test]
fn untouched_range_keeps_its_original_binding() {
    let f = SaveFixture::new(("p3", 4));
    let revision = f.save(
        f.initial,
        &[("p3", "ABcdEF"), ("p4", "khác"), ("p5", "khác")],
    );
    assert_ne!(revision, f.initial);
    assert_eq!(f.current(), f.binding(1));
    assert_eq!(f.counts(), [1, 0, 0, 0]);
}

// Nghiệm thu P-A47 ca 2: thêm ba scalar NFD trước vùng qua hai đoạn.
#[test]
fn relink_moves_part_and_preserves_historical_binding() {
    let f = SaveFixture::new(("p4", 1));
    let original = f.current();
    let revision = f.save(
        f.initial,
        &[("p3", "e\u{301} ABcdEF"), ("p4", "GHI"), ("p5", "khác")],
    );
    let current = f.current();
    assert_eq!(current.attachment, Attachment::Relinked);
    assert_eq!(current.range, range(revision, ("p3", 5), ("p4", 1)));
    assert_eq!(current.boundary_excerpt, original.boundary_excerpt);
    assert_eq!(f.binding(1), original);
    assert_eq!(f.counts(), [2, 0, 0, 0]);
    f.read(|conn| {
        let parts = super::super::parts::list(conn, f.target.context_id, f.scene)?;
        assert_eq!(parts[0].prose, Some((f.anchor_id, 2)));
        Ok(())
    });
    f.save(revision, REMOVED);
    assert_loss(&f, 2, "lost", &[(f.scene, f.part)]);
}

// Nghiệm thu P-A47 ca 3: mất ID đoạn biên, giữ vùng gốc và mở việc trong lượt lưu.
#[test]
fn deleting_a_boundary_preserves_the_original_range() {
    let f = SaveFixture::new(("p3", 4));
    f.save(f.initial, REMOVED);
    assert_loss(&f, 1, "lost", &[(f.scene, f.part)]);
    assert_eq!(f.counts(), [2, 1, 1, 1]);
}

// Nghiệm thu P-A47 ca 4: đoạn còn nhưng dấu vùng không còn lần khớp nào.
#[test]
fn editing_inside_the_range_reports_loss() {
    let f = SaveFixture::new(("p3", 4));
    f.save(
        f.initial,
        &[("p3", "ABxyEF"), ("p4", "GHI"), ("p5", "khác")],
    );
    assert_loss(&f, 1, "lost", &[(f.scene, f.part)]);
    assert_eq!(f.counts(), [2, 1, 1, 1]);
}

// Nghiệm thu P-A47 ca 5: đoạn còn, vùng cũ đổi và dấu vùng có hai vị trí.
#[test]
fn two_matches_in_the_same_paragraph_report_ambiguity() {
    let f = SaveFixture::new(("p3", 4));
    f.save(
        f.initial,
        &[("p3", "AABcdEFBcdEF"), ("p4", "GHI"), ("p5", "khác")],
    );
    assert_loss(&f, 1, "ambiguous", &[(f.scene, f.part)]);
    assert_eq!(f.counts(), [2, 1, 1, 1]);
}

// Nghiệm thu P-A47 ca 6 và 10: xác minh lượt gây mất, lượt gửi lại và lượt lưu tiếp.
#[test]
fn replay_and_the_next_save_keep_one_open_issue() {
    let f = SaveFixture::new(("p3", 4));
    let first = f.request(f.initial, REMOVED);
    let mut replay = f.request(f.initial, REMOVED);
    replay.op_id = first.op_id;
    let revision = f.send(first).unwrap().revision_id;
    assert_eq!(f.counts(), [2, 1, 1, 1]);
    assert_eq!(f.send(replay).unwrap().revision_id, revision);
    assert_eq!(f.save(revision, REMOVED), revision);
    assert_eq!(f.counts(), [2, 1, 1, 1]);
    assert_ne!(f.save(revision, &[("p4", "GHI"), ("p5", "mới")]), revision);
    assert_eq!(f.counts(), [2, 1, 1, 1]);
}

struct UnexpectedScan;

impl AnchorSaveHook for UnexpectedScan {
    fn owner_part(&self) -> &'static str {
        TimelineAnchorSave.owner_part()
    }

    fn accepts(&self, _: &Transaction<'_>, _: DocTarget) -> Result<bool, AppError> {
        panic!("save must return before consulting the anchor hook");
    }

    fn apply(&self, _: &Transaction<'_>, _: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        panic!("save must return before applying the anchor hook");
    }
}

// Ca kề 10: lần gắn vẫn còn hiệu lực, nên chỉ có đường trả sớm mới bỏ qua điểm nối.
#[test]
fn replay_and_unchanged_save_return_before_scanning_active_anchors() {
    let f = SaveFixture::new(("p3", 4));
    let paragraphs = &[("p3", "ABcdEF"), ("p4", "GHI"), ("p5", "mới")];
    let first = f.request(f.initial, paragraphs);
    let mut replay = f.request(f.initial, paragraphs);
    replay.op_id = first.op_id;
    let revision = f.send(first).unwrap().revision_id;
    for req in [replay, f.request(revision, paragraphs)] {
        assert_eq!(
            f.editor
                .ed_doc_save_with_hooks(req, &[&UnexpectedScan])
                .unwrap()
                .revision_id,
            revision,
        );
    }
    assert_eq!(f.counts(), [1, 0, 0, 0]);
}

// Ca kề 6 và 10: hồi quy, xanh trên mã cũ, với dấu mất được ghi sẵn qua API M4.
#[test]
fn a_preexisting_lost_binding_is_skipped_on_later_saves() {
    use super::super::parts::{PartKey, Problem, Role, report};

    let f = SaveFixture::new(("p3", 4));
    f.fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            report(
                tx,
                PartKey {
                    context_id: f.target.context_id,
                    part_id: f.part,
                },
                Role::Prose,
                Problem::Lost,
                NOW,
            )?;
            Ok(())
        })
        .unwrap();
    let first = f.request(f.initial, REMOVED);
    let mut replay = f.request(f.initial, REMOVED);
    replay.op_id = first.op_id;
    let revision = f.send(first).unwrap().revision_id;
    assert_eq!(f.send(replay).unwrap().revision_id, revision);
    assert_ne!(f.save(revision, &[("p4", "GHI"), ("p5", "mới")]), revision);
    assert_eq!(f.counts(), [2, 1, 0, 0]);
}

// Nghiệm thu P-A47 ca 7: hồi quy, xanh trên mã cũ. Timeline tắt vẫn cho ghi Doc.
#[test]
fn disabled_timeline_keeps_the_original_binding() {
    let f = SaveFixture::new(("p3", 4));
    set_feature(&f.fixture.vault, ScopeTarget::Story(f.fixture.story), false);
    assert_ne!(f.save(f.initial, REMOVED), f.initial);
    assert_eq!(f.current(), f.binding(1));
    assert_eq!(f.counts(), [1, 0, 0, 0]);
}

// Ca kề 7: API lõi không đăng ký điểm nối thì không đổi neo.
#[test]
fn save_without_registered_hooks_keeps_the_original_binding() {
    let f = SaveFixture::new(("p3", 4));
    let revision = f
        .editor
        .ed_doc_save(f.request(f.initial, REMOVED))
        .unwrap()
        .revision_id;
    assert_ne!(revision, f.initial);
    assert_eq!(f.current(), f.binding(1));
    assert_eq!(f.counts(), [1, 0, 0, 0]);
}

// Nghiệm thu P-A47 ca 8: hai cảnh cùng lần gắn, mỗi phần có việc riêng.
#[test]
fn shared_binding_creates_one_loss_and_reports_both_scenes() {
    let f = SaveFixture::new(("p3", 4));
    let other_scene = f.fixture.scene(f.timeline, "Cảnh khác");
    // Thứ tự phần ngược thứ tự cảnh để bắt lỗi chọn cảnh đích theo phần đầu.
    let other_part = if other_scene > f.scene {
        Uuid::nil()
    } else {
        Uuid::max()
    };
    f.fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO tl_scene_parts
                (context_id, scene_id, scene_part_id, part_order, prose_anchor_id, prose_binding_no)
             VALUES (?1, ?2, ?3, 1, ?4, 1)",
                params![
                    f.target.context_id.to_bytes(),
                    other_scene.as_bytes(),
                    other_part.as_bytes(),
                    f.anchor_id.as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    f.save(f.initial, REMOVED);
    assert_loss(
        &f,
        1,
        "lost",
        &[(f.scene, f.part), (other_scene, other_part)],
    );
    assert_eq!(f.counts(), [2, 2, 1, 1]);
}

// Điều kiện duyệt P-A47: neo cùng Doc có vùng trùng nhưng ở ngữ cảnh khác.
#[test]
fn the_same_doc_in_another_context_is_untouched() {
    let f = SaveFixture::new(("p3", 4));
    let other = ContextId::new();
    let other_revision = Uuid::new_v4();
    let other_anchor = f.fixture.vault.write(DbFile::Workspace, |tx| {
        create_object(tx, other.0, "context", Some(f.fixture.story.0), NOW)?;
        tx.execute(
            "INSERT INTO contexts (context_id, scope_id, parent_context_id, context_kind, created_utc_ms)
             VALUES (?1, ?2, ?3, 'branch', ?4)",
            params![other.to_bytes(), f.fixture.story.to_bytes(), f.target.context_id.to_bytes(), NOW],
        )?;
        tx.execute(
            "INSERT INTO doc_revisions
                (revision_id, doc_id, version_id, context_id, content_key, save_kind, saved_utc_ms, write_seq)
             SELECT ?1, doc_id, version_id, ?2, content_key, 'branch', ?3,
                    (SELECT MAX(write_seq) + 1 FROM doc_revisions)
             FROM doc_revisions WHERE revision_id = ?4",
            params![other_revision.as_bytes(), other.to_bytes(), NOW, f.initial.as_bytes()],
        )?;
        anchor::create(
            tx, DocTarget { context_id: other, ..f.target }, "scene_prose", "m04_tl",
            &range(other_revision, ("p3", 2), ("p3", 4)), NOW,
        )
    }).unwrap();
    let before = f.read(|conn| anchor::read_current(conn, other_anchor));
    let moved = f.save(
        f.initial,
        &[("p3", "xABcdEF"), ("p4", "GHI"), ("p5", "khác")],
    );
    assert_eq!(f.current().range, range(moved, ("p3", 3), ("p3", 5)));
    assert_eq!(
        f.read(|conn| anchor::read_current(conn, other_anchor)),
        before
    );
    f.save(moved, REMOVED);
    assert_eq!(
        f.read(|conn| anchor::read_current(conn, other_anchor)),
        before
    );
    assert_eq!(f.counts(), [4, 1, 1, 1]);
}

// Nghiệm thu P-A47 ca 9: lỗi sau khi điểm nối đã ghi dấu mất làm quay lui lượt lưu.
#[test]
fn hook_failure_rolls_back_the_entire_save() {
    let f = SaveFixture::new(("p3", 4));
    let req = f.request(f.initial, REMOVED);
    let revision = req.op_id.0;
    f.fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(&format!(
                "CREATE TRIGGER fail_relink_queue BEFORE INSERT ON review_queue
             WHEN NEW.item_kind = 'anchor_relink'
               AND EXISTS (SELECT 1 FROM doc_revisions WHERE revision_id = x'{}')
               AND EXISTS (SELECT 1 FROM tl_anchor_issues)
             BEGIN SELECT RAISE(ABORT, 'Anchor queue failure after issue and revision'); END",
                revision.simple(),
            ))?;
            Ok(())
        })
        .unwrap();
    let error = f
        .send(req)
        .expect_err("timeline hook must fail after its partial writes");
    assert_eq!(error.code, "db.integrity");
    assert!(
        error
            .detail
            .is_some_and(|detail| detail.contains("Anchor queue failure after issue and revision"))
    );
    assert_rolled_back(&f, revision);
}

struct FailAfterTimelineWrites(Uuid);

impl AnchorSaveHook for FailAfterTimelineWrites {
    fn owner_part(&self) -> &'static str {
        TimelineAnchorSave.owner_part()
    }

    fn accepts(&self, tx: &Transaction<'_>, target: DocTarget) -> Result<bool, AppError> {
        TimelineAnchorSave.accepts(tx, target)
    }

    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        TimelineAnchorSave.apply(tx, notice)?;
        assert!(has_revision(tx, self.0)?);
        assert_eq!(counts(tx)?, [2, 1, 1, 1]);
        Err(AppError::new("conflict.state").with_detail("Injected error after Timeline writes"))
    }
}

// Điều kiện duyệt ca 9: điểm nối thấy đủ kết quả trong giao dịch rồi trả lỗi.
#[test]
fn registered_hook_failure_after_the_event_rolls_back_every_write() {
    let f = SaveFixture::new(("p3", 4));
    let req = f.request(f.initial, REMOVED);
    let revision = req.op_id.0;
    let error = f
        .editor
        .ed_doc_save_with_hooks(req, &[&FailAfterTimelineWrites(revision)])
        .unwrap_err();
    assert_eq!(
        error,
        AppError::new("conflict.state").with_detail("Injected error after Timeline writes")
    );
    assert_rolled_back(&f, revision);
}

fn has_revision(conn: &Connection, revision: Uuid) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM doc_revisions WHERE revision_id = ?1)",
        [revision.as_bytes()],
        |r| r.get(0),
    )?)
}

fn assert_rolled_back(f: &SaveFixture, revision: Uuid) {
    f.read(|conn| {
        assert!(!has_revision(conn, revision)?);
        let doc_event: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM core_events WHERE event_kind = 'doc.saved'
             AND json_extract(payload, '$.revision_id') = ?1)",
            [revision.to_string()],
            |r| r.get(0),
        )?;
        assert!(!doc_event);
        assert_eq!(counts(conn)?, [1, 0, 0, 0]);
        Ok(())
    });
    let opened = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            target: f.target,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap();
    assert_eq!(opened.revision_id, f.initial);
    assert_eq!(f.current(), f.binding(1));
}

//! Nghiệm thu P-B56 qua IPC trên kho thật: các lệnh `ver_*`, dò neo khi khôi phục, quyền sửa và sao lưu.
use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use lilikan_core::{
    common::{
        error::AppError,
        id::{ContextId, DocId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            package::{ModuleRecords, PackageCodec, PackageSelection},
            storage::DbFile,
        },
        n3_editor::{
            DocTarget,
            anchor::{self, AnchorBinding, AnchorRange, Attachment, Boundary},
        },
        n4_versions::prune_history,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use tauri::Manager;
use uuid::Uuid;

use super::{Harness, PANE_ID, WORKSPACE_KEY, op, revision_count};
use crate::state::{AppState, utc_now_ms};

const WAIT: Duration = Duration::from_secs(15);

#[derive(Default)]
struct CaptureCounter {
    /// Chỉ lượt chụp của Truyện; gói Toàn Thư viện theo nhịp riêng (P-A92).
    calls: AtomicUsize,
}

impl PackageCodec for CaptureCounter {
    fn name(&self) -> &str {
        "version_backup_counter"
    }

    fn capture(
        &self,
        workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let library = workspace.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| row.get(0),
        )?;
        if !selection.contains_scope(Uuid::from_bytes(library)) {
            self.calls.fetch_add(1, Ordering::AcqRel);
        }
        Ok(ModuleRecords::default())
    }
}

struct Fixture {
    // Hủy Harness và đóng kho trước khi TempDir xóa dữ liệu.
    app: Harness,
    _root: tempfile::TempDir,
    data: PathBuf,
    folder: PathBuf,
    backup: PathBuf,
    counter: Arc<CaptureCounter>,
    vault_id: Value,
    story: Value,
    context: Value,
    doc: Value,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("data");
        let folder = root.path().join("vault");
        let backup = root.path().join("backup");
        fs::create_dir(&folder).unwrap();
        fs::create_dir(&backup).unwrap();
        let counter = Arc::new(CaptureCounter::default());
        let app = harness_with_counter(&data, &folder, counter.clone());
        let vault_id = app.open_vault()["vault_id"].clone();
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let context = app.call("lib_story_get", json!({ "story_id": story }))["context_id"].clone();
        let chapter = app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": story, "context_id": context, "volume_id": null }),
        );
        let doc = chapter["doc_id"].clone();
        let fixture = Self {
            _root: root,
            data,
            folder,
            backup,
            counter,
            app,
            vault_id,
            story,
            context,
            doc,
        };
        fixture.enable_timeline();
        fixture
    }

    fn enable_timeline(&self) {
        let story: StoryId = serde_json::from_value(self.story.clone()).unwrap();
        cfg_module_set(
            &self.vault(),
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Module {
                    module_code: "m04_tl".into(),
                    level: ModuleLevel::Basic.into(),
                },
            },
            utc_now_ms().unwrap(),
        )
        .unwrap();
    }

    fn state(&self) -> tauri::State<'_, AppState> {
        self.app._app.state::<AppState>()
    }

    fn vault(&self) -> lilikan_core::foundation::n1_vault::storage::Vault {
        self.state().session().unwrap().vault.clone()
    }

    fn target(&self) -> DocTarget {
        DocTarget {
            context_id: serde_json::from_value::<ContextId>(self.context.clone()).unwrap(),
            doc_id: serde_json::from_value::<DocId>(self.doc.clone()).unwrap(),
        }
    }

    fn reopen(&mut self) {
        self.state().close_vault();
        self.counter.calls.store(0, Ordering::Release);
        self.app = harness_with_counter(&self.data, &self.folder, self.counter.clone());
        let opened = self.app.open_vault();
        assert_eq!(opened["vault_id"], self.vault_id);
    }

    fn open_doc(&self) -> Value {
        self.app.call(
            "ed_doc_open",
            json!({
                "context_id": self.context,
                "doc_id": self.doc,
                "pane_id": PANE_ID,
                "is_main_pane": true,
                "workspace_key": WORKSPACE_KEY
            }),
        )
    }

    // Mở lại sau một lượt ghi phiên bản: không gửi khóa không gian nên lõi trả bản đang viết.
    fn reopen_working(&self) -> Value {
        self.app.call(
            "ed_doc_open",
            json!({
                "context_id": self.context,
                "doc_id": self.doc,
                "pane_id": PANE_ID,
                "is_main_pane": true,
                "workspace_key": null
            }),
        )
    }

    fn save_paragraphs(
        &self,
        expected_rev: &Value,
        save_kind: &str,
        paragraphs: &[(&str, &str)],
    ) -> Value {
        self.try_save_paragraphs(expected_rev, save_kind, paragraphs)
            .unwrap()
    }

    fn try_save_paragraphs(
        &self,
        expected_rev: &Value,
        save_kind: &str,
        paragraphs: &[(&str, &str)],
    ) -> Result<Value, Value> {
        self.app.invoke(
            "ed_doc_save",
            json!({
                "op_id": op(),
                "context_id": self.context,
                "doc_id": self.doc,
                "pane_id": PANE_ID,
                "expected_rev": expected_rev,
                "save_kind": save_kind,
                "content": paragraphs_content(paragraphs),
            }),
        )
    }

    fn add_chapter_doc(&self) -> Value {
        self.app.call(
            "lib_chapter_create",
            json!({
                "op_id": op(),
                "story_id": self.story,
                "context_id": self.context,
                "volume_id": null
            }),
        )["doc_id"]
            .clone()
    }

    fn ver_list(&self) -> Value {
        self.app.call(
            "ver_list",
            json!({ "context_id": self.context, "doc_id": self.doc }),
        )
    }

    fn ver_create(
        &self,
        op_id: &str,
        expected_rev: &Value,
        source_revision_id: Option<&Value>,
        label: Option<&str>,
    ) -> Value {
        self.app.call(
            "ver_create",
            json!({
                "op_id": op_id,
                "context_id": self.context,
                "doc_id": self.doc,
                "expected_rev": expected_rev,
                "source_revision_id": source_revision_id,
                "label": label,
            }),
        )
    }

    fn ver_set_working(&self, expected_rev: &Value, version_id: &Value) -> Value {
        self.app.call(
            "ver_set_working",
            json!({ "op_id": op(), "context_id": self.context, "doc_id": self.doc,
                    "expected_rev": expected_rev, "version_id": version_id }),
        )
    }

    fn ver_set_main(&self, expected_rev: &Value, version_id: Option<&Value>) -> Value {
        self.app.call(
            "ver_set_main",
            json!({
                "op_id": op(),
                "context_id": self.context,
                "doc_id": self.doc,
                "expected_rev": expected_rev,
                "version_id": version_id,
            }),
        )
    }

    fn ver_restore(&self, op_id: &str, expected_rev: &Value, source_revision_id: &Value) -> Value {
        self.try_ver_restore(op_id, expected_rev, source_revision_id)
            .unwrap()
    }

    fn try_ver_restore(
        &self,
        op_id: &str,
        expected_rev: &Value,
        source_revision_id: &Value,
    ) -> Result<Value, Value> {
        self.app.invoke(
            "ver_restore",
            json!({
                "op_id": op_id,
                "context_id": self.context,
                "doc_id": self.doc,
                "expected_rev": expected_rev,
                "source_revision_id": source_revision_id,
            }),
        )
    }

    fn ver_compare(&self, before: &Value, after: &Value) -> Result<Value, Value> {
        self.app.invoke(
            "ver_compare",
            json!({
                "context_id": self.context,
                "doc_id": self.doc,
                "before_revision_id": before,
                "after_revision_id": after,
            }),
        )
    }

    fn ver_revision_get(&self, revision: &Value) -> Result<Value, Value> {
        self.app.invoke(
            "ver_revision_get",
            json!({ "context_id": self.context, "doc_id": self.doc, "revision_id": revision }),
        )
    }

    fn attach_scene_anchor(
        &self,
        revision_id: &Value,
        paragraph_id: &str,
        end_offset: i64,
    ) -> (Uuid, Uuid) {
        let scene_id: Uuid = serde_json::from_value(
            self.app.call(
                "tl_scene_create",
                json!({
                    "op_id": op(),
                    "context_id": self.context,
                    "timeline_name": "Timeline chính",
                    "fields": { "title": "Đêm trước khi đi" },
                    "position": { "volume_id": null, "before_scene_id": null }
                }),
            )["scene_id"]
                .clone(),
        )
        .unwrap();
        let target = self.target();
        let rev: Uuid = serde_json::from_value(revision_id.clone()).unwrap();
        let now = utc_now_ms().unwrap();
        let part_id = Uuid::new_v4();
        let anchor_id = self
            .vault()
            .write(DbFile::Workspace, |tx| {
                let anchor_id = anchor::create(
                    tx,
                    target,
                    "scene_prose",
                    "m04_tl",
                    &AnchorRange {
                        revision_id: rev,
                        start: Boundary {
                            paragraph_id: paragraph_id.into(),
                            offset: 0,
                        },
                        end: Boundary {
                            paragraph_id: paragraph_id.into(),
                            offset: end_offset,
                        },
                    },
                    now,
                )?;
                tx.execute(
                    "INSERT INTO tl_scene_parts
                        (context_id, scene_id, scene_part_id, part_order, prose_anchor_id, prose_binding_no)
                     VALUES (?1, ?2, ?3, 1, ?4, 1)",
                    params![
                        target.context_id.to_bytes(),
                        scene_id.as_bytes(),
                        part_id.as_bytes(),
                        anchor_id.as_bytes(),
                    ],
                )?;
                Ok(anchor_id)
            })
            .unwrap();
        (scene_id, anchor_id)
    }

    fn read<T>(&self, read: impl FnOnce(&Connection) -> Result<T, AppError>) -> T {
        self.vault().read(DbFile::Workspace, read).unwrap()
    }

    fn anchor_current(&self, anchor_id: Uuid) -> AnchorBinding {
        self.read(|conn| anchor::read_current(conn, anchor_id))
            .unwrap()
    }

    fn anchor_counts(&self) -> [i64; 3] {
        self.read(|conn| {
            Ok(conn.query_row(
                "SELECT (SELECT count(*) FROM anchor_revisions),
                        (SELECT count(*) FROM tl_anchor_issues),
                        (SELECT count(*) FROM review_queue WHERE item_kind = 'anchor_relink')",
                [],
                |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]),
            )?)
        })
    }

    fn scene_part_binding(&self, scene_id: Uuid) -> (Uuid, i64) {
        self.read(|conn| {
            Ok(conn.query_row(
                "SELECT prose_anchor_id, prose_binding_no FROM tl_scene_parts WHERE scene_id = ?1",
                [scene_id.as_bytes()],
                |row| {
                    let bytes: [u8; 16] = row.get(0)?;
                    Ok((Uuid::from_bytes(bytes), row.get(1)?))
                },
            )?)
        })
    }

    fn set_backup_destination(&self) {
        self.app.call(
            "cfg_local_set",
            json!({
                "op_id": op(),
                "key": "backup.destination",
                "target": null,
                "value": self.backup,
            }),
        );
    }

    fn leave_studio_and_wait(&self) {
        self.app.call(
            "vault_backup_auto",
            json!({ "op_id": op(), "trigger": "left_studio" }),
        );
        let session = self.state().session().unwrap();
        let deadline = Instant::now() + WAIT;
        while !session.automatic.is_idle() {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
    }

    /// Chính sách các gói của Truyện, không gồm gói Toàn Thư viện.
    fn backup_policies(&self) -> Vec<String> {
        self.read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT policy_code FROM backup_publications
                 WHERE scope_id IN (SELECT scope_id FROM scopes WHERE scope_kind = 'story')
                 ORDER BY rowid",
            )?;
            let rows = stmt.query_map([], |row| row.get(0))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    fn revisions(&self) -> i64 {
        revision_count(&self.data, &self.vault_id, &self.doc)
    }

    fn make_read_only(&mut self) {
        self.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO vault_capabilities
                        (capability_key, owner_part, format_version, need_to_write,
                         first_app_version, added_utc_ms)
                     VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        self.reopen();
        assert!(self.vault().is_read_only());
    }

    fn archive_doc(&self) {
        let doc_id: Uuid = serde_json::from_value(self.doc.clone()).unwrap();
        let now = utc_now_ms().unwrap();
        self.vault()
            .write(DbFile::Workspace, |tx| {
                archive(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId::new(),
                        root_object_id: doc_id,
                        reason: Some("test"),
                        now,
                    },
                    &[],
                )
            })
            .unwrap();
    }
}

fn harness_with_counter(
    data: &std::path::Path,
    folder: &std::path::Path,
    counter: Arc<CaptureCounter>,
) -> Harness {
    let picked = folder.to_path_buf();
    let mut state = AppState::new(
        data.to_path_buf(),
        Box::new(move || Some(picked.clone())),
        None,
    );
    state.backup_codec = Some(counter);
    Harness::start(state)
}

fn paragraphs_content(paragraphs: &[(&str, &str)]) -> Value {
    let nodes: Vec<_> = paragraphs
        .iter()
        .map(|(id, text)| {
            json!({
                "type": "paragraph",
                "attrs": { "id": id },
                "content": [{ "type": "text", "text": text }],
            })
        })
        .collect();
    json!({ "type": "doc", "content": nodes })
}

fn check_save_after_reopen(f: &Fixture, expected_rev: &Value) {
    let opened = f.open_doc();
    assert_eq!(opened["revision_id"], *expected_rev);
    let saved = f.save_paragraphs(expected_rev, "manual", &[("p1", "Lưu tiếp")]);
    assert_ne!(saved["revision_id"], *expected_rev);
}

fn version_tip(list: &Value, version_id: &Value) -> Value {
    list["versions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|version| version["version_id"] == *version_id)
        .unwrap()["tip_revision_id"]
        .clone()
}

fn assert_paragraph_text_changed(
    f: &Fixture,
    before: &Value,
    after: &Value,
    paragraph_id: &str,
    before_text: &str,
    after_text: &str,
) {
    let diff = f.ver_compare(before, after).unwrap();
    assert!(diff["added"].as_array().unwrap().is_empty(), "{diff}");
    assert!(diff["removed"].as_array().unwrap().is_empty(), "{diff}");
    assert!(diff["moved"].as_array().unwrap().is_empty(), "{diff}");
    let changed = diff["changed"].as_array().unwrap();
    assert_eq!(changed.len(), 1, "{diff}");
    assert_eq!(changed[0]["paragraph_id"], paragraph_id);
    assert_eq!(changed[0]["before"]["content"][0]["text"], before_text);
    assert_eq!(changed[0]["after"]["content"][0]["text"], after_text);
}

// Ca 1: khôi phục mốc qua lệnh thật giữ được neo cảnh khi đoạn 3 dời vị trí và lệch offset, mở lại kho giữa các bước.
#[test]
fn case_1_restore_relinks_moved_anchor_across_reopen() {
    let mut f = Fixture::new();
    let old_paragraphs = [
        ("p1", "Mở đầu"),
        ("p2", "Chuyển cảnh"),
        ("p3", "ABcdEF đêm vắng"),
    ];
    let moved_paragraphs = [
        ("p3", "XXABcdEF đêm vắng"),
        ("p1", "Mở đầu mới"),
        ("p2", "Chuyển cảnh"),
    ];

    let opened = f.open_doc();
    let r1 =
        f.save_paragraphs(&opened["revision_id"], "manual", &old_paragraphs)["revision_id"].clone();
    let (scene_id, anchor_id) = f.attach_scene_anchor(&r1, "p3", 6);
    let original = f.anchor_current(anchor_id);

    let v2 = f.ver_create(&op(), &r1, None, Some("v2"));
    let r_v2 = v2["revision_id"].clone();
    let r2 = f.save_paragraphs(&r_v2, "manual", &moved_paragraphs)["revision_id"].clone();
    let binding_after_save = f.anchor_current(anchor_id);
    assert_eq!(binding_after_save.attachment, Attachment::Relinked);
    assert_eq!(binding_after_save.binding_no, 2);
    // Cảnh mở ở đầu đoạn thì chữ thêm ở đầu đoạn thuộc cảnh (P-G36).
    assert_eq!(binding_after_save.range.start.offset, 0);
    assert_eq!(binding_after_save.range.end.offset, 8);

    f.reopen();
    let restored = f.ver_restore(&op(), &r2, &r1);
    let r3 = restored["revision_id"].clone();
    assert_eq!(f.scene_part_binding(scene_id).0, anchor_id);
    let binding_after_restore = f.anchor_current(anchor_id);
    assert_eq!(binding_after_restore.attachment, Attachment::Relinked);
    // Lần gắn do lượt lưu tạo được cập nhật tại chỗ, không thêm lần mới (P-G36).
    assert_eq!(
        binding_after_restore.binding_no,
        binding_after_save.binding_no
    );
    assert_eq!(
        binding_after_restore.range.start.offset,
        original.range.start.offset
    );
    assert_eq!(
        binding_after_restore.range.end.offset,
        original.range.end.offset
    );
    assert_eq!(
        f.scene_part_binding(scene_id).1,
        binding_after_restore.binding_no
    );

    f.reopen();
    let reopened = f.open_doc();
    assert_eq!(reopened["revision_id"], r3);
    assert_eq!(reopened["content"], paragraphs_content(&old_paragraphs));
    let saved = f.save_paragraphs(&r3, "auto", &old_paragraphs);
    assert_eq!(saved["revision_id"], r3);
}

// Ca 2: khôi phục mốc mất đoạn 3 làm neo mất và tạo việc anchor_relink; khôi phục về mốc có đoạn 3 thì cảnh trở lại và việc tự đóng (P-G36).
#[test]
fn case_2_restore_missing_paragraph_marks_anchor_lost_until_it_returns() {
    let f = Fixture::new();
    let without_p3 = [("p1", "Mở đầu"), ("p2", "Giữa chương")];
    let with_p3 = [
        ("p1", "Mở đầu"),
        ("p2", "Giữa chương"),
        ("p3", "Đêm trước khi đi"),
    ];

    let opened = f.open_doc();
    let r_missing =
        f.save_paragraphs(&opened["revision_id"], "manual", &without_p3)["revision_id"].clone();
    let r_with_p3 = f.save_paragraphs(&r_missing, "manual", &with_p3)["revision_id"].clone();
    let (scene_id, anchor_id) = f.attach_scene_anchor(&r_with_p3, "p3", 8);
    assert_eq!(f.anchor_counts(), [1, 0, 0]);

    let r_lost = f.ver_restore(&op(), &r_with_p3, &r_missing)["revision_id"].clone();
    let lost = f.anchor_current(anchor_id);
    assert_eq!(lost.attachment, Attachment::Lost);
    assert_eq!(lost.binding_no, 2);
    assert_eq!(f.anchor_counts(), [2, 1, 1]);

    // Khôi phục lại mốc có đoạn 3: chữ về đúng chỗ cũ nên phần cảnh sang lần gắn mới.
    f.ver_restore(&op(), &r_lost, &r_with_p3);
    let returned = f.anchor_current(anchor_id);
    assert_eq!(returned.attachment, Attachment::Relinked);
    assert_eq!(returned.binding_no, 3);
    assert_eq!(returned.range.start, lost.range.start);
    assert_eq!(returned.range.end, lost.range.end);
    assert_eq!(f.scene_part_binding(scene_id).1, 3);
    let open: i64 = f.read(|conn| {
        Ok(conn.query_row(
            "SELECT (SELECT count(*) FROM tl_anchor_issues WHERE resolved_utc_ms IS NULL)
                  + (SELECT count(*) FROM review_queue
                     WHERE item_kind = 'anchor_relink' AND state = 'open')",
            [],
            |row| row.get(0),
        )?)
    });
    assert_eq!(open, 0);
}

// Ca 3 (hồi quy): lưu một Chương có neo qua `ed_doc_save` chỉ dò một lần, tối đa 1 binding mới.
#[test]
fn case_3_save_scans_anchor_once() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let r1 = f.save_paragraphs(
        &opened["revision_id"],
        "manual",
        &[("p1", "Một"), ("p3", "ABcdEF")],
    )["revision_id"]
        .clone();
    let (_scene_id, anchor_id) = f.attach_scene_anchor(&r1, "p3", 6);
    assert_eq!(f.anchor_counts()[0], 1);

    f.save_paragraphs(&r1, "manual", &[("p3", "XXABcdEF"), ("p1", "Một đã sửa")]);
    let current = f.anchor_current(anchor_id);
    assert_eq!(current.attachment, Attachment::Relinked);
    assert_eq!(current.binding_no, 2);
    // Cảnh mở ở đầu đoạn thì chữ thêm ở đầu đoạn thuộc cảnh (P-G36).
    assert_eq!(current.range.start.offset, 0);
    assert_eq!(current.range.end.offset, 8);
    assert_eq!(f.anchor_counts()[0], 2);
}

// Ca 4 (+ Bất biến 4): khôi phục tươi thu quyền của đúng Doc; mở lại mới lưu được; revision cũ trả conflict.stale.
#[test]
fn case_4_fresh_restore_releases_only_target_edit_rights() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let r1 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Bản 1")])["revision_id"]
        .clone();
    let r2 = f.save_paragraphs(&r1, "manual", &[("p1", "Bản 2")])["revision_id"].clone();

    let r3 = f.ver_restore(&op(), &r2, &r1)["revision_id"].clone();
    let error = f
        .try_save_paragraphs(&r3, "auto", &[("p1", "Chưa mở lại")])
        .unwrap_err();
    assert_eq!(error["code"], "conflict.edit_rights");

    let reopened = f.open_doc();
    assert_eq!(reopened["revision_id"], r3);
    let stale = f
        .try_save_paragraphs(&r2, "auto", &[("p1", "Bản cũ")])
        .unwrap_err();
    assert_eq!(stale["code"], "conflict.stale");
    check_save_after_reopen(&f, &r3);

    // Khôi phục một Doc khác không làm mất quyền sửa của Doc đang mở.
    let other_doc = f.add_chapter_doc();
    let other_open = f.app.call(
        "ed_doc_open",
        json!({
            "context_id": f.context,
            "doc_id": other_doc,
            "pane_id": PANE_ID,
            "is_main_pane": true,
            "workspace_key": WORKSPACE_KEY
        }),
    );
    let other_r1 = f.app.call(
        "ed_doc_save",
        json!({
            "op_id": op(),
            "context_id": f.context,
            "doc_id": other_doc,
            "pane_id": PANE_ID,
            "expected_rev": other_open["revision_id"],
            "save_kind": "manual",
            "content": paragraphs_content(&[("p1", "Khác 1")]),
        }),
    )["revision_id"]
        .clone();
    let other_r2 = f.app.call(
        "ed_doc_save",
        json!({
            "op_id": op(),
            "context_id": f.context,
            "doc_id": other_doc,
            "pane_id": PANE_ID,
            "expected_rev": other_r1,
            "save_kind": "manual",
            "content": paragraphs_content(&[("p1", "Khác 2")]),
        }),
    )["revision_id"]
        .clone();
    let current = f.open_doc();
    f.app.call(
        "ver_restore",
        json!({
            "op_id": op(),
            "context_id": f.context,
            "doc_id": other_doc,
            "expected_rev": other_r2,
            "source_revision_id": other_r1,
        }),
    );
    f.save_paragraphs(
        &current["revision_id"],
        "manual",
        &[("p1", "Vẫn giữ quyền")],
    );
}

// Ca 5: khôi phục với `expected_rev` cũ (hoặc lỗi nguồn) trả lỗi lõi, giữ nguyên quyền và không ghi thêm.
#[test]
fn case_5_failed_restore_preserves_grant_and_revisions() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let r1 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Bản 1")])["revision_id"]
        .clone();
    let r2 = f.save_paragraphs(&r1, "manual", &[("p1", "Bản 2")])["revision_id"].clone();
    let before = f.revisions();

    let stale = f.try_ver_restore(&op(), &r1, &r1).unwrap_err();
    assert_eq!(stale["code"], "conflict.stale");
    assert_eq!(f.revisions(), before);

    let missing_source = json!(Uuid::new_v4());
    let missing = f.try_ver_restore(&op(), &r2, &missing_source).unwrap_err();
    assert_eq!(missing["code"], "notfound.object");
    assert_eq!(f.revisions(), before);

    // Quyền sửa của khung chính vẫn còn nguyên.
    let saved = f.save_paragraphs(&r2, "manual", &[("p1", "Lưu sau lỗi")]);
    assert_ne!(saved["revision_id"], r2);
}

// Ca 6 (+ điều kiện 1 của xác nhận kế hoạch): gửi lại `ver_create`, `ver_restore` giữ nguyên kết quả và quyền mới;
// kiểm chứng đổi bản chính qua lệnh thật không đưa `working_revision_id` về lại `expected_rev` cũ.
#[test]
fn case_6_replays_and_version_switch_keep_new_grant() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let r0 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Gốc")])["revision_id"]
        .clone();
    let r1 = f.save_paragraphs(&r0, "manual", &[("p1", "Bản v1")])["revision_id"].clone();
    let v1 = f.ver_list()["versions"][0]["version_id"].clone();

    let before_create = f.revisions();
    let create_op = op();
    let created = f.ver_create(&create_op, &r1, None, Some("v2"));
    assert_eq!(f.ver_create(&create_op, &r1, None, Some("v2")), created);
    assert_eq!(f.revisions(), before_create + 1);
    let v2 = created["version_id"].clone();
    let r2 = created["revision_id"].clone();

    // Theo P-A61 (Bất biến 7), `ed_doc_save` vẫn chấp nhận tip của phiên bản khác (`r1` là tip `v1`),
    // còn revision không phải tip (`r0`) trả `conflict.stale`.
    let non_tip_stale = f
        .try_save_paragraphs(&r0, "auto", &[("p1", "Cũ")])
        .unwrap_err();
    assert_eq!(non_tip_stale["code"], "conflict.stale");
    // Xác nhận ghi trên `r1` vẫn hợp lệ trên `v1` (khớp P-A61): tip `v1` nhận chữ mới, tip `v2` giữ nguyên `r2`.
    let old_r1 = r1.clone();
    let saved_on_v1 =
        f.save_paragraphs(&old_r1, "manual", &[("p1", "Ghi tiếp v1")])["revision_id"].clone();
    let v1_after_save = f.ver_list();
    assert_eq!(v1_after_save["working_revision_id"], saved_on_v1);
    assert_eq!(version_tip(&v1_after_save, &v1), saved_on_v1);
    assert_eq!(version_tip(&v1_after_save, &v2), r2);
    assert_paragraph_text_changed(&f, &old_r1, &saved_on_v1, "p1", "Bản v1", "Ghi tiếp v1");
    let old_v1_stale = f
        .try_save_paragraphs(&old_r1, "auto", &[("p1", "Cũ sau ghi v1")])
        .unwrap_err();
    assert_eq!(old_v1_stale["code"], "conflict.stale");
    let r1 = saved_on_v1;

    // Quay về v1 (đầu làm việc hiện tại là `r1`) rồi khôi phục tươi từ `r1` về `r0`; sau đó đổi qua v2, v1 và tự động.
    f.ver_set_main(&r1, Some(&v1));
    assert_eq!(f.ver_list()["working_revision_id"], r1);

    let before_restore = f.revisions();
    let restore_op = op();
    let restored = f.ver_restore(&restore_op, &r1, &r0);
    assert_eq!(f.revisions(), before_restore + 1);

    for target in [Some(&v2), Some(&v1), None] {
        let head = f.ver_list()["working_revision_id"].clone();
        match target {
            Some(version) => f.ver_set_working(&head, version),
            None => f.ver_set_main(&head, None),
        };
        assert_ne!(
            f.ver_list()["working_revision_id"],
            r1,
            "working_revision_id must not return to pre-restore expected_rev"
        );
    }

    let reopened = f.open_doc();
    let head = reopened["revision_id"].clone();
    assert_ne!(head, r1);
    assert_eq!(f.ver_restore(&restore_op, &r1, &r0), restored);
    assert_eq!(f.revisions(), before_restore + 1);

    // Gửi lại `op_id` với nguồn khác trả `conflict.state` và giữ quyền mới.
    let conflict = f.try_ver_restore(&restore_op, &r1, &r1).unwrap_err();
    assert_eq!(conflict["code"], "conflict.state");

    // Quyền mới vẫn lưu được sau lượt gửi lại và lượt lỗi xung đột.
    let saved = f.save_paragraphs(&head, "manual", &[("p1", "Lưu bằng quyền mới")]);
    assert_ne!(saved["revision_id"], head);
}

// Ca 7 (+ kiểm tra P-A61): tạo v2, đặt v1 làm bản chính, trả về tự động, kiểm `ver_list` từng bước.
#[test]
fn case_7_create_and_set_main_updates_version_list() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let r0 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Bản 0")])["revision_id"]
        .clone();
    let r1 = f.save_paragraphs(&r0, "manual", &[("p1", "Bản đầu")])["revision_id"].clone();
    let v1 = f.ver_list()["versions"][0]["version_id"].clone();

    let v2 = f.ver_create(&op(), &r1, None, Some("Thử nghiệm"));
    let v2_id = v2["version_id"].clone();
    let r2_initial = v2["revision_id"].clone();
    let list_after_create = f.ver_list();
    assert_eq!(list_after_create["versions"].as_array().unwrap().len(), 2);
    assert_eq!(list_after_create["main_version_id"], v1);
    assert_eq!(list_after_create["main_auto"], true);
    assert_eq!(list_after_create["working_revision_id"], r2_initial);

    let set_manual = f.ver_set_main(&r2_initial, Some(&v1));
    assert_eq!(
        set_manual,
        json!({ "main_version_id": v1, "main_auto": false })
    );
    let list_manual = f.ver_list();
    assert_eq!(list_manual["main_version_id"], v1);
    assert_eq!(list_manual["main_auto"], false);
    // Đặt bản chính không dời chỗ viết (P-F46, ca 12).
    assert_eq!(list_manual["working_revision_id"], r2_initial);

    // Non-tip ancestor trả `conflict.stale`; tip `v2` vẫn lưu được theo P-A61 (Bất biến 7):
    // tip `v2` nhận chữ mới, tip `v1` giữ nguyên `r1`.
    let stale = f
        .try_save_paragraphs(&r0, "auto", &[("p1", "Cũ")])
        .unwrap_err();
    assert_eq!(stale["code"], "conflict.stale");
    let v2_tip =
        f.save_paragraphs(&r2_initial, "manual", &[("p1", "Sửa v2")])["revision_id"].clone();
    let list_after_v2_save = f.ver_list();
    assert_eq!(list_after_v2_save["main_version_id"], v1);
    assert_eq!(list_after_v2_save["main_auto"], false);
    assert_ne!(v2_tip, r2_initial);
    assert_eq!(version_tip(&list_after_v2_save, &v2_id), v2_tip);
    assert_eq!(version_tip(&list_after_v2_save, &v1), r1);
    assert_paragraph_text_changed(&f, &r2_initial, &v2_tip, "p1", "Bản đầu", "Sửa v2");
    let old_v2_stale = f
        .try_save_paragraphs(&r2_initial, "auto", &[("p1", "Cũ sau sửa v2")])
        .unwrap_err();
    assert_eq!(old_v2_stale["code"], "conflict.stale");

    let set_auto = f.ver_set_main(&v2_tip, None);
    let list_auto = f.ver_list();
    assert_eq!(set_auto["main_auto"], true);
    assert_eq!(list_auto["main_auto"], true);
    assert_eq!(list_auto["main_version_id"], v2_id);
    assert_eq!(list_auto["working_revision_id"], v2_tip);
}

// Ca 8: so sánh hai mốc hợp lệ ra khác biệt; một mốc đã bị dọn trả `notfound.*`.
#[test]
fn case_8_compare_and_pruned_revision() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let r1 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Một")])["revision_id"]
        .clone();
    // Ghi 13 mốc tự lưu (`[lich_su] moc_ky_thuat_so_luong = 12`) để dọn bỏ mốc cũ nhất mà không chạm trigger bất biến.
    let mut current = f.save_paragraphs(&r1, "auto", &[("p1", "Nháp 0")])["revision_id"].clone();
    let r_auto_oldest = current.clone();
    for step in 1..13 {
        current =
            f.save_paragraphs(&current, "auto", &[("p1", &format!("Nháp {step}"))])["revision_id"]
                .clone();
    }
    let r2 = f.save_paragraphs(
        &current,
        "manual",
        &[("p1", "Một đã sửa"), ("p2", "Hai")],
    )["revision_id"]
        .clone();

    let diff = f.ver_compare(&r1, &r2).unwrap();
    assert_eq!(diff["added"].as_array().unwrap().len(), 1);
    assert_eq!(diff["changed"].as_array().unwrap().len(), 1);

    let cleanup = prune_history(&f.vault(), utc_now_ms().unwrap()).unwrap();
    assert!(cleanup.revisions_deleted >= 1);

    let error = f.ver_compare(&r_auto_oldest, &r2).unwrap_err();
    assert_eq!(error["code"], "notfound.object");
    let error = f.ver_revision_get(&r_auto_oldest).unwrap_err();
    assert_eq!(error["code"], "notfound.object");
}

// Ca 9 (+ điều kiện 2): từng lệnh ghi (`ver_create`, `ver_set_main`, `ver_set_working`, `ver_restore` tươi, `ver_restore` gửi lại)
// đều kích hoạt lượt sao lưu tự động khi rời Studio trong phiên mới.
#[test]
fn case_9_each_version_mutation_triggers_automatic_backup() {
    let mut f = Fixture::new();
    f.set_backup_destination();
    let opened = f.open_doc();
    let r1 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Bản 1")])["revision_id"]
        .clone();
    let r2 = f.save_paragraphs(&r1, "manual", &[("p1", "Bản 2")])["revision_id"].clone();
    let v1 = f.ver_list()["versions"][0]["version_id"].clone();

    // 1. `ver_create`
    f.reopen();
    let created = f.ver_create(&op(), &r2, None, Some("v2"));
    let r_v2 = created["revision_id"].clone();
    f.leave_studio_and_wait();
    assert_eq!(f.counter.calls.load(Ordering::Acquire), 1);
    assert_eq!(f.backup_policies(), vec!["session_end"]);

    // 2. `ver_set_main`
    f.reopen();
    f.ver_set_main(&r_v2, Some(&v1));
    f.leave_studio_and_wait();
    assert_eq!(f.counter.calls.load(Ordering::Acquire), 1);
    assert_eq!(f.backup_policies(), vec!["session_end", "session_end"]);

    // 3. `ver_set_working`
    f.reopen();
    f.ver_set_working(&r_v2, &v1);
    f.leave_studio_and_wait();
    assert_eq!(f.counter.calls.load(Ordering::Acquire), 1);
    assert_eq!(f.backup_policies(), vec!["session_end"; 3]);

    // 4. `ver_restore` (tươi)
    f.reopen();
    let restore_op = op();
    let restored = f.ver_restore(&restore_op, &r2, &r1);
    f.leave_studio_and_wait();
    assert_eq!(f.counter.calls.load(Ordering::Acquire), 1);
    assert_eq!(f.backup_policies(), vec!["session_end"; 4]);

    // 5. `ver_restore` (gửi lại cùng `op_id`): đổi sang nơi lưu mới vì `commit_seq` không đổi sau lượt gửi lại,
    // nếu không `is_covered` của N1 sẽ bỏ qua trước khi chạy `capture`.
    f.reopen();
    let replay_backup = f._root.path().join("backup-replay");
    fs::create_dir(&replay_backup).unwrap();
    f.app.call(
        "cfg_local_set",
        json!({
            "op_id": op(),
            "key": "backup.destination",
            "target": null,
            "value": replay_backup,
        }),
    );
    assert_eq!(f.ver_restore(&restore_op, &r2, &r1), restored);
    f.leave_studio_and_wait();
    assert_eq!(f.counter.calls.load(Ordering::Acquire), 1);
    assert_eq!(f.backup_policies(), vec!["session_end"; 5]);
}

// Ca 10: kho chỉ đọc cho phép đọc nhưng từ chối ghi bằng `vault.read_only`; Doc lưu trữ trả `notfound.archived`;
// Doc thiếu trả `notfound.object` trên cả chín lệnh.
#[test]
fn case_10_read_only_archived_and_missing_errors() {
    let mut f = Fixture::new();
    let opened = f.open_doc();
    let r1 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Bản 1")])["revision_id"]
        .clone();
    let r2 = f.save_paragraphs(&r1, "manual", &[("p1", "Bản 2")])["revision_id"].clone();
    let v1 = f.ver_list()["versions"][0]["version_id"].clone();

    f.make_read_only();
    assert_eq!(f.ver_list()["working_revision_id"], r2);
    assert!(f.ver_compare(&r1, &r2).is_ok());
    assert!(f.ver_revision_get(&r1).is_ok());
    for (cmd, req) in [
        (
            "ver_create",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                    "expected_rev": r2, "source_revision_id": null, "label": null }),
        ),
        (
            "ver_set_main",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                    "expected_rev": r2, "version_id": v1 }),
        ),
        (
            "ver_set_working",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                    "expected_rev": r2, "version_id": v1 }),
        ),
        (
            "ver_restore",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                    "expected_rev": r2, "source_revision_id": r1 }),
        ),
        (
            "ver_rename",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                    "version_id": v1, "expected_label": null, "label": "Tên" }),
        ),
        (
            "ver_create_undo",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                    "version_id": v1, "return_revision_id": r2 }),
        ),
    ] {
        let error = f.app.invoke(cmd, req).unwrap_err();
        assert_eq!(error["code"], "vault.read_only", "{cmd}: {error}");
    }

    // Doc lưu trữ: cả chín lệnh trả `notfound.archived`.
    let archived = Fixture::new();
    let a_open = archived.open_doc();
    let a_r1 = archived.save_paragraphs(&a_open["revision_id"], "manual", &[("p1", "Lưu trữ")])["revision_id"].clone();
    let a_v1 = archived.ver_list()["versions"][0]["version_id"].clone();
    archived.archive_doc();
    assert_all_return(&archived, &archived.doc, &a_r1, &a_v1, "notfound.archived");

    // Doc không tồn tại: cả chín lệnh trả `notfound.object`.
    let missing_doc = json!(Uuid::new_v4());
    assert_all_return(&archived, &missing_doc, &a_r1, &a_v1, "notfound.object");
}

fn assert_all_return(f: &Fixture, doc: &Value, rev: &Value, version: &Value, code: &str) {
    for (cmd, req) in [
        (
            "ver_list",
            json!({ "context_id": f.context, "doc_id": doc }),
        ),
        (
            "ver_create",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": doc,
                    "expected_rev": rev, "source_revision_id": null, "label": null }),
        ),
        (
            "ver_set_main",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": doc,
                    "expected_rev": rev, "version_id": version }),
        ),
        (
            "ver_set_working",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": doc,
                    "expected_rev": rev, "version_id": version }),
        ),
        (
            "ver_restore",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": doc,
                    "expected_rev": rev, "source_revision_id": rev }),
        ),
        (
            "ver_rename",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": doc,
                    "version_id": version, "expected_label": null, "label": "Tên" }),
        ),
        (
            "ver_create_undo",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": doc,
                    "version_id": version, "return_revision_id": rev }),
        ),
        (
            "ver_compare",
            json!({ "context_id": f.context, "doc_id": doc,
                    "before_revision_id": rev, "after_revision_id": rev }),
        ),
        (
            "ver_revision_get",
            json!({ "context_id": f.context, "doc_id": doc, "revision_id": rev }),
        ),
    ] {
        let error = f.app.invoke(cmd, req).unwrap_err();
        assert_eq!(error["code"], code, "{cmd}: {error}");
    }
}

// P-E25, Bất biến 4: đọc mốc cũ trả đúng nội dung mốc đó, khung đang viết giữ quyền và lưu tiếp được, không thêm mốc.
#[test]
fn reading_a_revision_keeps_the_writing_session() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let r1 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Bản 1")])["revision_id"]
        .clone();
    let r2 = f.save_paragraphs(&r1, "manual", &[("p1", "Bản 2")])["revision_id"].clone();
    let before = f.revisions();

    let res = f.ver_revision_get(&r1).unwrap();
    assert_eq!(res["content"], paragraphs_content(&[("p1", "Bản 1")]));
    assert_eq!(f.revisions(), before);
    assert_eq!(f.ver_list()["working_revision_id"], r2);
    f.save_paragraphs(&r2, "manual", &[("p1", "Bản 3")]);
}

// P-E25: mốc của Doc khác không đọc được qua Doc này.
#[test]
fn a_revision_of_another_doc_is_not_found() {
    let f = Fixture::new();
    let opened = f.open_doc();
    // Chương phải có chữ: Chương còn trống được dùng lại thay vì tạo mới.
    let own = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Một")])["revision_id"]
        .clone();
    let other = f.add_chapter_doc();
    assert_ne!(other, f.doc);
    let error = f
        .app
        .invoke(
            "ver_revision_get",
            json!({ "context_id": f.context, "doc_id": other, "revision_id": own }),
        )
        .unwrap_err();
    assert_eq!(error["code"], "notfound.object");
}

// P-E25, ca 1: tạo v2, mở lại không khóa rồi gõ thì chữ vào v2. Mở có khóa trả bản chính, nên lượt mở lại không được
// gửi khóa.
#[test]
fn typing_after_create_goes_to_the_new_version() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let r1 =
        f.save_paragraphs(&opened["revision_id"], "session_end", &[("p1", "Một")])["revision_id"]
            .clone();
    let v2 = f.ver_create(&op(), &r1, None, None)["version_id"].clone();
    assert_ne!(f.open_doc()["version_id"], v2);

    let reopened = f.reopen_working();
    assert_eq!(reopened["version_id"], v2);
    assert_eq!(reopened["can_edit"], true);
    let typed =
        f.save_paragraphs(&reopened["revision_id"], "auto", &[("p1", "Một thêm")])["revision_id"]
            .clone();
    let list = f.ver_list();
    assert_eq!(version_tip(&list, &v2), typed);
    assert_eq!(version_tip(&list, &opened["version_id"]), r1);
}

// P-E25, ca 3, 4: màn hiện bản chính v1 còn bản đang viết là v2. `ver_set_working` đưa chỗ viết về v1 (P-F46) mà không đổi bản chính; khôi phục sau đó ghi vào v1, v2 còn nguyên.
#[test]
fn realigning_moves_writing_to_the_shown_main_version() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let v1 = opened["version_id"].clone();
    let r1 =
        f.save_paragraphs(&opened["revision_id"], "session_end", &[("p1", "Một")])["revision_id"]
            .clone();
    f.ver_set_main(&r1, Some(&v1));
    let v2 = f.ver_create(&op(), &r1, None, None)["version_id"].clone();
    let tip2 = f.save_paragraphs(
        &f.reopen_working()["revision_id"],
        "session_end",
        &[("p1", "Hai")],
    )["revision_id"]
        .clone();
    assert_eq!(f.open_doc()["version_id"], v1);

    let moved = f.ver_set_working(&tip2, &v1);
    assert_eq!(
        moved,
        json!({ "version_id": v1, "working_revision_id": r1 })
    );
    let list = f.ver_list();
    assert_eq!(list["working_revision_id"], r1);
    assert_eq!(list["main_version_id"], v1);
    assert_eq!(list["main_auto"], false);

    f.ver_restore(&op(), &r1, &tip2);
    let reopened = f.reopen_working();
    assert_eq!(reopened["version_id"], v1);
    assert_eq!(reopened["content"], paragraphs_content(&[("p1", "Hai")]));
    assert_eq!(version_tip(&f.ver_list(), &v2), tip2);
}

// P-F46, ca 12, 12b: đặt v1 làm bản chính khi đang viết v2; gõ tiếp, khôi phục, tạo rồi hoàn tác đều ở v2, mở lại vẫn v2.
#[test]
fn choosing_main_leaves_the_writer_in_the_same_version() {
    let mut f = Fixture::new();
    let opened = f.open_doc();
    let v1 = opened["version_id"].clone();
    let r1 = f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Một")])["revision_id"]
        .clone();
    let v2 = f.ver_create(&op(), &r1, None, None)["version_id"].clone();
    let tip2 = f.save_paragraphs(
        &f.reopen_working()["revision_id"],
        "manual",
        &[("p1", "Hai")],
    )["revision_id"]
        .clone();
    f.ver_set_main(&tip2, Some(&v1));
    // Quyền sửa còn nguyên: không mở lại bài mà vẫn lưu được.
    let typed = f.save_paragraphs(&tip2, "auto", &[("p1", "Hai thêm")])["revision_id"].clone();
    let restored = f.ver_restore(&op(), &typed, &tip2);
    assert_eq!(restored["version_id"], v2);
    let made = f.ver_create(&op(), &restored["revision_id"], None, None);
    let undone = f.app.call(
        "ver_create_undo",
        json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                "version_id": made["version_id"],
                "return_revision_id": restored["revision_id"] }),
    );
    assert_eq!(undone["working_version_id"], v2);

    f.reopen();
    let list = f.ver_list();
    assert_eq!(list["main_version_id"], v1);
    assert_eq!(list["main_auto"], false);
    assert_eq!(f.reopen_working()["version_id"], v2);
    assert_eq!(version_tip(&list, &v1), r1);
}

/// Đi hết Mục tiêu của P-E25 qua lệnh thật, kể cả mốc thêm cho bản đã tự lưu xong trước khi khôi phục.
#[test]
fn the_goal_runs_through_real_commands_and_survives_a_reopen() {
    let mut f = Fixture::new();
    let opened = f.open_doc();
    let v1 = opened["version_id"].clone();
    let r1 = f.save_paragraphs(
        &opened["revision_id"],
        "session_end",
        &[("p1", "Một"), ("p2", "Hai"), ("p3", "Ba"), ("p4", "Bốn")],
    )["revision_id"]
        .clone();
    let v2 = f.ver_create(&op(), &r1, None, None)["version_id"].clone();
    let written = [
        ("p1", "Một mới"),
        ("p2", "Hai mới"),
        ("p3", "Ba mới"),
        ("p4", "Bốn"),
    ];
    let tip2 =
        f.save_paragraphs(&f.reopen_working()["revision_id"], "auto", &written)["revision_id"]
            .clone();
    let compared = f.ver_compare(&r1, &tip2).unwrap();
    assert_eq!(compared["changed"].as_array().unwrap().len(), 3);
    assert_eq!(compared["unchanged"].as_array().unwrap().len(), 1);

    f.ver_set_main(&tip2, Some(&v2));
    f.reopen_working();
    let marks = |list: &Value| {
        list["checkpoints"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|mark| mark["revision_id"] == tip2)
            .count()
    };
    assert_eq!(marks(&f.ver_list()), 0);
    let revisions = f.revisions();
    let marked = f.save_paragraphs(&tip2, "session_end", &written);
    assert_eq!(marked["revision_id"], tip2);
    assert_eq!(f.revisions(), revisions);
    assert_eq!(marks(&f.ver_list()), 1);

    f.ver_restore(&op(), &tip2, &r1);
    f.reopen();
    let list = f.ver_list();
    assert_eq!(list["main_version_id"], v2);
    assert_eq!(version_tip(&list, &v1), r1);
    assert_eq!(marks(&list), 1);
    let restored = f.reopen_working();
    assert_eq!(restored["version_id"], v2);
    assert_eq!(
        restored["content"],
        paragraphs_content(&[("p1", "Một"), ("p2", "Hai"), ("p3", "Ba"), ("p4", "Bốn")])
    );
    // Khôi phục lại được bản ngay trước lúc khôi phục.
    f.ver_restore(&op(), &restored["revision_id"], &tip2);
    assert_eq!(f.reopen_working()["content"], paragraphs_content(&written));
}

// P-G19 ca 5: hoàn tác khi Chương đang mở ở v3. Quyền sửa cũ bị thu, chữ gửi trễ từ v3 bị từ chối chứ không
// ghi đè v2, mở lại thì viết tiếp được ở v2.
#[test]
fn undoing_a_version_moves_the_open_doc_back() {
    let mut f = Fixture::new();
    let opened = f.open_doc();
    let v1_rev =
        f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Chữ v1")])["revision_id"]
            .clone();
    f.ver_create(&op(), &v1_rev, None, None);
    let v2_open = f.reopen_working();
    let v2_rev =
        f.save_paragraphs(&v2_open["revision_id"], "manual", &[("p1", "Chữ v2")])["revision_id"]
            .clone();
    let before = f.ver_list();

    let created = f.ver_create(&op(), &v2_rev, Some(&v1_rev), Some("Nhầm"));
    assert_eq!(f.reopen_working()["revision_id"], created["revision_id"]);
    let undo = json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                       "version_id": created["version_id"], "return_revision_id": v2_rev });
    let undone = f.app.call("ver_create_undo", undo.clone());
    assert_eq!(undone["working_revision_id"], v2_rev);
    assert_eq!(undone["working_version_id"], v2_open["version_id"]);
    // Số của phiên bản đã bỏ không cấp lại.
    let mut expected = before;
    expected["next_version_no"] = json!(4);
    assert_eq!(f.ver_list(), expected);

    let late = f
        .try_save_paragraphs(&created["revision_id"], "auto", &[("p1", "Gửi trễ")])
        .unwrap_err();
    assert_eq!(late["code"], "conflict.edit_rights");
    let reopened = f.open_doc();
    assert_eq!(reopened["revision_id"], v2_rev);
    assert_eq!(reopened["resume"]["revision_id"], v2_rev, "{reopened}");
    let late = f
        .try_save_paragraphs(&created["revision_id"], "auto", &[("p1", "Gửi trễ")])
        .unwrap_err();
    assert_eq!(late["code"], "conflict.stale");

    // Gửi lại lệnh hoàn tác không thu quyền sửa vừa cấp.
    assert_eq!(f.app.call("ver_create_undo", undo), undone);
    f.save_paragraphs(&v2_rev, "manual", &[("p1", "Viết tiếp ở v2")]);
    f.reopen();
    assert_eq!(f.open_doc()["version_id"], v2_open["version_id"]);
    assert_eq!(f.ver_list()["versions"].as_array().unwrap().len(), 2);
}

// P-G19 ca 5: chữ đã lưu tự động vào v3 thì hoàn tác bị từ chối, chữ và quyền sửa còn nguyên.
#[test]
fn undoing_after_autosave_keeps_the_text_and_the_grant() {
    let f = Fixture::new();
    let opened = f.open_doc();
    let v1_rev =
        f.save_paragraphs(&opened["revision_id"], "manual", &[("p1", "Chữ v1")])["revision_id"]
            .clone();
    let created = f.ver_create(&op(), &v1_rev, None, None);
    f.reopen_working();
    let typed =
        f.save_paragraphs(&created["revision_id"], "auto", &[("p1", "Vừa gõ")])["revision_id"]
            .clone();
    let error = f
        .app
        .invoke(
            "ver_create_undo",
            json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                    "version_id": created["version_id"], "return_revision_id": v1_rev }),
        )
        .unwrap_err();
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(error["fields"][0]["reason_key"], "has_content");
    f.save_paragraphs(&typed, "auto", &[("p1", "Vừa gõ tiếp")]);
}

// P-G19 ca 1 qua lệnh thật: đặt tên cho v1, tên còn sau khi mở lại app.
#[test]
fn renaming_the_first_version_survives_a_reopen() {
    let mut f = Fixture::new();
    let v1 = f.ver_list()["versions"][0]["version_id"].clone();
    let renamed = f.app.call(
        "ver_rename",
        json!({ "op_id": op(), "context_id": f.context, "doc_id": f.doc,
                "version_id": v1, "expected_label": null, "label": " Bản gửi thi " }),
    );
    assert_eq!(renamed, json!({ "version_id": v1, "label": "Bản gửi thi" }));
    f.reopen();
    assert_eq!(f.ver_list()["versions"][0]["label"], "Bản gửi thi");
}

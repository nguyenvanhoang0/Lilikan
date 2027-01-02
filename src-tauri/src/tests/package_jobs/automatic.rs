//! Bảng ca P-B61: sao lưu tự động khi rời Studio và tạo bù, qua IPC và luồng nền thật.

use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    time::Instant,
};

use lilikan_core::{
    common::{
        error::AppError,
        id::{ContextId, OpId},
    },
    foundation::{
        n1_vault::{
            package::{ModuleRecords, PackageCodec, PackageSelection},
            storage::DbFile,
        },
        n3_editor::{DocKind, EdDocCreateReq},
        n6_framework::diagnostics::Recorder,
    },
};
use rusqlite::Connection;
use serde_json::Value;
use tauri::Listener;

use super::*;
use crate::tests::{PANE_ID, WORKSPACE_KEY, text_content};

mod changes;
mod diagnostics;
mod failure;
mod idle;
mod library;
mod recovery;
mod vault_folder;

type Gate = (mpsc::Sender<()>, mpsc::Receiver<()>);

/// Giữ lượt chụp kế tiếp ở trong giao dịch chụp, để ca thứ tự và hủy không dựa vào thời gian.
#[derive(Default)]
struct HeldCapture {
    gates: Mutex<VecDeque<Gate>>,
    registered: AtomicUsize,
    /// Cổng và lỗi riêng cho lượt Toàn Thư viện (P-A92), để lượt này không lấy cổng của Truyện.
    library_gates: Mutex<VecDeque<Gate>>,
    library_error: Mutex<Option<&'static str>>,
    library_captures: AtomicUsize,
    story_captures: AtomicUsize,
}

impl HeldCapture {
    fn hold_next(&self) -> Held {
        Self::hold(&self.gates)
    }

    fn hold_next_library(&self) -> Held {
        Self::hold(&self.library_gates)
    }

    fn hold(gates: &Mutex<VecDeque<Gate>>) -> Held {
        let (entered, wait_entered) = mpsc::channel();
        let (release, wait_release) = mpsc::channel();
        gates.lock().unwrap().push_back((entered, wait_release));
        Held {
            wait_entered,
            release,
        }
    }
}

struct Held {
    wait_entered: mpsc::Receiver<()>,
    release: mpsc::Sender<()>,
}

impl Held {
    fn entered(&self) {
        self.wait_entered.recv_timeout(WAIT).unwrap();
    }

    fn release(&self) {
        self.release.send(()).unwrap();
    }
}

impl PackageCodec for HeldCapture {
    fn name(&self) -> &str {
        self.registered.fetch_add(1, Ordering::AcqRel);
        "pause"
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
        let gates = if selection.contains_scope(Uuid::from_bytes(library)) {
            self.library_captures.fetch_add(1, Ordering::AcqRel);
            if let Some(code) = *self.library_error.lock().unwrap() {
                return Err(AppError::new(code));
            }
            &self.library_gates
        } else {
            self.story_captures.fetch_add(1, Ordering::AcqRel);
            &self.gates
        };
        let gate = gates.lock().unwrap().pop_front();
        if let Some((entered, release)) = gate {
            entered.send(()).unwrap();
            release.recv_timeout(WAIT).unwrap();
        }
        Ok(ModuleRecords::default())
    }
}

struct Desk {
    app: Harness,
    codec: Arc<HeldCapture>,
}

struct Chapter {
    story: Value,
    target: Value,
}

impl Desk {
    fn open(root: &Path, folder: &str) -> Self {
        Self::recorded(root, folder, None)
    }

    fn recorded(root: &Path, folder: &str, recorder: Option<Recorder>) -> Self {
        let codec = Arc::new(HeldCapture::default());
        let mut state = AppState::new(root.join("data"), Box::new(|| None), recorder);
        state.backup_codec = Some(codec.clone());
        let desk = Self {
            app: Harness::start(state),
            codec,
        };
        desk.switch(&root.join(folder));
        desk
    }

    fn switch(&self, folder: &Path) {
        fs::create_dir_all(folder).unwrap();
        self.app.call(
            "vault_open",
            json!({"op_id": Uuid::new_v4(), "vault_folder": folder, "create_new": true}),
        );
    }

    /// Giữ luồng nền ngay sau phạm vi kế tiếp, lúc nó báo giao diện đọc lại: lượt chụp, gồm cả bản chép nhật ký,
    /// đã xong mà luồng chưa dừng.
    fn hold_after_next_scope(&self) -> Held {
        let (entered, wait_entered) = mpsc::channel();
        let (release, wait_release) = mpsc::channel();
        self.app._app.once("lilikan://backup-changed", move |_| {
            entered.send(()).unwrap();
            wait_release.recv_timeout(WAIT).unwrap();
        });
        Held {
            wait_entered,
            release,
        }
    }

    fn state(&self) -> tauri::State<'_, AppState> {
        self.app._app.state::<AppState>()
    }

    fn choose(&self, destination: &Path) {
        self.app.call(
            "cfg_local_set",
            json!({"op_id": Uuid::new_v4(), "key": "backup.destination", "target": null,
                   "value": destination}),
        );
    }

    fn chapter(&self) -> Chapter {
        let story = self
            .app
            .call("lib_story_create", json!({"op_id": Uuid::new_v4()}))["story_id"]
            .clone();
        self.add_chapter(&story)
    }

    fn add_chapter(&self, story: &Value) -> Chapter {
        let context =
            self.app.call("lib_story_get", json!({"story_id": story}))["context_id"].clone();
        let doc = self.app.call(
            "lib_chapter_create",
            json!({"op_id": Uuid::new_v4(), "story_id": story, "context_id": null,
                   "volume_id": null}),
        )["doc_id"]
            .clone();
        Chapter {
            story: story.clone(),
            target: json!({"context_id": context, "doc_id": doc}),
        }
    }

    /// Bản thảo độc lập của Thư viện. Giao diện chưa tạo được loại này nên đi qua lõi.
    fn draft(&self) -> Value {
        let session = self.state().session().unwrap();
        let context = session
            .vault
            .read(DbFile::Workspace, |db| {
                Ok(Uuid::from_bytes(db.query_row(
                    "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                    [],
                    |row| row.get(0),
                )?))
            })
            .unwrap();
        let doc = session
            .editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: ContextId(context),
                volume_id: None,
                title: "Bản thảo".into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        json!({"context_id": context, "doc_id": doc})
    }

    fn save(&self, target: &Value, text: &str, kind: &str) {
        let doc = self.app.call(
            "ed_doc_open",
            json!({"context_id": target["context_id"], "doc_id": target["doc_id"],
                   "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY}),
        );
        self.app.call(
            "ed_doc_save",
            json!({"op_id": Uuid::new_v4(), "context_id": target["context_id"],
                   "doc_id": target["doc_id"], "pane_id": PANE_ID,
                   "expected_rev": doc["revision_id"], "save_kind": kind,
                   "content": text_content(text)}),
        );
    }

    fn report(&self, trigger: &str) -> bool {
        self.app.call(
            "vault_backup_auto",
            json!({"op_id": Uuid::new_v4(), "trigger": trigger}),
        )["no_destination"]
            .as_bool()
            .unwrap()
    }

    fn wait_idle(&self) {
        let session = self.state().session().unwrap();
        wait_until(|| session.automatic.is_idle());
    }

    fn list(&self, scope: Value) -> Value {
        self.app
            .call("vault_backup_list", json!({ "scope": scope }))
    }

    fn list_story(&self, story: &Value) -> Value {
        self.list(json!({"kind": "story", "id": story}))
    }

    /// Chính sách của mọi thế hệ trong kho đang mở, theo thứ tự công bố.
    fn policies(&self) -> Vec<String> {
        self.published().into_iter().map(|(_, code)| code).collect()
    }

    /// Bỏ gói Toàn Thư viện do lượt tự động tạo: các ca của `library` đọc riêng (P-A92).
    fn published(&self) -> Vec<(Uuid, String)> {
        self.every_published()
            .into_iter()
            .filter(|(library, _, code)| !library || code == "full_library")
            .map(|(_, scope, code)| (scope, code))
            .collect()
    }

    /// Mọi thế hệ, kèm dấu cho biết thế hệ đó là gói Toàn Thư viện.
    fn every_published(&self) -> Vec<(bool, Uuid, String)> {
        let vault = self.state().session().unwrap().vault.clone();
        vault
            .read(DbFile::Workspace, |db| {
                // Gói mục Thư viện và gói Toàn Thư viện cùng `scope_id`, chỉ khác thư mục đã công bố.
                let mut query = db.prepare(
                    "SELECT j.receipt ->> '$.directory', p.scope_id, p.policy_code
                     FROM backup_publications p JOIN op_jobs j ON j.job_id = p.generation_id
                     ORDER BY p.rowid",
                )?;
                let rows = query.query_map([], |row| {
                    let directory = PathBuf::from(row.get::<_, String>(0)?);
                    let kind = directory.ancestors().nth(2).and_then(Path::file_name);
                    Ok((
                        kind.is_some_and(|name| name == "library"),
                        Uuid::from_bytes(row.get(1)?),
                        row.get(2)?,
                    ))
                })?;
                Ok(rows.collect::<Result<_, _>>()?)
            })
            .unwrap()
    }
}

fn wait_until(ready: impl Fn() -> bool) {
    let deadline = Instant::now() + WAIT;
    while !ready() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn id(value: &Value) -> Uuid {
    serde_json::from_value(value.clone()).unwrap()
}

fn root_with_backup() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let destination = root.path().join("backup");
    fs::create_dir(&destination).unwrap();
    (root, destination)
}

#[test]
fn leaving_the_studio_backs_up_only_the_written_story() {
    // Ca 1, 2: đổi Chương không sao lưu; rời Studio thì một thế hệ của đúng Truyện vừa viết.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let written = desk.chapter();
    let next = desk.add_chapter(&written.story);
    let untouched = desk.chapter();
    desk.save(&written.target, "Chương 12", "session_end");
    desk.save(&next.target, "Chương 13", "session_end");
    desk.wait_idle();
    assert!(desk.published().is_empty());

    assert!(!desk.report("left_studio"));
    desk.wait_idle();
    assert_eq!(
        desk.published(),
        [(id(&written.story), "session_end".into())]
    );
    assert_eq!(desk.list_story(&written.story)["state"], "up_to_date");
    assert_eq!(desk.list_story(&untouched.story)["state"], "pending");

    // Đã quên tập vừa viết: rời Studio lần nữa mà chưa viết thì không có lượt mới.
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.published().len(), 1);
}

#[test]
fn text_already_autosaved_is_backed_up_when_leaving() {
    // Ca 1: vòng tự lưu ghi hết trước khi rời trang thì giao diện không gửi lượt `session_end`.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Đã tự lưu", "auto");
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["session_end"]);
}

#[test]
fn closing_cancels_the_backup_and_the_next_opening_catches_up() {
    // Ca 3, 4, 6: đóng kho không chờ lượt đang chạy, thế hệ cũ còn nguyên, mở lại tạo bù đúng một lần.
    let (root, destination) = root_with_backup();
    let story;
    {
        let desk = Desk::open(root.path(), "vault");
        desk.choose(&destination);
        let chapter = desk.chapter();
        story = chapter.story.clone();
        desk.save(&chapter.target, "Bản đầu", "session_end");
        desk.report("left_studio");
        desk.wait_idle();
        let before = desk.list_story(&story)["generations"].clone();

        desk.save(&chapter.target, "Bản sau", "session_end");
        let held = desk.codec.hold_next();
        desk.report("left_studio");
        held.entered();
        let session = desk.state().session().unwrap();
        desk.state().close_vault();
        assert!(!session.automatic.is_idle());
        held.release();
        wait_until(|| session.automatic.is_idle());
        drop(session);
        desk.switch(&root.path().join("vault"));
        assert_eq!(desk.policies(), ["session_end"]);
        assert_eq!(desk.list_story(&story)["generations"], before);
        desk.state().close_vault();
    }
    let desk = Desk::open(root.path(), "vault");
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["session_end", "catch_up"]);
    assert_eq!(desk.list_story(&story)["state"], "up_to_date");
    desk.state().close_vault();
    drop(desk);

    let desk = Desk::open(root.path(), "vault");
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["session_end", "catch_up"]);
}

#[test]
fn an_independent_draft_is_backed_up_as_its_own_item() {
    // Ca 5.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let other = desk.chapter();
    desk.save(&other.target, "Truyện khác", "auto");
    desk.report("left_studio");
    desk.wait_idle();
    let draft = desk.draft();
    let doc = draft["doc_id"].clone();
    desk.save(&draft, "Bản thảo độc lập", "session_end");
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["session_end", "session_end"]);
    let item = desk.list(json!({"kind": "library_item", "id": doc}));
    assert_eq!(item["state"], "up_to_date", "{item}");
    assert_eq!(item["generations"].as_array().unwrap().len(), 1);
}

#[test]
fn without_a_destination_nothing_runs_until_one_is_chosen() {
    // Ca 7: cờ chỉ bật khi kho có gì để sao lưu; chọn nơi lưu xong thì lượt tạo bù vẫn còn. Từ P-E75 chỉ
    // còn kho ở nơi đồng bộ là không có nơi lưu nào.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "Dropbox");
    assert!(!desk.report("opened"));
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    assert!(desk.report("left_studio"));
    assert!(desk.report("opened"));
    desk.wait_idle();
    assert!(desk.published().is_empty());
    desk.choose(&destination);
    assert!(!desk.report("opened"));
    desk.wait_idle();
    assert_eq!(desk.policies(), ["catch_up"]);
}

#[test]
fn an_automatic_failure_stays_on_the_card_until_the_scope_succeeds() {
    // Ca 8: lõi quên lỗi khi lượt cuối kết thúc, và danh sách không trả lỗi của nơi lưu ra ngoài.
    for name in ["Ổ rút", "OneDrive"] {
        let (root, destination) = root_with_backup();
        let broken = root.path().join(name);
        fs::create_dir(&broken).unwrap();
        let desk = Desk::open(root.path(), "vault");
        let chapter = desk.chapter();
        let other = desk.chapter();
        desk.choose(&broken);
        if name == "Ổ rút" {
            fs::remove_dir(&broken).unwrap();
        }
        desk.save(&chapter.target, "Chữ", "session_end");
        desk.report("left_studio");
        desk.wait_idle();

        let failed = desk.list_story(&chapter.story);
        assert_eq!(failed["state"], "failed", "{failed}");
        assert_eq!(failed["destination"], json!(broken));
        assert_eq!(desk.list_story(&other.story)["state"], "pending");
        assert_eq!(desk.list(json!({"kind": "library"}))["state"], "pending");
        desk.save(&chapter.target, "Vẫn viết được", "auto");
        // Nơi lưu khác mà tác giả đang thử vẫn được kiểm và trả lỗi như trước.
        let missing = json!({"scope": {"kind": "library"}, "destination": root.path().join("mất")});
        assert_eq!(
            desk.app.invoke("vault_backup_list", missing).unwrap_err()["code"],
            "io.unreadable"
        );

        if name == "Ổ rút" {
            fs::create_dir(&broken).unwrap();
            assert_eq!(desk.list_story(&chapter.story)["state"], "failed");
            let job = Uuid::new_v4();
            desk.app.call(
                "vault_backup_now",
                json!({"op_id": job, "scope": {"kind": "story", "id": chapter.story}}),
            );
            assert_eq!(finish(&desk.app, job)["phase"], "done");
            assert_eq!(desk.list_story(&chapter.story)["state"], "up_to_date");
        } else {
            desk.choose(&broken);
            assert_eq!(desk.list_story(&chapter.story)["state"], "failed");
            desk.choose(&destination);
            assert_eq!(desk.list_story(&chapter.story)["state"], "pending");
        }
    }
}

#[test]
fn a_failed_draft_backup_shows_on_the_library_row() {
    // Ca 5, 8: thẻ sao lưu không có dòng riêng cho bản thảo độc lập nên lỗi hiện ở dòng Toàn Thư viện.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let story = desk.chapter();
    desk.save(&story.target, "Truyện", "auto");
    desk.choose(&destination);
    desk.report("opened");
    desk.wait_idle();
    let draft = desk.draft();
    desk.save(&draft, "Bản thảo độc lập", "session_end");
    fs::rename(&destination, root.path().join("rút")).unwrap();
    desk.report("left_studio");
    desk.wait_idle();
    let library = || desk.list(json!({"kind": "library"}))["state"].clone();
    let item =
        || desk.list(json!({"kind": "library_item", "id": draft["doc_id"]}))["state"].clone();
    assert_eq!(item(), "failed");
    assert_eq!(library(), "failed");
    assert_eq!(desk.list_story(&story.story)["state"], "pending");

    // Nơi lưu trở lại thì lỗi còn đó; «Thử lại» ở dòng Toàn Thư viện sao lưu cả bản thảo và xóa lỗi.
    fs::rename(root.path().join("rút"), &destination).unwrap();
    assert_eq!(library(), "failed");
    let job = Uuid::new_v4();
    desk.app.call(
        "vault_backup_now",
        json!({"op_id": job, "scope": {"kind": "library"}}),
    );
    assert_eq!(finish(&desk.app, job)["phase"], "done");
    assert_eq!(library(), "up_to_date");
    assert_ne!(item(), "failed");
}

#[test]
fn a_manual_backup_goes_before_the_next_automatic_scope() {
    // Ca 10: A đang bị giữ, B còn chờ; lượt tay chạy giữa A và B.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let second = desk.chapter();
    desk.save(&second.target, "B", "auto");
    let first = desk.chapter();
    desk.save(&first.target, "A", "auto");
    desk.choose(&destination);
    let held = desk.codec.hold_next();
    desk.report("opened");
    held.entered();
    let registered = desk.codec.registered.load(Ordering::Acquire);
    let job = Uuid::new_v4();
    desk.app.call(
        "vault_backup_now",
        json!({"op_id": job, "scope": {"kind": "library"}}),
    );
    // Lượt tay đăng ký codec ngay trước khi vào hàng của lõi. Hàng này không quan sát được từ adapter,
    // nên chờ mốc đăng ký rồi chừa một quãng ngắn trước khi thả A.
    wait_until(|| desk.codec.registered.load(Ordering::Acquire) > registered);
    std::thread::sleep(Duration::from_millis(300));
    held.release();
    assert_eq!(finish(&desk.app, job)["phase"], "done");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["catch_up", "full_library", "catch_up"]);
    let published = desk.published();
    assert_eq!(published[0].0, id(&first.story));
    assert_eq!(published[2].0, id(&second.story));
}

#[test]
fn changing_vaults_cancels_only_the_automatic_backup() {
    // Ca 11, 15, 20: kho cũ không có thế hệ mới, việc khác chạy tiếp, kho thứ hai có lượt tạo bù riêng.
    let (root, destination) = root_with_backup();
    let second = root.path().join("second");
    let desk = Desk::open(root.path(), "second");
    desk.choose(&destination);
    let pending = desk.chapter();
    desk.save(&pending.target, "Chưa sao lưu", "auto");
    desk.switch(&root.path().join("first"));
    desk.choose(&destination);
    desk.report("opened");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Kho cũ", "session_end");
    let other = Uuid::new_v4();
    let (finish_other, wait_other) = mpsc::channel();
    let vault = desk.state().session().unwrap().vault.clone();
    vault
        .enqueue_job(JobRequest {
            job_id: other,
            job_kind: "vault_export",
            scope_id: None,
            format_code: Some("md"),
        })
        .unwrap();
    desk.state()
        .jobs
        .start(
            other,
            json!("vault_export"),
            Some(vault.clone()),
            true,
            || Ok(()),
            move |cancel| {
                wait_other.recv_timeout(WAIT).unwrap();
                vault.run_job(other, cancel, |_, _| {
                    Ok(JobBatch::Done {
                        item_count: 1,
                        receipt: None,
                    })
                })
            },
        )
        .unwrap();
    let held = desk.codec.hold_next();
    desk.report("left_studio");
    held.entered();
    let old = desk.state().session().unwrap();
    desk.switch(&second);
    held.release();
    wait_until(|| old.automatic.is_idle());
    drop(old);
    finish_other.send(()).unwrap();
    assert_eq!(finish(&desk.app, other)["phase"], "done");

    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.published(), [(id(&pending.story), "catch_up".into())]);
    desk.switch(&root.path().join("first"));
    assert!(desk.published().is_empty());
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["catch_up"]);
}

#[test]
fn a_repeated_request_returns_the_first_result() {
    // Ca 16, 18: gửi lại cùng `op_id` và lượt `opened` thứ hai đều không thêm lượt.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "Dropbox");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Một", "session_end");
    let request = json!({"op_id": Uuid::new_v4(), "trigger": "left_studio"});
    let first = desk.app.call("vault_backup_auto", request.clone());
    assert_eq!(first, json!({"no_destination": true}));
    desk.choose(&destination);
    desk.report("opened");
    desk.wait_idle();
    desk.save(&chapter.target, "Hai", "session_end");
    assert_eq!(desk.app.call("vault_backup_auto", request.clone()), first);
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["catch_up"]);
    let mut changed = request;
    changed["trigger"] = json!("opened");
    assert_eq!(
        desk.app.invoke("vault_backup_auto", changed).unwrap_err()["code"],
        "conflict.state"
    );
    // Lượt gửi lại không lấy mất Truyện vừa viết của lần rời Studio thật.
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["catch_up", "session_end"]);
}

#[test]
fn every_story_written_since_the_last_departure_is_backed_up() {
    // Ca 17.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let first = desk.chapter();
    let second = desk.chapter();
    desk.save(&first.target, "A", "session_end");
    desk.save(&second.target, "B", "session_end");
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(
        desk.published(),
        [
            (id(&first.story), "session_end".into()),
            (id(&second.story), "session_end".into())
        ]
    );
}

#[test]
fn a_missing_vault_folder_pauses_backups_without_a_failure() {
    // Ca 19; nơi lưu là thư mục kho (P-E90 đổi luật cho nơi lưu riêng, ca 8b).
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    fs::remove_dir_all(root.path().join("vault")).unwrap();
    assert!(!desk.report("left_studio"));
    assert!(!desk.report("opened"));
    desk.wait_idle();
    assert!(desk.published().is_empty());
    assert_eq!(desk.list_story(&chapter.story)["state"], "pending");
}

#[test]
fn text_written_while_the_folder_is_missing_is_backed_up_when_it_returns() {
    // Ca 19, kề bên: tập vừa viết chỉ được quên khi đã có lượt nhận nó, trước hay sau lượt tạo bù.
    for caught_up in [true, false] {
        let (root, _) = root_with_backup();
        let (folder, away) = (root.path().join("vault"), root.path().join("rút"));
        let desk = Desk::open(root.path(), "vault");
        let chapter = desk.chapter();
        if caught_up {
            desk.report("opened");
            desk.wait_idle();
        }
        let before = desk.published().len();
        desk.save(&chapter.target, "Chữ", "session_end");
        fs::rename(&folder, &away).unwrap();
        desk.report("left_studio");
        desk.wait_idle();
        assert_eq!(desk.published().len(), before);

        fs::rename(&away, &folder).unwrap();
        desk.report("left_studio");
        desk.wait_idle();
        assert_eq!(
            desk.published()[before..],
            [(id(&chapter.story), "session_end".into())]
        );
        desk.report("left_studio");
        desk.wait_idle();
        assert_eq!(desk.published().len(), before + 1);
    }
}

#[test]
fn text_written_in_a_launch_without_the_folder_is_backed_up_by_the_next_launch() {
    // Phiếu P-E76, ca 1: app tự mở kho khi ổ vắng, viết, đóng; hôm sau cắm ổ lại thì sao lưu chạy tiếp.
    let (root, _) = root_with_backup();
    let (folder, away) = (root.path().join("vault"), root.path().join("rút"));
    let chapter = {
        let desk = Desk::open(root.path(), "vault");
        desk.chapter()
    };
    let picker = || panic!("The picker opened by itself");
    let launch = || Desk {
        app: Harness::start(AppState::new(
            root.path().join("data"),
            Box::new(picker),
            None,
        )),
        codec: Arc::default(),
    };
    fs::rename(&folder, &away).unwrap();
    {
        let desk = launch();
        desk.app.open_vault();
        desk.report("opened");
        desk.save(&chapter.target, "Viết khi ổ vắng", "session_end");
        desk.report("left_studio");
        desk.wait_idle();
        assert!(desk.published().is_empty());
        assert!(!folder.exists());
    }
    fs::rename(&away, &folder).unwrap();
    let desk = launch();
    desk.app.open_vault();
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.published(), [(id(&chapter.story), "catch_up".into())]);
}

#[test]
fn scopes_left_when_the_folder_disappears_resume_when_it_returns() {
    // Ca 19, kề bên: thư mục mất ngay khi sang phạm vi sau thì phạm vi đó chờ, không bị bỏ.
    for trigger in ["opened", "left_studio"] {
        let (root, _) = root_with_backup();
        let (folder, away) = (root.path().join("vault"), root.path().join("rút"));
        let desk = Desk::open(root.path(), "vault");
        let second = desk.chapter();
        desk.save(&second.target, "B", "auto");
        let first = desk.chapter();
        desk.save(&first.target, "A", "auto");
        let (before, held) = (desk.codec.hold_next(), desk.codec.hold_next());
        desk.report("opened");
        before.entered();
        before.release();
        held.entered();
        fs::rename(&folder, &away).unwrap();
        held.release();
        desk.wait_idle();
        assert_eq!(desk.published(), [(id(&first.story), "catch_up".into())]);

        fs::rename(&away, &folder).unwrap();
        desk.report(trigger);
        desk.wait_idle();
        assert_eq!(
            desk.published()[1..],
            [(id(&second.story), "catch_up".into())]
        );
    }
}

#[test]
fn catching_up_takes_over_what_was_written_before() {
    // Ca 1, 7: chưa có nơi lưu thì tập vừa viết còn nguyên, và lượt tạo bù nhận cả tập đó. Rời Studio sau
    // này không tạo thêm thế hệ cho Truyện không viết lại.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "Dropbox");
    let first = desk.chapter();
    desk.save(&first.target, "A", "session_end");
    assert!(desk.report("left_studio"));
    desk.choose(&destination);
    desk.report("opened");
    desk.wait_idle();
    let second = desk.chapter();
    desk.save(&second.target, "B", "session_end");
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(
        desk.published(),
        [
            (id(&first.story), "catch_up".into()),
            (id(&second.story), "session_end".into())
        ]
    );
}

#[test]
fn a_read_only_vault_neither_runs_nor_asks_for_a_destination() {
    // Ca 9: khả năng lạ khiến bản ứng dụng này chỉ được đọc kho.
    let (root, destination) = root_with_backup();
    for chosen in [false, true] {
        let folder = format!("vault-{chosen}");
        {
            let desk = Desk::open(root.path(), &folder);
            let chapter = desk.chapter();
            desk.save(&chapter.target, "Chữ", "auto");
            if chosen {
                desk.choose(&destination);
            }
            let session = desk.state().session().unwrap();
            session
                .vault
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
            drop(session);
            desk.state().close_vault();
        }
        let desk = Desk::open(root.path(), &folder);
        assert!(desk.state().session().unwrap().vault.is_read_only());
        for trigger in ["opened", "left_studio"] {
            assert!(!desk.report(trigger));
        }
        desk.wait_idle();
        assert!(desk.published().is_empty());
    }
}

#[test]
fn a_draft_moved_before_leaving_is_backed_up_with_its_story() {
    // Nghiệm thu P-B60 ca 4: lưu ở Thư viện, dời, rồi mới rời Studio.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let story = desk.chapter().story;
    let draft = desk.draft();
    desk.save(&draft, "Cảnh đoàn tụ", "session_end");
    desk.app.call(
        "lib_draft_move",
        json!({"op_id": Uuid::new_v4(), "doc_id": draft["doc_id"],
               "from_context_id": draft["context_id"], "story_id": story, "volume_id": null}),
    );

    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.published(), [(id(&story), "session_end".into())]);
    assert_eq!(desk.list_story(&story)["state"], "up_to_date");
}

#[test]
fn drafts_moved_together_are_backed_up_with_their_story() {
    // Nghiệm thu P-A97: như P-B60 ca 4, cho lượt nhiều bản. Chữ đã lưu ở Thư viện theo Truyện nhận.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let story = desk.chapter().story;
    let draft = desk.draft();
    desk.save(&draft, "Cảnh đoàn tụ", "session_end");
    desk.app.call(
        "lib_drafts_move",
        json!({"op_id": Uuid::new_v4(), "from_context_id": draft["context_id"], "story_id": story,
               "volume_id": null, "moves": [{"doc_id": draft["doc_id"], "before_doc_id": null}]}),
    );

    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.published(), [(id(&story), "session_end".into())]);
}

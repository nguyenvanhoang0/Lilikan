//! Bảng ca P-E97: ngừng gõ 10 phút thì sao lưu, qua IPC và luồng hẹn giờ thật. Chỉ đồng hồ là giả.

use super::*;

impl Desk {
    /// Để yên thêm `minutes` phút rồi chờ hẹn giờ xét xong và mọi việc nền dừng.
    pub(super) fn rest(&self, minutes: u64) {
        let session = self.state().session().unwrap();
        session
            .automatic
            .advance_idle(Duration::from_secs(minutes * 60));
        wait_until(|| session.automatic.has_settled());
    }

    fn is_unsaved(&self, target: &Value) -> bool {
        let session = self.state().session().unwrap();
        session
            .automatic
            .pending_targets()
            .iter()
            .any(|pending| json!(pending.doc_id) == target["doc_id"])
    }

    pub(super) fn open_only(&self, target: &Value) {
        self.app.call(
            "ed_doc_open",
            json!({"context_id": target["context_id"], "doc_id": target["doc_id"],
                   "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY}),
        );
    }

    /// Lượt lưu bị từ chối vì bản gốc đã cũ.
    fn fail_to_save(&self, target: &Value) {
        self.open_only(target);
        let req = json!({"op_id": Uuid::new_v4(), "context_id": target["context_id"],
                         "doc_id": target["doc_id"], "pane_id": PANE_ID,
                         "expected_rev": Uuid::new_v4(), "save_kind": "auto",
                         "content": text_content("Không lưu được")});
        self.app.invoke("ed_doc_save", req).unwrap_err();
    }
}

fn written_desk() -> (tempfile::TempDir, PathBuf, Desk, Chapter) {
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Tối thứ nhất", "auto");
    (root, destination, desk, chapter)
}

#[test]
fn ten_quiet_minutes_back_up_the_story_once() {
    // Ca 1, 2, 3.
    let (_root, _destination, desk, chapter) = written_desk();
    desk.rest(9);
    assert!(desk.published().is_empty());
    desk.save(&chapter.target, "Viết tiếp", "auto");
    desk.rest(9);
    assert!(desk.published().is_empty());
    desk.rest(1);
    let once = [(id(&chapter.story), String::from("session_end"))];
    assert_eq!(desk.published(), once);
    assert_eq!(desk.list_story(&chapter.story)["state"], "up_to_date");
    let registered = desk.codec.registered.load(Ordering::Acquire);
    desk.rest(180);
    assert_eq!(desk.published(), once);
    assert_eq!(desk.codec.registered.load(Ordering::Acquire), registered);

    // Tối hôm sau viết tiếp thì lần ngừng đó có lượt riêng.
    desk.save(&chapter.target, "Tối thứ hai", "auto");
    desk.rest(10);
    assert_eq!(desk.policies(), ["session_end", "session_end"]);
}

#[test]
fn the_window_hears_about_an_idle_backup() {
    // Bất biến 6 của P-B61: thanh trạng thái và thẻ đọc lại sau mỗi lượt, kể cả lượt không do lệnh nào gọi.
    use tauri::Listener;
    let (_root, _destination, desk, _) = written_desk();
    let heard = Arc::new(AtomicUsize::new(0));
    let seen = heard.clone();
    desk.app
        ._app
        .listen_any("lilikan://backup-changed", move |_| {
            seen.fetch_add(1, Ordering::AcqRel);
        });
    desk.rest(10);
    // Truyện, rồi gói Toàn Thư viện đầu tiên (P-A92).
    assert_eq!(heard.load(Ordering::Acquire), 2);
}

#[test]
fn reading_without_writing_is_never_backed_up() {
    // Ca 4 (hồi quy), và kề bên: khép phiên không có chữ mới cũng không hẹn giờ.
    let (_root, _destination, desk, chapter) = written_desk();
    desk.rest(10);
    let registered = desk.codec.registered.load(Ordering::Acquire);
    desk.open_only(&chapter.target);
    desk.rest(60);
    desk.save(&chapter.target, "Tối thứ nhất", "session_end");
    desk.rest(60);
    assert_eq!(desk.codec.registered.load(Ordering::Acquire), registered);
    assert_eq!(desk.policies(), ["session_end"]);
}

#[test]
fn ten_quiet_minutes_after_a_goal_back_up_the_library_once() {
    // Nghiệm thu P-G65 ca 1b: lượt ghi ở Hành trình viết cũng là phần chưa sao lưu, dù không có chữ nào mới.
    // Gói Toàn Thư viện mới 1 giờ thì giữ nhịp 24 giờ.
    for (age, packages) in [(25, 3), (1, 2)] {
        let (root, destination, desk, _) = super::library::backed_up();
        crate::tests::journey::set_enabled(&desk.app, true);
        // Bật Hành trình viết cũng là phần đổi của kho (P-C47) nên có gói riêng; mở lại kho để không còn gì chờ.
        desk.age_library_package(&destination, 25);
        desk.rest(60);
        desk.age_library_package(&destination, age);
        let desk = super::library::reopened(root.path(), desk);
        desk.report("opened");
        desk.wait_idle();
        desk.rest(60);
        assert_eq!(desk.library_policies().len(), 2);
        super::library::create_goal(&desk);
        desk.rest(9);
        assert_eq!(desk.library_policies().len(), 2);
        desk.rest(1);
        assert_eq!(desk.library_policies().len(), packages, "{age}");
        let captures = desk.library_captures();
        desk.rest(180);
        assert_eq!(desk.library_captures(), captures);
    }
}

#[test]
fn every_story_written_before_the_pause_is_backed_up() {
    // Ca 5.
    let (_root, _destination, desk, first) = written_desk();
    let second = desk.chapter();
    desk.save(&second.target, "Truyện B", "auto");
    desk.rest(10);
    let scopes: Vec<_> = desk
        .published()
        .into_iter()
        .map(|(scope, _)| scope)
        .collect();
    assert_eq!(scopes, [id(&first.story), id(&second.story)]);
}

#[test]
fn waking_from_a_long_sleep_runs_one_turn() {
    // Ca 7: đồng hồ nhảy 8 giờ trong một bước.
    let (_root, _destination, desk, _) = written_desk();
    desk.rest(3);
    desk.rest(8 * 60);
    assert_eq!(desk.policies(), ["session_end"]);
}

#[test]
fn a_failing_save_holds_the_backup_until_it_succeeds() {
    // Ca 8.
    let (_root, _destination, desk, chapter) = written_desk();
    desk.fail_to_save(&chapter.target);
    desk.rest(60);
    assert!(desk.published().is_empty());
    assert!(desk.is_unsaved(&chapter.target));
    // Lưu lại được, dù không có chữ mới so với bản đã lưu: tính giờ từ lượt đó.
    desk.save(&chapter.target, "Tối thứ nhất", "auto");
    desk.rest(9);
    assert!(desk.published().is_empty());
    desk.rest(1);
    assert_eq!(desk.policies(), ["session_end"]);
}

#[test]
fn a_lost_destination_keeps_the_text_unsaved_without_retrying_on_its_own() {
    // Ca 8b, 8c: có lại nơi lưu rồi rời trang viết, hoặc gõ tiếp rồi ngừng.
    for leaves in [true, false] {
        let (root, destination, desk, chapter) = written_desk();
        let away = root.path().join("rút");
        fs::rename(&destination, &away).unwrap();
        desk.rest(10);
        assert_eq!(desk.list_story(&chapter.story)["state"], "failed");
        assert!(desk.is_unsaved(&chapter.target));
        let registered = desk.codec.registered.load(Ordering::Acquire);
        fs::rename(&away, &destination).unwrap();
        desk.rest(180);
        assert_eq!(desk.codec.registered.load(Ordering::Acquire), registered);

        if leaves {
            desk.report("left_studio");
            desk.wait_idle();
        } else {
            desk.save(&chapter.target, "Viết tiếp", "auto");
            desk.rest(10);
        }
        assert_eq!(desk.policies(), ["session_end"]);
        assert_eq!(desk.list_story(&chapter.story)["state"], "up_to_date");
        assert!(!desk.is_unsaved(&chapter.target));
    }
}

#[test]
fn a_missing_vault_folder_only_postpones_the_backup() {
    // Kề ca 8b: nơi lưu đi theo thư mục kho thì mất thư mục là tạm dừng, không phải lỗi (P-E90).
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "auto");
    let (folder, away) = (root.path().join("vault"), root.path().join("kho rút"));
    fs::rename(&folder, &away).unwrap();
    desk.rest(10);
    assert!(desk.is_unsaved(&chapter.target));
    fs::rename(&away, &folder).unwrap();
    assert_eq!(
        desk.list_story(&chapter.story)["failure"],
        Value::Null,
        "paused, not failed"
    );
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.policies(), ["session_end"]);
}

#[test]
fn leaving_during_the_idle_backup_does_not_repeat_it() {
    // Ca 9: mọi chữ đã tự lưu nên lúc rời trang màn không gửi thêm lượt lưu nào.
    let (_root, _destination, desk, _) = written_desk();
    let held = desk.codec.hold_next();
    let session = desk.state().session().unwrap();
    session.automatic.advance_idle(Duration::from_secs(600));
    held.entered();
    desk.report("left_studio");
    held.release();
    desk.wait_idle();
    assert_eq!(desk.policies(), ["session_end"]);
}

#[test]
fn typing_during_the_idle_backup_waits_for_the_next_pause() {
    // Bất biến 3: lưu không chờ lượt đang chụp, chữ mới có lượt của lần ngừng kế.
    let (_root, _destination, desk, chapter) = written_desk();
    let held = desk.codec.hold_next();
    let session = desk.state().session().unwrap();
    session.automatic.advance_idle(Duration::from_secs(600));
    held.entered();
    desk.save(&chapter.target, "Gõ lúc đang chụp", "auto");
    assert!(!session.automatic.is_idle());
    held.release();
    desk.wait_idle();
    assert_eq!(desk.policies(), ["session_end"]);
    desk.rest(9);
    assert_eq!(desk.policies().len(), 1);
    desk.rest(1);
    assert_eq!(desk.policies(), ["session_end", "session_end"]);
}

#[test]
fn a_draft_moved_during_a_failing_backup_is_kept_under_its_new_story() {
    // Kề ca 8b và P-B60: đích trả lại phải theo chỗ mới của bản thảo.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let story = desk.chapter();
    let draft = desk.draft();
    desk.save(&draft, "Bản thảo", "auto");
    let held = desk.codec.hold_next();
    let session = desk.state().session().unwrap();
    session.automatic.advance_idle(Duration::from_secs(600));
    held.entered();
    desk.app.call(
        "lib_draft_move",
        json!({"op_id": Uuid::new_v4(), "doc_id": draft["doc_id"],
               "from_context_id": draft["context_id"], "story_id": story.story,
               "volume_id": null}),
    );
    fs::rename(&destination, root.path().join("rút")).unwrap();
    held.release();
    desk.wait_idle();
    let pending = session.automatic.pending_targets();
    assert_eq!(pending.len(), 1);
    assert_eq!(
        json!(pending[0].context_id),
        story.target["context_id"],
        "{pending:?}"
    );
}

#[test]
fn closing_does_not_wait_for_the_timer_or_its_backup() {
    // Ca 10: lúc đang hẹn giờ, và lúc lượt đang chạy; mở lại ngay được.
    for running in [false, true] {
        let (root, _destination, desk, _) = written_desk();
        let session = desk.state().session().unwrap();
        let held = running.then(|| {
            let held = desk.codec.hold_next();
            session.automatic.advance_idle(Duration::from_secs(600));
            held.entered();
            held
        });
        let closing = Instant::now();
        desk.state().close_vault();
        assert!(closing.elapsed() < Duration::from_secs(1));
        if let Some(held) = held {
            held.release();
        }
        // Phiên đã đóng thì đồng hồ có tới hạn cũng không chạy.
        session.automatic.advance_idle(Duration::from_secs(600));
        wait_until(|| session.automatic.is_idle());
        drop(session);
        desk.switch(&root.path().join("vault"));
        assert!(desk.published().is_empty());
        desk.report("opened");
        desk.wait_idle();
        assert_eq!(desk.policies(), ["catch_up"]);
    }
}

//! Bảng ca P-A92: gói Toàn Thư viện tự động, qua IPC và luồng nền thật.

use lilikan_core::{
    common::{clock::SystemClock, id::LibraryId},
    foundation::{
        n1_vault::backup::Backup,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};

use super::*;

const HOUR_MS: i64 = 3_600_000;

impl Desk {
    pub(super) fn library_id(&self) -> Uuid {
        let vault = self.state().session().unwrap().vault.clone();
        vault
            .read(DbFile::Workspace, |db| {
                Ok(Uuid::from_bytes(db.query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                    [],
                    |row| row.get(0),
                )?))
            })
            .unwrap()
    }

    pub(super) fn library_policies(&self) -> Vec<String> {
        self.every_published()
            .into_iter()
            .filter(|(library, _, _)| *library)
            .map(|(_, _, code)| code)
            .collect()
    }

    pub(super) fn library_captures(&self) -> usize {
        self.codec.library_captures.load(Ordering::Acquire)
    }

    fn library_state(&self) -> Value {
        self.list(json!({"kind": "library"}))["state"].clone()
    }

    fn library_generations(&self) -> Vec<Value> {
        self.list(json!({"kind": "library"}))["generations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|generation| generation["id"].clone())
            .collect()
    }

    pub(super) fn idea(&self, title: &str) {
        self.app.call(
            "idea_create",
            json!({"scope_id": self.library_id(), "op_id": Uuid::new_v4(), "title": title,
                   "body": "Mưa"}),
        );
    }

    pub(super) fn use_module(&self, code: &str, level: ModuleLevel) {
        cfg_module_set(
            &self.state().session().unwrap().vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Library(LibraryId(self.library_id())),
                change: ModuleChange::Module {
                    module_code: code.into(),
                    level: level.into(),
                },
            },
            crate::state::utc_now_ms().unwrap(),
        )
        .unwrap();
    }

    pub(super) fn shared_profile(&self, title: &str) {
        self.app.call(
            "wiki_profile_create",
            json!({"op_id": Uuid::new_v4(), "scope_id": self.library_id(), "title": title,
                   "type_codes": []}),
        );
    }

    pub(super) fn back_up_now(&self, scope: Value) -> Uuid {
        let job = Uuid::new_v4();
        self.app
            .call("vault_backup_now", json!({"op_id": job, "scope": scope}));
        job
    }

    /// Chờ lượt tay xong hẳn: biên nhận chốt trước khi lượt trả lại quyền cho lượt tự động.
    fn finish_manual(&self, job: Uuid) {
        assert_eq!(finish(&self.app, job)["phase"], "done");
        let session = self.state().session().unwrap();
        wait_until(|| !session.automatic.manual_is_waiting());
    }

    /// Lùi giờ công bố của gói Toàn Thư viện mới nhất, ở cả nơi lưu lẫn sổ của kho.
    pub(super) fn age_library_package(&self, destination: &Path, hours: i64) {
        let root = library_root(destination);
        let current: Value =
            serde_json::from_slice(&fs::read(root.join("current.json")).unwrap()).unwrap();
        let generation = id(&current["id"]);
        let path = root
            .join(format!("{}-{generation}", current["number"]))
            .join("publication.json");
        let mut info: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let published = info["published_utc_ms"].as_i64().unwrap() - hours * HOUR_MS;
        info["published_utc_ms"] = json!(published);
        fs::write(&path, serde_json::to_vec(&info).unwrap()).unwrap();
        self.state()
            .session()
            .unwrap()
            .vault
            .write(DbFile::Workspace, |tx| {
                assert_eq!(
                    tx.execute(
                        "UPDATE backup_publications SET published_utc_ms = ?1
                         WHERE generation_id = ?2",
                        rusqlite::params![published, generation.as_bytes()],
                    )?,
                    1
                );
                Ok(())
            })
            .unwrap();
    }
}

/// `backup/<kho>/library/<phạm vi>` ở nơi lưu chỉ có một kho. Cạnh thư mục của kho còn tệp «Đọc trước» và
/// bộ Markdown (P-A94), không mang mã.
fn library_root(destination: &Path) -> PathBuf {
    let only = |path: PathBuf| {
        let entries: Vec<_> = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap())
            .filter(|entry| Uuid::parse_str(entry.file_name().to_str().unwrap()).is_ok())
            .collect();
        assert_eq!(entries.len(), 1);
        entries[0].path()
    };
    only(only(destination.join("backup")).join("library"))
}

/// Kho đã có một Truyện, một gói Truyện và một gói Toàn Thư viện vừa công bố.
pub(super) fn backed_up() -> (tempfile::TempDir, PathBuf, Desk, Chapter) {
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Bản đầu", "session_end");
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.library_policies().len(), 1);
    (root, destination, desk, chapter)
}

/// Mở lại kho để có phiên mới.
pub(super) fn reopened(root: &Path, desk: Desk) -> Desk {
    desk.state().close_vault();
    drop(desk);
    Desk::open(root, "vault")
}

#[test]
fn a_new_machine_gets_the_whole_library_back_without_any_manual_backup() {
    // Nghiệm thu P-A92 ca 1: Truyện, bản thảo, ý tưởng ở Thư viện và hồ sơ Dùng chung.
    let (root, destination) = root_with_backup();
    let folder = root.path().join("vault");
    fs::create_dir(&folder).unwrap();
    let start = |data: &str| Desk {
        app: Harness::start(AppState::new(
            root.path().join(data),
            Box::new(|| None),
            None,
        )),
        codec: Arc::default(),
    };
    let desk = start("data");
    desk.switch(&folder);
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chương đầu", "session_end");
    let draft = desk.draft();
    desk.save(&draft, "Bản thảo độc lập", "session_end");
    desk.use_module("m01_idea", ModuleLevel::Basic);
    desk.use_module("m02_wiki", ModuleLevel::Basic);
    desk.idea("Hải đăng");
    desk.shared_profile("Thu Hạnh");
    desk.report("left_studio");
    desk.wait_idle();

    let vault = desk.state().session().unwrap().vault.clone();
    let clock = SystemClock::default();
    let (codecs, _) = crate::backup::package_codecs().unwrap();
    let manifest = Backup::new(&vault, &clock)
        .published_library_manifest(&destination, &codecs)
        .unwrap()
        .expect("automatic library package");
    assert_eq!(manifest.history_level, "full");
    drop(vault);
    let list = desk.list(json!({"kind": "library"}));
    assert_eq!(list["state"], "up_to_date", "{list}");
    let current: Value =
        serde_json::from_slice(&fs::read(library_root(&destination).join("current.json")).unwrap())
            .unwrap();
    let package = library_root(&destination)
        .join(format!(
            "{}-{}",
            current["number"],
            current["id"].as_str().unwrap()
        ))
        .join("package");
    let titles = |desk: &Desk| {
        let vault = desk.state().session().unwrap().vault.clone();
        vault
            .read(DbFile::Workspace, |db| {
                let count = |sql: &str| db.query_row(sql, [], |row| row.get::<_, i64>(0));
                Ok([
                    count("SELECT count(*) FROM stories")?,
                    count("SELECT count(*) FROM objects WHERE kind = 'doc'")?,
                    count("SELECT count(*) FROM objects WHERE kind = 'idea'")?,
                    count("SELECT count(*) FROM objects WHERE kind = 'wiki_profile'")?,
                ])
            })
            .unwrap()
    };
    let before = titles(&desk);
    assert_eq!((before[0], before[2], before[3]), (1, 1, 1));
    desk.state().close_vault();
    drop(desk);

    let desk = start("new-machine");
    let restored = root.path().join("restored");
    fs::create_dir(&restored).unwrap();
    let job = Uuid::new_v4();
    desk.app.call(
        "vault_backup_restore",
        json!({"op_id": job, "package_directory": package, "vault_folder": restored}),
    );
    assert_eq!(finish(&desk.app, job)["phase"], "done");
    desk.switch(&restored);
    assert_eq!(titles(&desk), before);
    let text = desk.app.call(
        "ed_doc_open",
        json!({"context_id": chapter.target["context_id"], "doc_id": chapter.target["doc_id"],
               "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY}),
    );
    assert!(text["content"].to_string().contains("Chương đầu"));
}

#[test]
fn the_first_departure_backs_up_the_library_after_its_stories() {
    // Nghiệm thu P-A92 ca 2.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let first = desk.chapter();
    let second = desk.chapter();
    desk.save(&first.target, "A", "session_end");
    desk.save(&second.target, "B", "session_end");
    desk.report("left_studio");
    desk.wait_idle();
    let kinds: Vec<_> = desk
        .every_published()
        .into_iter()
        .map(|(library, _, code)| (library, code))
        .collect();
    let code = String::from("session_end");
    assert_eq!(
        kinds,
        [(false, code.clone()), (false, code.clone()), (true, code)]
    );
    assert_eq!(desk.library_state(), "up_to_date");
}

#[test]
fn a_recent_library_package_is_not_repeated() {
    // Nghiệm thu P-A92 ca 3, 10: gói cách đây 2 giờ, tự động hay do tác giả bấm.
    for by_hand in [false, true] {
        let (root, destination) = root_with_backup();
        let desk = Desk::open(root.path(), "vault");
        desk.choose(&destination);
        let chapter = desk.chapter();
        desk.save(&chapter.target, "Bản đầu", "session_end");
        if by_hand {
            let job = desk.back_up_now(json!({"kind": "library"}));
            desk.finish_manual(job);
        } else {
            desk.report("left_studio");
            desk.wait_idle();
        }
        desk.age_library_package(&destination, 2);
        let captures = desk.library_captures();
        let stories = desk.published().len();
        desk.save(&chapter.target, "Viết thêm", "session_end");
        desk.report("left_studio");
        desk.wait_idle();
        assert_eq!(desk.published().len(), stories + 1);
        assert_eq!(desk.library_policies().len(), 1);
        assert_eq!(desk.library_captures(), captures);
    }
}

#[test]
fn an_overdue_library_is_backed_up_after_opening_without_blocking_writing() {
    // Nghiệm thu P-A92 ca 4.
    let (root, destination, desk, chapter) = backed_up();
    desk.age_library_package(&destination, 25);
    desk.save(&chapter.target, "Viết thêm", "auto");
    let desk = reopened(root.path(), desk);
    let held = desk.codec.hold_next_library();
    desk.report("opened");
    held.entered();
    desk.save(&chapter.target, "Viết trong lúc đang chụp", "auto");
    held.release();
    desk.wait_idle();
    assert_eq!(desk.library_policies(), ["session_end", "catch_up"]);
}

#[test]
fn an_overdue_library_without_changes_is_compared_at_most_once() {
    // Nghiệm thu P-A92 ca 5.
    let (root, destination, desk, chapter) = backed_up();
    desk.age_library_package(&destination, 25);
    let desk = reopened(root.path(), desk);
    for trigger in ["opened", "left_studio", "left_studio"] {
        // Mở Chương làm mốc của kho tăng dù không viết gì, nên chỉ dấu đã so chặn được lượt chụp sau.
        desk.app.call(
            "ed_doc_open",
            json!({"context_id": chapter.target["context_id"], "doc_id": chapter.target["doc_id"],
                   "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY}),
        );
        desk.report(trigger);
        desk.wait_idle();
    }
    assert_eq!(desk.library_policies().len(), 1);
    assert_eq!(desk.library_captures(), 1);

    // Viết thật thì không còn là lượt chụp chỉ để so.
    desk.save(&chapter.target, "Viết thêm", "session_end");
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.library_policies(), ["session_end", "session_end"]);
}

#[test]
fn a_goal_set_after_the_comparison_reaches_the_next_package() {
    // Nghiệm thu P-G65 ca 1b: gói đã quá 24 giờ, không gõ chữ nào. Lượt đầu chỉ so; đặt mục tiêu rồi thì lần
    // báo sau trong cùng phiên ra gói mới, và gói đó thay gói tự động cũ.
    let (_root, destination, desk, _) = backed_up();
    // Bật Hành trình viết đổi cấu hình của kho, nên có gói riêng trước khi xét nhật ký.
    crate::tests::journey::set_enabled(&desk.app, true);
    desk.age_library_package(&destination, 25);
    desk.report("left_studio");
    desk.wait_idle();
    let first = desk.library_generations();
    assert_eq!(first.len(), 2);

    desk.age_library_package(&destination, 25);
    let captures = desk.library_captures();
    for _ in 0..2 {
        desk.report("left_studio");
        desk.wait_idle();
        assert_eq!(desk.library_generations(), first);
        assert_eq!(desk.library_captures(), captures + 1);
    }

    desk.app.call(
        "jour_goal_create",
        crate::tests::journey::goal_create(&Uuid::new_v4().to_string()),
    );
    desk.report("left_studio");
    desk.wait_idle();
    let second = desk.library_generations();
    assert_eq!(second.len(), 2);
    assert_eq!(second[0], first[0]);
    assert_ne!(second[1], first[1]);
    assert_eq!(desk.library_state(), "up_to_date");
}

/// Kho có gói Toàn Thư viện tự động đã quá 24 giờ và Hành trình viết đang bật; không có gì mới.
fn overdue_with_journey() -> (tempfile::TempDir, PathBuf, Desk) {
    let (root, destination, desk, _) = backed_up();
    crate::tests::journey::set_enabled(&desk.app, true);
    desk.age_library_package(&destination, 25);
    // Bật Hành trình viết đổi cấu hình của kho, nên có gói riêng trước khi xét nhật ký.
    desk.report("left_studio");
    desk.wait_idle();
    desk.age_library_package(&destination, 25);
    (root, destination, desk)
}

pub(super) fn create_goal(desk: &Desk) {
    desk.app.call(
        "jour_goal_create",
        crate::tests::journey::goal_create(&Uuid::new_v4().to_string()),
    );
}

fn goals(app: &Harness) -> Value {
    app.call(
        "jour_goal_list",
        json!({ "today": crate::tests::journey::TODAY, "include_archived": false }),
    )["goals"]
        .clone()
}

/// Mục tiêu đọc được ở máy mới sau khi phục hồi gói Toàn Thư viện mới nhất ở nơi lưu.
fn goals_on_a_new_machine(root: &Path, destination: &Path) -> Value {
    let library = library_root(destination);
    let current: Value =
        serde_json::from_slice(&fs::read(library.join("current.json")).unwrap()).unwrap();
    let package = library
        .join(format!("{}-{}", current["number"], id(&current["id"])))
        .join("package");
    let name = Uuid::new_v4().to_string();
    let folder = root.join(format!("restored-{name}"));
    fs::create_dir(&folder).unwrap();
    let app = Harness::start(AppState::new(root.join(name), Box::new(|| None), None));
    let job = Uuid::new_v4();
    app.call(
        "vault_backup_restore",
        json!({"op_id": job, "package_directory": package, "vault_folder": folder}),
    );
    let done = finish(&app, job);
    assert_eq!(done["receipt"]["journal"], "restored", "{done}");
    app.call(
        "vault_open",
        json!({"op_id": Uuid::new_v4(), "vault_folder": done["receipt"]["vault_folder"],
               "create_new": false}),
    );
    crate::tests::journey::set_enabled(&app, true);
    goals(&app)
}

#[test]
fn a_goal_survives_when_the_author_leaves_the_journey_then_closes_the_app() {
    // Nghiệm thu P-G65 ca 1b, đúng các bước: đặt mục tiêu, rời Hành trình viết, đóng app, phục hồi.
    let (root, destination, desk) = overdue_with_journey();
    create_goal(&desk);
    let written = goals(&desk.app);
    assert_eq!(written.as_array().unwrap().len(), 1);
    desk.report("left_journey");
    desk.wait_idle();
    desk.state().close_vault();
    drop(desk);
    assert_eq!(goals_on_a_new_machine(root.path(), &destination), written);
}

#[test]
fn closing_inside_the_journey_leaves_the_goal_to_the_next_opening() {
    // Nghiệm thu P-G65 ca 1b, 1c: chưa rời màn thì gói cũ chưa có mục tiêu và không nói là có.
    let (root, destination, desk) = overdue_with_journey();
    let before = crate::state::utc_now_ms().unwrap();
    create_goal(&desk);
    let written = goals(&desk.app);
    let desk = reopened(root.path(), desk);
    let list = desk.list(json!({"kind": "library"}));
    assert_eq!(list["state"], "pending");
    for generation in list["generations"].as_array().unwrap() {
        let through = generation["journal"]["through_utc_ms"].as_i64().unwrap();
        assert!(through <= before, "{generation}");
    }
    assert_eq!(goals_on_a_new_machine(root.path(), &destination), json!([]));

    desk.report("opened");
    desk.wait_idle();
    assert_eq!(goals_on_a_new_machine(root.path(), &destination), written);
}

#[test]
fn leaving_the_journey_during_a_comparison_still_backs_up_the_goal() {
    // Nghiệm thu P-G65 ca 1b: lượt đang chạy đã chép xong nhật ký mới tới lúc mục tiêu được đặt.
    let (root, destination, desk) = overdue_with_journey();
    // Lượt chỉ so mà không ra bản mới thì không báo, trừ khi nó vừa thấy một bản cũ hỏng (P-G59).
    let listed = desk.list(json!({"kind": "library"}))["generations"].clone();
    assert_eq!(listed.as_array().unwrap().len(), 2);
    let older = Path::new(listed[0]["directory"].as_str().unwrap());
    fs::write(older.join("publication.json"), "{}").unwrap();
    let held = desk.hold_after_next_scope();
    desk.report("left_journey");
    held.entered();
    create_goal(&desk);
    desk.report("left_journey");
    held.release();
    desk.wait_idle();
    assert_eq!(desk.library_state(), "up_to_date");
    assert_eq!(
        goals_on_a_new_machine(root.path(), &destination),
        goals(&desk.app)
    );
}

#[test]
fn a_package_made_right_after_typing_stays_up_to_date() {
    // Nghiệm thu P-G65 ca 1b: bộ ghi còn giữ dấu vừa gõ trong cửa sổ sắp xếp. Gói phải có chúng, không thì
    // thẻ sao lưu tự chuyển sang «có thay đổi» dù tác giả không làm gì.
    for by_hand in [true, false] {
        let (root, destination) = root_with_backup();
        let desk = Desk::open(root.path(), "vault");
        desk.choose(&destination);
        let chapter = desk.chapter();
        desk.app.type_twice_in_one_save(&chapter.target);
        if by_hand {
            let job = desk.back_up_now(json!({"kind": "library"}));
            desk.finish_manual(job);
        } else {
            desk.report("left_studio");
            desk.wait_idle();
        }
        assert_eq!(desk.library_state(), "up_to_date", "{by_hand}");
        // Đóng bộ ghi thì mọi dấu đang giữ được ghi ngay, thay cho việc chờ hết cửa sổ.
        let session = desk.state().session().unwrap();
        session.journal.as_ref().unwrap().close();
        assert_eq!(desk.library_state(), "up_to_date", "{by_hand}");
    }
}

#[test]
fn ending_a_session_without_new_text_does_not_compare_the_library_again() {
    // P-E97 Phần 2 ca 1, 2: gõ rồi xóa đúng chỗ đó thì lượt khép phiên gửi lại đúng chữ cũ.
    let (_root, destination, desk, chapter) = backed_up();
    desk.age_library_package(&destination, 25);
    let captures = desk.library_captures();
    for _ in 0..3 {
        desk.save(&chapter.target, "Bản đầu", "session_end");
        desk.report("left_studio");
        desk.wait_idle();
    }
    assert_eq!(desk.library_captures(), captures + 1);
    assert_eq!(desk.library_policies().len(), 1);

    desk.save(&chapter.target, "Bản sau", "session_end");
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.library_policies(), ["session_end", "session_end"]);
}

#[test]
fn text_saved_during_a_comparison_is_captured_next_time() {
    // P-E97 Phần 2 ca 3 (hồi quy).
    let (_root, destination, desk, chapter) = backed_up();
    desk.age_library_package(&destination, 25);
    let held = desk.codec.hold_next_library();
    desk.report("left_studio");
    held.entered();
    desk.save(&chapter.target, "Viết xen giữa", "auto");
    held.release();
    desk.wait_idle();
    let captures = desk.library_captures();
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.library_captures(), captures + 1);
    assert_eq!(desk.library_policies(), ["session_end", "session_end"]);
}

#[test]
fn creating_a_version_lets_the_library_be_compared_again() {
    // P-E97 Phần 2 ca 4 (hồi quy): tạo phiên bản luôn là thay đổi thật dù chữ không đổi.
    let (_root, destination, desk, chapter) = backed_up();
    desk.age_library_package(&destination, 25);
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.library_policies().len(), 1);
    let doc = desk.app.call(
        "ed_doc_open",
        json!({"context_id": chapter.target["context_id"], "doc_id": chapter.target["doc_id"],
               "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY}),
    );
    desk.app.call(
        "ver_create",
        json!({"op_id": Uuid::new_v4(), "context_id": chapter.target["context_id"],
               "doc_id": chapter.target["doc_id"], "expected_rev": doc["revision_id"],
               "source_revision_id": null, "label": null}),
    );
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.library_policies(), ["session_end", "session_end"]);
}

#[test]
fn library_only_changes_count_as_changes() {
    // Nghiệm thu P-A92 ca 6: không Truyện nào đổi.
    type Change = fn(&Desk);
    let changes: [Change; 3] = [
        |desk| desk.idea("Hải đăng"),
        |desk| desk.shared_profile("Thu Hạnh"),
        |desk| desk.use_module("m04_tl", ModuleLevel::Off),
    ];
    for change in changes {
        let (root, destination) = root_with_backup();
        let desk = Desk::open(root.path(), "vault");
        desk.choose(&destination);
        desk.use_module("m01_idea", ModuleLevel::Basic);
        desk.use_module("m02_wiki", ModuleLevel::Basic);
        let chapter = desk.chapter();
        desk.save(&chapter.target, "Chữ", "session_end");
        desk.report("left_studio");
        desk.wait_idle();
        desk.age_library_package(&destination, 25);
        change(&desk);
        let desk = reopened(root.path(), desk);
        desk.report("opened");
        desk.wait_idle();
        assert_eq!(desk.library_policies(), ["session_end", "catch_up"]);
        assert_eq!(desk.published().len(), 1);
    }
}

#[test]
fn closing_stops_the_library_backup_and_the_next_opening_repeats_it() {
    // Nghiệm thu P-A92 ca 7: gói lành cũ còn nguyên.
    let (root, destination, desk, chapter) = backed_up();
    desk.age_library_package(&destination, 25);
    desk.save(&chapter.target, "Viết thêm", "auto");
    let before = desk.list(json!({"kind": "library"}))["generations"].clone();
    let held = desk.codec.hold_next_library();
    desk.report("left_studio");
    held.entered();
    let session = desk.state().session().unwrap();
    let closing = Instant::now();
    desk.state().close_vault();
    assert!(closing.elapsed() < Duration::from_secs(1));
    assert!(!session.automatic.is_idle());
    held.release();
    wait_until(|| session.automatic.is_idle());
    drop(session);

    desk.switch(&root.path().join("vault"));
    assert_eq!(desk.library_policies().len(), 1);
    // Gói Truyện của lượt vừa bị ngắt đã xong, nên thế hệ cũ nay có thêm `later` (P-G72).
    let mut kept = desk.list(json!({"kind": "library"}))["generations"].clone();
    kept[0].as_object_mut().unwrap().remove("later");
    assert_eq!(kept, before);
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.library_policies(), ["session_end", "catch_up"]);
}

#[test]
fn a_library_failure_is_reported_once_and_waits_for_a_reason_to_retry() {
    // Nghiệm thu P-A92 ca 8: gói Truyện vẫn có; thử lại sau lượt tay thành công hoặc khi đổi nơi lưu.
    for by_hand in [true, false] {
        let (root, destination) = root_with_backup();
        let desk = Desk::open(root.path(), "vault");
        desk.choose(&destination);
        let chapter = desk.chapter();
        let write_and_leave = |text: &str| {
            desk.save(&chapter.target, text, "session_end");
            desk.report("left_studio");
            desk.wait_idle();
        };
        *desk.codec.library_error.lock().unwrap() = Some("io.disk_full");
        write_and_leave("Một");
        write_and_leave("Hai");
        desk.report("opened");
        desk.wait_idle();
        assert_eq!(desk.library_captures(), 1);
        assert_eq!(desk.published().len(), 2);
        assert_eq!(desk.list_story(&chapter.story)["state"], "up_to_date");
        assert_eq!(desk.library_state(), "failed");

        *desk.codec.library_error.lock().unwrap() = None;
        if by_hand {
            let job = desk.back_up_now(json!({"kind": "story", "id": chapter.story}));
            desk.finish_manual(job);
            // Lượt tay của Truyện chỉ mở lại quyền thử, chưa chứng minh Thư viện sao lưu được.
            assert_eq!(desk.library_state(), "failed");
        } else {
            let other = root.path().join("other");
            fs::create_dir(&other).unwrap();
            desk.choose(&other);
        }
        desk.report("left_studio");
        desk.wait_idle();
        assert_eq!(desk.library_policies(), ["session_end"]);
        assert_eq!(desk.library_state(), "up_to_date");
    }
}

#[test]
fn an_empty_vault_is_neither_captured_nor_nagged() {
    // Nghiệm thu P-A92 ca 11.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    assert!(!desk.report("opened"));
    desk.choose(&destination);
    // Truyện vừa tạo mà chưa có gì cũng không phải dữ liệu cần giữ.
    desk.app
        .call("lib_story_create", json!({"op_id": Uuid::new_v4()}));
    for trigger in ["opened", "left_studio"] {
        assert!(!desk.report(trigger));
        desk.wait_idle();
    }
    assert_eq!(desk.library_captures(), 0);
    assert!(desk.every_published().is_empty());
}

#[test]
fn a_manual_backup_takes_over_from_the_automatic_library_backup() {
    // Nghiệm thu P-A92 ca 12: lượt tay của một Truyện, và của chính Toàn Thư viện.
    for library in [false, true] {
        let (root, destination) = root_with_backup();
        let desk = Desk::open(root.path(), "vault");
        desk.choose(&destination);
        let chapter = desk.chapter();
        desk.save(&chapter.target, "Chữ", "session_end");
        let held = desk.codec.hold_next_library();
        desk.report("left_studio");
        held.entered();
        let session = desk.state().session().unwrap();
        let scope = if library {
            json!({"kind": "library"})
        } else {
            json!({"kind": "story", "id": chapter.story})
        };
        let job = desk.back_up_now(scope);
        wait_until(|| session.automatic.manual_is_waiting());
        held.release();
        desk.finish_manual(job);
        desk.wait_idle();
        let manual = if library {
            vec!["full_library"]
        } else {
            vec![]
        };
        assert_eq!(desk.library_policies(), manual);

        // Lần báo sau làm lại, kể cả khi chưa viết thêm; cờ hủy của lượt trước không còn.
        desk.report("left_studio");
        desk.wait_idle();
        assert_eq!(desk.library_policies().len(), 1);
        assert_eq!(desk.library_state(), "up_to_date");
    }
}

#[test]
fn a_library_with_only_ideas_is_backed_up() {
    // Nghiệm thu P-A92 ca 14: không Truyện, không bản thảo nào vào hàng.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.use_module("m01_idea", ModuleLevel::Basic);
    desk.idea("Hải đăng");
    desk.choose(&destination);
    desk.report("opened");
    desk.wait_idle();
    assert!(desk.published().is_empty());
    assert_eq!(desk.library_policies(), ["catch_up"]);
}

#[test]
fn a_new_destination_starts_without_a_library_package() {
    // Hợp đồng P-A92: nhịp tính ở nơi lưu đang dùng.
    let (root, destination, desk, _) = backed_up();
    // Kề bên: phiên này đã chụp để so ở nơi cũ thì nơi mới vẫn được tạo gói.
    desk.age_library_package(&destination, 25);
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(
        (desk.library_policies().len(), desk.library_captures()),
        (1, 2)
    );
    let other = root.path().join("other");
    fs::create_dir(&other).unwrap();
    desk.choose(&other);
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.library_policies().len(), 2);
    assert!(library_root(&other).join("current.json").is_file());
}

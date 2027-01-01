//! Ảnh bìa qua IPC (phiếu P-B58): nhập qua hộp chọn, gửi lại cùng `op_id`, liệt kê và đọc byte thô.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
    mpsc,
};

use super::*;

pub(super) const PNG: &[u8] =
    include_bytes!("../../../crates/lilikan-core/src/foundation/n2_library/tests/images/alpha.png");
const OVERSIZED: &[u8] = include_bytes!(
    "../../../crates/lilikan-core/src/foundation/n2_library/tests/images/oversized.png"
);

struct Opened {
    app: Harness,
    story: Value,
    picks: Arc<AtomicUsize>,
}

impl Opened {
    fn new(root: &Path, pick: impl Fn() -> Option<PathBuf> + Send + Sync + 'static) -> Self {
        let picks = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&picks);
        let folder = root.join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::start(
            AppState::new(
                root.join("data"),
                Box::new(move || Some(folder.clone())),
                None,
            )
            .with_image_picker(Box::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
                pick()
            })),
        );
        app.open_vault();
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        Self { app, story, picks }
    }

    fn picks(&self) -> usize {
        self.picks.load(Ordering::SeqCst)
    }

    fn list(&self) -> Value {
        self.app
            .call("lib_image_list", json!({ "story_id": self.story }))
    }
}

fn read(app: &Harness, asset_id: &Value) -> Result<Vec<u8>, Value> {
    app.invoke_raw("lib_image_read", json!({ "asset_id": asset_id }))
        .map(|body| match body {
            tauri::ipc::InvokeResponseBody::Raw(bytes) => bytes,
            tauri::ipc::InvokeResponseBody::Json(text) => panic!("expected raw bytes: {text}"),
        })
}

#[test]
fn imports_lists_reads_and_sets_a_cover() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("cau.png");
    std::fs::write(&file, PNG).unwrap();
    let opened = Opened::new(root.path(), move || Some(file.clone()));
    let app = &opened.app;

    let imported = app.call("lib_image_import", json!({ "op_id": op() }));
    assert_eq!(imported["status"], "imported");
    assert_eq!(imported["reused"], false);
    assert_eq!(imported["image"]["display_name"], "cau");
    // Giao diện không thấy đường dẫn nguồn.
    assert!(!imported.to_string().contains("cau.png"));
    let asset = &imported["image"]["asset_id"];
    let listed = opened.list();
    assert_eq!(listed["total"], 1);
    assert_eq!(&listed["images"][0]["asset_id"], asset);
    assert!(read(app, asset).unwrap().starts_with(b"\x89PNG"));

    app.call(
        "lib_story_update",
        json!({ "op_id": op(), "story_id": opened.story,
                "cover": { "set": { "asset_id": asset } } }),
    );
    let story = app.call("lib_story_get", json!({ "story_id": opened.story }));
    assert_eq!(&story["story"]["cover_asset_id"], asset);

    // Đóng mở app vẫn còn bìa và đọc được ảnh.
    let Opened { app, story, .. } = opened;
    drop(app);
    let opened = Opened {
        app: Harness::with_picker(&root.path().join("data"), None),
        story,
        picks: Arc::default(),
    };
    let app = &opened.app;
    app.open_vault();
    let story = app.call("lib_story_get", json!({ "story_id": opened.story }));
    assert_eq!(&story["story"]["cover_asset_id"], asset);
    assert!(read(app, asset).is_ok());
    app.call(
        "lib_story_update",
        json!({ "op_id": op(), "story_id": opened.story, "cover": "clear" }),
    );
    let story = app.call("lib_story_get", json!({ "story_id": opened.story }));
    assert_eq!(story["story"]["cover_asset_id"], Value::Null);
    assert_eq!(opened.list()["total"], 1);
}

#[test]
fn retry_after_a_failed_import_reuses_the_picked_file() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("cau.png");
    let picked = file.clone();
    let opened = Opened::new(root.path(), move || Some(picked.clone()));
    let request = json!({ "op_id": op() });

    // Lượt đầu lỗi sau khi đã chọn tệp: tệp chưa đọc được.
    assert!(
        opened
            .app
            .invoke("lib_image_import", request.clone())
            .is_err()
    );
    std::fs::write(&file, PNG).unwrap();
    let first = opened.app.call("lib_image_import", request.clone());
    let second = opened.app.call("lib_image_import", request);
    assert_eq!(first, second);
    assert_eq!(opened.picks(), 1);
    assert_eq!(opened.list()["total"], 1);
}

#[test]
fn retry_of_a_cancelled_import_stays_cancelled() {
    let root = tempfile::tempdir().unwrap();
    let opened = Opened::new(root.path(), || None);
    let request = json!({ "op_id": op() });
    for _ in 0..2 {
        assert_eq!(
            opened.app.call("lib_image_import", request.clone()),
            json!({ "status": "cancelled" })
        );
    }
    assert_eq!(opened.picks(), 1);
    // Lượt mới thì mở hộp mới.
    opened
        .app
        .call("lib_image_import", json!({ "op_id": op() }));
    assert_eq!(opened.picks(), 2);
}

#[test]
fn concurrent_imports_of_one_operation_share_one_picker() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("cau.png");
    std::fs::write(&file, PNG).unwrap();
    let (entered_tx, entered) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = std::sync::Mutex::new(released);
    let opened = Opened::new(root.path(), move || {
        entered_tx.send(()).unwrap();
        released.lock().unwrap().recv().unwrap();
        Some(file.clone())
    });
    let managed = opened.app.state();
    let state = managed.inner();
    let session = state.session().unwrap();
    let op_id = lilikan_core::common::id::OpId(Uuid::new_v4());
    let pick = || state.pick_image(&session, op_id).unwrap();
    std::thread::scope(|threads| {
        let first = threads.spawn(pick);
        entered.recv().unwrap();
        let second = threads.spawn(pick);
        // Lượt hai không mở hộp thứ hai trong khi hộp đầu còn mở.
        assert!(
            entered
                .recv_timeout(std::time::Duration::from_millis(100))
                .is_err()
        );
        release.send(()).unwrap();
        assert_eq!(first.join().unwrap(), second.join().unwrap());
    });
    assert_eq!(opened.picks(), 1);
}

#[test]
fn unusable_files_and_missing_images_return_their_codes() {
    let root = tempfile::tempdir().unwrap();
    let text = root.path().join("chu.png");
    std::fs::write(&text, "không phải ảnh").unwrap();
    let edge = root.path().join("canh.png");
    std::fs::write(&edge, OVERSIZED).unwrap();
    let heavy = root.path().join("nang.png");
    std::fs::File::create(&heavy)
        .unwrap()
        .set_len(20 * 1024 * 1024 + 1)
        .unwrap();
    let files = std::sync::Mutex::new(vec![heavy, edge, text]);
    let opened = Opened::new(root.path(), move || files.lock().unwrap().pop());
    for code in ["input.invalid", "input.too_large", "input.too_large"] {
        let error = opened
            .app
            .invoke("lib_image_import", json!({ "op_id": op() }))
            .unwrap_err();
        assert_eq!(error["code"], code);
    }
    assert_eq!(opened.list()["total"], 0);
    let error = read(&opened.app, &json!(Uuid::new_v4())).unwrap_err();
    assert_eq!(error["code"], "io.unreadable");
}

//! Chuyển quyền sửa giữa hai Doc qua IPC (phiếu P-B95, bất biến 3): đích mở lỗi thì quyền về đích cũ.
use super::*;

struct Desk {
    app: Harness,
    context: Value,
    workspace_db: PathBuf,
}

impl Desk {
    fn new(root: &Path) -> (Self, Value) {
        let folder = root.join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.join("data"), Some(folder));
        let vault_id = app.open_vault()["vault_id"].clone();
        let story = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
        let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
        let workspace_db = root
            .join("data")
            .join("vaults")
            .join(vault_id.as_str().unwrap())
            .join("workspace.sqlite3");
        (
            Self {
                app,
                context,
                workspace_db,
            },
            story,
        )
    }

    fn chapter(&self, story: &Value) -> Value {
        self.app.call(
            "lib_chapter_create",
            json!({"op_id":op(),"story_id":story,"context_id":null,"volume_id":null}),
        )["doc_id"]
            .clone()
    }

    fn open(&self, doc: &Value) -> Result<Value, Value> {
        self.app.invoke(
            "ed_doc_open",
            json!({"context_id":self.context,"doc_id":doc,"pane_id":PANE_ID,"is_main_pane":true,
                "workspace_key":WORKSPACE_KEY}),
        )
    }

    fn save(&self, doc: &Value, rev: &Value, text: &str) -> Result<Value, Value> {
        self.app.invoke(
            "ed_doc_save",
            json!({"op_id":op(),"context_id":self.context,"doc_id":doc,"pane_id":PANE_ID,
                "expected_rev":rev,"save_kind":"session_end","content":text_content(text)}),
        )
    }

    /// Làm hỏng nội dung của mốc: bước nhận quyền vẫn qua, bước đọc nội dung thì lỗi.
    fn break_content(&self, revision: &Value) {
        let changed = rusqlite::Connection::open(&self.workspace_db)
            .unwrap()
            .execute(
                "UPDATE content_blobs SET stored_bytes = stored_bytes + 1 WHERE content_key =
                 (SELECT content_key FROM doc_revisions WHERE revision_id = ?1)",
                [Uuid::parse_str(revision.as_str().unwrap())
                    .unwrap()
                    .as_bytes()
                    .to_vec()],
            )
            .unwrap();
        assert_eq!(changed, 1);
    }
}

// Ca 3 của P-B95.
#[test]
fn failed_read_returns_the_grant_to_the_previous_doc() {
    let root = tempfile::tempdir().unwrap();
    let (desk, story) = Desk::new(root.path());
    let second = desk.chapter(&story);
    let blank = desk.open(&second).unwrap();
    let broken = desk
        .save(&second, &blank["revision_id"], "Bên kia mùa nước lớn.")
        .unwrap();
    // Chương trống cuối được dùng lại, nên chỉ tạo Chương kế khi Chương trước đã có chữ.
    let first = desk.chapter(&story);
    assert_ne!(first, second);
    let opened = desk.open(&first).unwrap();
    let kept = desk
        .save(&first, &opened["revision_id"], "Cầu Bến Gió.")
        .unwrap();
    desk.break_content(&broken["revision_id"]);

    assert_eq!(
        desk.open(&second).unwrap_err()["code"],
        json!("db.integrity")
    );
    desk.save(&first, &kept["revision_id"], "Cầu Bến Gió, đêm.")
        .expect("the previous doc keeps its edit rights");
    assert_eq!(
        desk.save(&second, &broken["revision_id"], "x").unwrap_err()["code"],
        json!("conflict.edit_rights")
    );
}

#[test]
fn failed_read_without_a_previous_doc_drops_the_grant() {
    let root = tempfile::tempdir().unwrap();
    let (desk, story) = Desk::new(root.path());
    let doc = desk.chapter(&story);
    let blank = desk.open(&doc).unwrap();
    let broken = desk
        .save(&doc, &blank["revision_id"], "Bên kia mùa nước lớn.")
        .unwrap();
    desk.break_content(&broken["revision_id"]);
    // Mở lại app: chưa khung nào giữ quyền.
    let Desk { app, context, .. } = desk;
    drop(app);
    let app = Harness::with_picker(&root.path().join("data"), None);
    app.open_vault();
    let desk = Desk {
        app,
        context,
        workspace_db: PathBuf::new(),
    };

    assert_eq!(desk.open(&doc).unwrap_err()["code"], json!("db.integrity"));
    assert_eq!(
        desk.save(&doc, &broken["revision_id"], "x").unwrap_err()["code"],
        json!("conflict.edit_rights")
    );
}

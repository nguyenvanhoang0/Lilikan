//! Kho mẫu và các hàm gọi dùng chung của bộ thử hợp đồng đọc trên Timeline và Wiki thật (P-C52).

use lilikan_core::{
    common::{error::AppError, id::*},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::*,
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
        n6_framework::configuration::*,
    },
};
use rusqlite::{Connection, Transaction};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::template::seed;

const SAMPLE: &str = include_str!("../../../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql");
/// Truyện của kho mẫu.
pub const STORY: Uuid = Uuid::from_u128(0x10);

/// Thư mục kho tạm, tự xóa khi ca kết thúc.
pub struct Dir(std::path::PathBuf);
impl Dir {
    fn open() -> (Vault, Self) {
        let dir = Self(std::env::temp_dir().join(format!("lilikan-contract-{}", Uuid::new_v4())));
        seed(&dir.0);
        (Vault::open(&dir.0).unwrap(), dir)
    }
    /// Kết nối SQLite thẳng vào kho làm việc, để nạp thêm dữ liệu mẫu.
    pub fn workspace(&self) -> Connection {
        Connection::open(self.0.join("workspace.sqlite3")).unwrap()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Bật hoặc tắt một công cụ của Truyện mẫu.
pub fn feature(vault: &Vault, key: &str, on: bool) {
    feature_of(vault, STORY, key, on)
}

/// Bật hoặc tắt một công cụ của Truyện `story`.
pub fn feature_of(vault: &Vault, story: Uuid, key: &str, on: bool) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(story)),
            change: ModuleChange::Feature {
                feature_key: key.into(),
                enabled: on.into(),
            },
        },
        5,
    )
    .unwrap();
}

// Kho mẫu chỉ có nội dung giữ chỗ `{}`, Timeline thật không đọc được thứ tự đoạn từ đó.
// Lưu ba đoạn p1–p3 bằng Editor ở một kho khác rồi chép nguyên hàng nội dung sang.
fn real_content(sample: &Connection) -> String {
    let (vault, dir) = Dir::open();
    let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let request = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        volume_id: None,
    };
    let target = DocTarget {
        doc_id: lib_chapter_create(&vault, request, 1).unwrap().doc_id,
        context_id: lib_story_get(&vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id,
    };
    let editor = Editor::new(vault);
    let pane_id = "contract".to_string();
    let head = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: pane_id.clone(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    let paragraphs = ["p1", "p2", "p3"].map(|id| {
        json!({"type": "paragraph", "attrs": {"id": id},
               "content": [{"type": "text", "text": "Nước lên quá bến."}]})
    });
    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            edit_token: editor.acquire_edit_rights(target, &pane_id).unwrap(),
            pane_id,
            expected_rev: head.revision_id,
            save_kind: SaveKind::Manual,
            content: json!({"type": "doc", "content": paragraphs}),
        })
        .unwrap()
        .revision_id;
    dir.workspace()
        .query_row(
            "SELECT b.* FROM content_blobs b JOIN doc_revisions r USING (content_key)
             WHERE r.revision_id=?",
            [saved.as_bytes()],
            |row| {
                let row = (0..7)
                    .map(|i| row.get::<_, rusqlite::types::Value>(i))
                    .collect::<Result<Vec<_>, _>>()?;
                sample.execute(
                    "INSERT INTO content_blobs VALUES (?,?,?,?,?,?,?)",
                    rusqlite::params_from_iter(&row),
                )?;
                match &row[0] {
                    rusqlite::types::Value::Text(key) => Ok(key.clone()),
                    other => panic!("content key: {other:?}"),
                }
            },
        )
        .unwrap()
}

/// Kho mẫu của bộ dữ liệu mẫu, đã bật các công cụ trong `features`.
pub fn sample(features: &[&str]) -> (Vault, Dir) {
    let (vault, dir) = Dir::open();
    let conn = dir.workspace();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    let key = real_content(&conn);
    let placeholder = "'k1', 'session_end'";
    assert!(SAMPLE.contains(placeholder));
    conn.execute_batch(&SAMPLE.replace(placeholder, &format!("'{key}', 'session_end'")))
        .unwrap();
    // Bỏ khả năng N4 trong kho mẫu để kho ghi được (cùng cách với bộ thử Wiki).
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    drop(conn);
    for key in features {
        feature(&vault, key, true);
    }
    (vault, dir)
}

/// Chạy truy vấn đọc trong một giao dịch của kho.
pub fn read<T>(vault: &Vault, run: impl FnOnce(&Transaction) -> T) -> T {
    vault.write(DbFile::Workspace, |tx| Ok(run(tx))).unwrap()
}

/// Gọi truy vấn bằng tham số JSON như adapter, trả kết quả JSON.
pub fn call<Q: DeserializeOwned, R: Serialize>(
    parameters: &Value,
    method: impl FnOnce(Q) -> Result<R, AppError>,
) -> Value {
    let request = serde_json::from_value(parameters.clone()).unwrap();
    serde_json::to_value(method(request).unwrap()).unwrap()
}

/// Kiểu `name` trong `$defs` của schema hợp đồng.
pub fn item(name: &str) -> Value {
    json!({"$ref": format!("#/$defs/{name}")})
}

/// Kiểm kết quả của `method` theo `shape`, với `$defs` lấy từ `schema`.
pub fn check_shape(schema: &str, shape: &Value, method: &str, actual: &Value) {
    let mut root: Value = serde_json::from_str(schema).unwrap();
    root.as_object_mut()
        .unwrap()
        .extend(shape.as_object().unwrap().clone());
    jsonschema::validator_for(&root)
        .unwrap()
        .validate(actual)
        .unwrap_or_else(|e| panic!("{method}: {e}"));
}

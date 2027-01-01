//! P-C47 ca 2: bản làm việc hỏng đúng lúc sổ kho cũng mất. Kho không còn mục trong sổ vẫn phục hồi được, bản cũ
//! được cất như P-G11.

use super::*;
use crate::tests::{hold_vault_lock, register_vaults};

fn lose_registry(desk: &Desk) {
    for name in ["vaults.json", "vaults.json.bak"] {
        fs::write(desk.data().join(name), b"").unwrap();
    }
}

fn startup(app: &Harness) -> Result<Value, Value> {
    app.invoke("vault_open", json!({ "op_id": op(), "vault_folder": null }))
}

fn list(app: &Harness) -> Value {
    app.call("vault_registry_list", json!({}))
}

fn reason(status: &Value) -> &Value {
    &status["error"]["fields"][0]["reason_key"]
}

// Ca 2: tệp hỏng hay mất tệp; phục hồi vào thư mục cũ còn trống, thư mục cũ đang giữ bản sao lưu, hay thư mục mới.
#[test]
fn a_damaged_vault_missing_from_the_registry_is_restored() {
    for deleted in [false, true] {
        for place in ["old", "old with backups", "new"] {
            let case = format!("deleted: {deleted}, {place}");
            let desk = Desk::new();
            if place == "old with backups" {
                let app = desk.app();
                app.open_vault();
                back_up(&app, &desk.folder);
            }
            let file = desk.workspace().join("workspace.sqlite3");
            if deleted {
                fs::remove_file(&file).unwrap();
            } else {
                wreck(&desk.workspace());
            }
            let wrecked = fs::read(&file).ok();
            lose_registry(&desk);
            let target = match place {
                "new" => desk.base().join("Kho phục hồi"),
                _ => desk.folder.clone(),
            };

            let app = desk.app();
            assert_eq!(startup(&app).unwrap_err()["code"], "io.unreadable");
            let done = restore(&app, Uuid::new_v4(), &desk.package, &target);
            assert_eq!(done["phase"], "done", "{case}: {done}");
            assert_eq!(done["receipt"]["vault_id"], json!(desk.vault_id), "{case}");
            assert_eq!(done["receipt"]["vault_folder"], json!(target), "{case}");
            assert_eq!(done["receipt"]["old_copy_kept"], true, "{case}");
            let [kept] = desk.kept().try_into().unwrap();
            assert_eq!(fs::read(kept.join("workspace.sqlite3")).ok(), wrecked);

            let opened = open(&app, &target, false);
            assert_eq!(opened["vault_id"], json!(desk.vault_id), "{case}");
            assert_eq!(opened["vault_status"]["folder_exists"], true, "{case}");
            assert_eq!(story_count(&app), 1, "{case}");
            assert_eq!(desk.registry()["vaults"].as_array().unwrap().len(), 1);
            drop(app);
            let app = desk.app();
            assert_eq!(startup(&app).unwrap()["vault_id"], json!(desk.vault_id));
            assert_eq!(list(&app)["rebuilt"], false, "{case}");
        }
    }
}

// Kề ca 2: lượt phục hồi lỗi hay bị ngắt đã ghi danh sách dựng lại xuống đĩa. Lần mở app sau vẫn nói không đọc được
// kho, không coi như máy chưa từng có kho.
#[test]
fn an_unfinished_restore_keeps_the_way_back() {
    for reserved in [false, true] {
        let desk = Desk::new();
        wreck(&desk.workspace());
        lose_registry(&desk);
        let mut book = json!({ "open_seq": 0, "vaults": [], "pending": [], "restores": {} });
        if reserved {
            book["restores"][Uuid::new_v4().to_string()] = json!({
                "manifest_sha256": vec![0; 32], "folder": desk.folder, "vault_id": desk.vault_id,
                "phase": "Reserved", "replaces": {
                    "kept": "", "backup_destination": null, "settings_lost": false,
                },
            });
        }
        fs::write(desk.data().join("vaults.json"), book.to_string()).unwrap();

        let app = desk.app();
        assert_eq!(startup(&app).unwrap_err()["code"], "io.unreadable");
        let listed = list(&app);
        assert_eq!(listed["rebuilt"], true, "{listed}");
        assert_eq!(listed["unreadable_count"], 1, "{listed}");
        assert_eq!(desk.restore(&app)["phase"], "done");
        assert_eq!(list(&app)["unreadable_count"], 0);
    }
}

// Ca 2, 2b: kho A còn lành và đã được chọn, kho B hỏng nên không có trong sổ. Phục hồi B không đụng kho A.
#[test]
fn a_damaged_neighbour_is_restored_after_the_author_chose_a_vault() {
    let desk = Desk::new();
    let [(other, other_folder)] = register_vaults(&desk.base(), &desk.data(), &["Kho A"])
        .try_into()
        .unwrap();
    wreck(&desk.workspace());
    lose_registry(&desk);
    let app = desk.app();
    assert_eq!(startup(&app).unwrap()["status"], "cancelled");
    assert_eq!(open(&app, &other_folder, false)["vault_id"], json!(other));
    let done = desk.restore(&app);
    assert_eq!(done["phase"], "done", "{done}");
    assert_eq!(desk.kept().len(), 1);
    assert_eq!(list(&app)["vaults"].as_array().unwrap().len(), 2);
    assert_eq!(
        open(&app, &desk.folder, false)["vault_id"],
        json!(desk.vault_id)
    );
    assert_eq!(open(&app, &other_folder, false)["vault_id"], json!(other));
}

// Chỉ bản hỏng thật của đúng kho mới bị thay: kho đang bị giữ, và gói của kho khác, đều để bản cũ nguyên chỗ.
#[test]
fn only_the_damaged_copy_of_the_same_vault_is_replaced() {
    let desk = Desk::new();
    lose_registry(&desk);
    let lock = hold_vault_lock(&desk.data(), &desk.vault_id);
    let app = desk.app();
    assert_eq!(code(&desk.restore(&app)), "vault.locked");
    drop(lock);

    wreck(&desk.workspace());
    let other = Desk::new();
    let target = desk.base().join("Kho khác");
    let done = restore(&app, Uuid::new_v4(), &other.package, &target);
    assert_eq!(done["phase"], "done", "{done}");
    assert_eq!(done["receipt"]["vault_id"], json!(other.vault_id));
    assert_eq!(done["receipt"]["replaced"], false);

    // Thư mục có tệp lạ mà không có bản sao lưu của kho này thì vẫn bị từ chối như thường.
    fs::write(desk.folder.join("ghi chú.txt"), "x").unwrap();
    let refused = desk.restore(&app);
    assert_eq!(reason(&refused), "folder_not_empty", "{refused}");
    assert!(desk.kept().is_empty());
    assert!(desk.workspace().is_dir());
}

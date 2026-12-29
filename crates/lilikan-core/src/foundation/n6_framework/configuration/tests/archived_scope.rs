// Nghiệm thu P-A82: chỉ đường đọc nội bộ đọc được phạm vi ở Lưu trữ, các lệnh thiết lập vẫn từ chối.

use super::*;
use crate::foundation::n1_vault::archive::{ArchiveOperation, archive};

fn archive_target(vault: &Vault, target: ScopeTarget) {
    let op = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: target.id(),
        reason: None,
        now: 8,
    };
    vault
        .write(DbFile::Workspace, |tx| archive(tx, &op, &[]))
        .unwrap();
}

fn save_main_auto(vault: &Vault, target: ScopeTarget, enabled: bool) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
                 VALUES (?1, ?2, 'ver.main_auto', ?3, 7)
                 ON CONFLICT (target_id, setting_key) DO UPDATE SET value = excluded.value",
                rusqlite::params![target.id().as_bytes(), target.kind(), enabled.to_string()],
            )?;
            Ok(())
        })
        .unwrap();
}

fn read_main_auto(vault: &Vault, target: ScopeTarget) -> Result<serde_json::Value, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_scope_setting_including_archived(conn, Some(target), "ver.main_auto")
    })
}

// Ca 6, hồi quy: đọc và đặt thiết lập của Quyển ở Lưu trữ đều bị từ chối, không ghi gì.
#[test]
fn setting_commands_refuse_an_archived_volume() {
    let (_directory, vault) = sample_vault();
    archive_target(&vault, VOLUME);
    let before = snapshot(&vault);

    let read = cfg_scope_get(&vault, CfgScopeGetReq { target: VOLUME }).unwrap_err();
    assert_eq!(read.code, "notfound.archived");
    let local_read = cfg_local_get(
        &vault,
        CfgLocalGetReq {
            key: "journal.enabled".into(),
            target: Some(VOLUME),
        },
    )
    .unwrap_err();
    assert_eq!(local_read.code, "notfound.archived");
    let local_write = cfg_local_set(
        &vault,
        CfgLocalSetReq {
            op_id: OpId::new(),
            key: "journal.enabled".into(),
            target: Some(VOLUME),
            value: json!(false),
        },
        9,
    )
    .unwrap_err();
    assert_eq!(local_write.code, "notfound.archived");
    let module_write = cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: VOLUME,
            change: module_change("m01_idea", ModuleLevel::Off),
        },
        9,
    )
    .unwrap_err();
    assert_eq!(module_write.code, "notfound.archived");

    assert_eq!(snapshot(&vault), before);
}

// Bất biến 2 và 3: chỉ đường đọc nội bộ thấy giá trị đã đặt ở Quyển đang ở Lưu trữ.
#[test]
fn internal_read_keeps_the_value_set_before_archiving() {
    let (_directory, vault) = sample_vault();
    save_main_auto(&vault, STORY, true);
    save_main_auto(&vault, VOLUME, false);
    assert_eq!(read_main_auto(&vault, VOLUME).unwrap(), json!(false));

    archive_target(&vault, VOLUME);
    assert_eq!(read_main_auto(&vault, VOLUME).unwrap(), json!(false));
    let public = vault
        .read(DbFile::Workspace, |conn| {
            read_scope_setting(conn, Some(VOLUME), "ver.main_auto")
        })
        .unwrap_err();
    assert_eq!(public.code, "notfound.archived");
}

// Bất biến 4: phạm vi đã xóa vĩnh viễn, không có hoặc sai loại vẫn là lỗi.
#[test]
fn internal_read_still_refuses_missing_scopes() {
    let (_directory, vault) = sample_vault();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [VOLUME.id().as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let unknown = ScopeTarget::Volume(VolumeId(Uuid::new_v4()));
    let wrong_kind = ScopeTarget::Volume(VolumeId(STORY_ID.0));
    for (target, code) in [
        (VOLUME, "notfound.object"),
        (unknown, "notfound.object"),
        (wrong_kind, "input.invalid"),
    ] {
        assert_eq!(read_main_auto(&vault, target).unwrap_err().code, code);
    }
}

//! Nghiệm thu P-G98: số phút ngừng tay vẫn tính là đang viết.
use super::*;
use crate::foundation::n6_framework::session_recorder::DEFAULT_ACTIVE_GAP_MS;

const KEY: &str = "journal.active_gap_min";

fn read(vault: &Vault) -> Effective<serde_json::Value> {
    cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: KEY.into(),
            target: None,
        },
    )
    .unwrap()
}

fn write(vault: &Vault, value: serde_json::Value) -> Result<CfgLocalSetRes, AppError> {
    cfg_local_set(
        vault,
        CfgLocalSetReq {
            op_id: OpId::new(),
            key: KEY.into(),
            target: None,
            value,
        },
        9,
    )
}

// Ca 7: kho chưa từng đặt số này thì dùng 3 phút; mặc định của khóa khớp hằng của bộ ghi phiên.
#[test]
fn a_vault_without_the_setting_uses_three_minutes() {
    let (_directory, vault) = sample_vault();
    let effective = read(&vault);
    assert_eq!(effective.value, 3);
    assert_eq!(
        effective.source,
        ScopeSource::Local(LocalSettingSource::Default)
    );
    assert_eq!(
        effective.value.as_i64().unwrap() * 60_000,
        DEFAULT_ACTIVE_GAP_MS
    );
}

// Ca 2: lõi chỉ nhận số nguyên từ 1 đến 10, giá trị sai không đổi số đang có.
#[test]
fn only_whole_minutes_from_one_to_ten_are_stored() {
    let (_directory, vault) = sample_vault();
    for minutes in [1, 10, 5] {
        write(&vault, json!(minutes)).unwrap();
        assert_eq!(read(&vault).value, minutes);
    }
    for value in [
        json!(0),
        json!(-1),
        json!(11),
        json!(500),
        json!(2.5),
        json!("4"),
        json!(null),
    ] {
        assert_eq!(
            write(&vault, value.clone()).unwrap_err().code,
            "input.invalid",
            "{value}"
        );
    }
    assert_eq!(read(&vault).value, 5);
}

// Hai số của khoảng lấy ở `tham_so_mac_dinh.toml`.
#[test]
fn the_range_matches_the_parameters() {
    let parameters: toml::Table = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml",
    ))
    .parse()
    .unwrap();
    let bound = |key: &str| parameters["phien"][key]["gia_tri"].as_integer().unwrap();
    assert_eq!(
        local::ACTIVE_GAP_MINUTES,
        bound("ngung_tay_nho_nhat")..=bound("ngung_tay_lon_nhat")
    );
}

// Ca 8: thay kho hỏng trên cùng máy thì giữ số đã đặt; kho mới chỉ nhận thiết lập hiển thị nên dùng 3 phút; tệp chép
// mang số ngoài khoảng thì bỏ qua.
#[test]
fn the_minutes_follow_the_same_vault_but_not_a_new_one() {
    let (_directory, old) = sample_vault();
    write(&old, json!(5)).unwrap();
    let copied = cfg_machine_settings(&old).unwrap();

    let (_directory, replaced) = sample_vault();
    cfg_machine_settings_restore(&replaced, &copied, 10).unwrap();
    assert_eq!(read(&replaced).value, 5);

    let (_directory, fresh) = sample_vault();
    cfg_machine_settings_apply(&fresh, &copied.clone().display_only(), 10).unwrap();
    assert_eq!(read(&fresh).value, 3);

    let mut damaged = serde_json::to_value(&copied).unwrap();
    damaged["values"][KEY] = json!(99);
    let damaged: MachineSettings = serde_json::from_value(damaged).unwrap();
    cfg_machine_settings_apply(&fresh, &damaged, 10).unwrap();
    assert_eq!(read(&fresh).value, 3);
}

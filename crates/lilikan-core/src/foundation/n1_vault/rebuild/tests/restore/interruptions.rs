use super::{
    D03, RestoreFixture, RestoreVaultRequest, assert_d03, count, fixture_codecs,
    vault_backup_restore,
};
use crate::foundation::n1_vault::storage::Vault;
use std::{fs, path::Path};

fn interrupt(fixture: &RestoreFixture, point: &'static str) {
    use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
    use std::num::NonZeroUsize;

    let (result, visits) = with_breakpoints(&[(point, NonZeroUsize::MIN)], || {
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry())
    })
    .unwrap();
    let error = result.unwrap_err();
    assert!(is_breakpoint(&error, point));
    assert_eq!(visits[point], 1);
}

// Nghiệm thu P-A17, ca 2: gián đoạn sau blob đầu, trước commit. Mở từ đĩa
// trong khi vùng tạm còn đó, rồi thử lại với sổ đọc từ đĩa.
#[test]
fn interrupted_blob_load_rolls_back_before_registration() {
    let fixture = RestoreFixture::new("goi-truyen");
    interrupt(&fixture, "rebuild.after_first_blob");
    assert_eq!(fixture.registry().registered(), 0);
    assert!(fixture.stage().is_dir());
    let staged = Vault::open(fixture.stage()).unwrap();
    assert_eq!(count(&staged, "content_blobs"), 0);
    assert_eq!(count(&staged, "vault_info"), 0);
    drop(staged);
    let reservation = fixture.registry().entries()[0].vault;

    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert_eq!(result.vault_id, reservation);
    assert_eq!(fixture.registry().registered(), 1);
    assert_d03(&fixture.registry().opened(result.vault_id));
    assert!(!fixture.stage().exists());
}

// Nghiệm thu P-A17, ca 3: bản dựng đã đọc kiểm vẫn chưa vào sổ kho.
#[test]
fn resumes_after_validation_before_publication() {
    let fixture = RestoreFixture::new("goi-truyen");
    interrupt(&fixture, "rebuild.after_validate");
    assert_eq!(fixture.registry().registered(), 0);
    let staged = Vault::open(fixture.stage()).unwrap();
    assert_d03(&staged);
    drop(staged);
    let reserved = fixture.registry().entries()[0].vault;

    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert_eq!(result.vault_id, reserved);
    assert_eq!(fixture.registry().registered(), 1);
    assert_eq!(
        fs::read_dir(fixture.root.0.join("workspaces"))
            .unwrap()
            .count(),
        1
    );
    assert_d03(&fixture.registry().opened(result.vault_id));
}

// Nghiệm thu P-A17, ca 4: đã chốt sổ nhưng chưa trả kết quả. Giữ nguyên
// đúng bản làm việc và ID, cả khi tạo lại adapter đọc sổ.
#[test]
fn returns_the_registered_workspace_on_retry_without_rebuilding() {
    let fixture = RestoreFixture::new("goi-truyen");
    interrupt(&fixture, "rebuild.after_register");
    assert_eq!(fixture.registry().registered(), 1);
    let id = fixture.registry().entries()[0].vault;
    let stored = fixture.registry().opened(id);
    assert_d03(&stored);
    drop(stored);
    let before = fs::read(fixture.root.0.join("vaults.json")).unwrap();
    assert!(!fixture.stage().exists());

    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert_eq!(result.vault_id, id);
    assert_eq!(fixture.registry().registered(), 1);
    assert_eq!(
        fs::read(fixture.root.0.join("vaults.json")).unwrap(),
        before
    );
    assert!(!fixture.stage().exists());

    let other = fixture.root.folder("other");
    let changed = RestoreVaultRequest {
        vault_folder: &other,
        ..fixture.request()
    };
    let error = vault_backup_restore(&changed, &fixture_codecs(), &fixture.registry()).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let other_package = Path::new(D03).join("goi-codec-la");
    let changed = RestoreVaultRequest {
        package_directory: &other_package,
        ..fixture.request()
    };
    let error = vault_backup_restore(&changed, &fixture_codecs(), &fixture.registry()).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(
        fs::read(fixture.root.0.join("vaults.json")).unwrap(),
        before
    );
    assert_d03(&fixture.registry().opened(result.vault_id));
}

// Nghiệm thu P-A17, ca 5 hồi quy. Thiếu ảnh được phát hiện trước cả vùng tạm.
#[test]
fn rejects_a_missing_asset_before_writing() {
    let fixture = RestoreFixture::new("hong/thieu-1-anh");
    let error = vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry())
        .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(fixture.source.join("manifest.json")).unwrap()).unwrap();
    let missing = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| {
            file["kind"] == "asset" && !fixture.source.join(file["path"].as_str().unwrap()).exists()
        })
        .unwrap()["sha256"]
        .as_str()
        .unwrap();
    assert!(error.detail.unwrap().contains(missing));
    assert!(!fixture.staging.exists());
    assert!(!fixture.root.0.join("vaults.json").exists());
}

// Nghiệm thu P-A17, ca 6 và hai ca kề. Bộ đọc chụp P-A15 giữ mã cũ.
#[test]
fn rejects_unsupported_versions_before_touching_staging_or_registry() {
    use crate::foundation::n1_vault::package::{CodecRegistry, open_package};

    let fixture = RestoreFixture::new("hong/format-version-3");
    for (version, minimum, expected) in [
        (3, 2, "vault.format_newer"),
        (2, 3, "vault.format_newer"),
        (1, 1, "io.unreadable"),
    ] {
        let test_package = fixture.root.folder(&format!("package-{version}-{minimum}"));
        let mut manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(fixture.source.join("manifest.json")).unwrap())
                .unwrap();
        manifest["format_version"] = version.into();
        manifest["min_reader_format_version"] = minimum.into();
        fs::write(
            test_package.join("manifest.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        let req = RestoreVaultRequest {
            package_directory: &test_package,
            ..fixture.request()
        };
        let error = vault_backup_restore(&req, &fixture_codecs(), &fixture.registry()).unwrap_err();
        assert_eq!(error.code, expected);
        assert_eq!(
            open_package(&test_package, &CodecRegistry::default())
                .unwrap_err()
                .code,
            "io.unreadable"
        );
        assert!(!fixture.staging.exists());
        assert!(!fixture.root.0.join("vaults.json").exists());
        assert_eq!(fs::read_dir(&fixture.destination).unwrap().count(), 0);
    }
}

// Nghiệm thu P-A17, bất biến 1. Ảnh chân dung cần hồ sơ thật. Thiếu trình
// nạp thì khóa ngoại báo lỗi, dọn vùng tạm và giữ sổ chưa có mục công bố.
#[test]
fn clears_staging_and_refuses_registration_after_validation_failure() {
    use crate::foundation::n1_vault::package::RestoreCodecRegistry;
    let fixture = RestoreFixture::new("goi-truyen");
    let error = vault_backup_restore(
        &fixture.request(),
        &RestoreCodecRegistry::default(),
        &fixture.registry(),
    )
    .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains("asset_uses"));
    assert_eq!(fixture.registry().registered(), 0);
    assert!(!fixture.stage().exists());
}

// Ca kề vùng tạm: gốc tạm nằm trong đích sẽ làm lần dọn chạm dữ liệu tác giả.
#[test]
fn refuses_a_staging_root_inside_the_vault_folder() {
    let fixture = RestoreFixture::new("goi-codec-la");
    let inside = fixture.destination.join("staging");
    let request = RestoreVaultRequest {
        staging_root: &inside,
        ..fixture.request()
    };
    let result = vault_backup_restore(&request, &fixture_codecs(), &fixture.registry());
    assert_eq!(result.unwrap_err().code, "input.invalid");
    assert!(!inside.exists());
    assert!(!fixture.root.0.join("vaults.json").exists());
}

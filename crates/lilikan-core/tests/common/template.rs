//! Khuôn kho cho bộ thử ngoài crate lõi, cùng cách với khuôn của P-C23: dựng thật một lần mỗi tiến
//! trình, giữ byte trong bộ nhớ, mỗi ca chép ra kho riêng. Bộ thử Tauri cũng dùng tệp này.

use std::{fs, io::Write as _, path::Path, sync::OnceLock};

use lilikan_core::foundation::n1_vault::storage::Vault;

const FILES: [&str; 3] = ["workspace.sqlite3", "journal.sqlite3", "index.sqlite3"];

/// Byte của một kho vừa dựng bằng `Vault::open` và đã đóng. Chụp trước khi có ID kho, ID Thư viện.
fn image() -> &'static [Vec<u8>; 3] {
    static IMAGE: OnceLock<[Vec<u8>; 3]> = OnceLock::new();
    IMAGE.get_or_init(|| {
        let root = std::env::temp_dir().join(format!("lilikan-template-{}", uuid::Uuid::new_v4()));
        // Đóng kết nối cuối thì SQLite đưa WAL về tệp chính.
        drop(Vault::open(&root).unwrap());
        let image = FILES.map(|name| fs::read(root.join(name)).unwrap());
        fs::remove_dir_all(&root).unwrap();
        image
    })
}

/// Chép khuôn vào thư mục trống hoặc chưa có. Thư mục đã có tệp thì giữ nguyên.
pub fn seed(directory: &Path) {
    fs::create_dir_all(directory).unwrap();
    if fs::read_dir(directory).unwrap().next().is_some() {
        return;
    }
    for (name, bytes) in FILES.into_iter().zip(image()) {
        let mut file = fs::File::create_new(directory.join(name)).unwrap();
        file.write_all(bytes).unwrap();
    }
}

use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;
use uuid::Uuid;

use crate::foundation::n1_vault::storage::Vault;

mod definition;
mod migration;
mod section;
mod value;

const SAMPLE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
));
const STORY: Uuid = Uuid::from_u128(0x10);
const HANH: Uuid = Uuid::from_u128(0x21);
const OTHER_PROFILE: Uuid = Uuid::from_u128(0x22);
const PLACE: Uuid = Uuid::from_u128(0x23);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("lilikan-wiki-{}", Uuid::new_v4())))
    }

    fn open(&self) -> Vault {
        Vault::open(&self.0).unwrap()
    }

    fn workspace(&self) -> Connection {
        let conn = Connection::open(self.0.join("workspace.sqlite3")).unwrap();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        conn
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sample_vault() -> (TestDirectory, Vault) {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let conn = directory.workspace();
    conn.execute_batch(SAMPLE).unwrap();
    // Bỏ khả năng N4 trong kho mẫu để ca Wiki có thể mở lại ở chế độ ghi.
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    for profile in [HANH, OTHER_PROFILE, PLACE] {
        conn.execute(
            "INSERT INTO wiki_sections (profile_id, section_code) VALUES (?1, 'overview')",
            [profile.as_bytes()],
        )
        .unwrap();
    }
    (directory, vault)
}

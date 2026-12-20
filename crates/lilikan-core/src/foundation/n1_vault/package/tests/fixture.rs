use std::{fs, path::PathBuf, sync::Arc};

use rusqlite::params;
use serde_json::json;
use uuid::Uuid;

use super::{DbFile, Vault};
use crate::{
    common::clock::TestClock,
    foundation::{n1_vault::assets::AssetInput, n4_versions::ContentBlob},
};

pub(super) const LIBRARY: Uuid = Uuid::from_u128(1);
pub(super) const STORY: Uuid = Uuid::from_u128(10);
pub(super) const OTHER: Uuid = Uuid::from_u128(20);
pub(super) const DRAFT: Uuid = Uuid::from_u128(32);

pub(super) struct Fixture {
    pub root: PathBuf,
    pub vault: Vault,
    pub destination: PathBuf,
    pub clock: Arc<TestClock>,
    pub hashes: Vec<String>,
    cleanup: Cleanup,
}

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Fixture {
    pub fn new() -> Self {
        let root = std::env::temp_dir().join(format!("lilikan-p-a15-{}", Uuid::new_v4()));
        let clock = Arc::new(TestClock::new(100));
        let destination = root.join("Bộ tệp");
        fs::create_dir_all(&destination).unwrap();
        let vault = Vault::open_with_clock(root.join("vault"), clock.clone()).unwrap();
        vault.write(DbFile::Workspace, |tx| {
            // Fixture SQL dùng ID gốc cố định. Các ca mở kho thật gọi vault_open riêng.
            let version: i32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            tx.execute(
                "INSERT INTO vault_info
                   (singleton, vault_id, format_version, vault_folder, created_utc_ms, created_app_version)
                 VALUES (1, ?1, ?2, ?3, 100, ?4)",
                params![Uuid::new_v4().as_bytes(), version, destination.to_str(), env!("CARGO_PKG_VERSION")],
            )?;
            for (scope, context, kind, title) in [
                (LIBRARY, Uuid::from_u128(2), "library", "Thư viện"),
                (STORY, Uuid::from_u128(11), "story", "Gió ấ"),
                (OTHER, Uuid::from_u128(21), "story", "Truyện thứ hai"),
            ] {
                tx.execute(
                    "INSERT INTO objects (object_id, kind, owner_part, created_utc_ms, updated_utc_ms)
                     VALUES (?1, ?2, 'n2', 1, 1)",
                    params![scope.as_bytes(), kind],
                )?;
                tx.execute(
                    "INSERT INTO scopes VALUES (?1, ?2, 1)",
                    params![scope.as_bytes(), kind],
                )?;
                tx.execute(
                    "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                     VALUES (?1, 'context', 'n2', ?2, 1, 1)",
                    params![context.as_bytes(), scope.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
                     VALUES (?1, ?2, ?3, 1)",
                    params![context.as_bytes(), scope.as_bytes(),
                         if scope == LIBRARY { "library" } else { "main" }],
                )?;
                if scope != LIBRARY {
                    tx.execute(
                        "INSERT INTO stories (story_id, title, created_utc_ms, updated_utc_ms)
                         VALUES (?1, ?2, 1, 1)",
                        params![scope.as_bytes(), title],
                    )?;
                }
                let doc = Uuid::from_u128(context.as_u128() + 30);
                let version = Uuid::from_u128(doc.as_u128() + 100);
                let content = ContentBlob::from_content(json!({
                    "type":"doc","attrs":{"z":"ấ","a":"a\u{0306}\u{0301}","weight":1e-7},
                }))?;
                content.store(tx)?;
                tx.execute(
                    "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                     VALUES (?1, 'doc', 'n3', ?3, 1, 1), (?2, 'doc_version', 'n4', ?3, 1, 1)",
                    params![doc.as_bytes(), version.as_bytes(), scope.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO docs (doc_id, title, doc_kind, language_tag, created_utc_ms, updated_utc_ms)
                     VALUES (?1, ?2, 'prose', 'vi', 1, 1)",
                    params![doc.as_bytes(), title],
                )?;
                tx.execute(
                    "INSERT INTO doc_placements (context_id,doc_id,scope_id,sort_key) VALUES (?1,?2,?3,'a')",
                    params![context.as_bytes(), doc.as_bytes(), scope.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO doc_versions (version_id,doc_id,version_no,created_utc_ms) VALUES (?1,?2,1,1)",
                    params![version.as_bytes(), doc.as_bytes()],
                )?;
                for step in 1..=3 {
                    let rev = Uuid::from_u128(doc.as_u128() * 100 + step);
                    tx.execute(
                        "INSERT INTO doc_revisions (revision_id,doc_id,version_id,context_id,content_key,save_kind,saved_utc_ms,write_seq)
                         VALUES (?1,?2,?3,?4,?5,'manual',1,?6)",
                        params![rev.as_bytes(), doc.as_bytes(),version.as_bytes(),context.as_bytes(),content.key(), crate::foundation::n4_versions::next_write_seq(tx)?],
                    )?;
                }
                let head = Uuid::from_u128(doc.as_u128() * 100 + 3);
                tx.execute(
                    "INSERT INTO doc_version_tips VALUES (?1,?2,?3,?4)",
                    params![context.as_bytes(),doc.as_bytes(),version.as_bytes(),head.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO doc_heads VALUES (?1,?2,?3,1,?4,1)",
                    params![context.as_bytes(),doc.as_bytes(),version.as_bytes(),head.as_bytes()],
                )?;
            }
            tx.execute("INSERT INTO core_events (seq,event_kind,committed_utc_ms) VALUES (41,'doc.created',1)", [])?;
            Ok(())
        }).unwrap();
        let hashes = [1, 2, 3].into_iter().map(|n| {
            let bytes = vec![n; 96 * 1024];
            let staged = vault.stage_asset(&bytes[..], AssetInput {
                byte_size: bytes.len() as u64, mime_type:"image/png", sha256:None,
            }, |_,_| Ok(())).unwrap();
            vault.write(DbFile::Workspace, |tx| {
                let asset = vault.publish_asset(tx, staged)?;
                let id = Uuid::from_u128(300 + u128::from(n));
                tx.execute(
                    "INSERT INTO objects (object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
                     VALUES (?1,'asset','n2',?2,1,1)", params![id.as_bytes(),LIBRARY.as_bytes()])?;
                tx.execute("INSERT INTO asset_items (asset_id,owner_scope_id,display_name,created_utc_ms)
                     VALUES (?1,?2,'Ảnh',1)",params![id.as_bytes(),LIBRARY.as_bytes()])?;
                tx.execute("INSERT INTO asset_versions (asset_id,ver,sha256,created_utc_ms) VALUES (?1,1,?2,1)",
                    params![id.as_bytes(),asset.sha256])?;
                tx.execute("INSERT INTO scope_shared_refs VALUES (?1,?2,'asset',1)",params![STORY.as_bytes(), id.as_bytes()])?;
                tx.execute("INSERT INTO scope_shared_refs VALUES (?1,?2,'asset',1)",params![OTHER.as_bytes(), id.as_bytes()])?;
                Ok(asset.sha256)
            }).unwrap()
        }).collect();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE workspace_marks SET commit_seq = 41", [])?;
                Ok(())
            })
            .unwrap();
        fs::create_dir(destination.join("40")).unwrap();
        let cleanup = Cleanup(root.clone());
        Self {
            root,
            vault,
            destination,
            clock,
            hashes,
            cleanup,
        }
    }

    pub fn link_images_to_story_head(&self) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO content_assets (content_key,asset_id)
                 SELECT r.content_key, i.asset_id FROM doc_heads h
                 JOIN doc_revisions r ON r.revision_id=h.working_revision_id
                 JOIN asset_items i ON i.asset_id IN
                      (SELECT object_id FROM scope_shared_refs WHERE using_scope_id=?1)
                 WHERE h.doc_id=?2",
                    params![STORY.as_bytes(), Uuid::from_u128(41).as_bytes()],
                )?;
                // Gieo mốc ngay sau lần chuẩn bị dữ liệu cuối của ca.
                tx.execute("UPDATE workspace_marks SET commit_seq = 40", [])?;
                Ok(())
            })
            .unwrap();
    }

    pub fn advance(vault: &Vault) {
        vault.write(DbFile::Workspace, |tx| {
            let (doc, context, version, parent) = (
                Uuid::from_u128(41), Uuid::from_u128(11),
                Uuid::from_u128(141), Uuid::from_u128(4103),
            );
            let next = Uuid::from_u128(4199);
            let content = ContentBlob::from_content(json!({
                "type":"doc","attrs":{"mark":"Mốc 42"},
            }))?;
            content.store(tx)?;
            tx.execute(
                "INSERT INTO doc_revisions (revision_id,doc_id,version_id,context_id,content_key,
                     parent_revision_id,save_kind,saved_utc_ms,write_seq) VALUES (?1,?2,?3,?4,?5,?6,'manual',2,?7)",
                params![next.as_bytes(),doc.as_bytes(),version.as_bytes(),context.as_bytes(),
                        content.key(),parent.as_bytes(), crate::foundation::n4_versions::next_write_seq(tx)?],
            )?;
            for id in [Uuid::from_u128(301), Uuid::from_u128(303)] {
                tx.execute("INSERT INTO content_assets VALUES (?1,?2)", params![content.key(),id.as_bytes()])?;
            }
            tx.execute("UPDATE doc_version_tips SET revision_id=?1 WHERE doc_id=?2",
                       params![next.as_bytes(),doc.as_bytes()])?;
            tx.execute("UPDATE doc_heads SET working_revision_id=?1,last_content_write_utc_ms=2 WHERE doc_id=?2",
                       params![next.as_bytes(),doc.as_bytes()])?;
            tx.execute("UPDATE stories SET title = 'Mốc 42'", [])?;
            tx.execute("UPDATE docs SET title = 'Mốc 42'", [])?;
            tx.execute("DELETE FROM scope_shared_refs WHERE using_scope_id=?1 AND object_id=?2",
                       params![STORY.as_bytes(), Uuid::from_u128(302).as_bytes()])?;
            tx.execute("INSERT INTO core_events (event_kind, committed_utc_ms) VALUES ('doc.created', 2)", [])?;
            Ok(())
        }).unwrap();
    }

    pub fn add_wiki(&self) {
        self.vault.write(DbFile::Workspace, |tx| {
            tx.execute("INSERT INTO module_preferences (target_id,target_kind,module_code,level,updated_utc_ms)
                        VALUES (?1,'story','m02_wiki','off',1)", [STORY.as_bytes()])?;
            for n in 1..=12 {
                let id = Uuid::from_u128(400 + n);
                tx.execute(
                    "INSERT INTO objects (object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
                     VALUES (?1,'wiki_profile','m02_wiki',?2,1,1)",
                    params![id.as_bytes(), STORY.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO wiki_profiles (profile_id,title,created_utc_ms,updated_utc_ms)
                     VALUES (?1,'Nhân vật',1,1)", [id.as_bytes()],
                )?;
            }
            Ok(())
        }).unwrap();
    }

    pub fn reopen(self) -> Self {
        let Self {
            root,
            vault,
            destination,
            clock,
            hashes,
            cleanup,
        } = self;
        drop(vault);
        let vault = Vault::open_with_clock(root.join("vault"), clock.clone()).unwrap();
        Self {
            root,
            vault,
            destination,
            clock,
            hashes,
            cleanup,
        }
    }
}

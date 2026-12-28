//! Dữ liệu thử chung cho nâng lược đồ M7 (`m07_moc`).

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags, Transaction, params, types::Value};
use uuid::Uuid;

use crate::common::{error::AppError, file_ops::TempDir};
use crate::foundation::n1_vault::{
    object_registry::create_object,
    storage::{DbFile, Vault, open_with_workspace_migrations_through},
};

mod migration;

struct TestWorkspace {
    directory: TempDir,
}

impl TestWorkspace {
    fn new() -> Self {
        Self {
            directory: TempDir::new(),
        }
    }

    fn path(&self) -> &Path {
        &self.directory.0
    }

    fn database(&self) -> PathBuf {
        self.path().join("workspace.sqlite3")
    }

    fn open(&self) -> Vault {
        Vault::open(self.path()).unwrap()
    }

    fn open_m7_0001(&self) -> Vault {
        self.open_m7_through(1)
    }

    fn open_m7_through(&self, sequence: i64) -> Vault {
        open_with_workspace_migrations_through(self.path(), "m07_moc", sequence).unwrap()
    }

    fn snapshot(&self) -> Connection {
        Connection::open_with_flags(self.database(), OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
    }
}

struct SeededRefs {
    context_id: Uuid,
    profile_id: Uuid,
    relation_id: Uuid,
    claim_id: Uuid,
    chapter_id: Uuid,
    scene_id: Uuid,
    anchor_id: Uuid,
    binding_no: i64,
    event_id: Uuid,
    evidence_id: Uuid,
    line_id: Uuid,
}

fn seed_refs(tx: &Transaction<'_>) -> Result<SeededRefs, AppError> {
    let scope_id = Uuid::new_v4();
    let context_id = Uuid::new_v4();
    let chapter_id = Uuid::new_v4();
    let doc_id = Uuid::new_v4();
    let version_id = Uuid::new_v4();
    let revision_id = Uuid::new_v4();
    let anchor_id = Uuid::new_v4();
    let binding_no = 1_i64;
    let profile_id = Uuid::new_v4();
    let relation_id = Uuid::new_v4();
    let rel_type_id = Uuid::new_v4();
    let scene_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let evidence_id = Uuid::new_v4();
    let claim_id = Uuid::new_v4();
    let line_id = Uuid::new_v4();

    // Tạo đối tượng nền: truyện, ngữ cảnh, chương, tài liệu, bản ghi neo.
    create_object(tx, scope_id, "story", None, 1)?;
    tx.execute(
        "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms) VALUES (?1, 'story', 1)",
        [scope_id.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO stories (story_id, title, created_utc_ms, updated_utc_ms)
         VALUES (?1, 'Story', 1, 1)",
        [scope_id.as_bytes()],
    )?;
    create_object(tx, context_id, "context", Some(scope_id), 1)?;
    tx.execute(
        "INSERT INTO contexts (context_id, scope_id, context_kind, name, created_utc_ms)
         VALUES (?1, ?2, 'main', 'Main', 1)",
        params![context_id.as_bytes(), scope_id.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO chapter_kinds (story_id, kind_id, name, builtin)
         VALUES (?1, 'main', 'Chapter', 1)",
        [scope_id.as_bytes()],
    )?;
    create_object(tx, chapter_id, "chapter", Some(scope_id), 1)?;
    tx.execute(
        "INSERT INTO chapters (chapter_id, story_id, title, kind_id, created_utc_ms)
         VALUES (?1, ?2, 'Ch 1', 'main', 1)",
        params![chapter_id.as_bytes(), scope_id.as_bytes()],
    )?;
    create_object(tx, doc_id, "doc", Some(scope_id), 1)?;
    tx.execute(
        "INSERT INTO docs (doc_id, title, doc_kind, language_tag, created_utc_ms, updated_utc_ms)
         VALUES (?1, 'Doc', 'prose', 'vi', 1, 1)",
        [doc_id.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO content_blobs (content_key, schema_version, sha256, codec, raw_bytes, stored_bytes, payload)
         VALUES ('k_m7', 1, '1111111111111111111111111111111111111111111111111111111111111111', 'none', 2, 2, X'7B7D')",
        [],
    )?;
    create_object(tx, version_id, "doc_version", Some(scope_id), 1)?;
    tx.execute(
        "INSERT INTO doc_versions (version_id, doc_id, version_no, label, created_utc_ms)
         VALUES (?1, ?2, 1, 'v1', 1)",
        params![version_id.as_bytes(), doc_id.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO doc_revisions (revision_id, doc_id, version_id, context_id, content_key, save_kind, saved_utc_ms)
         VALUES (?1, ?2, ?3, ?4, 'k_m7', 'session_end', 2)",
        params![
            revision_id.as_bytes(),
            doc_id.as_bytes(),
            version_id.as_bytes(),
            context_id.as_bytes(),
        ],
    )?;
    tx.execute(
        "INSERT INTO text_anchors (anchor_id, doc_id, context_id, current_binding_no, anchor_role, owner_part, created_utc_ms)
         VALUES (?1, ?2, ?3, 1, 'scene_prose', 'm04_tl', 2)",
        params![
            anchor_id.as_bytes(),
            doc_id.as_bytes(),
            context_id.as_bytes(),
        ],
    )?;
    tx.execute(
        "INSERT INTO anchor_revisions
            (anchor_id, binding_no, doc_id, revision_id, start_paragraph_id, start_offset,
             end_paragraph_id, end_offset, attachment_code, bound_utc_ms)
         VALUES (?1, ?2, ?3, ?4, 'p1', 0, 'p1', 5, 'exact', 2)",
        params![
            anchor_id.as_bytes(),
            binding_no,
            doc_id.as_bytes(),
            revision_id.as_bytes(),
        ],
    )?;

    // Tạo hồ sơ, quan hệ, cảnh, sự kiện, căn cứ và mệnh đề M7 hợp lệ để kiểm đúng CHECK.
    create_object(tx, profile_id, "wiki_profile", Some(scope_id), 1)?;
    tx.execute(
        "INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms)
         VALUES (?1, 'Character', 1, 1)",
        [profile_id.as_bytes()],
    )?;
    create_object(tx, rel_type_id, "rel_type", Some(scope_id), 1)?;
    create_object(tx, relation_id, "rel_relation", Some(scope_id), 1)?;
    create_object(tx, scene_id, "tl_scene", Some(scope_id), 1)?;
    create_object(tx, event_id, "cal_event", Some(scope_id), 1)?;
    tx.execute(
        "INSERT INTO relation_evidence
            (evidence_id, context_id, link_object_id, link_kind, anchor_id, binding_no, basis_role, note, created_utc_ms)
         VALUES (?1, ?2, ?3, 'wiki_profile', ?4, ?5, 'explicit', 'Evidence', 2)",
        params![
            evidence_id.as_bytes(),
            context_id.as_bytes(),
            profile_id.as_bytes(),
            anchor_id.as_bytes(),
            binding_no,
        ],
    )?;
    tx.execute(
        "INSERT INTO moc_claims
            (context_id, claim_id, subject_id, subject_kind, claim_kind, truth_code, canon_code, statement)
         VALUES (?1, ?2, ?3, 'wiki_profile', 'fact', 'true', 'canon', 'Claim')",
        params![
            context_id.as_bytes(),
            claim_id.as_bytes(),
            profile_id.as_bytes(),
        ],
    )?;

    Ok(SeededRefs {
        context_id,
        profile_id,
        relation_id,
        claim_id,
        chapter_id,
        scene_id,
        anchor_id,
        binding_no,
        event_id,
        evidence_id,
        line_id,
    })
}

fn rows(conn: &Connection, sql: &str) -> Vec<Vec<Value>> {
    let mut statement = conn.prepare(sql).unwrap();
    let columns = statement.column_count();
    statement
        .query_map([], |row| {
            (0..columns)
                .map(|index| row.get::<_, Value>(index))
                .collect()
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

fn scalar_i64(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn run_write<T>(vault: &Vault, f: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>) -> T {
    vault.write(DbFile::Workspace, f).unwrap()
}

mod states;

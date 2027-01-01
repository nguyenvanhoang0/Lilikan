use rusqlite::params;
use serde_json::json;

use super::*;
use crate::foundation::n4_versions::storage::uuid_at;
use crate::foundation::{
    n3_editor::{DocTarget, Editor},
    n4_versions::{
        ContentBlob, Revision, find_revision, insert_revision, read_working_revision,
        tests::{TestDirectory, context, doc},
    },
};

fn create_revision(
    tx: &Transaction<'_>,
    initial: &Revision,
    blob: &ContentBlob,
    kind: &str,
    written: bool,
    saved: UtcMs,
) -> Result<Uuid, AppError> {
    let id = Uuid::new_v4();
    blob.store(tx)?;
    insert_revision(
        tx,
        &Revision {
            context_id: initial.context_id,
            doc_id: initial.doc_id,
            version_id: initial.version_id,
            revision_id: id,
            parent_revision_id: Some(initial.revision_id),
            content_key: blob.key().into(),
            save_kind: kind.into(),
        },
        written,
        saved,
    )?;
    Ok(id)
}

fn blob(label: impl ToString) -> ContentBlob {
    ContentBlob::from_content(json!({
        "type": "doc",
        "content": [{"type": "paragraph", "content": [{"type": "text", "text": label.to_string()}]}],
    }))
    .unwrap()
}

fn add_checkpoint(
    tx: &Transaction<'_>,
    target: DocTarget,
    revision_id: Uuid,
    kind: &str,
    created: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO doc_checkpoints
            (checkpoint_id, doc_id, revision_id, checkpoint_kind, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            Uuid::new_v4().as_bytes(),
            target.doc_id.to_bytes(),
            revision_id.as_bytes(),
            kind,
            created,
        ],
    )?;
    Ok(())
}

// Nghiệm thu P-A08: 200 ngày có hai phiên mỗi ngày; giữ hai đầu của phiên mới nhất mỗi kỳ UTC.
#[test]
fn retains_recent_technical_writes_and_two_ends_of_each_selected_session() {
    let dir = TestDirectory::new();
    let vault = dir.open();
    let target = doc(&Editor::new(dir.open()), context(&vault));
    let now = 350 * DAY_MS + 23 * HOUR_MS;
    let mut expected = HashSet::new();
    let today = now.div_euclid(DAY_MS) * DAY_MS;
    let mut kept_ages: HashSet<_> = (1..=30).collect();
    kept_ages.insert(31);
    kept_ages.extend((32..=179).step_by(7));
    let shared = blob("shared");
    vault
        .write(DbFile::Workspace, |tx| {
            let initial = read_working_revision(tx, target.context_id, target.doc_id)?;
            expected.insert(initial.revision_id);
            for age in (1..=200).rev() {
                for session in [0, HOUR_MS] {
                    let time = today - age * DAY_MS + session;
                    let start = create_revision(tx, &initial, &shared, "auto", false, time)?;
                    let end =
                        create_revision(tx, &initial, &shared, "session_end", false, time + 1)?;
                    add_checkpoint(tx, target, start, "session_start", time)?;
                    if (age, session) != (1, HOUR_MS) {
                        add_checkpoint(tx, target, end, "session_end", time + 1)?;
                    }
                    if session > 0 && kept_ages.contains(&age) {
                        expected.extend([start, end]);
                    }
                }
            }
            for offset in (1..=20).rev() {
                let id = create_revision(tx, &initial, &shared, "auto", false, now - offset)?;
                if offset <= 12 {
                    expected.insert(id);
                }
            }
            create_revision(tx, &initial, &shared, "auto", false, now - DAY_MS - 1)?;
            Ok(())
        })
        .unwrap();

    let result = prune_history(&vault, now).unwrap();
    assert_eq!(result.checkpoints_deleted, 800 - 2 * kept_ages.len());
    assert_eq!(result.revisions_deleted, 822 - expected.len());
    vault
        .read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare("SELECT revision_id FROM doc_revisions")?;
            let actual = stmt
                .query_map([], |row| uuid_at(row, 0))?
                .collect::<Result<HashSet<_>, _>>()?;
            assert_eq!(actual, expected);
            Ok(())
        })
        .unwrap();
    let again = prune_history(&vault, now).unwrap();
    assert_eq!(again.revisions_deleted, 0);
    assert_eq!(again.checkpoints_deleted, 0);
    assert_eq!(again.automatic_bytes, result.automatic_bytes);
}

// Nghiệm thu P-A08: ngân sách tính blob chung một lần, xóa mốc cũ nhất và giữ mọi căn cứ.
#[test]
fn budget_evicts_oldest_first_without_charging_pinned_or_anchored_blobs() {
    let dir = TestDirectory::new();
    let vault = dir.open();
    let target = doc(&Editor::new(dir.open()), context(&vault));
    let now = 200 * DAY_MS;
    let older_blob = blob("old");
    let shared_blob = blob("current");
    let pinned_blob = blob("pinned");
    let anchored_blob = blob("anchor");
    let defaults: Defaults = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();

    vault.write(DbFile::Workspace, |tx| {
        let initial = read_working_revision(tx, target.context_id, target.doc_id)?;
        let older = create_revision(tx, &initial, &older_blob, "auto", false, now - 4)?;
        let shared = create_revision(tx, &initial, &shared_blob, "auto", false, now - 3)?;
        let newest = create_revision(tx, &initial, &shared_blob, "auto", false, now - 2)?;
        let pinned = create_revision(tx, &initial, &pinned_blob, "auto", false, 1)?;
        let pinned_copy = create_revision(tx, &initial, &pinned_blob, "auto", false, now - 1)?;
        let anchored = create_revision(tx, &initial, &anchored_blob, "auto", false, 2)?;
        let latest_write = create_revision(tx, &initial, &anchored_blob, "auto", true, 3)?;
        tx.execute(
            "INSERT INTO doc_pins (revision_id, reason_code, reason_part, pinned_utc_ms)
             VALUES (?1, 'author_pin', 'n4', 1)",
            [pinned.as_bytes()],
        )?;
        let anchor = Uuid::new_v4();
        tx.execute(
            "INSERT INTO text_anchors
                 (anchor_id, doc_id, context_id, current_binding_no, anchor_role, owner_part, created_utc_ms)
             VALUES (?1, ?2, ?3, 1, 'evidence', 'n3', 1)",
            params![anchor.as_bytes(), target.doc_id.to_bytes(), target.context_id.to_bytes()],
        )?;
        tx.execute(
            "INSERT INTO anchor_revisions (anchor_id, binding_no, doc_id, revision_id,
                                          start_paragraph_id, start_offset, end_paragraph_id,
                                          end_offset, attachment_code, bound_utc_ms)
             VALUES (?1, 1, ?2, ?3, 'p', 0, 'p', 0, 'exact', 1)",
            params![anchor.as_bytes(), target.doc_id.to_bytes(), anchored.as_bytes()],
        )?;

        let blob_bytes = tx.query_row(
            "SELECT stored_bytes FROM content_blobs WHERE content_key = ?1",
            [shared_blob.key()],
            |row| row.get::<_, i64>(0),
        )? as u64;
        let revisions = read_revisions(tx)?;
        let (mut selected, _) = retention_candidates(
            &revisions, read_sessions(tx)?, now,
            &defaults.history,
        );
        assert_eq!(apply_budget(&revisions, &mut selected, blob_bytes)?, blob_bytes);
        assert_eq!(
            selected.iter().flat_map(|group| &group.revisions).copied().collect::<HashSet<_>>(),
            HashSet::from([shared, newest, pinned_copy]),
        );

        let policy = RetentionPolicy {
            budget_mib: DefaultValue { value: 0 },
            ..defaults.history
        };
        let result = prune(tx, now, &policy)?;
        assert_eq!(result.revisions_deleted, 3);
        assert_eq!(result.blobs_deleted, 2);
        assert_eq!(result.automatic_bytes, 0);
        for id in [initial.revision_id, pinned, anchored, latest_write, pinned_copy] {
            assert!(find_revision(tx, id)?.is_some());
        }
        for id in [older, shared, newest] {
            assert!(find_revision(tx, id)?.is_none());
        }
        Ok(())
    }).unwrap();
}

// Kiểm A08-Q1: phiên được ghép và chọn theo thứ tự ghi khi UTC trùng hoặc lùi.
#[test]
fn review_a08_q1_uses_durable_session_order_when_utc_repeats_or_moves_back() {
    for end_time in [2 * HOUR_MS, 4 * HOUR_MS] {
        let dir = TestDirectory::new();
        let vault = dir.open();
        let target = doc(&Editor::new(dir.open()), context(&vault));
        let day = 350 * DAY_MS;
        let (old, recent) = vault
            .write(DbFile::Workspace, |tx| {
                let initial = read_working_revision(tx, target.context_id, target.doc_id)?;
                let shared = blob("shared");
                let add = |begin, end| -> Result<[Uuid; 2], AppError> {
                    let start = create_revision(tx, &initial, &shared, "auto", false, day + begin)?;
                    add_checkpoint(tx, target, start, "session_start", day + begin)?;
                    let finish =
                        create_revision(tx, &initial, &shared, "session_end", false, day + end)?;
                    add_checkpoint(tx, target, finish, "session_end", day + end)?;
                    Ok([start, finish])
                };
                Ok((add(HOUR_MS, 4 * HOUR_MS)?, add(3 * HOUR_MS, end_time)?))
            })
            .unwrap();
        // Qua 24 giờ, để mốc 10 phút không giữ thêm phiên cũ (P-E95).
        prune_history(&vault, day + DAY_MS + 5 * HOUR_MS).unwrap();
        vault
            .read(DbFile::Workspace, |conn| {
                for revision in old {
                    assert!(find_revision(conn, revision)?.is_none());
                }
                for revision in recent {
                    assert!(find_revision(conn, revision)?.is_some());
                }
                Ok(())
            })
            .unwrap();
    }
}

mod day;

//! Ca nghiệm thu M8 trên kho SQLite thật và dữ liệu bền từ N6.

use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::{
    common::{
        file_ops::TempDir,
        id::{ContextId, DocId, LibraryId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::{DbFile, Vault},
        },
        n3_editor::{DocKind, EdDocCreateReq, Editor},
        n4_versions::{VerCreateReq, VerListReq, ver_create, ver_list},
        n6_framework::{
            configuration::{
                CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
            },
            session_recorder::{
                DEFAULT_ACTIVE_GAP_MS, Edit, EditPlace, Observation, Scope, SessionBoundary,
                SessionRecorder, SpanRetention, TransactionKind,
            },
        },
    },
};

use super::{Journey, MilestoneScope, OutputScope, WritingSession};

const LIBRARY: LibraryId = LibraryId(Uuid::from_u128(1));
const STORY: StoryId = StoryId(Uuid::from_u128(0x10));
const DOC: DocId = DocId(Uuid::from_u128(0x20));
const DAY: &str = "2026-12-16";
const NEXT_DAY: &str = "2026-12-17";
const MINUTE_MS: i64 = 60_000;
const START: i64 = 1_797_439_800_000; // 16/12 23:50 ở UTC+07:00.
const END: i64 = START + 50 * MINUTE_MS;

fn open_vault() -> (TempDir, Vault) {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let conn = Connection::open(directory.0.join("workspace.sqlite3")).unwrap();
    conn.execute_batch(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
    )))
    .unwrap();
    // Kho mẫu có dấu N4 dùng riêng cho ca kiểm đọc; ca M8 cần mở lại để ghi.
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId(Uuid::new_v4()),
            target: ScopeTarget::Library(LIBRARY),
            change: ModuleChange::Module {
                module_code: "m08_journey".into(),
                level: ModuleLevel::Basic.into(),
            },
        },
        START,
    )
    .unwrap();
    set_journey_feature(&vault, true);
    (directory, vault)
}

fn set_journey_feature(vault: &Vault, enabled: bool) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId(Uuid::new_v4()),
            target: ScopeTarget::Library(LIBRARY),
            change: ModuleChange::Feature {
                feature_key: "jour.goal".into(),
                enabled: enabled.into(),
            },
        },
        START,
    )
    .unwrap();
}

fn listed(journey: &Journey<'_>, day: &str, scope: OutputScope) -> Vec<WritingSession> {
    journey.list_sessions(day, day, scope).unwrap().sessions
}

fn fixture_session(vault: &Vault, kind: &str, start: i64, end: Option<i64>) -> Uuid {
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO act_sessions
                 (session_id, session_kind, source_code, started_utc_ms, ended_utc_ms,
                  local_day, tz_offset_min, rule_version, scope_id, doc_id, end_reason)
                 VALUES (?1, ?2, 'auto', ?3, ?4, ?5, 420, 1, ?6, ?7, ?8)",
                params![
                    id.as_bytes(),
                    kind,
                    start,
                    end,
                    DAY,
                    STORY.0.as_bytes(),
                    DOC.0.as_bytes(),
                    end.map(|_| "closed"),
                ],
            )?;
            Ok(())
        })
        .unwrap();
    id
}

#[test]
fn lists_real_writing_session_on_its_original_local_day() {
    // Nghiệm thu P-C17, ca 5: hồi quy danh sách theo ngày bắt đầu và tổng cả phiên.
    let (_directory, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    let marks: Vec<_> = std::iter::once(0)
        .chain(4..=18)
        .chain([30])
        .map(|minute| (minute * MINUTE_MS, 1))
        .collect();
    record_typing(&mut recorder, DOC, Scope::Story(STORY), None, &marks);
    finish_session(&mut recorder);

    let journey = Journey::new(&vault, LIBRARY);
    let sessions = listed(&journey, DAY, OutputScope::Story(STORY));
    assert_eq!(sessions.len(), 1);
    let session = &sessions[0];
    assert_eq!(session.local_day, DAY);
    assert_eq!(
        (
            session.started_utc_ms,
            session.ended_utc_ms,
            session.active_ms
        ),
        (START, Some(START + 30 * MINUTE_MS), Some(14 * MINUTE_MS))
    );
    assert_eq!(session.doc_id, Some(DOC));
    assert_eq!(session.scope_id, Some(STORY.0));
    assert!(listed(&journey, NEXT_DAY, OutputScope::All).is_empty());
    assert!(listed(&journey, DAY, OutputScope::Story(StoryId(Uuid::nil()))).is_empty());
}

#[test]
fn reads_measured_total_once_even_with_multiple_notes() {
    // Nghiệm thu P-M23: 20 + 15 phút đo, trong phiên có 50 phút theo lịch.
    let (_directory, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    let marks: Vec<_> = (0..=20)
        .chain(35..=50)
        .map(|minute| (minute * MINUTE_MS, 1))
        .collect();
    record_typing(&mut recorder, DOC, Scope::Story(STORY), None, &marks);
    finish_session(&mut recorder);
    let journey = Journey::new(&vault, LIBRARY);
    let session = listed(&journey, DAY, OutputScope::All)[0].session_id;
    vault
        .write(DbFile::Journal, |tx| {
            for note_no in [1, 2] {
                tx.execute(
                    "INSERT INTO journey_session_notes (session_id, note_no, body, created_utc_ms)
                     VALUES (?1, ?2, 'Ghi chú', ?3)",
                    params![session.as_bytes(), note_no, END],
                )?;
            }
            Ok(())
        })
        .unwrap();

    let sessions = listed(&journey, DAY, OutputScope::All);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].active_ms, Some(35 * MINUTE_MS));
    assert_eq!(sessions[0].note_count, 2);
}

#[test]
fn lists_writing_sessions_newest_first_without_usage_sessions() {
    // Nghiệm thu P-M23, đổi theo P-G20: chỉ phiên viết, gồm phiên đang mở; mới nhất đứng trước.
    let (_directory, vault) = open_vault();
    let older = fixture_session(&vault, "writing", START - MINUTE_MS, Some(START));
    let newer = fixture_session(&vault, "writing", START, Some(END));
    let open = fixture_session(&vault, "writing", END, None);
    fixture_session(&vault, "usage", START, Some(END));

    let sessions = listed(&Journey::new(&vault, LIBRARY), DAY, OutputScope::All);
    assert_eq!(
        sessions
            .iter()
            .map(|session| (session.session_id, session.open))
            .collect::<Vec<_>>(),
        [(open, true), (newer, false), (older, false)]
    );
    assert!(
        sessions[1..]
            .iter()
            .all(|session| session.active_ms.is_none())
    );
}

#[test]
fn persists_numbered_notes_and_can_edit_and_delete_them() {
    // Nghiệm thu P-M23: ghi chú số 1, 2 đọc lại được sau khi mở lại kho.
    let (directory, vault) = open_vault();
    let session = fixture_session(&vault, "writing", START, Some(END));

    let journey = Journey::new(&vault, LIBRARY);
    let first = journey
        .add_session_note(session, "Viết xong cảnh chậu mai", END)
        .unwrap();
    let second = journey
        .add_session_note(session, "Đọc lại đoạn cuối", END + 1)
        .unwrap();
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    let notes = journey.list_session_notes(session).unwrap();
    assert_eq!((first, second), (1, 2));
    assert_eq!(
        notes
            .iter()
            .map(|note| (note.note_no, note.body.as_str()))
            .collect::<Vec<_>>(),
        [(1, "Viết xong cảnh chậu mai"), (2, "Đọc lại đoạn cuối")]
    );
    journey
        .edit_session_note(session, first, "Sửa cảnh chậu mai")
        .unwrap();
    journey.delete_session_note(session, second).unwrap();
    let notes = journey.list_session_notes(session).unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(
        (
            notes[0].note_no,
            notes[0].body.as_str(),
            notes[0].created_utc_ms
        ),
        (first, "Sửa cảnh chậu mai", END)
    );

    let usage = fixture_session(&vault, "usage", START, Some(END));
    for invalid in [usage, Uuid::nil()] {
        assert_eq!(
            journey
                .add_session_note(invalid, "Không ghi", END)
                .unwrap_err()
                .code,
            "notfound.object"
        );
        assert_eq!(
            journey.list_session_notes(invalid).unwrap_err().code,
            "notfound.object"
        );
        assert_eq!(
            journey
                .edit_session_note(invalid, first, "")
                .unwrap_err()
                .code,
            "notfound.object"
        );
        assert_eq!(
            journey
                .delete_session_note(invalid, first)
                .unwrap_err()
                .code,
            "notfound.object"
        );
    }
}

#[test]
fn does_not_reuse_session_note_numbers_after_deleting_all_and_reopening() {
    // Nghiệm thu P-M31: cấp 1, 2, xóa cả hai, mở lại kho rồi cấp 3.
    let (directory, vault) = open_vault();
    let session = fixture_session(&vault, "writing", START, Some(END));
    let journey = Journey::new(&vault, LIBRARY);
    for expected in [1, 2] {
        assert_eq!(
            journey.add_session_note(session, "Ghi chú", END).unwrap(),
            expected
        );
    }
    for note_no in [1, 2] {
        journey.delete_session_note(session, note_no).unwrap();
    }
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    assert!(journey.list_session_notes(session).unwrap().is_empty());
    assert_eq!(
        journey
            .add_session_note(session, "Ghi chú mới", END)
            .unwrap(),
        3
    );
}

fn seed_legacy_session_notes(vault: &Vault, sessions: &[(Uuid, &[i64])]) {
    vault
        .write(DbFile::Journal, |tx| {
            // Trả riêng dãy M8 về 0001 để lần mở sau chạy migration thật.
            tx.execute_batch(
                "DROP TABLE IF EXISTS journey_session_note_counters;
                 DELETE FROM schema_migrations WHERE owner = 'm08_journey' AND seq = 2;",
            )?;
            for (id, note_numbers) in sessions {
                for &note_no in *note_numbers {
                    tx.execute(
                        "INSERT INTO journey_session_notes (session_id, note_no, body, created_utc_ms)
                         VALUES (?1, ?2, 'Ghi chú cũ', ?3)",
                        params![id.as_bytes(), note_no, END],
                    )?;
                }
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn migrates_each_session_to_the_largest_legacy_note_number() {
    // Nghiệm thu P-M31: kho cũ có 1, 3 thì cấp 4, kể cả khi xóa 3 sau nâng cấp.
    let (directory, vault) = open_vault();
    let session = fixture_session(&vault, "writing", START, Some(END));
    let other_session = fixture_session(&vault, "writing", START, Some(END));
    seed_legacy_session_notes(&vault, &[(session, &[1, 3]), (other_session, &[1, 5])]);
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    assert_eq!(
        journey
            .add_session_note(session, "Ghi chú mới", END)
            .unwrap(),
        4
    );
    // Xóa số lớn nhất trước lượt thêm đầu để chứng minh bộ đếm đã được khởi tạo khi mở kho.
    journey.delete_session_note(other_session, 5).unwrap();
    assert_eq!(
        journey
            .add_session_note(other_session, "Ghi chú mới", END)
            .unwrap(),
        6
    );
}

#[test]
fn can_reissue_a_number_deleted_before_migration_only_once() {
    // Nghiệm thu P-M31: xóa 3 trước nâng cấp thì cấp lại 3 một lần, sau đó cấp 4.
    let (directory, vault) = open_vault();
    let session = fixture_session(&vault, "writing", START, Some(END));
    seed_legacy_session_notes(&vault, &[(session, &[1, 2, 3])]);
    Journey::new(&vault, LIBRARY)
        .delete_session_note(session, 3)
        .unwrap();
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    let reissued = journey
        .add_session_note(session, "Ghi chú sau nâng cấp", END)
        .unwrap();
    assert_eq!(reissued, 3);
    journey.delete_session_note(session, reissued).unwrap();
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    assert_eq!(
        journey
            .add_session_note(session, "Ghi chú tiếp theo", END)
            .unwrap(),
        4
    );
}

#[test]
fn failed_note_insert_does_not_consume_the_next_number() {
    // Nghiệm thu P-M31: hồi quy, xanh trên mã cũ; hủy sau khi đã chạm lệnh chèn số 2.
    let (_directory, vault) = open_vault();
    let session = fixture_session(&vault, "writing", START, Some(END));
    let journey = Journey::new(&vault, LIBRARY);
    assert_eq!(
        journey
            .add_session_note(session, "Ghi chú đầu", END)
            .unwrap(),
        1
    );
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER abort_test_session_note AFTER INSERT ON journey_session_notes
                 WHEN NEW.note_no = 2 AND NEW.body = 'Hủy lượt thêm'
                 BEGIN SELECT RAISE(ABORT, 'Interrupted session note insert'); END;",
            )?;
            Ok(())
        })
        .unwrap();

    let error = journey
        .add_session_note(session, "Hủy lượt thêm", END)
        .unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert_eq!(
        error.detail.as_deref(),
        Some("Interrupted session note insert")
    );
    let notes = journey.list_session_notes(session).unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(
        (notes[0].note_no, notes[0].body.as_str()),
        (1, "Ghi chú đầu")
    );
    assert_eq!(
        journey.add_session_note(session, "Thử lại", END).unwrap(),
        2
    );
}

// Nghiệm thu P-G65 ca 1b: thêm, sửa hay ẩn đều đổi dấu, kể cả khi không có giờ nào đổi theo; ghim thì không.
#[test]
fn the_stamp_follows_goals_milestones_and_notes_but_not_pins() {
    let (_directory, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let session = fixture_session(&vault, "writing", START, Some(END));
    let stamp = || vault.read(DbFile::Journal, super::journey_stamp).unwrap();
    let mut seen = vec![stamp()];
    let changed = |seen: &mut Vec<String>, what: &str| {
        let now = stamp();
        assert!(!seen.contains(&now), "{what}");
        assert_eq!(now, stamp());
        seen.push(now);
    };
    let milestone = journey
        .create_milestone(MilestoneScope::Personal, "Bản thảo đầu", START)
        .unwrap();
    changed(&mut seen, "create milestone");
    journey.rename_milestone(milestone, "Bản thảo hai").unwrap();
    changed(&mut seen, "rename milestone");
    journey
        .set_milestone_reached_day(milestone, Some(NEXT_DAY))
        .unwrap();
    changed(&mut seen, "reach milestone");
    journey.pin_milestone(milestone).unwrap();
    assert_eq!(Some(&stamp()), seen.last());
    journey.set_milestone_hidden(milestone, true).unwrap();
    changed(&mut seen, "hide milestone");
    for (table, sql) in [
        (
            "note",
            "INSERT INTO journey_session_notes (session_id, note_no, body, created_utc_ms) VALUES (?1, 900, 'Xong cảnh cầu', 1)",
        ),
        (
            "note body",
            "UPDATE journey_session_notes SET body = 'Xong cảnh mưa' WHERE session_id = ?1 AND note_no = 900",
        ),
        (
            "goal",
            "INSERT INTO journey_goals (goal_id, measure, scope_kind, period_kind, created_utc_ms) VALUES (?1, 'words', 'all', 'day', 1)",
        ),
        (
            "goal target",
            "INSERT INTO journey_goal_periods (goal_id, period_no, start_day, target) VALUES (?1, 1, '2026-12-16', 500)",
        ),
        (
            "manual entry",
            "INSERT INTO journey_manual_entries (entry_id, day, minutes, work_kind, scope_kind, created_utc_ms) VALUES (?1, '2026-12-16', 30, 'writing', 'all', 1)",
        ),
    ] {
        vault
            .write(DbFile::Journal, |tx| {
                assert_eq!(tx.execute(sql, [session.as_bytes()])?, 1);
                Ok(())
            })
            .unwrap();
        changed(&mut seen, table);
    }
}

#[test]
fn retains_hidden_pin_and_rejects_pin_on_hidden_milestone() {
    // Nghiệm thu P-M23: ẩn cột mốc vẫn giữ thứ tự ghim, ghim khi ẩn bị từ chối.
    let (directory, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let personal = journey
        .create_milestone(MilestoneScope::Personal, "Cột mốc cá nhân", START)
        .unwrap();
    let story = journey
        .create_milestone(MilestoneScope::Story(STORY), "Cảnh chậu mai", END)
        .unwrap();
    journey
        .rename_milestone(story, "Xong cảnh chậu mai")
        .unwrap();
    journey
        .set_milestone_reached_day(story, Some(NEXT_DAY))
        .unwrap();
    journey.pin_milestone(personal).unwrap();
    journey.pin_milestone(story).unwrap();
    journey.set_milestone_pin_sort(story, -1).unwrap();
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    let visible = journey.list_pinned_milestones().unwrap();
    assert_eq!(visible[0].milestone.milestone_id, story);
    assert_eq!(visible[0].milestone.name, "Xong cảnh chậu mai");
    journey.set_milestone_hidden(story, true).unwrap();

    let retained_sort = vault
        .read(DbFile::Journal, |db| {
            Ok(db.query_row(
                "SELECT sort FROM journey_pins WHERE pin_kind = 'milestone' AND target_id = ?1",
                [story.as_bytes()],
                |row| row.get::<_, i64>(0),
            )?)
        })
        .unwrap();
    assert_eq!(retained_sort, -1);
    let visible = journey.list_pinned_milestones().unwrap();
    assert_eq!(
        visible
            .iter()
            .map(|pin| pin.milestone.milestone_id)
            .collect::<Vec<_>>(),
        [personal]
    );
    assert_eq!(
        journey.pin_milestone(story).unwrap_err().code,
        "conflict.state"
    );

    let milestones = journey.list_milestones().unwrap();
    let hidden = milestones
        .iter()
        .find(|item| item.milestone_id == story)
        .unwrap();
    assert_eq!(hidden.scope, MilestoneScope::Story(STORY));
    assert_eq!(hidden.name, "Xong cảnh chậu mai");
    assert_eq!(hidden.reached_day.as_deref(), Some(NEXT_DAY));
    assert!(hidden.hidden);

    journey.set_milestone_hidden(story, false).unwrap();
    journey.pin_milestone(story).unwrap();
    let visible = journey.list_pinned_milestones().unwrap();
    assert_eq!(
        visible
            .iter()
            .map(|pin| pin.milestone.milestone_id)
            .collect::<Vec<_>>(),
        [story, personal]
    );
    assert_eq!(visible[0].sort, -1);
    journey.unpin_milestone(personal).unwrap();
    assert_eq!(journey.list_pinned_milestones().unwrap().len(), 1);
    assert_eq!(journey.list_milestones().unwrap().len(), 2);
}

#[test]
fn disables_all_journey_mutations_but_preserves_reads() {
    // Nghiệm thu P-M23: tắt ở Thư viện từ chối ghi, vẫn đọc dữ liệu đã có.
    let (_directory, vault) = open_vault();
    let session = fixture_session(&vault, "writing", START, Some(END));
    let journey = Journey::new(&vault, LIBRARY);
    let note = journey.add_session_note(session, "Lịch sử", END).unwrap();
    let milestone = journey
        .create_milestone(MilestoneScope::Personal, "Đã đạt", END)
        .unwrap();
    journey.pin_milestone(milestone).unwrap();
    set_journey_feature(&vault, false);

    let mutations = [
        journey
            .add_session_note(session, "Không ghi", END)
            .map(drop),
        journey.edit_session_note(session, note, "Không sửa"),
        journey.delete_session_note(session, note),
        journey
            .create_milestone(MilestoneScope::Personal, "Không tạo", END)
            .map(drop),
        journey.rename_milestone(milestone, "Không đổi tên"),
        journey.set_milestone_reached_day(milestone, Some(DAY)),
        journey.set_milestone_hidden(milestone, true),
        journey.pin_milestone(milestone),
        journey.set_milestone_pin_sort(milestone, 2),
        journey.unpin_milestone(milestone),
    ];
    for mutation in mutations {
        // Nghiệm thu P-M45: từ chối ghi đúng khóa tính năng.
        let error = mutation.unwrap_err();
        assert_eq!(error.code, "module.off");
        assert_eq!(error.detail.as_deref(), Some("jour.goal"));
    }

    assert_eq!(
        listed(&journey, DAY, OutputScope::All)[0].session_id,
        session
    );
    assert_eq!(
        journey.list_session_notes(session).unwrap()[0].body,
        "Lịch sử"
    );
    let milestones = journey.list_milestones().unwrap();
    assert_eq!(milestones.len(), 1);
    assert_eq!(milestones[0].name, "Đã đạt");
    assert!(!milestones[0].hidden);
    assert_eq!(journey.list_pinned_milestones().unwrap().len(), 1);
}

const LIBRARY_CONTEXT: ContextId = ContextId(Uuid::from_u128(2));
const FIRST_CUTOFF: i64 = 1_805_259_600_000; // 17/03 12:00 ở UTC+07:00.

fn observation(utc_ms: i64) -> Observation {
    Observation {
        utc_ms,
        tz_offset_min: 420,
        monotonic_ms: utc_ms - START,
        recording_enabled: true,
        active_gap_ms: DEFAULT_ACTIVE_GAP_MS,
    }
}

fn record_typing(
    recorder: &mut SessionRecorder<'_>,
    doc: DocId,
    scope: Scope,
    version_id: Option<Uuid>,
    marks: &[(i64, u32)],
) {
    for &(delta_ms, added) in marks {
        recorder.record_edit(
            observation(START + delta_ms),
            Edit {
                doc,
                place: EditPlace::Text(scope),
                version_id,
                kind: TransactionKind::Typing,
                added,
                removed: 0,
            },
        );
    }
}

fn finish_session(recorder: &mut SessionRecorder<'_>) {
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();
}

fn create_standalone(vault: &Vault, title: &str) -> DocId {
    Editor::new(vault.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: LIBRARY_CONTEXT,
            volume_id: None,
            title: title.to_owned(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".to_owned(),
        })
        .unwrap()
        .doc_id
}

#[test]
fn retention_preserves_total_and_notes_after_each_prune() {
    // Hạn giữ lần lượt bỏ quãng trước và sau nửa đêm, giữ tổng và ghi chú.
    let (_directory, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        DOC,
        Scope::Story(STORY),
        None,
        &[(0, 1), (20_000, 1), (610_000, 1), (630_000, 1)],
    );
    finish_session(&mut recorder);
    let journey = Journey::new(&vault, LIBRARY);
    let read = || listed(&journey, DAY, OutputScope::All).remove(0);
    let session = read();
    assert_eq!(session.active_ms, Some(40_000));
    journey
        .add_session_note(session.session_id, "Ghi chú còn lại", END)
        .unwrap();

    assert_eq!(
        recorder
            .prune_spans(observation(FIRST_CUTOFF), SpanRetention::ThreeMonths)
            .unwrap(),
        1,
    );
    let partial = read();
    assert_eq!(partial.session_id, session.session_id);
    assert_eq!(partial.note_count, 1);
    assert_eq!(partial.active_ms, Some(40_000));

    assert_eq!(
        recorder
            .prune_spans(
                observation(FIRST_CUTOFF + 24 * 60 * MINUTE_MS),
                SpanRetention::ThreeMonths
            )
            .unwrap(),
        1,
    );
    assert_eq!(read().active_ms, Some(40_000));
    assert_eq!(
        journey.list_session_notes(session.session_id).unwrap()[0].body,
        "Ghi chú còn lại"
    );
}

#[test]
fn review_filters_sessions_by_every_scope_they_edited() {
    // P-M23 B3, đổi theo P-G20 ca 6: phiên đầu bắt đầu ở bản thảo rồi viết trong Truyện nên có ở cả hai.
    let (_directory, vault) = open_vault();
    let first = create_standalone(&vault, "Bản thảo 1");
    let second = create_standalone(&vault, "Bản thảo 2");
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    for (doc, scope, offset) in [
        (first, Scope::Standalone(first), 0),
        (second, Scope::Standalone(second), 3_000),
        (DOC, Scope::Story(STORY), 6_000),
    ] {
        record_typing(
            &mut recorder,
            doc,
            scope,
            None,
            &[(offset, 1), (offset + 1_000, 1)],
        );
        if doc == first {
            // Phạm vi giao dịch đổi sau lúc bắt đầu phiên.
            record_typing(
                &mut recorder,
                doc,
                Scope::Story(STORY),
                None,
                &[(offset + 2_000, 1)],
            );
        }
        finish_session(&mut recorder);
    }
    let journey = Journey::new(&vault, LIBRARY);
    assert_eq!(listed(&journey, DAY, OutputScope::All).len(), 3);
    for (filter, expected) in [
        (OutputScope::Standalone, [second, first]),
        (OutputScope::Story(STORY), [DOC, first]),
    ] {
        let sessions = listed(&journey, DAY, filter);
        assert_eq!(
            sessions
                .iter()
                .map(|session| session.doc_id)
                .collect::<Vec<_>>(),
            expected.map(Some)
        );
    }
}

fn listed_targets(session: &WritingSession) -> Vec<(DocId, Option<Uuid>, bool)> {
    session
        .targets
        .iter()
        .map(|target| (target.doc_id, target.version_id, target.available))
        .collect()
}

#[test]
fn review_keeps_every_recorded_version_target_and_its_availability() {
    // P-M23 B4: hai phiên một bản, một phiên nhiều bản, và đích đã Lưu trữ.
    let (_directory, vault) = open_vault();
    let doc = create_standalone(&vault, "Bản thảo có nhiều bản");
    let history = ver_list(
        &vault,
        VerListReq {
            context_id: LIBRARY_CONTEXT,
            doc_id: doc,
        },
    )
    .unwrap();
    let v1 = history.main_version_id;
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        doc,
        Scope::Standalone(doc),
        Some(v1),
        &[(0, 1), (1_000, 1)],
    );
    finish_session(&mut recorder);

    let v2 = ver_create(
        &vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id: LIBRARY_CONTEXT,
            doc_id: doc,
            expected_rev: history.working_revision_id,
            source_revision_id: None,
            label: Some("v2".to_owned()),
        },
        START + 2_000,
    )
    .unwrap()
    .version_id;
    record_typing(
        &mut recorder,
        doc,
        Scope::Standalone(doc),
        Some(v2),
        &[(3_000, 1), (4_000, 1)],
    );
    finish_session(&mut recorder);

    record_typing(
        &mut recorder,
        doc,
        Scope::Standalone(doc),
        Some(v1),
        &[(6_000, 1)],
    );
    record_typing(
        &mut recorder,
        doc,
        Scope::Standalone(doc),
        Some(v2),
        &[(7_000, 1), (8_000, 1)],
    );
    record_typing(
        &mut recorder,
        doc,
        Scope::Standalone(doc),
        None,
        &[(9_000, 1)],
    );
    finish_session(&mut recorder);

    let journey = Journey::new(&vault, LIBRARY);
    let sessions = listed(&journey, DAY, OutputScope::All);
    assert_eq!(sessions.len(), 3);
    assert_eq!(listed_targets(&sessions[2]), [(doc, Some(v1), true)]);
    assert_eq!(listed_targets(&sessions[1]), [(doc, Some(v2), true)]);
    let mut expected = vec![
        (doc, Some(v1), true),
        (doc, Some(v2), true),
        (doc, None, false),
    ];
    expected.sort_unstable();
    assert_eq!(listed_targets(&sessions[0]), expected);

    vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: v1,
                    reason: None,
                    now: END,
                },
                &[],
            )
        })
        .unwrap();
    let sessions = listed(&journey, DAY, OutputScope::All);
    assert_eq!(listed_targets(&sessions[2]), [(doc, Some(v1), false)]);
    assert_eq!(listed_targets(&sessions[1]), [(doc, Some(v2), true)]);
}

#[test]
fn review_requires_full_coverage_before_reporting_session_time() {
    // Vòng 2: cả hai phiên nhận cùng bốn dấu, chỉ phiên đóng sạch ghi hết.
    for interrupted in [false, true] {
        let (directory, vault) = open_vault();
        let session_id = {
            let mut recorder = SessionRecorder::open(&vault).unwrap();
            record_typing(
                &mut recorder,
                DOC,
                Scope::Story(STORY),
                None,
                &[(0, 1), (1_000, 1)],
            );
            recorder.flush().unwrap();
            let (session_id, durable_ms) = vault
                .read(DbFile::Journal, |conn| {
                    Ok(conn.query_row(
                        "SELECT s.session_id, SUM(p.measured_ms)
                         FROM act_sessions AS s JOIN act_spans AS p USING (session_id)
                         WHERE s.session_kind = 'writing' GROUP BY s.session_id",
                        [],
                        |row| Ok((row.get::<_, [u8; 16]>(0)?, row.get::<_, i64>(1)?)),
                    )?)
                })
                .unwrap();
            assert_eq!(durable_ms, 1_000);
            let session_id = Uuid::from_bytes(session_id);
            Journey::new(&vault, LIBRARY)
                .add_session_note(session_id, "Ghi chú trước khi mở lại", START + 1_000)
                .unwrap();

            record_typing(
                &mut recorder,
                DOC,
                Scope::Story(STORY),
                None,
                &[(2_000, 1), (3_000, 1)],
            );
            if !interrupted {
                finish_session(&mut recorder);
            }
            session_id
        };
        drop(vault);

        let vault = Vault::open(&directory.0).unwrap();
        SessionRecorder::open(&vault).unwrap();
        let journey = Journey::new(&vault, LIBRARY);
        let sessions = listed(&journey, DAY, OutputScope::All);
        assert_eq!(sessions.len(), 1);
        let session = &sessions[0];
        assert_eq!(session.session_id, session_id);
        assert_eq!(session.end_estimated, interrupted);
        let (elapsed, active_ms) = if interrupted {
            (1_000, None)
        } else {
            (3_000, Some(3_000))
        };
        assert_eq!(session.ended_utc_ms, Some(START + elapsed));
        assert_eq!(session.note_count, 1);
        assert_eq!(
            journey.list_session_notes(session_id).unwrap()[0].body,
            "Ghi chú trước khi mở lại"
        );
        assert_eq!(session.active_ms, active_ms);
    }
}

#[test]
fn c17_clean_session_measures_zero_for_edits_181_seconds_apart() {
    // Nghiệm thu P-C17, ca 1: phiên đóng sạch đo được 0 ms.
    let (_directory, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        DOC,
        Scope::Story(STORY),
        None,
        &[(0, 1), (181_000, 1)],
    );
    finish_session(&mut recorder);
    let sessions = listed(&Journey::new(&vault, LIBRARY), DAY, OutputScope::All);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].active_ms, Some(0));
}

#[test]
fn c17_keeps_500_ms_after_pruning_the_detail() {
    // Nghiệm thu P-C17, ca 2: quãng 500 ms đã xóa, tổng phiên còn chính xác.
    let (_directory, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        DOC,
        Scope::Story(STORY),
        None,
        &[(0, 1), (500, 1)],
    );
    finish_session(&mut recorder);
    let journey = Journey::new(&vault, LIBRARY);
    let read = || listed(&journey, DAY, OutputScope::All);
    assert_eq!(read()[0].active_ms, Some(500));
    assert_eq!(
        recorder
            .prune_spans(observation(FIRST_CUTOFF), SpanRetention::ThreeMonths)
            .unwrap(),
        1
    );
    assert_eq!(read()[0].active_ms, Some(500));
}

#[test]
fn c17_pre_migration_session_has_no_measured_total() {
    // Điều kiện duyệt P-C17: phiên cũ có quãng nhưng thiếu hàng độ phủ.
    let (_directory, vault) = open_vault();
    let end = START + 500;
    let session_id = fixture_session(&vault, "writing", START, Some(end));
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO act_spans
                 (session_id, span_no, start_utc_ms, end_utc_ms, measured_ms,
                  tz_offset_min, area_code, activity_code)
                 VALUES (?1, 1, ?2, ?3, 500, 420, 'editor', 'writing')",
                params![session_id.as_bytes(), START, end],
            )?;
            Ok(())
        })
        .unwrap();
    let sessions = listed(&Journey::new(&vault, LIBRARY), DAY, OutputScope::All);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].session_id, session_id);
    assert_eq!(sessions[0].active_ms, None);
}

// Nghiệm thu P-B44: gửi lại trước lượt ghi kế tiếp không cấp thêm số.
#[test]
fn journey_note_retry() {
    let (_dir, vault) = open_vault();
    let session = fixture_session(&vault, "writing", START, Some(END));
    let j = Journey::new(&vault, LIBRARY);
    let op = Uuid::new_v4();
    let add = |op: Uuid, time| j.add_note(Some(op), session, "coffee", time).unwrap();
    assert_eq!(add(op, START), add(op, END));
    assert_eq!(j.list_session_notes(session).unwrap().len(), 1);
    assert_eq!(add(Uuid::new_v4(), END), 2);
}

// Nghiệm thu P-B44: cùng ý định tạo trả cùng ID, khác nội dung thì từ chối.
#[test]
fn journey_creation_retry() {
    let (_dir, vault) = open_vault();
    let j = Journey::new(&vault, LIBRARY);
    let op = Uuid::new_v4();
    let create =
        |op: Uuid, name: &str, time| j.create_with_id(op, MilestoneScope::Personal, name, time);
    assert_eq!(
        create(op, "one", START).unwrap(),
        create(op, "one", END).unwrap()
    );
    assert_eq!(create(op, "two", END).unwrap_err().code, "conflict.state");
    assert_eq!(j.list_milestones().unwrap().len(), 1);
}

// Nghiệm thu P-B44: ghim lại không đẩy xuống cuối.
#[test]
fn journey_append_pin() {
    let (_dir, vault) = open_vault();
    let j = Journey::new(&vault, LIBRARY);
    let [a, b] = ["one", "two"].map(|name| {
        j.create_milestone(MilestoneScope::Personal, name, START)
            .unwrap()
    });
    for id in [a, b, a] {
        j.pin_milestone(id).unwrap();
    }
    let pins = j.list_pinned_milestones().unwrap();
    assert_eq!(pins[1].sort, 1);
    assert_eq!(pins[0].milestone.milestone_id, a);
}

// Nghiệm thu P-B44: chặn cập nhật thứ hai khi ghim đầu đã đổi, cả hai phải trở về vị trí cũ.
#[test]
fn journey_sort_rolls_back_second_failure() {
    let (_dir, vault) = open_vault();
    let j = Journey::new(&vault, LIBRARY);
    let [a, b] = ["one", "two"].map(|name| {
        j.create_milestone(MilestoneScope::Personal, name, START)
            .unwrap()
    });
    for id in [a, b] {
        j.pin_milestone(id).unwrap();
    }
    let before = j.list_pinned_milestones().unwrap();
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER abort_second_sort AFTER UPDATE OF sort ON journey_pins
         WHEN NEW.sort=1 AND (SELECT COUNT(*) FROM journey_pins WHERE sort=0)=1
         BEGIN SELECT RAISE(ABORT, 'Interrupted second pin update'); END;",
            )?;
            Ok(())
        })
        .unwrap();
    let result = super::commands::jour_pin_sort(
        &j,
        super::commands::JourPinSortReq {
            op_id: OpId::new(),
            milestone_ids: vec![b, a],
        },
    );
    assert!(result.is_err());
    assert_eq!(j.list_pinned_milestones().unwrap(), before);
}
#[path = "draft_words_tests.rs"]
mod draft_words_tests;
#[path = "goal_words_tests.rs"]
mod goal_words_tests;

#[path = "goal_archive_tests.rs"]
mod goal_archive_tests;
#[path = "goal_tests.rs"]
mod goal_tests;
#[path = "output_tests.rs"]
mod output_tests;
#[path = "output_wiki_tests.rs"]
mod output_wiki_tests;
#[path = "session_tests.rs"]
mod session_tests;

// Nghiệm thu P-B44: biên số IPC không được làm mất số hoặc để lại ghim không đọc được.
#[test]
fn journey_safe_number_writes() {
    use super::commands::*;
    let (_dir, vault) = open_vault();
    let j = Journey::new(&vault, LIBRARY);
    let id = fixture_session(&vault, "writing", START, Some(END));
    let max = (1_i64 << 53) - 1;
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO journey_session_note_counters(session_id,last_note_no) VALUES (?1,?2)",
                params![id.as_bytes(), max - 1],
            )?;
            Ok(())
        })
        .unwrap();
    let add = || {
        jour_note_add(
            &j,
            JourNoteAddReq {
                op_id: OpId::new(),
                session_id: id,
                body: "tea".into(),
                created_utc_ms: None,
            },
            END,
        )
    };
    assert_eq!(add().unwrap().note_no, max);
    assert_eq!(add().unwrap_err().code, "input.invalid");
    assert_eq!(j.list_session_notes(id).unwrap().len(), 1);
}

#[test]
fn journey_safe_pin_append() {
    let (_dir, vault) = open_vault();
    let j = Journey::new(&vault, LIBRARY);
    let [a, b] = ["a", "b"].map(|name| {
        j.create_milestone(MilestoneScope::Personal, name, START)
            .unwrap()
    });
    j.pin_milestone(a).unwrap();
    j.set_milestone_pin_sort(a, (1_i64 << 53) - 1).unwrap();
    j.pin_milestone(a).unwrap();
    assert_eq!(j.pin_milestone(b).unwrap_err().code, "input.invalid");
    assert_eq!(j.list_pinned_milestones().unwrap().len(), 1);
}

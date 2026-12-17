//! Ca nghiệm thu M8 trên kho SQLite thật và dữ liệu bền từ N6.

use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::{
    common::{
        file_ops::TempDir,
        id::{DocId, LibraryId, OpId, StoryId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::{
            configuration::{
                CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
            },
            session_recorder::{
                Edit, Observation, Scope, SessionBoundary, SessionRecorder, TransactionKind,
            },
        },
    },
};

use super::{Journey, MilestoneScope};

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

fn fixture_session(vault: &Vault, kind: &str, start: i64, end: Option<i64>) -> Uuid {
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO act_sessions
                 (session_id, session_kind, source_code, started_utc_ms, ended_utc_ms,
                  local_day, tz_offset_min, rule_version, scope_id, doc_id)
                 VALUES (?1, ?2, 'auto', ?3, ?4, ?5, 420, 1, ?6, ?7)",
                params![
                    id.as_bytes(),
                    kind,
                    start,
                    end,
                    DAY,
                    STORY.0.as_bytes(),
                    DOC.0.as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    id
}

#[test]
fn lists_real_writing_session_on_its_original_local_day() {
    // Nghiệm thu P-M23: phiên qua nửa đêm nằm ở ngày bắt đầu.
    let (_directory, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    for utc_ms in (START..=END).step_by(MINUTE_MS as usize) {
        recorder.record_edit(
            Observation {
                utc_ms,
                tz_offset_min: 420,
                monotonic_ms: utc_ms - START,
                recording_enabled: true,
            },
            Edit {
                doc: DOC,
                scope: Scope::Story(STORY),
                version_id: None,
                kind: TransactionKind::Typing,
                added: 1,
                removed: 0,
            },
        );
    }
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();

    let journey = Journey::new(&vault, LIBRARY);
    let sessions = journey.list_sessions(DAY, DAY, Some(STORY.0)).unwrap();
    assert_eq!(sessions.len(), 1);
    let session = &sessions[0];
    assert_eq!(session.local_day, DAY);
    assert_eq!((session.started_utc_ms, session.ended_utc_ms), (START, END));
    assert_eq!(session.doc_id, Some(DOC));
    assert_eq!(session.scope_id, Some(STORY.0));
    assert!(
        journey
            .list_sessions(NEXT_DAY, NEXT_DAY, None)
            .unwrap()
            .is_empty()
    );
    assert!(
        journey
            .list_sessions(DAY, DAY, Some(Uuid::nil()))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn sums_measured_spans_once_even_with_multiple_notes() {
    // Nghiệm thu P-M23: 20 + 15 phút đo, trong phiên có 50 phút theo lịch.
    let (_directory, vault) = open_vault();
    let session = fixture_session(&vault, "writing", START, Some(END));
    vault
        .write(DbFile::Journal, |tx| {
            for (span_no, offset, measured) in [(1, 0, 20), (2, 35, 15)] {
                let start = START + offset * MINUTE_MS;
                let end = start + measured * MINUTE_MS;
                tx.execute(
                    "INSERT INTO act_spans
                     (session_id, span_no, start_utc_ms, end_utc_ms, measured_ms,
                      tz_offset_min, area_code, activity_code)
                     VALUES (?1, ?2, ?3, ?4, ?5, 420, 'editor', 'writing')",
                    params![
                        session.as_bytes(),
                        span_no,
                        start,
                        end,
                        measured * MINUTE_MS
                    ],
                )?;
            }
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

    let sessions = Journey::new(&vault, LIBRARY)
        .list_sessions(DAY, DAY, None)
        .unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].active_ms, Some(35 * MINUTE_MS));
    assert_eq!(sessions[0].note_count, 2);
}

#[test]
fn excludes_open_and_usage_sessions_and_sorts_finished_writing() {
    // Nghiệm thu P-M23: chỉ phiên viết đã kết thúc; mới nhất đứng trước.
    let (_directory, vault) = open_vault();
    let older = fixture_session(&vault, "writing", START - MINUTE_MS, Some(START));
    let newer = fixture_session(&vault, "writing", START, Some(END));
    fixture_session(&vault, "writing", END, None);
    fixture_session(&vault, "usage", START, Some(END));

    let sessions = Journey::new(&vault, LIBRARY)
        .list_sessions(DAY, DAY, None)
        .unwrap();
    assert_eq!(
        sessions
            .iter()
            .map(|session| session.session_id)
            .collect::<Vec<_>>(),
        [newer, older]
    );
    assert!(sessions.iter().all(|session| session.active_ms.is_none()));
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
fn retains_hidden_pin_and_rejects_pin_on_hidden_milestone() {
    // Nghiệm thu P-M23: ẩn cột mốc vẫn giữ thứ tự ghim, ghim khi ẩn bị từ chối.
    let (_directory, vault) = open_vault();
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
        assert_eq!(mutation.unwrap_err().code, "conflict.state");
    }

    assert_eq!(
        journey.list_sessions(DAY, DAY, None).unwrap()[0].session_id,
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

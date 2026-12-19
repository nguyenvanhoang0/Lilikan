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
                Edit, Observation, Scope, SessionBoundary, SessionRecorder, SpanRetention,
                TransactionKind,
            },
        },
    },
};

use super::{Journey, MilestoneScope, SessionFilter, WritingSession};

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
    let sessions = journey
        .list_sessions(DAY, DAY, SessionFilter::Story(STORY))
        .unwrap();
    assert_eq!(sessions.len(), 1);
    let session = &sessions[0];
    assert_eq!(session.local_day, DAY);
    assert_eq!((session.started_utc_ms, session.ended_utc_ms), (START, END));
    assert_eq!(session.doc_id, Some(DOC));
    assert_eq!(session.scope_id, Some(STORY.0));
    assert!(
        journey
            .list_sessions(NEXT_DAY, NEXT_DAY, SessionFilter::All)
            .unwrap()
            .is_empty()
    );
    assert!(
        journey
            .list_sessions(DAY, DAY, SessionFilter::Story(StoryId(Uuid::nil())))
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
        .list_sessions(DAY, DAY, SessionFilter::All)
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
        .list_sessions(DAY, DAY, SessionFilter::All)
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
        assert_eq!(mutation.unwrap_err().code, "conflict.state");
    }

    assert_eq!(
        journey.list_sessions(DAY, DAY, SessionFilter::All).unwrap()[0].session_id,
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
                scope,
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
fn review_retention_preserves_history_without_reporting_a_partial_total() {
    // P-M23 B2: hạn giữ lần lượt bỏ quãng trước và sau nửa đêm.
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
    let read = || {
        journey
            .list_sessions(DAY, DAY, SessionFilter::All)
            .unwrap()
            .remove(0)
    };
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
    assert_eq!(partial.active_ms, None);

    assert_eq!(
        recorder
            .prune_spans(
                observation(FIRST_CUTOFF + 24 * 60 * MINUTE_MS),
                SpanRetention::ThreeMonths
            )
            .unwrap(),
        1,
    );
    assert_eq!(read().active_ms, None);
    assert_eq!(
        journey.list_session_notes(session.session_id).unwrap()[0].body,
        "Ghi chú còn lại"
    );
}

#[test]
fn review_filters_standalone_and_story_by_the_start_of_the_session() {
    // P-M23 B3: hai bản thảo độc lập và một phiên thuộc Truyện.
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
    assert_eq!(
        journey
            .list_sessions(DAY, DAY, SessionFilter::All)
            .unwrap()
            .len(),
        3
    );
    for (filter, expected) in [
        (SessionFilter::Standalone(first), first),
        (SessionFilter::Standalone(second), second),
        (SessionFilter::Story(STORY), DOC),
    ] {
        let sessions = journey.list_sessions(DAY, DAY, filter).unwrap();
        assert_eq!(
            sessions
                .iter()
                .map(|session| session.doc_id)
                .collect::<Vec<_>>(),
            [Some(expected)]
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
    let sessions = journey.list_sessions(DAY, DAY, SessionFilter::All).unwrap();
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
    let sessions = journey.list_sessions(DAY, DAY, SessionFilter::All).unwrap();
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
        let sessions = journey.list_sessions(DAY, DAY, SessionFilter::All).unwrap();
        assert_eq!(sessions.len(), 1);
        let session = &sessions[0];
        assert_eq!(session.session_id, session_id);
        assert_eq!(session.end_estimated, interrupted);
        let (elapsed, active_ms) = if interrupted {
            (1_000, None)
        } else {
            (3_000, Some(3_000))
        };
        assert_eq!(session.ended_utc_ms, START + elapsed);
        assert_eq!(session.note_count, 1);
        assert_eq!(
            journey.list_session_notes(session_id).unwrap()[0].body,
            "Ghi chú trước khi mở lại"
        );
        assert_eq!(session.active_ms, active_ms);
    }
}

#[test]
fn review_pruned_subminute_activity_leaves_the_same_evidence_as_a_zero() {
    // Một quãng 500 ms bị gộp thành 0 phút và mất danh tính phiên.
    let read_evidence = |with_short_span| {
        let (_directory, vault) = open_vault();
        let mut recorder = SessionRecorder::open(&vault).unwrap();
        let mut marks = vec![(0, 1)];
        if with_short_span {
            marks.push((500, 0));
        }
        marks.push((MINUTE_MS + 1_000, 1));
        record_typing(&mut recorder, DOC, Scope::Story(STORY), None, &marks);
        finish_session(&mut recorder);
        assert_eq!(
            recorder
                .prune_spans(observation(FIRST_CUTOFF), SpanRetention::ThreeMonths)
                .unwrap(),
            usize::from(with_short_span),
        );
        let sessions = Journey::new(&vault, LIBRARY)
            .list_sessions(DAY, DAY, SessionFilter::All)
            .unwrap();
        assert_eq!(sessions[0].active_ms, None);
        vault
            .read(DbFile::Journal, |conn| {
                let mut stmt = conn.prepare(
                    "SELECT json_array(session_kind, source_code, started_utc_ms, ended_utc_ms,
                                   local_day, tz_offset_min, rule_version, end_reason,
                                   hex(scope_id), hex(doc_id)) FROM act_sessions
                 UNION ALL
                 SELECT json_array(batch_seq, item_no, day, txn_kind, added, removed,
                                   rule_version, hex(doc_id), hex(version_id), scope_kind,
                                   hex(scope_id)) FROM act_counts
                 UNION ALL
                 SELECT json_array(day, scope_kind, hex(scope_id), active_min, words_added,
                                   words_removed, sessions, hour_hist, rule_version)
                 FROM act_daily_totals
                 ORDER BY 1",
                )?;
                Ok(stmt
                    .query_map([], |row| row.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()?)
            })
            .unwrap()
    };
    assert_eq!(read_evidence(false), read_evidence(true));
}

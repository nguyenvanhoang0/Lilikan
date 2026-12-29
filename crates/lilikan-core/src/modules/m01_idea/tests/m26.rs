use super::*;
use crate::foundation::n1_vault::archive;

mod backup;
mod view;

pub(super) fn enable(v: &Vault, s: Uuid, on: bool) {
    cfg_module_set(
        v,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(s)),
            change: ModuleChange::Feature {
                feature_key: "idea.review".into(),
                enabled: on.into(),
            },
        },
        NOW,
    )
    .unwrap();
}

fn setup(count: usize) -> (TempDir, Vault, Uuid, Vec<Uuid>) {
    let (d, v, _, story) = fixture();
    let s = story.0;
    enable(&v, s, true);
    let mut ids: Vec<_> = (0..count).map(|_| create(&v, s, Some("A"), BODY)).collect();
    ids.sort_unstable_by(|a, b| b.cmp(a));
    (d, v, s, ids)
}

fn ready<T>(outcome: ReviewOutcome<T>) -> T {
    match outcome {
        ReviewOutcome::Ready(value) => value,
        ReviewOutcome::IndexPending => panic!("unexpected pending search index"),
    }
}

fn start(v: &Vault, s: Uuid) -> Uuid {
    ready(begin_review(v, OpId::new(), s, ReviewFilter::default()).unwrap())
}

fn card(v: &Vault, r: Uuid) -> Option<Uuid> {
    ready(next_card(v, OpId::new(), r).unwrap()).map(|i| i.id)
}

fn rate(v: &Vault, r: Uuid, id: Uuid, a: &str) {
    ready(rate_card(v, OpId::new(), r, id, a, NOW).unwrap())
}

fn undo(v: &Vault, r: Uuid) {
    undo_review(v, OpId::new(), r, false, NOW).unwrap()
}

fn position(v: &Vault, s: Uuid) -> i64 {
    open_review(v, s).unwrap().unwrap().position
}

fn archive_op(id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: NOW,
    }
}

fn purge(v: &Vault, id: Uuid) {
    v.write(DbFile::Workspace, |tx| {
        archive::purge(tx, &archive_op(id), &[])
    })
    .unwrap()
}

#[test]
fn resumes_on_restored_fourth_card() {
    // Nghiệm thu P-M26 ca 1.
    let (d, v, s, i) = setup(4);
    let r = start(&v, s);
    for (&id, a) in i.iter().zip(["keep", "later", "skip", "archive"]) {
        assert_eq!(card(&v, r), Some(id));
        rate(&v, r, id, a)
    }
    undo(&v, r);
    drop(v);
    let v = open(&d);
    for (&id, code) in i.iter().zip(["keep", "later", "new", "new"]) {
        let idea = read_idea(&v, id).unwrap();
        assert_eq!(idea.lifecycle_code, code);
        assert!(!idea.archived)
    }
    assert_eq!(position(&v, s), 3);
    assert_eq!(card(&v, r), Some(i[3]));
}

#[test]
fn excludes_ideas_created_after_start() {
    // Nghiệm thu P-M26 ca 2.
    let (_d, v, s, i) = setup(1);
    let r = start(&v, s);
    create(&v, s, None, BODY);
    rate(&v, r, i[0], "skip");
    assert_eq!(card(&v, r), None);
}

#[test]
fn advances_past_idea_outside_lifecycle_filter() {
    // Nghiệm thu P-M26 ca 3.
    let (_d, v, s, i) = setup(2);
    let r = start(&v, s);
    set_idea_lifecycle(&v, OpId::new(), i[0], "keep", NOW).unwrap();
    assert_eq!(card(&v, r), Some(i[1]));
    assert_eq!(position(&v, s), 1);
}

#[test]
fn advances_past_purged_idea_after_reopen() {
    // Nghiệm thu P-M26 ca 4.
    let (d, v, s, i) = setup(2);
    let r = start(&v, s);
    archive_idea(&v, &archive_op(i[0])).unwrap();
    purge(&v, i[0]);
    assert_eq!(card(&v, r), Some(i[1]));
    drop(v);
    assert_eq!(position(&open(&d), s), 1);
}

#[test]
fn detects_title_and_body_edits_in_same_millisecond() {
    // Nghiệm thu P-M26 ca 5, sửa cùng mili giây.
    for (title, body) in [("B", BODY), ("A", "Khác")] {
        let (_d, v, s, i) = setup(1);
        let id = i[0];
        let r = start(&v, s);
        rate(&v, r, id, "keep");
        edit_idea(
            &v,
            EditIdea {
                op_id: OpId::new(),
                id,
                expected_rev: read_idea(&v, id).unwrap().revision_id.unwrap(),
                expected_title: "A",
                title: Some(title),
                body,
            },
            &[],
            NOW,
        )
        .unwrap();
        let e = undo_review(&v, OpId::new(), r, false, NOW).unwrap_err();
        assert_eq!(e.code, "conflict.state");
        let state: serde_json::Value = serde_json::from_str(&e.detail.unwrap()).unwrap();
        assert_eq!(state["title"], title);
        assert_eq!(
            state["body_revision_id"],
            json!(read_idea(&v, id).unwrap().revision_id)
        );
        assert_eq!(position(&v, s), 1);
        assert_eq!(read_idea(&v, id).unwrap().lifecycle_code, "keep");
        undo_review(&v, OpId::new(), r, true, NOW).unwrap();
        let idea = read_idea(&v, id).unwrap();
        assert_eq!(idea.lifecycle_code, "new");
        assert_eq!(idea.body, body);
        assert_eq!(idea.title, title);
    }
}

#[test]
fn undo_returns_to_three_cards_in_reverse_order() {
    // Nghiệm thu P-M26 ca 6.
    let (_d, v, s, i) = setup(3);
    let r = start(&v, s);
    for &id in &i {
        rate(&v, r, id, "keep")
    }
    for &id in i.iter().rev() {
        undo(&v, r);
        assert_eq!(card(&v, r), Some(id))
    }
}

fn gate(e: AppError, key: &str) {
    assert_eq!(e.code, "module.off");
    assert_eq!(e.detail.as_deref(), Some(key))
}

#[test]
fn rejects_start_and_ratings_when_review_is_disabled() {
    // Nghiệm thu P-M26 ca 7.
    let (_d, v, s, i) = setup(1);
    let r = start(&v, s);
    enable(&v, s, false);
    let errors = ["keep", "later", "skip"].map(|a| rate_card(&v, OpId::new(), r, i[0], a, NOW));
    gate(
        begin_review(&v, OpId::new(), s, ReviewFilter::default()).unwrap_err(),
        "idea.review",
    );
    for result in errors {
        gate(result.unwrap_err(), "idea.review")
    }
}

#[test]
fn blocks_archive_when_only_quick_is_enabled() {
    // Nghiệm thu P-M26 ca 7b.
    let (_d, v, s, i) = setup(1);
    let r = start(&v, s);
    enable(&v, s, false);
    gate(
        rate_card(&v, OpId::new(), r, i[0], "archive", NOW).unwrap_err(),
        "idea.review",
    );
    assert!(!read_idea(&v, i[0]).unwrap().archived)
}

#[test]
fn requires_quick_for_archive_but_allows_undo_with_review_off() {
    let (_d, v, s, i) = setup(1);
    let r = start(&v, s);
    set_quick(&v, ScopeTarget::Story(StoryId(s)), false);
    gate(
        rate_card(&v, OpId::new(), r, i[0], "archive", NOW).unwrap_err(),
        "idea.quick",
    );
    set_quick(&v, ScopeTarget::Story(StoryId(s)), true);
    rate(&v, r, i[0], "keep");
    enable(&v, s, false);
    undo(&v, r);
    assert_eq!(position(&v, s), 0);
}

fn steps(v: &Vault) -> i64 {
    v.read(DbFile::Workspace, |c| {
        Ok(
            c.query_row("SELECT count(*) FROM local_idea_review_steps", [], |r| {
                r.get(0)
            })?,
        )
    })
    .unwrap()
}

#[test]
fn replaying_rating_and_undo_moves_cursor_once() {
    // Nghiệm thu P-M26 ca 8.
    let (_d, v, s, i) = setup(2);
    let r = start(&v, s);
    let op = OpId::new();
    for _ in 0..2 {
        ready(rate_card(&v, op, r, i[0], "keep", NOW).unwrap())
    }
    assert_eq!(position(&v, s), 1);
    assert_eq!(steps(&v), 1);
    let op = OpId::new();
    for _ in 0..2 {
        undo_review(&v, op, r, false, NOW).unwrap()
    }
    assert_eq!(position(&v, s), 0);
}

#[test]
fn captures_5475_ids_and_advances_100_cards() {
    // Nghiệm thu P-M26 ca 10, không áp ngưỡng.
    let (_d, v, s, _) = setup(0);
    v.write(DbFile::Workspace, |tx| {
        for _ in 0..5475 {
            let id = Uuid::new_v4();
            crate::foundation::n1_vault::object_registry::create_object(
                tx,
                id,
                "idea",
                Some(s),
                NOW,
            )?;
            tx.execute("INSERT INTO ideas(idea_id, title, created_utc_ms, updated_utc_ms) VALUES(?1,'A',100,100)", [id.as_bytes()])?;
        }
        Ok(())
    })
    .unwrap();
    let t = Instant::now();
    let r = start(&v, s);
    let first = t.elapsed();
    let t = Instant::now();
    let mut reads = Duration::ZERO;
    for _ in 0..100 {
        let start_read = Instant::now();
        let id = card(&v, r).unwrap();
        reads += start_read.elapsed();
        rate(&v, r, id, "skip")
    }
    eprintln!(
        "start {first:?}, 100 reads {reads:?}, with skip {:?}",
        t.elapsed()
    );
    assert_eq!(position(&v, s), 100);
    assert_eq!(open_review(&v, s).unwrap().unwrap().total, 5475)
}

#[test]
fn keeps_completed_session_open_for_undo() {
    // Nghiệm thu P-M26 ca 11.
    let (_d, v, s, i) = setup(1);
    let r = start(&v, s);
    rate(&v, r, i[0], "later");
    let end = card(&v, r);
    assert_eq!(position(&v, s), 1);
    undo(&v, r);
    assert_eq!(end, None);
    assert_eq!(card(&v, r), Some(i[0]));
    assert_eq!(position(&v, s), 0)
}

#[test]
fn forced_undo_of_purged_idea_only_rewinds() {
    // Nghiệm thu P-M26 ca 12.
    let (_d, v, s, i) = setup(1);
    let r = start(&v, s);
    rate(&v, r, i[0], "archive");
    purge(&v, i[0]);
    assert_eq!(
        undo_review(&v, OpId::new(), r, false, NOW)
            .unwrap_err()
            .code,
        "notfound.object"
    );
    let before = open_review(&v, s).unwrap();
    undo_review(&v, OpId::new(), r, true, NOW).unwrap();
    assert_eq!(before.unwrap().position, 1);
    assert_eq!(position(&v, s), 0);
    assert_eq!(card(&v, r), None)
}

#[test]
fn step_failure_rolls_back_archive_and_cursor() {
    // Nghiệm thu P-M26 ca 13. Chỉ ngắt sau khi cả hai đối tượng đã đổi.
    let (_d, v, s, i) = setup(1);
    let r = start(&v, s);
    v.write(DbFile::Workspace, |tx| {
        tx.execute_batch("CREATE TRIGGER fail_step BEFORE INSERT ON local_idea_review_steps  WHEN (SELECT count(*)
            FROM objects WHERE lifecycle='archived' AND object_id IN(NEW.idea_id,(SELECT body_doc_id
            FROM ideas WHERE idea_id=NEW.idea_id)))=2  BEGIN SELECT RAISE(ABORT,'after archive');
            END;")?;
        Ok(())
    })
    .unwrap();
    let error = rate_card(&v, OpId::new(), r, i[0], "archive", NOW).unwrap_err();
    assert!(error.detail.unwrap().contains("after archive"));
    assert!(!read_idea(&v, i[0]).unwrap().archived);
    assert_eq!(
        v.read(DbFile::Workspace, |c| Ok(c.query_row(
            "SELECT count(*) FROM objects WHERE lifecycle='archived'",
            [],
            |r| r.get::<_, i64>(0)
        )?))
        .unwrap(),
        0
    );
    assert_eq!(steps(&v), 0);
    assert_eq!(card(&v, r), Some(i[0]));
    assert_eq!(position(&v, s), 0)
}

#[test]
fn filters_owned_cards_and_closes_only_requested_session() {
    let (_d, v, library, story) = fixture();
    let s = story.0;
    enable(&v, s, true);
    let shared = create(&v, library, Some("Mai"), BODY);
    share_idea(&v, shared, s, NOW).unwrap();
    let a = create(&v, s, Some("Cành mai"), BODY);
    let old = start(&v, s);
    assert_eq!(open_review(&v, s).unwrap().unwrap().total, 1);
    let tag = create_tag(&v, OpId::new(), s, "Hoa").unwrap().id;
    link_tag(&v, OpId::new(), a, tag, true, NOW).unwrap();
    create(&v, s, Some("Mai"), BODY);
    let other = create(&v, s, Some("Cành đào"), "Hoa đào");
    link_tag(&v, OpId::new(), other, tag, true, NOW).unwrap();
    let index = bind(&v);
    catch_up(&index);
    let op = OpId::new();
    let filter = ReviewFilter {
        tag_id: Some(tag),
        text: Some("mai"),
        ..Default::default()
    };
    let r = ready(begin_review(&v, op, s, filter).unwrap());
    assert_eq!(ready(begin_review(&v, op, s, filter).unwrap()), r);
    assert_eq!(card(&v, r), Some(a));
    assert_eq!(open_review(&v, s).unwrap().unwrap().total, 1);
    assert!(next_card(&v, OpId::new(), old).is_err());
    link_tag(&v, OpId::new(), a, tag, false, NOW).unwrap();
    assert_eq!(card(&v, r), None);
    let op = OpId::new();
    for _ in 0..2 {
        close_review(&v, op, r).unwrap()
    }
    assert!(open_review(&v, s).unwrap().is_none());
}

#[test]
fn detects_replaced_archive_operation() {
    let (_d, v, s, i) = setup(1);
    let r = start(&v, s);
    rate(&v, r, i[0], "archive");
    restore_idea(&v, &archive_op(i[0])).unwrap();
    archive_idea(&v, &archive_op(i[0])).unwrap();
    assert_eq!(
        undo_review(&v, OpId::new(), r, false, NOW)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(position(&v, s), 1);
    undo_review(&v, OpId::new(), r, true, NOW).unwrap();
    assert_eq!(card(&v, r), Some(i[0]));
}

// Điểm hẹn B1 nằm giữa kết quả N5 và giao dịch Workspace trên cùng luồng gọi.
thread_local! {
    static EDIT_AFTER_SEARCH: std::cell::Cell<Option<(Uuid, SearchIndex)>> = const { std::cell::Cell::new(None) };
}

pub(in crate::modules::m01_idea) fn after_search(vault: &Vault) {
    if let Some((id, index)) = EDIT_AFTER_SEARCH.take() {
        replace_body(vault, id, "Mây trắng");
        // N5 đã theo kịp khi vào giao dịch, nhưng kết quả tìm thuộc mốc trước.
        catch_up(&index);
    }
}

fn replace_body(vault: &Vault, id: Uuid, body: &str) {
    let idea = read_idea(vault, id).unwrap();
    edit_idea(
        vault,
        EditIdea {
            op_id: OpId::new(),
            id,
            expected_rev: idea.revision_id.unwrap(),
            expected_title: &idea.title,
            title: Some(&idea.title),
            body,
        },
        &[],
        NOW + 1,
    )
    .unwrap();
}

fn flower_filter() -> ReviewFilter<'static> {
    ReviewFilter {
        text: Some("chau mai"),
        ..Default::default()
    }
}

#[test]
fn keeps_matching_card_until_search_catches_up() {
    // B1. Cùng ý, sửa lần đầu vẫn khớp, lần sau mới thật sự ra khỏi bộ lọc.
    let (_dir, v, s, ids) = setup(1);
    let index = bind(&v);
    catch_up(&index);
    let r = ready(begin_review(&v, OpId::new(), s, flower_filter()).unwrap());
    assert_eq!(card(&v, r), Some(ids[0]));
    for (body, expected) in [("Chậu mai mới", Some(ids[0])), ("Mây trắng", None)] {
        replace_body(&v, ids[0], body);
        assert!(search_status(&v).unwrap().updating);
        let op = OpId::new();
        let pending = next_card(&v, op, r);
        assert_eq!(position(&v, s), 0);
        assert_eq!(steps(&v), 0);
        assert!(matches!(pending.unwrap(), ReviewOutcome::IndexPending));
        catch_up(&index);
        assert_eq!(ready(next_card(&v, op, r).unwrap()).map(|i| i.id), expected);
        assert_eq!(position(&v, s), i64::from(expected.is_none()));
        assert_eq!(
            search_ideas(&v, page(s), "chau mai").unwrap().len(),
            usize::from(expected.is_some())
        );
    }
}

#[test]
fn retains_previous_session_when_start_needs_new_index() {
    let (_dir, v, s, ids) = setup(1);
    let index = bind(&v);
    replace_body(&v, ids[0], "Mây trắng");
    catch_up(&index);
    let first = OpId::new();
    let old = ready(begin_review(&v, first, s, ReviewFilter::default()).unwrap());
    rate(&v, old, ids[0], "skip");
    replace_body(&v, ids[0], "Chậu mai mới");
    let second = OpId::new();
    let pending = begin_review(&v, second, s, flower_filter());
    assert_eq!(open_review(&v, s).unwrap().unwrap().id, old);
    assert_eq!(
        ready(begin_review(&v, first, s, ReviewFilter::default()).unwrap()),
        old
    );
    assert_eq!(position(&v, s), 1);
    assert_eq!(steps(&v), 1);
    assert!(matches!(pending.unwrap(), ReviewOutcome::IndexPending));
    catch_up(&index);
    let new = ready(begin_review(&v, second, s, flower_filter()).unwrap());
    assert_eq!(card(&v, new), Some(ids[0]));
}

#[test]
fn postpones_rating_without_changing_history() {
    let (_dir, v, s, ids) = setup(2);
    let index = bind(&v);
    catch_up(&index);
    let r = ready(begin_review(&v, OpId::new(), s, flower_filter()).unwrap());
    rate(&v, r, ids[0], "skip");
    replace_body(&v, ids[1], "Chậu mai mới");
    let op = OpId::new();
    let pending = rate_card(&v, op, r, ids[1], "keep", NOW + 2);
    assert_eq!(position(&v, s), 1);
    assert_eq!(steps(&v), 1);
    assert_eq!(read_idea(&v, ids[1]).unwrap().lifecycle_code, "new");
    assert!(matches!(pending.unwrap(), ReviewOutcome::IndexPending));
    catch_up(&index);
    ready(rate_card(&v, op, r, ids[1], "keep", NOW + 2).unwrap());
    assert_eq!(position(&v, s), 2);
    assert_eq!(steps(&v), 2);
}

#[test]
fn rejects_start_if_source_changes_after_search() {
    let (_dir, v, s, ids) = setup(1);
    let index = bind(&v);
    catch_up(&index);
    let op = OpId::new();
    EDIT_AFTER_SEARCH.set(Some((ids[0], index)));
    let pending = begin_review(&v, op, s, flower_filter());
    assert_eq!(read_idea(&v, ids[0]).unwrap().body, "Mây trắng");
    assert!(open_review(&v, s).unwrap().is_none());
    assert!(matches!(pending.unwrap(), ReviewOutcome::IndexPending));
    assert!(!search_status(&v).unwrap().updating);
    let r = ready(begin_review(&v, op, s, flower_filter()).unwrap());
    assert_eq!(open_review(&v, s).unwrap().unwrap().total, 0);
    assert_eq!(card(&v, r), None);
}

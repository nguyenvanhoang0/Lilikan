//! Nghiệm thu P-E52: lượt đang dở đọc trong một ảnh chụp, không ghi vị trí.
use super::*;

fn view(v: &Vault, s: Uuid) -> ReviewView {
    view_review(v, s).unwrap().unwrap()
}

fn step(v: &Vault, s: Uuid) -> ReviewStep {
    view(v, s).last_step.unwrap()
}

fn shown(view: &ReviewView) -> Option<Uuid> {
    match &view.card {
        ReviewOutcome::Ready(idea) => idea.as_ref().map(|i| i.id),
        ReviewOutcome::IndexPending => panic!("unexpected pending search index"),
    }
}

fn reopen_read_only(dir: &TempDir, v: Vault) -> Vault {
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO vault_capabilities (capability_key, owner_part, format_version,
                need_to_write, first_app_version, added_utc_ms)
             VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    drop(v);
    let v = open(dir);
    assert!(v.is_read_only());
    v
}

#[test]
fn reads_nothing_when_no_session_is_open() {
    let (_d, v, s, _) = setup(1);
    assert!(view_review(&v, s).unwrap().is_none());
}

#[test]
fn read_only_vault_shows_the_waiting_card_and_step() {
    let (d, v, s, i) = setup(3);
    let r = start(&v, s);
    rate(&v, r, i[0], "keep");
    let v = reopen_read_only(&d, v);
    let read = view(&v, s);
    assert_eq!(shown(&read), Some(i[1]));
    assert_eq!((read.session.position, read.session.total), (1, 3));
    assert_eq!(read.rated_count, 1);
    assert_eq!(read.last_step.unwrap().returns_to.as_deref(), Some("new"));
    let error = next_card(&v, OpId::new(), r).err().unwrap();
    assert_eq!(error.code, "vault.read_only");
}

#[test]
fn read_only_vault_reports_a_stale_search_index_with_the_stored_position() {
    let (d, v, s, ids) = setup(3);
    let index = bind(&v);
    catch_up(&index);
    let r = ready(begin_review(&v, OpId::new(), s, flower_filter()).unwrap());
    rate(&v, r, ids[0], "skip");
    // Thẻ 2 ra khỏi vòng đời nên vị trí đang lưu (1) khác vị trí thẻ có thể hiện (2).
    set_idea_lifecycle(&v, OpId::new(), ids[1], "keep", NOW).unwrap();
    replace_body(&v, ids[2], "Mây trắng");
    drop(index);
    let v = reopen_read_only(&d, v);
    let read = view(&v, s);
    assert!(matches!(read.card, ReviewOutcome::IndexPending));
    assert_eq!((read.session.position, read.session.total), (1, 3));
    assert_eq!(read.last_step.unwrap().action, "skip");
    let error = next_card(&v, OpId::new(), r).err().unwrap();
    assert_eq!(error.code, "vault.read_only");
}

#[test]
fn stale_search_index_without_candidates_is_the_end() {
    // Cùng luật với next_card: không còn ứng viên thì không cần chờ chỉ mục.
    let (_d, v, s, ids) = setup(1);
    let index = bind(&v);
    catch_up(&index);
    let r = ready(begin_review(&v, OpId::new(), s, flower_filter()).unwrap());
    rate(&v, r, ids[0], "keep");
    assert!(search_status(&v).unwrap().updating);
    let read = view(&v, s);
    assert_eq!(shown(&read), None);
    assert_eq!(read.session.position, 1);
}

#[test]
fn edit_between_search_and_snapshot_is_not_shown_as_a_match() {
    let (_d, v, s, ids) = setup(1);
    let index = bind(&v);
    catch_up(&index);
    ready(begin_review(&v, OpId::new(), s, flower_filter()).unwrap());
    EDIT_AFTER_SEARCH.set(Some((ids[0], index)));
    assert!(matches!(view(&v, s).card, ReviewOutcome::IndexPending));
    let read = view(&v, s);
    assert_eq!(shown(&read), None);
    assert_eq!(read.session.position, 1);
}

#[test]
fn position_follows_the_card_past_filtered_ideas_without_writing() {
    let (_d, v, s, i) = setup(3);
    let r = start(&v, s);
    set_idea_lifecycle(&v, OpId::new(), i[0], "later", NOW).unwrap();
    let read = view(&v, s);
    assert_eq!(shown(&read), Some(i[1]));
    assert_eq!(read.session.position, 1);
    assert_eq!(position(&v, s), 0);
    // Tới thẻ kế báo cùng con số với lượt đọc.
    let card = next_card(&v, OpId::new(), r).unwrap();
    assert_eq!(card_position(&v, r, &card).unwrap(), (1, 3));
    for id in &i[1..] {
        set_idea_lifecycle(&v, OpId::new(), *id, "later", NOW).unwrap();
    }
    let read = view(&v, s);
    assert_eq!(shown(&read), None);
    assert_eq!(read.session.position, 3);
    assert_eq!(position(&v, s), 1);
    let card = next_card(&v, OpId::new(), r).unwrap();
    assert_eq!(card_position(&v, r, &card).unwrap(), (3, 3));
}

#[test]
fn skip_and_lost_idea_return_to_nothing() {
    let (_d, v, s, i) = setup(2);
    let r = start(&v, s);
    assert!(view(&v, s).last_step.is_none());
    rate(&v, r, i[0], "skip");
    let skipped = step(&v, s);
    assert_eq!((skipped.idea_id, skipped.action.as_str()), (i[0], "skip"));
    assert_eq!(skipped.title.as_deref(), Some("A"));
    assert_eq!(skipped.returns_to, None);
    rate(&v, r, i[1], "archive");
    purge(&v, i[1]);
    let lost = step(&v, s);
    assert_eq!((lost.idea_id, lost.action.as_str()), (i[1], "archive"));
    assert_eq!((lost.title, lost.returns_to), (None, None));
}

#[test]
fn returns_to_names_what_a_forced_undo_does() {
    // Đổi ở nơi khác giữa lượt chấm và hoàn tác, ép hoàn tác rồi so với điều đã báo.
    type Change = fn(&Vault, Uuid);
    let nothing: Change = |_, _| {};
    let restored_then_kept: Change = |v, id| {
        restore_idea(v, &archive_op(id)).unwrap();
        set_idea_lifecycle(v, OpId::new(), id, "keep", NOW).unwrap();
    };
    let deferred: Change = |v, id| {
        set_idea_lifecycle(v, OpId::new(), id, "later", NOW).unwrap();
    };
    let archived: Change = |v, id| archive_idea(v, &archive_op(id)).unwrap();
    for (action, change, expected) in [
        ("keep", nothing, "new"),
        ("keep", deferred, "new"),
        ("later", archived, "new"),
        ("archive", nothing, "new"),
        ("archive", restored_then_kept, "keep"),
    ] {
        let (_d, v, s, i) = setup(1);
        let r = start(&v, s);
        rate(&v, r, i[0], action);
        change(&v, i[0]);
        let told = step(&v, s).returns_to;
        assert_eq!(told.as_deref(), Some(expected), "{action}");
        undo_review(&v, OpId::new(), r, true, NOW).unwrap();
        let idea = read_idea(&v, i[0]).unwrap();
        assert_eq!(told, Some(idea.lifecycle_code), "{action}");
        assert!(!idea.archived, "{action}");
        assert!(view(&v, s).last_step.is_none());
    }
}

#[test]
fn view_and_undo_work_after_review_is_turned_off() {
    let (_d, v, s, i) = setup(2);
    let r = start(&v, s);
    rate(&v, r, i[0], "later");
    enable(&v, s, false);
    assert_eq!(step(&v, s).returns_to.as_deref(), Some("new"));
    undo(&v, r);
    let read = view(&v, s);
    assert_eq!(shown(&read), Some(i[0]));
    assert_eq!((read.session.position, read.rated_count), (0, 0));
    // Hết bước thì không còn gì để hoàn tác.
    assert!(read.last_step.is_none());
    let error = undo_review(&v, OpId::new(), r, false, NOW).unwrap_err();
    assert_eq!(error.code, "conflict.state");
}

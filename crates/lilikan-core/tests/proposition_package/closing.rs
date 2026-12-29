//! Trạng thái đóng.
use super::fixture::*;

fn state(c: &Case, i: Ids, id: Uuid) -> Option<ClosingState> {
    c.write(|tx| closing_state(tx, &TimelineReadProvider, i.ctx, id))
}

/// Đóng «Ai đốt ghe» ở cảnh của Chương 5, «chìa khóa» đóng kiểu cũ, không có chỗ.
fn closed() -> Case {
    let c = Case::new();
    c.close(c.id.fire, 2);
    set_closed(&c.v, c.id.ctx, c.id.key, true).unwrap();
    let ClosingRecord::Placed(record) = state(&c, c.id, c.id.fire).unwrap().record else {
        panic!("not placed");
    };
    assert_eq!(record.final_answers, [c.id.luc_answer].into());
    c
}

fn undo_closing(c: &Case, i: Ids) {
    for id in [i.fire, i.key] {
        let seen = state(c, i, id).map(|s| s.record);
        assert!(seen.is_some());
        restore_closing(&c.v, &TimelineReadProvider, i.ctx, id, None, seen).unwrap();
        assert_eq!(state(c, i, id), None);
    }
}

// Nghiệm thu P-M86: ca 22.
#[test]
fn closings_survive_restore_and_import_and_can_be_undone() {
    let c = closed();
    let i = c.id;
    let expected = [i.fire, i.key].map(|id| state(&c, i, id));
    let restored = c.twin();
    let imported = c.twin();
    for id in [i.fire, i.key] {
        reopen_proposition(&imported.v, i.ctx, id).unwrap();
    }
    let decisions = [(i.fire, TakeIncoming), (i.key, TakeIncoming)];
    imported.import(&c.package(), &decisions).unwrap();
    for other in [restored, imported] {
        assert_eq!(other.state(), c.state());
        assert_eq!([i.fire, i.key].map(|id| state(&other, i, id)), expected);
        undo_closing(&other, i);
    }
}

// Nghiệm thu P-M86: ca 22.
#[test]
fn copied_closing_points_at_the_copied_scene_and_can_be_undone() {
    let c = closed();
    let story = c.copy_story();
    assert_eq!(c.labeled(story), c.labeled(c.id.story));
    let source = c.rows(Some(c.id.ctx));
    undo_closing(&c, c.copied(story));
    assert_eq!(c.rows(Some(c.id.ctx)), source);
}

// Nghiệm thu P-M86: ca 23.
#[test]
fn taking_the_package_replaces_the_whole_closing() {
    let open = Case::new();
    let closed = open.twin();
    let i = open.id;
    closed.close(i.fire, 2);
    let (open_package, closed_package) = (open.package(), closed.package());
    let expected = closed.state();

    closed
        .import(&open_package, &[(i.fire, TakeIncoming)])
        .unwrap();
    assert!(!closed.get(i.fire).closed);
    assert_eq!(
        closed.one::<i64>("SELECT count(*) FROM prop_closings", &[]),
        0
    );
    assert_eq!(closed.state(), open.state());

    open.import(&closed_package, &[(i.fire, TakeIncoming)])
        .unwrap();
    assert_eq!(open.state(), expected);
    assert!(state(&open, i, i.fire).unwrap().reopen.is_empty());
}

// Nghiệm thu P-M86: ca 24. Ghi thẳng bảng để hai bên chỉ khác đúng một cột.
#[test]
fn closings_that_differ_in_one_column_are_reported() {
    let c = closed();
    let i = c.id;
    let package = c.package();
    assert!(c.twin().differing(&package).is_empty());
    let scene = bytes(i.scene[1]);
    let changes: [(&str, &dyn rusqlite::ToSql); 5] = [
        ("scene_id", &scene),
        ("chapter_id", &i.ch[1].to_bytes()),
        ("kind_code", &"irrelevant"),
        ("final_answers", &"[]"),
        ("closed_utc_ms", &99),
    ];
    for (column, value) in changes {
        let other = c.twin();
        other.sql(&format!("UPDATE prop_closings SET {column}=?1"), &[value]);
        assert_eq!(other.differing(&package), [i.fire], "{column}");
    }
}

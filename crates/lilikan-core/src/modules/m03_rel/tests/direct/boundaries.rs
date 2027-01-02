//! P-M42 · Hồi quy vòng 1 về thứ tự Chương và biên phút thế giới.
use super::*;

#[test]
fn rejects_reversed_chapters_on_create() {
    let f = ready();
    assert_issue(
        f.invalid(&f.edge(MASTER, 0, 1, vec![f.span(40, 3)])),
        "spans",
        "invalid",
    );
}

#[test]
fn rejects_reversed_chapters_on_replacement() {
    let f = ready();
    let id = f.add(&f.edge(MASTER, 0, 1, vec![f.span(3, 40)])).unwrap();
    assert_issue(
        f.reject("input.invalid", || {
            replace_spans(&f.vault, f.context, id, &[f.span(3, 40), f.span(40, 3)])
        }),
        "spans",
        "invalid",
    );
}

#[test]
fn single_chapter_counts_on_create_and_replacement() {
    let f = ready();
    let id = f.add(&f.edge(BOSS, 0, 1, vec![f.span(3, 3)])).unwrap();
    let other = f.add(&f.edge(BOSS, 2, 1, vec![f.span(4, 4)])).unwrap();
    assert_issue(
        f.invalid(&f.edge(BOSS, 3, 1, vec![f.span(2, 3)])),
        "type_id",
        "max_count_exceeded",
    );
    assert_issue(
        f.reject("input.invalid", || {
            replace_spans(&f.vault, f.context, other, &[f.span(3, 3)])
        }),
        "type_id",
        "max_count_exceeded",
    );
    replace_spans(&f.vault, f.context, id, &[f.span(2, 2)]).unwrap();
    replace_spans(&f.vault, f.context, other, &[f.span(3, 3)]).unwrap();
    assert_issue(
        f.invalid(&f.edge(BOSS, 3, 1, vec![f.span(3, 4)])),
        "type_id",
        "max_count_exceeded",
    );
}

#[test]
fn missing_position_does_not_prove_reverse_order() {
    let f = ready();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM chapter_placements WHERE context_id=?1 AND chapter_id=?2",
                params![f.context.as_bytes(), f.chapters[3].as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let id = f.add(&f.edge(MASTER, 0, 1, vec![f.span(40, 3)])).unwrap();
    replace_spans(&f.vault, f.context, id, &[f.span(4, 3)]).unwrap();
    f.add(&f.edge(MASTER, 2, 1, vec![f.span(4, 5)])).unwrap();
}

#[test]
fn zero_boundaries_remove_before_adding() {
    let f = ready();
    f.vault.write(DbFile::Workspace,|tx|{
        tx.execute("UPDATE feature_overrides SET enabled=1 WHERE feature_key='tl.world' AND target_id=?1",[f.scope.as_bytes()])?;
        Ok(())
    }).unwrap();
    let world = |start, end| Span {
        id: Uuid::new_v4(),
        period: Period::Between {
            start: Bound::World(start),
            end: Bound::World(end),
        },
        note: None,
        end_reason: None,
    };
    f.add(&f.edge(BOSS, 0, 1, vec![world(-10., 0.)])).unwrap();
    let id = f.add(&f.edge(BOSS, 2, 1, vec![world(0., 10.)])).unwrap();
    replace_spans(&f.vault, f.context, id, &[world(1., 10.)]).unwrap();
    assert_issue(
        f.reject("input.invalid", || {
            replace_spans(&f.vault, f.context, id, &[world(-1., 10.)])
        }),
        "type_id",
        "max_count_exceeded",
    );
    replace_spans(&f.vault, f.context, id, &[world(-0.0, 10.)]).unwrap();
}

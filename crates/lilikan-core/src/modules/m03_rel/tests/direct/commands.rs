//! Nghiệm thu P-E36 ở lõi: số câu SQL của `rel_list` và `rel_removed_list`.
use super::ranks::Line;
use super::*;
use crate::{
    common::id::ContextId,
    contracts::profile_merge::ProfileMergeLog,
    modules::m03_rel::commands::{RelListReq, RelRemovedListReq, rel_list, rel_removed_list},
};
use rusqlite::trace::TraceEventCodes;
use std::cell::Cell;

thread_local! {
    static STATEMENTS: Cell<usize> = const { Cell::new(0) };
}

struct NoMerges;
impl ProfileMergeLog for NoMerges {
    fn merge_ids(&self, _: &Transaction<'_>, _: Uuid) -> Result<Vec<Uuid>, AppError> {
        Ok(vec![])
    }
}

/// Số quan hệ đọc được và số câu SQL. Cổng Wiki của bộ thử không chạy SQL, nên mọi câu là của M3.
fn counted(f: &Fixture, read: impl FnOnce() -> usize) -> (usize, usize) {
    let trace = |on: bool| {
        f.vault
            .read_transaction(DbFile::Workspace, |tx| {
                let hook: Option<fn(rusqlite::trace::TraceEvent<'_>)> =
                    on.then_some(|_| STATEMENTS.set(STATEMENTS.get() + 1));
                tx.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, hook);
                Ok(())
            })
            .unwrap()
    };
    trace(true);
    STATEMENTS.set(0);
    let seen = read();
    let count = STATEMENTS.get();
    trace(false);
    (seen, count)
}

#[test]
fn statement_count_does_not_grow_with_relations() {
    let f = Fixture::new();
    f.seed();
    let line = Line(Uuid::nil(), [Uuid::nil(); 2]);
    let [first, second] = [MASTER, "thích"].map(|name| f.ty(name));
    let hanh = f.wiki.0[0];
    let grow = |from: usize, to: usize| {
        f.vault
            .write(DbFile::Workspace, |tx| {
                for i in from..to {
                    let (id, other) = (Uuid::new_v4(), Uuid::new_v4());
                    create_object(tx, other, "wiki_profile", Some(f.scope), 1)?;
                    create_object(tx, id, "rel_relation", Some(f.scope), 1)?;
                    let kind = if i % 2 == 0 { first } else { second };
                    tx.execute(
                        "INSERT INTO rel_relations(context_id,relation_id,type_id,source_id,
                         source_kind,target_id,target_kind,created_utc_ms)
                         VALUES(?1,?2,?3,?4,'wiki_profile',?5,'wiki_profile',?6)",
                        params![
                            f.context.as_bytes(),
                            id.as_bytes(),
                            kind.as_bytes(),
                            other.as_bytes(),
                            hanh.as_bytes(),
                            i as i64
                        ],
                    )?;
                }
                Ok(())
            })
            .unwrap();
    };
    let list = || {
        let req = RelListReq {
            context_id: ContextId(f.context),
            profile_ids: vec![hanh],
        };
        let mut res = rel_list(&f.vault, &f.wiki, &line, req).unwrap();
        let rows = res.groups.remove(0).relations;
        // Từ hai sư phụ cùng lúc trở lên thì mọi cạnh sư phụ đều được nhắc.
        let mentors = rows.iter().filter(|r| r.type_id == first).count();
        let reminded = rows.iter().filter(|r| r.overlapping).count();
        assert_eq!(reminded, mentors);
        rows.len()
    };
    grow(0, 4);
    let (few, base) = counted(&f, list);
    grow(4, 500);
    let (many, full) = counted(&f, list);
    assert_eq!((few, many), (4, 500));
    assert_eq!(base, full);

    let removed = || {
        let req = RelRemovedListReq {
            context_id: ContextId(f.context),
            profile_id: hanh,
        };
        let res = rel_removed_list(&f.vault, &f.wiki, &NoMerges, req).unwrap();
        res.relations.len()
    };
    let ids: Vec<Uuid> = list_relations(&f.vault, f.context, hanh)
        .unwrap()
        .into_iter()
        .map(|(_, r)| r.id)
        .take(40)
        .collect();
    let drop = |id: &Uuid| {
        remove_relation(&f.vault, f.context, OpId::new(), *id, &[], 5).unwrap();
    };
    ids[..2].iter().for_each(drop);
    let (few, base) = counted(&f, removed);
    ids[2..].iter().for_each(drop);
    let (many, full) = counted(&f, removed);
    assert_eq!((few, many), (2, 40));
    assert_eq!(base, full);
}

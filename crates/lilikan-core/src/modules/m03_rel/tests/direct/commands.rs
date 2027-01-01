//! Nghiệm thu P-E36 ở lõi: số câu SQL của `rel_list` và `rel_removed_list`.
use super::ranks::{Line, flag};
use super::*;
use crate::{
    common::id::ContextId, contracts::profile_merge::ProfileMergeLog, modules::m03_rel::commands::*,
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

// Nghiệm thu P-E62: số câu SQL của các lệnh đọc không tăng theo số lần giữ hay số hàng đã học.
#[test]
fn statement_count_does_not_grow_with_progress() {
    let f = Fixture::new();
    let line = Line(Uuid::nil(), [Uuid::nil(); 2]);
    let hanh = f.wiki.0[0];
    let context_id = ContextId(f.context);
    let (system_id, tree_id) = f
        .vault
        .write(DbFile::Workspace, |tx| {
            for key in ["wiki.prof", "wiki.stat"] {
                flag(tx, &f, key, true);
            }
            let ranks = Ranks::new(tx, &f.wiki, &line);
            let system =
                ranks.create_rank_system(OpId::new(), f.scope, "Cảnh giới", "character", 1)?;
            let level = RankInput {
                rank_id: Uuid::new_v4().to_string(),
                name: "Trúc Cơ".into(),
            };
            ranks.set_ranks(system, &[level])?;
            let skills = Skills::new(tx, &f.wiki, &line);
            let tree = skills.create_skill_tree(OpId::new(), f.scope, "Kiếm thuật", 1)?;
            skills.upsert_skill(tree, &Uuid::new_v4().to_string(), "Kiếm khí", None, 0)?;
            Ok((system, tree))
        })
        .unwrap();
    // Cảnh không có trong mạch kể: hàng vẫn phải hiện trong lịch sử.
    let grow = |from: usize, to: usize| {
        f.vault
            .write(DbFile::Workspace, |tx| {
                for _ in from..to {
                    let scene = Uuid::new_v4();
                    create_object(tx, scene, "tl_scene", Some(f.scope), 1)?;
                    for sql in [
                        "INSERT INTO rel_rank_holdings(holding_id,context_id,system_id,rank_id,
                         holder_id,holder_kind,from_mode,from_scene_id)
                         SELECT ?1,?2,system_id,rank_id,?3,'wiki_profile','scene',?4 FROM rel_ranks",
                        "INSERT INTO rel_skill_learned(learn_id,context_id,tree_id,node_id,
                         learner_id,learner_kind,from_mode,from_scene_id,lost)
                         SELECT ?1,?2,tree_id,node_id,?3,'wiki_profile','scene',?4,0
                         FROM rel_skill_nodes",
                    ] {
                        let key = Uuid::new_v4();
                        let ids = [key, f.context, hanh, scene].map(|id| *id.as_bytes());
                        tx.execute(sql, params![ids[0], ids[1], ids[2], ids[3]])?;
                    }
                }
                Ok(())
            })
            .unwrap();
    };
    let unit = RelBound::from(Bound::Chapter(f.chapters[0]));
    let read = || {
        let holder_id = hanh;
        let learner_id = hanh;
        let req = RelRankHistoryGetReq {
            context_id,
            holder_id,
        };
        let held = rel_rank_history_get(&f.vault, &f.wiki, &line, req).unwrap();
        let req = RelRankAtGetReq {
            context_id,
            system_id,
            holder_id,
            unit: unit.clone(),
        };
        let at = rel_rank_at_get(&f.vault, &f.wiki, &line, req).unwrap();
        assert!(at.uncertain);
        let req = RelRankHoldersGetReq {
            context_id,
            system_id,
            unit: unit.clone(),
        };
        rel_rank_holders_get(&f.vault, &f.wiki, &line, req).unwrap();
        let req = RelSkillHistoryGetReq {
            context_id,
            tree_id,
            learner_id,
        };
        let learned = rel_skill_history_get(&f.vault, &f.wiki, &line, req).unwrap();
        let req = RelSkillAtGetReq {
            context_id,
            tree_id,
            learner_id,
            unit: unit.clone(),
        };
        rel_skill_at_get(&f.vault, &f.wiki, &line, req).unwrap();
        assert_eq!(held.holdings.len(), learned.records.len());
        held.holdings.len()
    };
    grow(0, 4);
    let (few, base) = counted(&f, read);
    grow(4, 400);
    let (many, full) = counted(&f, read);
    assert_eq!((few, many), (4, 400));
    assert_eq!(base, full);
}

//! Nghiệm thu P-G78: 8. Số đo ghi ở Bàn giao; chạy bằng `--ignored --nocapture`.
use super::*;
use crate::{
    common::id::ContextId,
    modules::m03_rel::commands::{
        RelFamilyGetReq, RelKinshipGetReq, rel_family_get, rel_kinship_get,
    },
};
use std::{collections::VecDeque, time::Instant};

/// Dòng họ 5.000 quan hệ: mỗi cặp ba con, con nào cũng có vợ chồng, một phần ba đã ly hôn.
/// Trả một người ở đời thứ tư.
fn clan(g: &Family) -> Uuid {
    let [parent, spouse] = ["cha/mẹ của", "vợ chồng"].map(|name| g.f.ty(name));
    let context = g.f.context;
    g.f.vault
        .write(DbFile::Workspace, |tx| {
            let person = |_| {
                let id = Uuid::new_v4();
                create_object(tx, id, "wiki_profile", Some(g.f.scope), 1).map(|_| id)
            };
            let mut count = 0;
            let mut link = |kind: Uuid, a: Uuid, b: Uuid| {
                count += 1;
                let id = Uuid::new_v4();
                create_object(tx, id, "rel_relation", Some(g.f.scope), 1)?;
                tx.execute(
                    "INSERT INTO rel_relations(context_id,relation_id,type_id,source_id,
                     source_kind,target_id,target_kind,created_utc_ms)
                     VALUES(?,?,?,?,'wiki_profile',?,'wiki_profile',1)",
                    params![
                        context.as_bytes(),
                        id.as_bytes(),
                        kind.as_bytes(),
                        a.as_bytes(),
                        b.as_bytes()
                    ],
                )?;
                if kind == spouse && count % 9 == 0 {
                    tx.execute(
                        "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode,
                         end_chapter_id) VALUES(?1,?2,?1,'unknown','chapter',?3)",
                        params![
                            id.as_bytes(),
                            context.as_bytes(),
                            g.f.chapters[9].as_bytes()
                        ],
                    )?;
                }
                Ok::<_, AppError>(count)
            };
            let first = [person(())?, person(())?];
            link(spouse, first[0], first[1])?;
            let mut couples = VecDeque::from([(0, first)]);
            let mut ego = first[0];
            while let Some((generation, [a, b])) = couples.pop_front() {
                for _ in 0..3 {
                    let pair = [person(())?, person(())?];
                    link(parent, a, pair[0])?;
                    link(parent, b, pair[0])?;
                    if link(spouse, pair[0], pair[1])? >= 5000 {
                        return Ok(ego);
                    }
                    if generation == 2 {
                        ego = pair[0];
                    }
                    couples.push_back((generation + 1, pair));
                }
            }
            Ok(ego)
        })
        .unwrap()
}

#[test]
#[ignore = "5000 relations, timing only"]
fn five_thousand_relations() {
    let g = Family::new();
    let profile_id = clan(&g);
    let (context_id, chapter_id) = (ContextId(g.f.context), Some(ChapterId(g.f.chapters[19])));
    let median = |read: &dyn Fn() -> usize| {
        let seen = read();
        let mut times: Vec<_> = (0..15)
            .map(|_| {
                let start = Instant::now();
                assert_eq!(read(), seen);
                start.elapsed()
            })
            .collect();
        times.sort();
        (seen, times[7])
    };
    let family = median(&|| {
        let req = RelFamilyGetReq {
            context_id,
            profile_id,
            chapter_id,
        };
        rel_family_get(&g.f.vault, &g, &g.line, req)
            .unwrap()
            .members
            .len()
    });
    let kinship = median(&|| {
        let req = RelKinshipGetReq {
            context_id,
            profile_id,
            chapter_id,
        };
        rel_kinship_get(&g.f.vault, &g, &g.line, req)
            .unwrap()
            .kin
            .len()
    });
    eprintln!("family: {family:?}, kinship: {kinship:?}");
}

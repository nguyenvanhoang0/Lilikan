//! Nghiệm thu P-G89 ca 7: mở cây gia đình đọc mạch kể một lần cho cả vai, cây và điều còn thiếu.
use super::*;
use crate::{
    common::id::ContextId,
    contracts::timeline::v1::*,
    modules::m03_rel::commands::{RelFamilyGetReq, rel_family_get},
};
use std::{cell::Cell, time::Instant};

struct Counted<'a>(&'a Line, Cell<usize>);
impl TimelineProvider<Transaction<'_>> for Counted<'_> {
    fn narrative_units(
        &self,
        tx: &Transaction,
        q: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        self.1.set(self.1.get() + 1);
        self.0.narrative_units(tx, q)
    }
    fn scene_get(&self, _: &Transaction, _: SceneGetRequest) -> Result<SceneGetResult, AppError> {
        unreachable!()
    }
    fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>, AppError> {
        unreachable!()
    }
}

// Hồi quy, xanh trên mã cũ: P-G78 đã gom ba phép tính về `family_view`.
#[test]
fn opening_a_tree_reads_the_narrative_once() {
    let g = Family::example();
    g.f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &g.f, "tl.lin", true);
            Ok(())
        })
        .unwrap();
    let line = Counted(&g.line, Cell::new(0));
    let chapter_id = Some(ChapterId(g.f.chapters[9]));
    let req = RelFamilyGetReq {
        context_id: ContextId(g.f.context),
        profile_id: g.ids[0],
        chapter_id,
    };
    let seen = rel_family_get(&g.f.vault, &g, &line, req).unwrap();
    assert_eq!(line.1.get(), 1);
    assert_eq!(seen.members.len(), 6);

    let (context, ego) = (g.f.context, g.ids[0]);
    let (tree, gaps) =
        g.f.vault
            .write(DbFile::Workspace, |tx| {
                let tree = family_tree(tx, &g, &g.line, context, ego, chapter_id)?;
                Ok((
                    tree,
                    kinship_gaps(tx, &g, &g.line, context, ego, chapter_id)?,
                ))
            })
            .unwrap();
    let members: Vec<_> = seen.members.iter().map(|m| m.profile.profile_id).collect();
    let expected: Vec<_> = tree.nodes.iter().map(|n| n.profile_id).collect();
    assert_eq!(members, expected);
    let missing = |list: &[crate::modules::m03_rel::commands::RelProfile]| {
        list.iter().map(|p| p.profile_id).collect::<Vec<_>>()
    };
    assert_eq!(missing(&seen.missing_gender), gaps.gender);
    assert_eq!(missing(&seen.missing_seniority), gaps.seniority);
}

// Số đo của ca 7, ghi ở Bàn giao; chạy bằng `--ignored --nocapture`.
#[test]
#[ignore = "3000 chapters, timing only"]
fn three_thousand_chapters() {
    let g = Family::example();
    let (context, scope) = (g.f.context, g.f.scope);
    g.f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &g.f, "tl.lin", true);
            for i in g.f.chapters.len()..3000 {
                let id = Uuid::new_v4();
                create_object(tx, id, "chapter", Some(scope), 1)?;
                tx.execute(
                    "INSERT INTO chapters(chapter_id,story_id,title,created_utc_ms)
                     VALUES(?1,?2,'Test',1)",
                    params![id.as_bytes(), scope.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO chapter_placements(context_id,chapter_id,story_id,sort_key)
                     VALUES(?1,?2,?3,?4)",
                    params![
                        context.as_bytes(),
                        id.as_bytes(),
                        scope.as_bytes(),
                        format!("z{i:05}")
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let (ego, at) = (g.ids[0], Some(ChapterId(g.f.chapters[9])));
    let median = |read: &dyn Fn(&Transaction)| {
        let mut times: Vec<_> = (0..15)
            .map(|_| {
                g.f.vault
                    .read_transaction(DbFile::Workspace, |tx| {
                        let start = Instant::now();
                        read(tx);
                        Ok(start.elapsed())
                    })
                    .unwrap()
            })
            .collect();
        times.sort();
        times[7]
    };
    let once = median(&|tx| {
        family_view(tx, &g, &g.line, context, ego, at).unwrap();
    });
    let thrice = median(&|tx| {
        kinship(tx, &g, &g.line, context, ego, at, |_, _| None).unwrap();
        family_tree(tx, &g, &g.line, context, ego, at).unwrap();
        kinship_gaps(tx, &g, &g.line, context, ego, at).unwrap();
    });
    eprintln!("3000 chapters: one read {once:?}, three reads {thrice:?}");
}

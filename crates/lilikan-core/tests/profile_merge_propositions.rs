//! Nghiệm thu P-M65: gộp hồ sơ qua M2 thật, đọc lại bằng API của M6 và ảnh chụp bảng.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use lilikan_core::{
    common::{error::AppError, id::*},
    contracts::profile_merge::{ReviewItem, ReviewKind},
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            storage::{DbFile, Vault},
        },
        n2_library::*,
        n6_framework::configuration::*,
    },
    modules::{
        m02_wiki::{WikiReadProvider, lifecycle::*, profile::*},
        m04_tl::TimelineReadProvider,
        m06_prop::*,
    },
};
use rusqlite::{params, types::Value as Cell};
use serde_json::Value;
use uuid::Uuid;

/// Thứ tự hồ sơ trong `Case::p`.
const FERRYMAN: usize = 0;
const LUC: usize = 1;
const HANH: usize = 2;

fn propositions(ids: &[Uuid]) -> Vec<ReviewItem> {
    let kind = ReviewKind::Proposition;
    ids.iter().map(|&id| ReviewItem { kind, id }).collect()
}

struct Dir(std::path::PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Case {
    v: Vault,
    dir: Dir,
    story: StoryId,
    ctx: ContextId,
    p: [Uuid; 3],
    chapter: ChapterId,
}

/// Mọi hàng của năm bảng M6, xếp ổn định.
type Snapshot = Vec<(&'static str, Vec<Vec<Cell>>)>;

impl Case {
    fn new() -> Self {
        let dir = Dir(std::env::temp_dir().join(Uuid::new_v4().to_string()));
        template::seed(&dir.0);
        let v = Vault::open(&dir.0).unwrap();
        let story = lib_story_create(&v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let ctx = lib_story_get(&v, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        let chapter = lib_chapter_create(
            &v,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: story,
                context_id: Some(ctx),
                volume_id: None,
            },
            1,
        )
        .unwrap()
        .chapter_id;
        let mut f = Self {
            v,
            dir,
            story,
            ctx,
            p: [Uuid::nil(); 3],
            chapter,
        };
        for key in ["wiki.prof", "wiki.prop", "tl.lin"] {
            f.feature(key, true);
        }
        f.p = ["Ông lái đò", "Lão Lục", "Hạnh"].map(|title| {
            create_profile(
                &f.v,
                &NewProfile {
                    op_id: OpId::new(),
                    scope_id: story.0,
                    title,
                    type_codes: &["character"],
                },
                1,
            )
            .unwrap()
        });
        f
    }

    fn feature(&self, key: &str, on: bool) {
        cfg_module_set(
            &self.v,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(self.story),
                change: ModuleChange::Feature {
                    feature_key: key.into(),
                    enabled: on.into(),
                },
            },
            2,
        )
        .unwrap();
    }

    fn reopen(self) -> Self {
        drop(self.v);
        Self {
            v: Vault::open(&self.dir.0).unwrap(),
            ..self
        }
    }

    fn proposition(&self, question: &str, participants: &[(usize, &str)]) -> Uuid {
        create_proposition(
            &self.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            &CreateProposition {
                op_id: OpId::new(),
                context_id: self.ctx,
                question: question.into(),
                note: String::new(),
                answers: vec!["Không ai cả".into()],
                participants: participants
                    .iter()
                    .map(|&(who, role)| (self.p[who], role.into()))
                    .collect(),
                start: NarrativePlace::Chapter(self.chapter),
            },
            3,
        )
        .unwrap()
    }

    fn answer(&self, id: Uuid, who: usize) -> Uuid {
        add_profile_answer(
            &self.v,
            &WikiReadProvider,
            self.ctx,
            id,
            OpId::new(),
            self.p[who],
            4,
        )
        .unwrap()
    }

    fn content(
        &self,
        id: Uuid,
        kind: TurnKind,
        from: &[usize],
        to: &[(usize, Option<Reaction>)],
    ) -> TurnContent {
        TurnContent {
            kind,
            sort: Some(1),
            from: from
                .iter()
                .map(|&who| TurnSubject::Profile(self.p[who]))
                .collect(),
            to: to
                .iter()
                .map(|&(who, reaction)| Recipient {
                    subject: TurnSubject::Profile(self.p[who]),
                    reaction,
                })
                .collect(),
            answer: Some(SpokenAnswer {
                answer_id: self.read(id).answers[0].id,
                negated: false,
            }),
            implication: None,
            quote: String::new(),
            place: NarrativePlace::Chapter(self.chapter),
        }
    }

    fn turn(&self, id: Uuid, content: &TurnContent) -> Uuid {
        create_turn(
            &self.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            self.ctx,
            id,
            OpId::new(),
            content,
        )
        .unwrap()
    }

    fn say(&self, id: Uuid, from: usize, to: &[(usize, Reaction)]) -> Uuid {
        let to: Vec<_> = to.iter().map(|&(who, r)| (who, Some(r))).collect();
        self.turn(id, &self.content(id, TurnKind::Say, &[from], &to))
    }

    fn edit(&self, id: Uuid, turn: Uuid, content: &TurnContent) {
        update_turn(
            &self.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            self.ctx,
            id,
            turn,
            content,
            4,
        )
        .unwrap();
    }

    fn read(&self, id: Uuid) -> Proposition {
        self.v
            .write(DbFile::Workspace, |tx| {
                get_proposition(tx, &TimelineReadProvider, self.ctx, id)
            })
            .unwrap()
    }

    fn heard(&self, id: Uuid) -> Turn {
        self.v
            .write(DbFile::Workspace, |tx| {
                list_turns(tx, &TimelineReadProvider, self.ctx, id)
            })
            .unwrap()
            .remove(0)
    }

    /// M6 chưa có lệnh ghim nên bộ thử ghi thẳng bảng của nó.
    fn pin(&self, id: Uuid, who: usize, sort: i64) {
        self.sql(
            "INSERT INTO prop_pins VALUES (?1, ?2, ?3, 'wiki_profile', ?4)",
            params![
                self.ctx.to_bytes(),
                id.as_bytes(),
                self.p[who].as_bytes(),
                sort
            ],
        );
    }

    fn pins(&self, id: Uuid) -> Vec<(Uuid, i64)> {
        self.v
            .read(DbFile::Workspace, |c| {
                Ok(c.prepare(
                    "SELECT profile_id, sort FROM prop_pins WHERE proposition_id=? ORDER BY sort",
                )?
                .query_map([id.as_bytes()], |r| {
                    Ok((Uuid::from_bytes(r.get(0)?), r.get(1)?))
                })?
                .collect::<Result<_, _>>()?)
            })
            .unwrap()
    }

    fn sql(&self, sql: &str, args: impl rusqlite::Params) {
        self.v
            .write(DbFile::Workspace, |tx| {
                assert_ne!(tx.execute(sql, args)?, 0);
                Ok(())
            })
            .unwrap();
    }

    fn snapshot(&self) -> Snapshot {
        self.tables([
            "prop_propositions",
            "prop_participants",
            "prop_answers",
            "prop_turn_people",
            "prop_pins",
        ])
    }

    fn tables<const N: usize>(&self, tables: [&'static str; N]) -> Snapshot {
        tables
            .map(|table| {
                let mut rows = self
                    .v
                    .read(DbFile::Workspace, |c| {
                        let mut stmt = c.prepare(&format!("SELECT * FROM {table}"))?;
                        let width = stmt.column_count();
                        Ok(stmt
                            .query_map([], |r| {
                                (0..width).map(|i| r.get(i)).collect::<Result<Vec<_>, _>>()
                            })?
                            .collect::<Result<Vec<_>, _>>()?)
                    })
                    .unwrap();
                rows.sort_by_key(|row| format!("{row:?}"));
                (table, rows)
            })
            .into()
    }

    fn merge(&self, from: usize, into: usize) -> MergeOutcome {
        merge_profiles_with_hooks(
            &self.v,
            OpId::new(),
            self.p[from],
            self.p[into],
            5,
            &[&PropositionMerge],
        )
        .unwrap()
    }

    fn undo(&self, id: Uuid) -> Result<(), AppError> {
        undo_merge_with_hooks(&self.v, id, 6, &[&PropositionMerge])
    }

    /// Hoàn tác bị từ chối thì không bảng nào của M6 đổi.
    fn refuses_undo(&self, id: Uuid) {
        let before = self.snapshot();
        assert_eq!(self.undo(id).unwrap_err().code, "conflict.state");
        assert_eq!(self.snapshot(), before);
    }

    fn parts(&self, id: Uuid) -> Value {
        let raw: String = self
            .v
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT moved_links FROM wiki_merges WHERE merge_id=?",
                    [id.as_bytes()],
                    |r| r.get(0),
                )?)
            })
            .unwrap();
        serde_json::from_str::<Value>(&raw).unwrap()["parts"].clone()
    }

    /// Không bảng nào của M6 còn trỏ hồ sơ đã gộp.
    fn assert_gone(&self, who: usize) {
        for (table, rows) in self.snapshot() {
            let id = Cell::Blob(self.p[who].as_bytes().to_vec());
            assert!(!rows.iter().any(|row| row.contains(&id)), "{table}");
        }
    }

    fn believer(&self, who: usize, reaction: Reaction) -> Recipient {
        Recipient {
            subject: TurnSubject::Profile(self.p[who]),
            reaction: Some(reaction),
        }
    }
}

use Reaction::{Believe, Doubt};

// Nghiệm thu P-M65: 1
#[test]
fn moves_all_three_places_and_back_across_reopen() {
    let f = Case::new();
    let id = f.proposition("Ai lấy lá thư?", &[(FERRYMAN, "knower")]);
    let answer = f.answer(id, FERRYMAN);
    f.say(id, HANH, &[(FERRYMAN, Doubt)]);
    let before = f.snapshot();
    let f = f.reopen();
    let merged = f.merge(FERRYMAN, LUC);
    assert!(merged.needs_review.is_empty());
    let f = f.reopen();
    let read = f.read(id);
    assert_eq!(read.question, "Ai lấy lá thư?");
    assert_eq!(read.participants, [(f.p[LUC], "knower".into())]);
    let moved = read.answers.iter().find(|a| a.id == answer).unwrap();
    assert_eq!(
        (moved.profile, moved.text.as_str()),
        (Some(f.p[LUC]), "Ông lái đò")
    );
    assert_eq!(f.heard(id).to, [f.believer(LUC, Doubt)]);
    f.assert_gone(FERRYMAN);
    f.undo(merged.merge_id).unwrap();
    assert_eq!(f.reopen().snapshot(), before);
}

// Nghiệm thu P-M65: 2
#[test]
fn shared_role_keeps_one_row() {
    let f = Case::new();
    let id = f.proposition(
        "Ai biết?",
        &[(FERRYMAN, "knower"), (LUC, "knower"), (FERRYMAN, "witness")],
    );
    let before = f.snapshot();
    let merged = f.merge(FERRYMAN, LUC);
    assert_eq!(
        f.read(id).participants,
        [(f.p[LUC], "knower".into()), (f.p[LUC], "witness".into())]
    );
    assert!(merged.needs_review.is_empty());
    f.undo(merged.merge_id).unwrap();
    assert_eq!(f.snapshot(), before);
}

// Nghiệm thu P-M65: 3, 4. Một bên trống cũng là khác nên cần đối chiếu.
#[test]
fn shared_turn_keeps_destination_reaction() {
    for (source, destination, review) in [
        (Some(Believe), Some(Doubt), true),
        (Some(Believe), Some(Believe), false),
        (Some(Believe), None, true),
        (None, Some(Believe), true),
        (None, None, false),
    ] {
        let f = Case::new();
        let id = f.proposition("Ai nghe?", &[]);
        f.turn(
            id,
            &f.content(
                id,
                TurnKind::Propaganda,
                &[HANH],
                &[(FERRYMAN, source), (LUC, destination)],
            ),
        );
        let before = f.snapshot();
        let merged = f.merge(FERRYMAN, LUC);
        assert_eq!(
            f.heard(id).to,
            [Recipient {
                subject: TurnSubject::Profile(f.p[LUC]),
                reaction: destination,
            }]
        );
        let expected = if review { propositions(&[id]) } else { vec![] };
        assert_eq!(merged.needs_review, expected, "{source:?} {destination:?}");
        f.undo(merged.merge_id).unwrap();
        assert_eq!(f.snapshot(), before);
    }
}

// Nghiệm thu P-M65: 5
#[test]
fn speaker_and_listener_both_stay() {
    let f = Case::new();
    let id = f.proposition("Ai nói với ai?", &[]);
    f.say(id, FERRYMAN, &[(LUC, Believe)]);
    let before = f.snapshot();
    let merged = f.merge(FERRYMAN, LUC);
    let turn = f.heard(id);
    assert_eq!(turn.from, [TurnSubject::Profile(f.p[LUC])]);
    assert_eq!(turn.to, [f.believer(LUC, Believe)]);
    assert!(merged.needs_review.is_empty());
    f.undo(merged.merge_id).unwrap();
    assert_eq!(f.snapshot(), before);
}

// Nghiệm thu P-M65: 6. Lượt cùng mệnh đề cũng cần đối chiếu, ID chỉ xuất hiện một lần.
#[test]
fn both_answers_stay_and_need_review_once() {
    let f = Case::new();
    let mut ids: Vec<_> = (0..4)
        .map(|n| {
            let id = f.proposition(&format!("Ai lấy {n}?"), &[]);
            let answer = f.answer(id, FERRYMAN);
            f.answer(id, LUC);
            revise_answer(&f.v, f.ctx, id, answer, "Người lái đò", 5).unwrap();
            set_final(&f.v, f.ctx, id, answer, true).unwrap();
            f.say(id, HANH, &[(FERRYMAN, Believe), (LUC, Doubt)]);
            id
        })
        .collect();
    let before = f.snapshot();
    let merged = f.merge(FERRYMAN, LUC);
    f.assert_gone(FERRYMAN);
    let read = f.read(ids[0]);
    let from_profile: Vec<_> = read
        .answers
        .iter()
        .filter(|a| a.profile.is_some())
        .collect();
    assert_eq!(from_profile.len(), 2);
    assert!(from_profile.iter().all(|a| a.profile == Some(f.p[LUC])));
    assert_eq!(from_profile.iter().filter(|a| a.is_final).count(), 1);
    ids.sort();
    assert_eq!(merged.needs_review, propositions(&ids));
    f.undo(merged.merge_id).unwrap();
    assert_eq!(f.snapshot(), before);
}

// Nghiệm thu P-M65: 7, 8. Mệnh đề đã đóng và công tắc Timeline tắt cũng không lọc.
#[test]
fn moves_everything_regardless_of_state() {
    let mut f = Case::new();
    let archived = f.proposition("Lưu trữ?", &[(FERRYMAN, "asker")]);
    f.answer(archived, FERRYMAN);
    set_archived(
        &f.v,
        &TimelineReadProvider,
        f.ctx,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: archived,
            reason: None,
            now: 4,
        },
        true,
    )
    .unwrap();
    let closed = f.proposition("Đã đóng?", &[(FERRYMAN, "subject")]);
    set_closed(&f.v, f.ctx, closed, true).unwrap();
    let hidden = f.proposition("Lượt tắt?", &[]);
    let turn = f.say(hidden, HANH, &[(FERRYMAN, Believe)]);
    set_turn_hidden(&f.v, f.ctx, hidden, turn, true, 4).unwrap();
    let main = f.ctx;
    f.ctx = ContextId::new();
    f.sql(
        "INSERT INTO objects(object_id, kind, owner_part, owner_scope_id, created_utc_ms,
                 updated_utc_ms)
             SELECT ?1, kind, owner_part, owner_scope_id, 0, 0 FROM objects WHERE object_id=?2",
        params![f.ctx.to_bytes(), main.to_bytes()],
    );
    f.sql(
        "INSERT INTO contexts(context_id, scope_id, parent_context_id, context_kind,
                 created_utc_ms)
             VALUES(?, ?, ?, 'branch', 0)",
        params![f.ctx.to_bytes(), f.story.to_bytes(), main.to_bytes()],
    );
    let branch = Uuid::new_v4();
    f.v.write(DbFile::Workspace, |tx| {
        lilikan_core::foundation::n1_vault::object_registry::create_object(
            tx,
            branch,
            "prop_proposition",
            Some(f.story.0),
            1,
        )
    })
    .unwrap();
    f.sql(
        "INSERT INTO prop_propositions(context_id, proposition_id, question, start_chapter_id,
                 created_utc_ms)
             VALUES(?, ?, 'Ở nhánh?', ?, 1)",
        params![f.ctx.to_bytes(), branch.as_bytes(), f.chapter.to_bytes()],
    );
    f.sql(
        "INSERT INTO prop_participants VALUES(?, ?, ?, 'wiki_profile', 'knower')",
        params![
            f.ctx.to_bytes(),
            branch.as_bytes(),
            f.p[FERRYMAN].as_bytes()
        ],
    );
    f.feature("wiki.prop", false);
    f.feature("tl.lin", false);
    let before = f.snapshot();
    let merged = f.merge(FERRYMAN, LUC);
    f.assert_gone(FERRYMAN);
    assert!(merged.needs_review.is_empty());
    f.undo(merged.merge_id).unwrap();
    assert_eq!(f.snapshot(), before);
}

// Nghiệm thu P-M65: 9. Bỏ người, đổi vai hay đổi phản ứng đều cản, sửa trả về y hệt thì không.
#[test]
fn changed_turn_person_blocks_undo() {
    let f = Case::new();
    let id = f.proposition("Ai tin?", &[]);
    let turn = f.say(id, HANH, &[(FERRYMAN, Believe)]);
    let before = f.snapshot();
    let merged = f.merge(FERRYMAN, LUC).merge_id;
    let say = |from: usize, to| f.content(id, TurnKind::Say, &[from], &[to]);
    for changed in [
        say(HANH, (LUC, Some(Doubt))),
        say(HANH, (HANH, Some(Believe))),
        say(LUC, (HANH, Some(Believe))),
    ] {
        f.edit(id, turn, &changed);
        f.refuses_undo(merged);
    }
    f.edit(id, turn, &say(HANH, (LUC, Some(Believe))));
    f.undo(merged).unwrap();
    assert_eq!(f.snapshot(), before);
}

// Nghiệm thu P-M65: 9 ở vai và ghim, cả hàng đã chuyển lẫn hàng của đích được giữ vì trùng.
#[test]
fn changed_role_or_pin_blocks_undo() {
    for shared in [false, true] {
        for change in [
            "UPDATE prop_participants SET role_code='asker' WHERE subject_id=?",
            "DELETE FROM prop_participants WHERE subject_id=?",
            "DELETE FROM prop_pins WHERE profile_id=?",
        ] {
            let f = Case::new();
            let id = f.proposition("Ai biết?", &[(FERRYMAN, "knower")]);
            f.pin(id, FERRYMAN, 1);
            if shared {
                f.sql(
                    "INSERT INTO prop_participants VALUES(?, ?, ?, 'wiki_profile', 'knower')",
                    params![f.ctx.to_bytes(), id.as_bytes(), f.p[LUC].as_bytes()],
                );
                f.pin(id, LUC, 2);
            }
            let merged = f.merge(FERRYMAN, LUC).merge_id;
            f.sql(change, [f.p[LUC].as_bytes()]);
            f.refuses_undo(merged);
        }
    }
}

// Nghiệm thu P-M65: 10, hồi quy với hàng mới. Vai có trước vẫn phải trở về.
#[test]
fn rows_added_after_merge_stay() {
    let f = Case::new();
    let old = f.proposition("Trước?", &[(FERRYMAN, "knower")]);
    let merged = f.merge(FERRYMAN, LUC).merge_id;
    let new = f.proposition("Sau?", &[(LUC, "knower")]);
    let answer = f.answer(old, LUC);
    f.undo(merged).unwrap();
    assert_eq!(f.read(new).participants, [(f.p[LUC], "knower".into())]);
    let read = f.read(old);
    assert_eq!(read.participants, [(f.p[FERRYMAN], "knower".into())]);
    let added = read.answers.iter().find(|a| a.id == answer).unwrap();
    assert_eq!(added.profile, Some(f.p[LUC]));
}

// Nghiệm thu P-M65: 11, hồi quy, xanh trên mã cũ.
#[test]
fn unrelated_profile_writes_no_part() {
    let f = Case::new();
    f.proposition("Ai?", &[(LUC, "knower")]);
    let before = f.snapshot();
    let merged = f.merge(FERRYMAN, LUC).merge_id;
    assert!(f.parts(merged).get("m06_prop").is_none());
    f.undo(merged).unwrap();
    assert_eq!(f.snapshot(), before);
}

// Nghiệm thu P-M65: 12. Cả hàng chuyển lẫn hàng trùng ở từng bước.
#[test]
fn chained_merges_undo_step_by_step() {
    let f = Case::new();
    let shared = f.proposition(
        "Cả ba?",
        &[(FERRYMAN, "knower"), (LUC, "knower"), (HANH, "knower")],
    );
    f.say(shared, HANH, &[(FERRYMAN, Believe), (LUC, Doubt)]);
    let single = f.proposition("Một người?", &[(FERRYMAN, "witness")]);
    let answer = f.answer(single, FERRYMAN);
    let before = f.snapshot();
    let first = f.merge(FERRYMAN, LUC).merge_id;
    let middle = f.snapshot();
    let second = f.merge(LUC, HANH).merge_id;
    f.assert_gone(FERRYMAN);
    f.assert_gone(LUC);
    let read = f.read(single);
    assert_eq!(read.participants, [(f.p[HANH], "witness".into())]);
    let moved = read.answers.iter().find(|a| a.id == answer).unwrap();
    assert_eq!(moved.profile, Some(f.p[HANH]));
    f.undo(second).unwrap();
    assert_eq!(f.snapshot(), middle);
    f.undo(first).unwrap();
    assert_eq!(f.snapshot(), before);
}

// Nghiệm thu P-M65: 13. Cờ cuối đổi sau khi gộp cũng không cản.
#[test]
fn revised_answer_returns_with_new_text() {
    let f = Case::new();
    let id = f.proposition("Ai lấy?", &[]);
    let answer = f.answer(id, FERRYMAN);
    let merged = f.merge(FERRYMAN, LUC).merge_id;
    assert_eq!(
        answer_rows(&f, answer),
        [(1, f.p[LUC], "Ông lái đò".into())]
    );
    revise_answer(&f.v, f.ctx, id, answer, "Người chèo đò", 7).unwrap();
    set_final(&f.v, f.ctx, id, answer, true).unwrap();
    f.undo(merged).unwrap();
    assert_eq!(
        answer_rows(&f, answer),
        [
            (1, f.p[FERRYMAN], "Ông lái đò".into()),
            (2, f.p[FERRYMAN], "Người chèo đò".into())
        ]
    );
    let read = f.read(id);
    assert!(
        read.answers
            .iter()
            .find(|a| a.id == answer)
            .unwrap()
            .is_final
    );
}

fn answer_rows(f: &Case, answer: Uuid) -> Vec<(i64, Uuid, String)> {
    f.v.read(DbFile::Workspace, |c| {
        Ok(c.prepare(
            "SELECT answer_version, answer_profile_id, answer_text
             FROM prop_answers
             WHERE answer_id=? ORDER BY answer_version",
        )?
        .query_map([answer.as_bytes()], |r| {
            Ok((r.get(0)?, Uuid::from_bytes(r.get(1)?), r.get(2)?))
        })?
        .collect::<Result<_, _>>()?)
    })
    .unwrap()
}

// Nghiệm thu P-M65: 13. Một phiên bản đã trỏ hồ sơ khác thì không trả một phần.
#[test]
fn answer_with_another_profile_blocks_undo() {
    let f = Case::new();
    let id = f.proposition("Ai lấy?", &[]);
    let answer = f.answer(id, FERRYMAN);
    let merged = f.merge(FERRYMAN, LUC).merge_id;
    revise_answer(&f.v, f.ctx, id, answer, "Người chèo đò", 7).unwrap();
    f.sql(
        "UPDATE prop_answers SET answer_profile_id=? WHERE answer_id=? AND answer_version=2",
        params![f.p[HANH].as_bytes(), answer.as_bytes()],
    );
    f.refuses_undo(merged);
}

// Nghiệm thu P-M65: 14
#[test]
fn turn_that_now_forbids_reactions_blocks_undo() {
    let f = Case::new();
    let id = f.proposition("Ai tin?", &[]);
    let turn = f.say(id, HANH, &[(FERRYMAN, Believe), (LUC, Doubt)]);
    let merged = f.merge(FERRYMAN, LUC).merge_id;
    f.edit(
        id,
        turn,
        &f.content(id, TurnKind::Pretend, &[HANH], &[(LUC, None)]),
    );
    f.refuses_undo(merged);
}

// Nghiệm thu P-M65: 14, ca kề. Hàng của đích không đổi nhưng phản ứng cũ trái loại lượt mới.
#[test]
fn restored_reaction_must_fit_the_turn_kind() {
    for (source, destination, kind) in [
        (Some(Believe), None, TurnKind::Pretend),
        (None, Some(Believe), TurnKind::Say),
    ] {
        let f = Case::new();
        let id = f.proposition("Ai tin?", &[]);
        let turn = f.turn(
            id,
            &f.content(
                id,
                TurnKind::Propaganda,
                &[HANH],
                &[(FERRYMAN, source), (LUC, destination)],
            ),
        );
        let merged = f.merge(FERRYMAN, LUC).merge_id;
        f.edit(
            id,
            turn,
            &f.content(id, kind, &[HANH], &[(LUC, destination)]),
        );
        f.refuses_undo(merged);
    }
}

// Nghiệm thu P-M65: 15
#[test]
fn pins_follow_the_profile() {
    let f = Case::new();
    let both = f.proposition("Cả hai ghim?", &[]);
    let one = f.proposition("Một ghim?", &[]);
    f.pin(both, FERRYMAN, 1);
    f.pin(both, LUC, 2);
    f.pin(one, FERRYMAN, 3);
    let before = f.snapshot();
    let merged = f.merge(FERRYMAN, LUC);
    assert_eq!(f.pins(both), [(f.p[LUC], 2)]);
    assert_eq!(f.pins(one), [(f.p[LUC], 3)]);
    assert!(merged.needs_review.is_empty());
    f.undo(merged.merge_id).unwrap();
    assert_eq!(f.snapshot(), before);
}

impl Case {
    fn merge_state(&self) -> Snapshot {
        let mut state = self.snapshot();
        state.extend(self.tables([
            "wiki_merges",
            "wiki_redirects",
            "wiki_attribute_refs",
            "core_events",
        ]));
        state
    }

    fn blocked_by(&self, first: Uuid, last: Uuid) {
        let before = self.merge_state();
        let error = self.undo(first).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(error.detail, Some(last.to_string()));
        assert_eq!(self.merge_state(), before);
    }
}

// Nghiệm thu P-M83: 1. Hàng vai trùng phải còn cho tới khi gỡ lượt sau.
#[test]
fn shared_role_requires_latest_merge_first() {
    let f = Case::new();
    f.proposition("Ai biết?", &[(FERRYMAN, "knower"), (LUC, "knower")]);
    let before = f.snapshot();
    let first = f.merge(FERRYMAN, HANH).merge_id;
    let middle = f.snapshot();
    let last = f.merge(LUC, HANH).merge_id;
    f.blocked_by(first, last);
    // Không truyền điểm nối để phân biệt với lỗi thiếu điểm nối.
    assert_eq!(
        undo_merge(&f.v, first, 6).unwrap_err().detail,
        Some(last.to_string())
    );
    f.undo(last).unwrap();
    assert_eq!(f.snapshot(), middle);
    f.undo(first).unwrap();
    assert_eq!(f.snapshot(), before);
}

// Nghiệm thu P-M83: 3. Kể cả lượt đã gỡ, giờ sự kiện vẫn theo đồng hồ.
#[test]
fn merge_clock_survives_ties_and_rollback() {
    let f = Case::new();
    let mut times = Vec::new();
    for now in [5, 5, 3, 12] {
        let id = merge_profiles(&f.v, OpId::new(), f.p[LUC], f.p[HANH], now).unwrap();
        let pair: (i64, i64) =
            f.v.read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT merged_utc_ms,
                        (SELECT committed_utc_ms FROM core_events ORDER BY seq DESC LIMIT 1)
                 FROM wiki_merges WHERE merge_id=?1",
                    [id.as_bytes()],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?)
            })
            .unwrap();
        times.push(pair);
        f.undo(id).unwrap();
    }
    assert_eq!(times, [(5, 5), (6, 5), (7, 3), (12, 12)]);
}

// Nghiệm thu P-M83: 4, 6. Hồi quy, xanh trên mã cũ.
#[test]
fn undone_merge_neither_blocks_nor_writes_on_retry() {
    let f = Case::new();
    let first = f.merge(FERRYMAN, HANH).merge_id;
    let second = f.merge(LUC, HANH).merge_id;
    f.undo(second).unwrap();
    f.undo(first).unwrap();
    f.merge(LUC, HANH);
    let before = f.merge_state();
    undo_merge(&f.v, first, 10).unwrap();
    assert_eq!(f.merge_state(), before);
}

// Nghiệm thu P-M83: 5. Hồi quy, xanh trên mã cũ.
#[test]
fn redirected_destination_still_blocks_undo() {
    let f = Case::new();
    let first = f.merge(FERRYMAN, LUC).merge_id;
    f.merge(LUC, HANH);
    f.refuses_undo(first);
}

// Nghiệm thu P-M83: 7. Không có hàng chuyển, cả khi hai mốc cũ bằng nhau.
#[test]
fn empty_merges_follow_clock_then_id() {
    let f = Case::new();
    let first =
        merge_profiles(&f.v, OpId(Uuid::from_u128(2)), f.p[FERRYMAN], f.p[HANH], 5).unwrap();
    let last = merge_profiles(&f.v, OpId(Uuid::from_u128(1)), f.p[LUC], f.p[HANH], 5).unwrap();
    f.blocked_by(first, last);
    f.sql("UPDATE wiki_merges SET merged_utc_ms=5", []);
    f.blocked_by(last, first);
    f.undo(first).unwrap();
    f.undo(last).unwrap();
}

// Nghiệm thu P-M83: 3. Không thể ghi mốc lớn hơn thì giữ nguyên kho.
#[test]
fn exhausted_merge_clock_refuses_another_merge() {
    let f = Case::new();
    f.merge(FERRYMAN, HANH);
    f.sql("UPDATE wiki_merges SET merged_utc_ms=?1", [i64::MAX]);
    let before = f.merge_state();
    let error = merge_profiles(&f.v, OpId::new(), f.p[LUC], f.p[HANH], 6).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(f.merge_state(), before);
}

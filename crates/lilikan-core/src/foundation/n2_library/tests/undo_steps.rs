// Nghiệm thu P-F74 ca 4c: nhiều lượt dời chồng trên một Chương hoàn tác lần lượt thì về đúng khóa thứ tự cũ.
use serde::Deserialize;

use super::{
    chapter_moves::{code, context, titled},
    volume_order::named,
    *,
};

/// Bảng ca chung với cầu mẫu: `sample-undo-steps.test.js` đọc cùng tệp.
#[derive(Deserialize)]
struct Cases {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    volumes: usize,
    before: String,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    /// Các Chương của một lượt dời; rỗng là bước hoàn tác.
    r#move: Option<String>,
    /// Quyển đích đếm từ 1, 0 là ngoài Quyển.
    #[serde(default)]
    to: usize,
    /// Chương đứng ngay sau nhóm, rỗng là cuối mạch.
    next: Option<String>,
    /// Lượt dời cần hoàn tác, đếm từ 0.
    undo: Option<usize>,
    error: Option<String>,
    after: String,
}

struct Shelf<'a> {
    v: &'a Vault,
    s: StoryId,
    volumes: Vec<VolumeId>,
    ids: Vec<(String, ChapterId)>,
}

impl Shelf<'_> {
    fn id(&self, name: &str) -> ChapterId {
        self.ids.iter().find(|(known, _)| known == name).unwrap().1
    }

    fn move_to(&self, names: &str, to: usize, next: Option<&str>) -> OpId {
        let context_id = context(self.v, self.s);
        let stamp = self
            .v
            .read(DbFile::Workspace, |db| narrative_stamp(db, context_id))
            .unwrap();
        let req = LibChaptersMoveReq {
            op_id: OpId::new(),
            story_id: self.s,
            context_id,
            stamp,
            volume: match to {
                0 => MoveVolume::None,
                number => MoveVolume::Existing(self.volumes[number - 1]),
            },
            moves: names
                .split(' ')
                .map(|name| ChapterMove {
                    chapter_id: self.id(name),
                    before_chapter_id: next.map(|name| self.id(name)),
                })
                .collect(),
        };
        let op_id = req.op_id;
        lib_chapters_move(self.v, req, 20, &[], &[]).unwrap();
        op_id
    }

    fn places(&self) -> Vec<(ChapterId, String)> {
        chapters(self.v, self.s, None)
            .into_iter()
            .map(|chapter| (chapter.chapter_id, chapter.sort_key))
            .collect()
    }

    fn shown(&self) -> String {
        let words: Vec<_> = chapters(self.v, self.s, None)
            .iter()
            .map(|chapter| {
                let (name, _) = self
                    .ids
                    .iter()
                    .find(|(_, id)| *id == chapter.chapter_id)
                    .unwrap();
                let volume = self
                    .volumes
                    .iter()
                    .position(|id| Some(*id) == chapter.volume_id);
                volume.map_or_else(|| name.clone(), |at| format!("{name}{}", at + 1))
            })
            .collect();
        words.join(" ")
    }
}

#[test]
fn stacked_moves_undo_to_the_very_same_places() {
    let Cases { cases } = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/tests/fixtures/p-f74/undo-steps.json"
    )))
    .unwrap();
    for case in cases {
        let test = TestVault::new();
        let v = test.vault();
        let s = story(v);
        let mut shelf = Shelf {
            v,
            s,
            volumes: (0..case.volumes)
                .map(|at| named(v, s, &format!("Quyển {at}")))
                .collect(),
            ids: Vec::new(),
        };
        for word in case.before.split(' ') {
            let (name, volume) = word.split_at(1);
            shelf.ids.push((name.into(), titled(v, s, None)));
            if let Ok(number) = volume.parse() {
                shelf.move_to(name, number, None);
            }
        }
        assert_eq!(shelf.shown(), case.before, "{}", case.name);
        let first = shelf.places();
        let mut made = Vec::new();
        for step in &case.steps {
            if let Some(names) = &step.r#move {
                made.push(shelf.move_to(names, step.to, step.next.as_deref()));
            } else {
                let req = LibChaptersMoveUndoReq {
                    op_id: OpId::new(),
                    move_op_id: made[step.undo.unwrap()],
                };
                let result = lib_chapters_move_undo(v, req, 30, &[], &[]);
                match &step.error {
                    Some(wanted) => assert_eq!(code(result), *wanted, "{}", case.name),
                    None => assert!(result.is_ok(), "{}: {result:?}", case.name),
                }
            }
            assert_eq!(shelf.shown(), step.after, "{}", case.name);
            // Về đúng thứ tự cũ thì cũng về đúng khóa cũ, để lượt trước đó còn nhận ra chỗ của mình.
            if step.after == case.before {
                assert_eq!(shelf.places(), first, "{}", case.name);
            }
        }
    }
}

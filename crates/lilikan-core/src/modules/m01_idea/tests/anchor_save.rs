//! Nghiệm thu P-A80: lượt sửa ý báo cho phần sở hữu neo trong cùng giao dịch.

use std::sync::Mutex;

use rusqlite::Transaction;

use super::super::{idea_target, record_idea_changed, root_context};
use super::*;
use crate::foundation::n3_editor::anchor::{
    self, AnchorBinding, AnchorProblem, AnchorRange, AnchorSaveChange, AnchorSaveHook,
    AnchorSaveNotice, Attachment, Boundary,
};

const WIKI: &str = "m02_wiki";
const TIMELINE: &str = "m04_tl";
const FIRST: &str = "Thư cũ.";
const QUOTE: &str = "Sáu giấu thư.";
const TITLE: &str = "Lá thư trong mái chèo";
const RENAMED: &str = "Mái chèo";
const LOST: AnchorSaveChange = AnchorSaveChange::NeedsRelink(AnchorProblem::Lost);

/// Điểm nối giả: ghi lại điều N3 báo; có thể ghi dữ liệu rồi trả lỗi ở lần báo thứ `fail_at`.
struct RecordingHook {
    owner: &'static str,
    targets: Mutex<Vec<DocTarget>>,
    notices: Mutex<Vec<(Uuid, AnchorSaveChange)>>,
    fail_at: Option<(usize, Uuid, Uuid)>,
}

impl RecordingHook {
    fn new(owner: &'static str) -> Self {
        Self {
            owner,
            targets: Mutex::default(),
            notices: Mutex::default(),
            fail_at: None,
        }
    }

    fn notices(&self) -> Vec<(Uuid, AnchorSaveChange)> {
        self.notices.lock().unwrap().clone()
    }

    fn targets(&self) -> Vec<DocTarget> {
        self.targets.lock().unwrap().clone()
    }
}

impl AnchorSaveHook for RecordingHook {
    fn owner_part(&self) -> &'static str {
        self.owner
    }

    fn accepts(&self, _: &Transaction<'_>, target: DocTarget) -> Result<bool, AppError> {
        self.targets.lock().unwrap().push(target);
        Ok(true)
    }

    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        let mut notices = self.notices.lock().unwrap();
        notices.push((notice.anchor_id, notice.change));
        if let Some((count, idea, scope)) = self.fail_at {
            // Ghi trước khi lỗi để ca quay lui thấy được cả phần điểm nối đã ghi.
            record_idea_changed(tx, idea, scope, OpId::new(), notice.now)?;
            if notices.len() == count {
                return Err(AppError::new("conflict.state").with_detail("Injected hook error"));
            }
        }
        Ok(())
    }
}

/// Mọi thứ một lượt sửa ý có thể đổi.
#[derive(Debug, PartialEq)]
struct Stored {
    title: String,
    body: String,
    revision: Option<Uuid>,
    updated: UtcMs,
    revisions: i64,
    bindings: i64,
    events: i64,
}

struct AnchoredIdea {
    _dir: TempDir,
    vault: Vault,
    scope: Uuid,
    id: Uuid,
    target: DocTarget,
}

impl AnchoredIdea {
    fn new(in_library: bool, body: &str) -> Self {
        let (dir, vault, library, story) = fixture();
        let scope = if in_library { library } else { story.0 };
        let id = create(&vault, scope, Some(TITLE), body);
        let target = vault
            .read(DbFile::Workspace, |db| {
                Ok(DocTarget {
                    context_id: root_context(db, scope)?.unwrap(),
                    doc_id: idea_target(db, id)?.doc_id.unwrap(),
                })
            })
            .unwrap();
        Self {
            _dir: dir,
            vault,
            scope,
            id,
            target,
        }
    }

    /// Đặt neo lên lần xuất hiện đầu của `quote`, tính biên theo scalar trong đoạn chứa nó.
    fn anchor(&self, owner: &str, quote: &str) -> Uuid {
        self.vault
            .write(DbFile::Workspace, |tx| {
                let revision = body::read(tx, self.target)?;
                let (paragraph_id, offset) = revision.content["content"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find_map(|paragraph| {
                        let text = paragraph["content"][0]["text"].as_str()?;
                        let id = paragraph["attrs"]["id"].as_str()?;
                        Some((
                            id.to_owned(),
                            text[..text.find(quote)?].chars().count() as i64,
                        ))
                    })
                    .unwrap();
                let boundary = |offset| Boundary {
                    paragraph_id: paragraph_id.clone(),
                    offset,
                };
                let range = AnchorRange {
                    revision_id: revision.revision_id,
                    start: boundary(offset),
                    end: boundary(offset + quote.chars().count() as i64),
                };
                anchor::create(tx, self.target, "test_quote", owner, &range, NOW)
            })
            .unwrap()
    }

    fn binding(&self, anchor: Uuid) -> AnchorBinding {
        self.vault
            .read(DbFile::Workspace, |db| anchor::read_current(db, anchor))
            .unwrap()
            .unwrap()
    }

    fn stored(&self) -> Stored {
        let idea = read_idea(&self.vault, self.id).unwrap();
        self.vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT (SELECT updated_utc_ms FROM ideas WHERE idea_id = ?1),
                            (SELECT count(*) FROM doc_revisions),
                            (SELECT count(*) FROM anchor_revisions),
                            (SELECT count(*) FROM core_events)",
                    [self.id.as_bytes()],
                    |row| {
                        Ok(Stored {
                            title: idea.title,
                            body: idea.body,
                            revision: idea.revision_id,
                            updated: row.get(0)?,
                            revisions: row.get(1)?,
                            bindings: row.get(2)?,
                            events: row.get(3)?,
                        })
                    },
                )?)
            })
            .unwrap()
    }

    fn edit(
        &self,
        op_id: OpId,
        before: &Stored,
        title: &str,
        body: &str,
        hooks: &[&dyn AnchorSaveHook],
    ) -> Result<Uuid, AppError> {
        edit_idea(
            &self.vault,
            EditIdea {
                op_id,
                id: self.id,
                expected_rev: before.revision.unwrap(),
                expected_title: &before.title,
                title: Some(title),
                body,
            },
            hooks,
            NOW + 1,
        )
    }
}

// Ca 1 và 7: chữ có dấu thêm phía trước làm neo dời theo, ở ý của Thư viện và của Truyện.
#[test]
fn moves_the_anchor_with_its_sentence_in_both_scopes() {
    for in_library in [true, false] {
        let f = AnchoredIdea::new(in_library, &format!("{FIRST} {QUOTE}"));
        let anchor = f.anchor(TIMELINE, QUOTE);
        let original = f.binding(anchor);
        assert_eq!(
            (original.range.start.offset, original.range.end.offset),
            (8, 21)
        );
        let hook = RecordingHook::new(TIMELINE);
        let body = format!("Mưa. {FIRST} {QUOTE}");
        let revision = f
            .edit(OpId::new(), &f.stored(), RENAMED, &body, &[&hook])
            .unwrap();

        assert_eq!(hook.targets(), [f.target]);
        assert_eq!(hook.notices(), [(anchor, AnchorSaveChange::Relinked(2))]);
        let moved = f.binding(anchor);
        assert_eq!(moved.binding_no, 2);
        assert_eq!(moved.attachment, Attachment::Relinked);
        assert_eq!(moved.boundary_excerpt.as_deref(), Some(QUOTE));
        assert_eq!(moved.range.revision_id, revision);
        assert_eq!(moved.range.start.offset, 13);
        assert_eq!(moved.range.end.offset, 26);
        assert_eq!(
            moved.range.start.paragraph_id,
            original.range.start.paragraph_id
        );
        let stored = f.stored();
        assert_eq!((stored.title.as_str(), stored.body), (RENAMED, body));
    }
}

// Ca 2: câu có neo mất thì báo mất, lần gắn cũ còn nguyên cho phần sở hữu quyết định.
#[test]
fn reports_loss_when_the_sentence_is_deleted() {
    let f = AnchoredIdea::new(false, &format!("{FIRST} {QUOTE}"));
    let anchor = f.anchor(TIMELINE, QUOTE);
    let original = f.binding(anchor);
    let hook = RecordingHook::new(TIMELINE);
    f.edit(OpId::new(), &f.stored(), TITLE, FIRST, &[&hook])
        .unwrap();
    assert_eq!(hook.notices(), [(anchor, LOST)]);
    assert_eq!(f.binding(anchor), original);
}

// Ca 3: lỗi ở neo thứ hai bỏ cả phần neo thứ nhất đã ghi, nội dung, tiêu đề, sự kiện và giờ sửa.
#[test]
fn a_failing_hook_rolls_back_the_whole_edit() {
    let f = AnchoredIdea::new(false, &format!("{FIRST} {QUOTE}"));
    let anchors = [f.anchor(TIMELINE, FIRST), f.anchor(TIMELINE, QUOTE)];
    let before = f.stored();
    let bindings = anchors.map(|anchor| f.binding(anchor));
    let hook = RecordingHook {
        fail_at: Some((2, f.id, f.scope)),
        ..RecordingHook::new(TIMELINE)
    };
    let body = format!("Mưa. {FIRST} {QUOTE}");
    let op_id = OpId::new();
    let error = f
        .edit(op_id, &before, RENAMED, &body, &[&hook])
        .unwrap_err();
    assert_eq!(
        error,
        AppError::new("conflict.state").with_detail("Injected hook error")
    );
    assert_eq!(hook.notices().len(), 2);
    assert_eq!(f.stored(), before);
    assert_eq!(anchors.map(|anchor| f.binding(anchor)), bindings);

    // Lượt lỗi không để lại dấu nhận nào chặn việc gửi lại cùng thao tác.
    let healthy = RecordingHook::new(TIMELINE);
    f.edit(op_id, &before, RENAMED, &body, &[&healthy]).unwrap();
    assert_eq!(healthy.notices().len(), 2);
}

// Ca 4 (hồi quy, xanh trên mã cũ): gửi lại trả cùng mốc, không dò lần hai.
#[test]
fn replay_does_not_scan_again() {
    let f = AnchoredIdea::new(false, &format!("{FIRST} {QUOTE}"));
    f.anchor(TIMELINE, QUOTE);
    let before = f.stored();
    let op_id = OpId::new();
    let body = format!("Mưa. {FIRST} {QUOTE}");
    let first = f
        .edit(
            op_id,
            &before,
            RENAMED,
            &body,
            &[&RecordingHook::new(TIMELINE)],
        )
        .unwrap();
    let after = f.stored();
    let hook = RecordingHook::new(TIMELINE);
    assert_eq!(
        f.edit(op_id, &before, RENAMED, &body, &[&hook]).unwrap(),
        first
    );
    assert!(hook.targets().is_empty());
    assert!(hook.notices().is_empty());
    assert_eq!(f.stored(), after);
}

// Ca 5 (hồi quy, xanh trên mã cũ): nội dung không đổi thì không dò.
#[test]
fn a_title_only_edit_does_not_scan() {
    let body = format!("{FIRST} {QUOTE}");
    let f = AnchoredIdea::new(false, &body);
    let anchor = f.anchor(TIMELINE, QUOTE);
    let original = f.binding(anchor);
    let hook = RecordingHook::new(TIMELINE);
    f.edit(OpId::new(), &f.stored(), RENAMED, &body, &[&hook])
        .unwrap();
    assert_eq!(f.stored().title, RENAMED);
    assert!(hook.targets().is_empty());
    assert!(hook.notices().is_empty());
    assert_eq!(f.binding(anchor), original);
}

// Ca 6: hai chủ trên cùng ý, mỗi điểm nối chỉ nhận neo của mình.
#[test]
fn each_owner_only_receives_its_own_anchor() {
    let f = AnchoredIdea::new(false, &format!("{FIRST} {QUOTE}"));
    let wiki_anchor = f.anchor(WIKI, FIRST);
    let timeline_anchor = f.anchor(TIMELINE, QUOTE);
    let wiki = RecordingHook::new(WIKI);
    let timeline = RecordingHook::new(TIMELINE);
    // Bỏ câu của Wiki, giữ câu của Timeline: hai chủ phải nhận hai kết quả khác nhau.
    f.edit(OpId::new(), &f.stored(), TITLE, QUOTE, &[&wiki, &timeline])
        .unwrap();
    assert_eq!(wiki.notices(), [(wiki_anchor, LOST)]);
    assert_eq!(
        timeline.notices(),
        [(timeline_anchor, AnchorSaveChange::Relinked(2))]
    );
}

// Ca 9: ý lưu bằng chữ thuần, đoạn mất ID thì báo mất dù câu còn nguyên (ngoài miền tìm lại).
#[test]
fn reports_loss_when_the_paragraph_loses_its_id() {
    for body in [
        format!("Mưa.\nThư rất cũ. {QUOTE}"),
        format!("{FIRST}\n{QUOTE}"),
    ] {
        let f = AnchoredIdea::new(false, &format!("{FIRST} {QUOTE}"));
        let anchor = f.anchor(TIMELINE, QUOTE);
        let original = f.binding(anchor);
        let hook = RecordingHook::new(TIMELINE);
        f.edit(OpId::new(), &f.stored(), TITLE, &body, &[&hook])
            .unwrap();
        assert_eq!(hook.notices(), [(anchor, LOST)], "{body}");
        assert_eq!(f.binding(anchor), original, "{body}");
    }
}

// Ca 10 (hồi quy, xanh trên mã cũ): thêm dòng phía trên giữ ID đoạn, neo không đổi.
#[test]
fn a_new_line_above_keeps_the_anchor() {
    let f = AnchoredIdea::new(false, &format!("{FIRST} {QUOTE}"));
    let anchor = f.anchor(TIMELINE, QUOTE);
    let original = f.binding(anchor);
    let hook = RecordingHook::new(TIMELINE);
    let body = format!("Mưa.\n{FIRST} {QUOTE}");
    f.edit(OpId::new(), &f.stored(), TITLE, &body, &[&hook])
        .unwrap();
    assert_eq!(f.stored().body, body);
    assert!(hook.notices().is_empty());
    assert_eq!(f.binding(anchor), original);
}

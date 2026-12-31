//! Ghi một lượt quyết định của tác giả trong một giao dịch, và lượt hoàn tác của nó.

use std::collections::BTreeSet;

use rusqlite::Transaction;
use uuid::Uuid;

use super::{
    Known,
    marks::{
        ReviewedAt, add_later, chapter_of, is_marked, read_later, read_reviewed, remove_later,
        sync_reviews, write_reviewed,
    },
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    contracts::profile_merge::ProfileMergeHook,
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            storage::{DbFile, Vault},
        },
        n3_editor::DocTarget,
        n4_versions::find_visible_revision,
    },
    modules::m02_wiki::{
        invalid,
        lifecycle::{has_incoming_uses, resolve_profile_in},
        profile::{
            NewProfile, archive_profile_in, emit_profile_changed, insert_profile, read_head,
        },
        text_links::{
            DecideTextLink, DecidedTextLink, LinkDecision, LinkPlace, TextSpan,
            decide_text_link_in, open_story_doc,
        },
    },
};

/// Một mục trong lượt. ID ghi xuống suy từ `op_id` và thứ tự, nên gửi lại phải giữ nguyên thứ tự.
#[derive(Clone, Debug)]
pub enum CandidateItem {
    Confirm {
        place: LinkPlace,
        profile_id: Uuid,
    },
    Reject {
        place: LinkPlace,
    },
    /// Chỉ nhận neo đã có; vùng mới chưa có gì để xóa nên trả `input.invalid`.
    Clear {
        place: LinkPlace,
    },
    /// Để hồ sơ này lại sau trong cả Chương.
    Later {
        profile_id: Uuid,
    },
    /// Hồ sơ mới khai một lần, mọi vùng cùng trỏ tới nó.
    Create {
        title: String,
        type_codes: Vec<String>,
        places: Vec<TextSpan>,
    },
}

/// Trạng thái màn giữ từ trước lượt đang hoàn tác.
#[derive(Clone, Debug, Default)]
pub struct RestoreBefore {
    /// Các hồ sơ đang để sau, đúng như [`DecidedCandidates::later_before`].
    pub later: Vec<Uuid>,
    pub reviewed: Option<ReviewedAt>,
    /// Hồ sơ lượt đó đã tạo, sẽ vào Lưu trữ.
    pub created: Vec<Uuid>,
}

#[derive(Clone, Debug)]
pub struct DecideCandidates {
    pub op_id: OpId,
    pub target: DocTarget,
    pub expected_rev: Uuid,
    pub items: Vec<CandidateItem>,
    /// Có thì đây là lượt hoàn tác: không tự ghi «đã duyệt», không nhận mục để sau hay tạo mới.
    pub restore: Option<RestoreBefore>,
}

/// Kết quả của một mục: `created` chỉ có ở mục tạo hồ sơ, `places` trống ở mục để sau.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DecidedItem {
    pub created: Option<Uuid>,
    pub places: Vec<DecidedTextLink>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecidedCandidates {
    pub items: Vec<DecidedItem>,
    /// Hồ sơ đang để sau và lượt duyệt ngay trước lượt này, để gửi lại khi hoàn tác. Ở lượt gửi
    /// lại, đây là trạng thái sau lượt đầu, nên màn phải giữ từ danh sách đã đọc.
    pub later_before: Vec<Uuid>,
    pub reviewed_before: Option<ReviewedAt>,
    /// Hồ sơ không vào Lưu trữ được vì đã có thứ khác trỏ tới.
    pub kept: Vec<Uuid>,
}

/// Ghi cả lượt hoặc không ghi gì. Mục lỗi đầu tiên trả ngay lỗi của nó.
///
/// Danh sách rỗng là hợp lệ: chỉ ghi Chương đã duyệt. `hooks` là các phần có thể đang trỏ tới hồ sơ
/// mà lượt hoàn tác đưa vào Lưu trữ. Để sau ở Doc không phải bản văn chính của Chương trả
/// `input.invalid`; các lỗi khác như [`decide_text_link_in`].
pub fn decide_candidates(
    vault: &Vault,
    req: &DecideCandidates,
    now: UtcMs,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<DecidedCandidates, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        Turn {
            vault,
            tx,
            req,
            now,
        }
        .run(hooks)
    })
}

struct Turn<'a> {
    vault: &'a Vault,
    tx: &'a Transaction<'a>,
    req: &'a DecideCandidates,
    now: UtcMs,
}

impl Turn<'_> {
    fn run(&self, hooks: &[&dyn ProfileMergeHook]) -> Result<DecidedCandidates, AppError> {
        let Self { tx, req, now, .. } = *self;
        let target = req.target;
        let replayed = self.is_replayed()?;
        // Lượt đã ghi trọn thì không xét lại bản văn: tác giả có thể đã gõ tiếp trước khi gửi lại.
        let story = if replayed {
            None
        } else {
            Some(open_story_doc(tx, target, req.expected_rev)?)
        };
        let chapter = chapter_of(tx, target)?;
        let before = read_later(tx, target)?;
        let mut result = DecidedCandidates {
            items: Vec::with_capacity(req.items.len()),
            later_before: before.iter().map(|mark| mark.stored).collect(),
            reviewed_before: chapter
                .map(|(chapter, _)| read_reviewed(tx, target, chapter))
                .transpose()?
                .flatten(),
            kept: Vec::new(),
        };
        let mut confirmed = BTreeSet::new();
        let mut later = BTreeSet::new();
        for (index, item) in req.items.iter().enumerate() {
            if let CandidateItem::Later { profile_id } = item {
                if req.restore.is_some() || !chapter.is_some_and(|(_, is_main)| is_main) {
                    return Err(invalid("items"));
                }
                later.insert(resolve_profile_in(tx, *profile_id)?);
                result.items.push(DecidedItem::default());
            } else {
                result
                    .items
                    .push(self.apply(index, item, story, &mut confirmed)?);
            }
        }
        let Some(story) = story else {
            return Ok(result);
        };

        if let Some(restore) = &req.restore {
            self.restore(story, chapter.map(|(chapter, _)| chapter), restore)?;
            result.kept = self.archive_created(story, restore, hooks)?;
        } else {
            self.settle_later(story, &confirmed, &later)?;
            if let Some((chapter, _)) = chapter {
                let reviewed = ReviewedAt {
                    revision_id: req.expected_rev,
                    reviewed_at: now,
                };
                write_reviewed(tx, target, chapter, Some(reviewed))?;
            }
        }
        let asked = chapter
            .map(|(chapter, _)| later.iter().map(|profile| (*profile, chapter)).collect())
            .unwrap_or_default();
        sync_reviews(tx, &asked, now)?;
        Ok(result)
    }

    fn id(&self, part: &str) -> Uuid {
        Uuid::new_v5(&self.req.op_id.0, part.as_bytes())
    }

    fn link_id(&self, item: usize, place: usize) -> Uuid {
        self.id(&format!("item:{item}:{place}"))
    }

    fn profile_id(&self, item: usize) -> Uuid {
        self.id(&format!("profile:{item}"))
    }

    /// Cả lượt nằm trong một giao dịch, nên còn một hàng mang ID của lượt là lượt đã ghi trọn.
    fn is_replayed(&self) -> Result<bool, AppError> {
        let mut row = self
            .tx
            .prepare_cached("SELECT 1 FROM wiki_text_links WHERE link_id = ?1")?;
        let mut profile = self
            .tx
            .prepare_cached("SELECT 1 FROM wiki_profiles WHERE profile_id = ?1")?;
        for (index, item) in self.req.items.iter().enumerate() {
            let found = match item {
                CandidateItem::Create { .. } => {
                    profile.exists([self.profile_id(index).as_bytes()])?
                }
                CandidateItem::Confirm { .. } | CandidateItem::Reject { .. } => {
                    row.exists([self.link_id(index, 0).as_bytes()])?
                }
                CandidateItem::Clear { .. } | CandidateItem::Later { .. } => false,
            };
            if found {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn apply(
        &self,
        index: usize,
        item: &CandidateItem,
        story: Option<Uuid>,
        confirmed: &mut BTreeSet<Uuid>,
    ) -> Result<DecidedItem, AppError> {
        let decide = |place: usize, at: &LinkPlace, decision| {
            decide_text_link_in(
                self.tx,
                &DecideTextLink {
                    op_id: OpId(self.link_id(index, place)),
                    target: self.req.target,
                    expected_rev: self.req.expected_rev,
                    place: at.clone(),
                    decision,
                },
                self.now,
            )
        };
        let one = |link| DecidedItem {
            created: None,
            places: vec![link],
        };
        match item {
            CandidateItem::Confirm { place, profile_id } => {
                let profile_id = *profile_id;
                let link = decide(0, place, LinkDecision::Confirm { profile_id })?;
                confirmed.insert(resolve_profile_in(self.tx, profile_id)?);
                Ok(one(link))
            }
            CandidateItem::Reject { place } => Ok(one(decide(0, place, LinkDecision::Reject)?)),
            CandidateItem::Clear { place } => Ok(one(decide(0, place, LinkDecision::Clear)?)),
            CandidateItem::Create {
                title,
                type_codes,
                places,
            } => {
                if self.req.restore.is_some() || places.is_empty() {
                    return Err(invalid("items"));
                }
                let profile_id = self.profile_id(index);
                self.create(story, profile_id, title, type_codes)?;
                let places = places
                    .iter()
                    .enumerate()
                    .map(|(place, span)| {
                        decide(
                            place,
                            &LinkPlace::New(span.clone()),
                            LinkDecision::Confirm { profile_id },
                        )
                    })
                    .collect::<Result<_, _>>()?;
                Ok(DecidedItem {
                    created: Some(profile_id),
                    places,
                })
            }
            // Bên gọi gom riêng để áp sau cùng.
            CandidateItem::Later { .. } => Err(AppError::new("internal.bug")),
        }
    }

    fn create(
        &self,
        story: Option<Uuid>,
        id: Uuid,
        title: &str,
        type_codes: &[String],
    ) -> Result<(), AppError> {
        let known = self
            .tx
            .prepare_cached("SELECT 1 FROM wiki_profiles WHERE profile_id = ?1")?
            .exists([id.as_bytes()])?;
        match (known, story) {
            // Tác giả có thể đã đổi tên hồ sơ trước khi lượt cũ gửi lại, nên chỉ tin ID.
            (true, None) => Ok(()),
            (false, Some(story)) => {
                if title.trim().is_empty() {
                    return Err(invalid("title"));
                }
                let types: Vec<_> = type_codes.iter().map(String::as_str).collect();
                let request = NewProfile {
                    op_id: OpId(id),
                    scope_id: story,
                    title,
                    type_codes: &types,
                };
                insert_profile(self.vault, self.tx, &request, None, self.now)?;
                emit_profile_changed(self.tx, request.op_id, story, id, self.now)
            }
            _ => {
                Err(AppError::new("conflict.state").with_detail("Candidate operation already used"))
            }
        }
    }

    /// Xác nhận gỡ dấu cũ, «Để sau» áp sau cùng, rồi dò lại một lượt để gỡ dấu của hồ sơ không còn
    /// chỗ nào chờ trả lời. Hồ sơ đang ở Lưu trữ không dò được nên giữ dấu đến khi khôi phục.
    fn settle_later(
        &self,
        story: Uuid,
        confirmed: &BTreeSet<Uuid>,
        later: &BTreeSet<Uuid>,
    ) -> Result<(), AppError> {
        let (tx, target) = (self.tx, self.req.target);
        for mark in read_later(tx, target)? {
            if confirmed.contains(&mark.profile) {
                remove_later(tx, target, mark.stored)?;
            }
        }
        let marked = read_later(tx, target)?;
        if marked.is_empty() && later.is_empty() {
            return Ok(());
        }
        let known = Known::read(tx, story)?;
        for profile in later {
            if !known.profiles.contains(profile) {
                return Err(if read_head(tx, *profile)?.archived {
                    AppError::new("notfound.archived")
                } else {
                    invalid("profile_id")
                });
            }
            if !marked.iter().any(|mark| mark.profile == *profile) {
                add_later(tx, target, *profile)?;
            }
        }
        let open = known.undecided(tx, target, self.req.expected_rev)?;
        for mark in read_later(tx, target)? {
            if known.profiles.contains(&mark.profile)
                && !open.iter().any(|place| place.asks_about(mark.profile))
            {
                remove_later(tx, target, mark.stored)?;
            }
        }
        Ok(())
    }

    /// Đặt dấu và lượt duyệt đúng như màn gửi, không dò lại.
    fn restore(
        &self,
        story: Uuid,
        chapter: Option<Uuid>,
        before: &RestoreBefore,
    ) -> Result<(), AppError> {
        let (tx, target) = (self.tx, self.req.target);
        for mark in read_later(tx, target)? {
            if !before.later.contains(&mark.stored) {
                remove_later(tx, target, mark.stored)?;
            }
        }
        for &profile in &before.later {
            match read_head(tx, profile) {
                Ok(head) if head.scope == story || self.is_library(head.scope)? => {
                    add_later(tx, target, profile)?;
                }
                Ok(_) => return Err(invalid("later")),
                // Hồ sơ bị xóa vĩnh viễn sau lượt đó thì dấu của nó cũng đã hết nghĩa.
                Err(error) if error.code == "notfound.object" => {}
                Err(error) => return Err(error),
            }
        }
        if let Some(chapter) = chapter {
            // Mốc cũ có thể đã bị dọn khỏi lịch sử. Khi đó Chương về chưa duyệt, vẫn được hỏi lại.
            let reviewed = match before.reviewed {
                Some(reviewed) => find_visible_revision(
                    tx,
                    target.context_id,
                    target.doc_id,
                    reviewed.revision_id,
                )?
                .map(|_| reviewed),
                None => None,
            };
            write_reviewed(tx, target, chapter, reviewed)?;
        }
        Ok(())
    }

    fn is_library(&self, scope: Uuid) -> Result<bool, AppError> {
        Ok(self
            .tx
            .prepare_cached("SELECT 1 FROM scopes WHERE scope_id = ?1 AND scope_kind = 'library'")?
            .exists([scope.as_bytes()])?)
    }

    /// Đưa hồ sơ lượt trước đã tạo vào Lưu trữ, trả các hồ sơ phải giữ.
    fn archive_created(
        &self,
        story: Uuid,
        before: &RestoreBefore,
        hooks: &[&dyn ProfileMergeHook],
    ) -> Result<Vec<Uuid>, AppError> {
        let tx = self.tx;
        let mut kept = Vec::new();
        for &profile in &before.created {
            let head = match read_head(tx, profile) {
                Ok(head) => head,
                Err(error) if error.code == "notfound.object" => continue,
                Err(error) => return Err(error),
            };
            if head.scope != story {
                return Err(invalid("created"));
            }
            // Đã gộp sang hồ sơ khác thì hồ sơ đích không phải của lượt này.
            if head.id != profile
                || is_marked(tx, profile)?
                || has_incoming_uses(tx, profile, hooks)?
            {
                kept.push(profile);
                continue;
            }
            if !head.archived {
                archive_profile_in(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId(self.id(&format!("archive:{profile}"))),
                        root_object_id: profile,
                        reason: None,
                        now: self.now,
                    },
                )?;
            }
        }
        Ok(kept)
    }
}

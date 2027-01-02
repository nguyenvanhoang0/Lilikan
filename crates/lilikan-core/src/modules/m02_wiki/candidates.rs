//! M2 · Tìm tên hồ sơ có thể có trong một Chương để tác giả duyệt (phiếu P-K05).
//!
//! Ứng viên là dẫn xuất, tính lại mỗi lần hỏi từ chữ hiện hành, tên hồ sơ và quyết định đã có.
//! Kho chỉ giữ quyết định của từng chỗ, dấu «để sau» theo hồ sơ và lượt duyệt của Chương.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    invalid,
    lifecycle::resolve_profile_in,
    require_wiki_enabled,
    text_links::{TextSpan, open_story_doc, read_places},
    wiki_reader::read_known_names,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::read_chapters,
        n3_editor::{
            DocTarget,
            anchor::{Attachment, Boundary},
        },
        n4_versions::{find_visible_revision, revision_content},
    },
};

mod decide;
mod marks;
mod scan;

pub use decide::{
    CandidateItem, DecideCandidates, DecidedCandidates, DecidedItem, RestoreBefore,
    decide_candidates,
};
pub use marks::ReviewedAt;
pub(super) use marks::{move_marks, purge_marks, sync_reviews};
pub use scan::Doubt;
use scan::NameIndex;

/// Một chỗ chưa có quyết định. `doubt` trống là khớp chắc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidatePlace {
    pub span: TextSpan,
    pub doubt: Option<Doubt>,
}

/// Các chỗ của một hồ sơ, theo vị trí trong bản văn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileCandidates {
    pub profile_id: Uuid,
    pub title: String,
    pub places: Vec<CandidatePlace>,
}

/// Chương đã được duyệt tới đâu. «Đã duyệt» là tác giả đã ghi một lượt trên chữ đó, không phải mọi
/// chỗ đã có quyết định.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChapterReviewState {
    NotReviewed,
    Reviewed { at: UtcMs },
    EditedSince { at: UtcMs },
}

/// Ứng viên của một bản văn. Mỗi phần xếp theo chỗ đầu tiên của hồ sơ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidates {
    /// Trống khi Doc không thuộc Chương nào.
    pub review: Option<ChapterReviewState>,
    /// Mốc và giờ của lượt duyệt gần nhất, để màn giữ cho Hoàn tác.
    pub reviewed: Option<ReviewedAt>,
    pub profiles: Vec<ProfileCandidates>,
    /// Chỗ tên viết hoa mà bài viết thường. Không phải việc của tác giả (bất biến 9).
    pub lowercase: Vec<ProfileCandidates>,
    /// Hồ sơ đang để sau, kể cả khi chữ đã sửa và không còn chỗ nào.
    pub later: Vec<ProfileCandidates>,
}

/// Tìm ứng viên trên bản văn đang xem, không ghi gì. Lỗi như
/// [`decide_text_link_in`](super::text_links::decide_text_link_in): mốc cũ trả `conflict.stale`,
/// bản thảo ở Thư viện trả `input.invalid`, Wiki tắt trả `module.off`.
pub fn find_candidates(
    vault: &Vault,
    target: DocTarget,
    revision: Uuid,
) -> Result<Candidates, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let story = open_story_doc(conn, target, revision)?;
        let known = Known::read(conn, story)?;
        let later: BTreeSet<_> = marks::read_later(conn, target)?
            .into_iter()
            .map(|mark| mark.profile)
            .filter(|profile| known.profiles.contains(profile))
            .collect();
        let mut open = Groups::default();
        let mut lowercase = Groups::default();
        let mut postponed = Groups::default();
        for place in known.undecided(conn, target, revision)? {
            for (profile, doubt) in place.profiles {
                let group = match doubt {
                    Some(Doubt::Lowercase) => &mut lowercase,
                    _ if later.contains(&profile) => &mut postponed,
                    _ => &mut open,
                };
                group.at(profile).push(CandidatePlace {
                    span: place.span.clone(),
                    doubt,
                });
            }
        }
        for profile in later {
            postponed.at(profile);
        }
        let chapter = marks::chapter_of(conn, target)?.map(|(chapter, _)| chapter);
        let reviewed = chapter
            .map(|chapter| marks::read_reviewed(conn, target, chapter))
            .transpose()?
            .flatten();
        Ok(Candidates {
            review: chapter
                .map(|_| review_state(conn, target, revision, reviewed))
                .transpose()?,
            reviewed,
            profiles: open.titled(conn)?,
            lowercase: lowercase.titled(conn)?,
            later: postponed.titled(conn)?,
        })
    })
}

/// Chương kế và, khi hỏi theo hồ sơ, số Chương còn chỗ chưa quyết định của hồ sơ đó.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextReview {
    pub chapter: Option<NextChapter>,
    pub chapters_left: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextChapter {
    pub chapter_id: ChapterId,
    pub doc_id: DocId,
    pub title: String,
}

/// Chương kế tiếp cần duyệt theo thứ tự kể: tìm từ sau `current`, hết thì vòng về đầu, `current`
/// xét sau cùng. Không kèm hồ sơ thì tính Chương chưa duyệt hoặc đã sửa sau khi duyệt; có hồ sơ
/// thì tính Chương còn chỗ chưa quyết định của nó, dù đã duyệt. Không ghi gì.
pub fn next_review(
    vault: &Vault,
    context: ContextId,
    current: ChapterId,
    profile: Option<Uuid>,
) -> Result<NextReview, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let story = story_of(conn, context)?;
        require_wiki_enabled(conn, story)?;
        let mut chapters = read_chapters(conn, context)?;
        let start = chapters
            .iter()
            .position(|chapter| chapter.chapter_id == current)
            .ok_or_else(|| {
                AppError::new("notfound.object").with_detail("Chapter not in this story")
            })?;
        chapters.rotate_left(start + 1);

        let wanted = match profile {
            Some(id) => {
                let id = resolve_profile_in(conn, id)?;
                let known = Known::read(conn, story)?;
                if !known.profiles.contains(&id) {
                    return Err(invalid("profile_id"));
                }
                Some((id, known))
            }
            None => None,
        };
        let mut next = None;
        let mut left = 0_u32;
        for chapter in chapters {
            let Some(doc_id) = chapter.doc_id else {
                continue;
            };
            let target = DocTarget {
                doc_id,
                context_id: context,
            };
            let revision = working_revision(conn, target)?;
            let open = match &wanted {
                Some((id, known)) => known
                    .undecided(conn, target, revision)?
                    .iter()
                    .any(|place| place.asks_about(*id)),
                None => {
                    let reviewed = marks::read_reviewed(conn, target, chapter.chapter_id.0)?;
                    !matches!(
                        review_state(conn, target, revision, reviewed)?,
                        ChapterReviewState::Reviewed { .. }
                    )
                }
            };
            if !open {
                continue;
            }
            left += 1;
            if next.is_none() {
                next = Some(NextChapter {
                    chapter_id: chapter.chapter_id,
                    doc_id,
                    title: chapter.title,
                });
                if wanted.is_none() {
                    break;
                }
            }
        }
        Ok(NextReview {
            chapter: next,
            chapters_left: wanted.map(|_| left),
        })
    })
}

fn story_of(conn: &Connection, context: ContextId) -> Result<Uuid, AppError> {
    conn.query_row(
        "SELECT c.scope_id FROM contexts c JOIN scopes s ON s.scope_id = c.scope_id
         WHERE c.context_id = ?1 AND c.context_kind = 'main' AND s.scope_kind = 'story'",
        [context.to_bytes()],
        |row| row.get(0).map(Uuid::from_bytes),
    )
    .optional()?
    .ok_or_else(|| invalid("context_id"))
}

fn working_revision(conn: &Connection, target: DocTarget) -> Result<Uuid, AppError> {
    Ok(conn
        .prepare_cached(
            "SELECT working_revision_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
        )?
        .query_row(
            params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )?)
}

/// So nội dung chứ không so ID: lưu lại đúng chữ cũ hay nhập gói đổi ID mốc mà chữ không đổi.
fn review_state(
    conn: &Connection,
    target: DocTarget,
    working: Uuid,
    reviewed: Option<ReviewedAt>,
) -> Result<ChapterReviewState, AppError> {
    let Some(ReviewedAt {
        revision_id,
        reviewed_at: at,
    }) = reviewed
    else {
        return Ok(ChapterReviewState::NotReviewed);
    };
    let same = revision_id == working || {
        // Mốc đã duyệt có thể đã bị dọn khỏi lịch sử.
        find_visible_revision(conn, target.context_id, target.doc_id, revision_id)?.is_some()
            && revision_content(conn, target.context_id, target.doc_id, revision_id)?
                == revision_content(conn, target.context_id, target.doc_id, working)?
    };
    Ok(if same {
        ChapterReviewState::Reviewed { at }
    } else {
        ChapterReviewState::EditedSince { at }
    })
}

/// Hồ sơ tìm được trong một Truyện và tên của chúng, đọc một lượt.
struct Known {
    profiles: BTreeSet<Uuid>,
    names: NameIndex,
}

/// Một chỗ khớp tên chưa có quyết định, cùng mọi hồ sơ mang tên đó.
struct OpenPlace {
    span: TextSpan,
    profiles: BTreeMap<Uuid, Option<Doubt>>,
}

impl OpenPlace {
    /// Chỗ này còn chờ tác giả trả lời cho hồ sơ. Chỗ bài viết thường thì không.
    fn asks_about(&self, profile: Uuid) -> bool {
        self.profiles
            .get(&profile)
            .is_some_and(|doubt| *doubt != Some(Doubt::Lowercase))
    }
}

impl Known {
    fn read(conn: &Connection, story: Uuid) -> Result<Self, AppError> {
        let names = read_known_names(conn, story, None)?;
        Ok(Self {
            profiles: names.iter().map(|name| name.profile_id).collect(),
            names: NameIndex::new(
                names
                    .iter()
                    .map(|name| (name.profile_id, name.text.as_str())),
            ),
        })
    }

    /// Chỗ giao với liên kết đã xác nhận, hoặc trùng khít chỗ đã từ chối, không hỏi lại.
    fn undecided(
        &self,
        conn: &Connection,
        target: DocTarget,
        revision: Uuid,
    ) -> Result<Vec<OpenPlace>, AppError> {
        let content = revision_content(conn, target.context_id, target.doc_id, revision)?;
        let mut paragraphs = Vec::new();
        collect_paragraphs(&content, &mut paragraphs);
        let mut decided = HashMap::<_, Vec<_>>::new();
        for place in read_places(conn, target, None)? {
            if place.attachment != Attachment::Lost && place.decided.is_some() {
                decided
                    .entry(place.span.start.paragraph_id.clone())
                    .or_default()
                    .push(place);
            }
        }
        let mut open = Vec::new();
        for (id, text) in paragraphs {
            let decided = decided.get(id).map_or(&[][..], Vec::as_slice);
            for hit in self.names.scan(&text) {
                let boundary = |offset| {
                    Ok::<_, AppError>(Boundary {
                        paragraph_id: id.to_owned(),
                        offset: i64::try_from(offset).map_err(|_| invalid("target"))?,
                    })
                };
                let span = TextSpan {
                    start: boundary(hit.start)?,
                    end: boundary(hit.end)?,
                };
                if !decided.iter().any(|place| place.blocks(&span)) {
                    open.push(OpenPlace {
                        span,
                        profiles: hit.profiles,
                    });
                }
            }
        }
        Ok(open)
    }
}

/// Đoạn và chữ theo đúng cách N3 đếm biên neo: một `hardBreak` là một ký tự xuống dòng.
fn collect_paragraphs<'a>(node: &'a Value, paragraphs: &mut Vec<(&'a str, String)>) {
    let children = node["content"].as_array().map_or(&[][..], Vec::as_slice);
    if matches!(node["type"].as_str(), Some("paragraph" | "heading"))
        && let Some(id) = node["attrs"]["id"].as_str()
    {
        let text = children
            .iter()
            .map(|inline| match inline["type"].as_str() {
                Some("text") => inline["text"].as_str().unwrap_or_default(),
                Some("hardBreak") => "\n",
                _ => "",
            })
            .collect();
        paragraphs.push((id, text));
    }
    for child in children {
        collect_paragraphs(child, paragraphs);
    }
}

/// Các chỗ gom theo hồ sơ, giữ thứ tự gặp lần đầu.
#[derive(Default)]
struct Groups {
    order: Vec<(Uuid, Vec<CandidatePlace>)>,
    index: HashMap<Uuid, usize>,
}

impl Groups {
    fn at(&mut self, profile: Uuid) -> &mut Vec<CandidatePlace> {
        let index = *self.index.entry(profile).or_insert_with(|| {
            self.order.push((profile, Vec::new()));
            self.order.len() - 1
        });
        &mut self.order[index].1
    }

    fn titled(self, conn: &Connection) -> Result<Vec<ProfileCandidates>, AppError> {
        let mut title =
            conn.prepare_cached("SELECT title FROM wiki_profiles WHERE profile_id = ?1")?;
        self.order
            .into_iter()
            .map(|(profile_id, places)| {
                Ok(ProfileCandidates {
                    profile_id,
                    title: title.query_row([profile_id.as_bytes()], |row| row.get(0))?,
                    places,
                })
            })
            .collect()
    }
}

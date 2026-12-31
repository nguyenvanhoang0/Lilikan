//! Bản ghi con của Doc trong gói Wiki: dấu ở gợi ý và lượt duyệt Wiki của Chương (phiếu P-K14).
//!
//! Hai bảng dùng khóa chính ghép. `id` trong gói chỉ để N1 ghi biên nhận, nên mọi phép tra và so
//! ở đây đi theo khóa thật của bảng.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    PROFILE_KIND,
    capture::derived_id,
    placed::{OUTSIDE, id_at, target_profile},
    records::{CHAPTER_REVIEW, Record, SUGGESTION_MARK, unreadable},
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::{
        import::ImportLoadContext,
        package::{ExternalEndpoint, PackageSelection},
    },
};

/// Khóa của gợi ý gắn với một hồ sơ. Khóa khác tiền tố này không mang ID (P-E48).
const CANDIDATE: &str = "cand:";

/// Một hàng `wiki_suggestion_marks`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct SuggestionMark {
    pub id: Uuid,
    /// Chép lại `id` lúc chụp. N1 chỉ đổi `id` khi Sao chép, nên khác nhau nghĩa là bản sao.
    pub origin_id: Uuid,
    pub context_id: Uuid,
    pub doc_id: Uuid,
    pub suggestion_key: String,
    pub mark: String,
    pub until_utc_ms: Option<UtcMs>,
}

/// Một hàng `wiki_chapter_reviews`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct ChapterReview {
    pub id: Uuid,
    pub context_id: Uuid,
    pub chapter_id: Uuid,
    pub doc_id: Uuid,
    pub reviewed_revision_id: Uuid,
    /// Nội dung của mốc đó, để nhận ra nó khi N1 ghi lại bằng ID mới.
    pub reviewed_content_key: Option<String>,
    pub reviewed_utc_ms: UtcMs,
}

impl SuggestionMark {
    /// Hồ sơ mà khóa trỏ tới; khóa không theo dạng `cand:<profile_id>` được mang nguyên.
    fn profile(&self) -> Option<Uuid> {
        Uuid::parse_str(self.suggestion_key.strip_prefix(CANDIDATE)?).ok()
    }

    pub(super) fn validate(&self) -> Result<(), AppError> {
        if !matches!(self.mark.as_str(), "dismissed" | "later") {
            return Err(unreadable("Unknown Wiki suggestion mark"));
        }
        Ok(())
    }

    /// Đổi phần ID trong khóa theo hồ sơ của bản sao.
    pub(super) fn remap(
        &mut self,
        db: &Connection,
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        let Some(original) = self.profile() else {
            return Ok(());
        };
        let target = target_profile(db, ctx, original, self.id != self.origin_id)?;
        if target != original {
            self.suggestion_key = format!("{CANDIDATE}{target}");
        }
        Ok(())
    }

    /// Hồ sơ của khóa có ở kho này. Bảng không có khóa ngoại tới hồ sơ nên phải tự kiểm.
    fn fits(&self, db: &Connection) -> Result<bool, AppError> {
        let Some(profile) = self.profile() else {
            return Ok(true);
        };
        Ok(db
            .prepare_cached(
                "SELECT 1 FROM objects WHERE object_id=?1 AND kind=?2 AND presence='present'
                   AND lifecycle<>'purged_stub'",
            )?
            .exists(params![profile.as_bytes(), PROFILE_KIND])?)
    }

    pub(super) fn load(
        &self,
        tx: &Transaction<'_>,
        ctx: Option<&ImportLoadContext>,
    ) -> Result<(), AppError> {
        if !self.fits(tx)? {
            return skip(ctx, SUGGESTION_MARK, self.id);
        }
        tx.prepare_cached(
            "INSERT INTO wiki_suggestion_marks
                (context_id,doc_id,suggestion_key,mark,until_utc_ms) VALUES (?1,?2,?3,?4,?5)",
        )?
        .execute(params![
            self.context_id.as_bytes(),
            self.doc_id.as_bytes(),
            self.suggestion_key,
            self.mark,
            self.until_utc_ms
        ])?;
        Ok(())
    }

    fn stored(&self, db: &Connection) -> Result<Option<(String, Option<UtcMs>)>, AppError> {
        Ok(db
            .prepare_cached(
                "SELECT mark,until_utc_ms FROM wiki_suggestion_marks
                 WHERE context_id=?1 AND doc_id=?2 AND suggestion_key=?3",
            )?
            .query_row(
                params![
                    self.context_id.as_bytes(),
                    self.doc_id.as_bytes(),
                    self.suggestion_key
                ],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?)
    }

    pub(super) fn is_stored(&self, db: &Connection) -> Result<bool, AppError> {
        Ok(self.stored(db)? == Some((self.mark.clone(), self.until_utc_ms)))
    }

    pub(super) fn is_present(&self, db: &Connection) -> Result<bool, AppError> {
        Ok(self.stored(db)?.is_some())
    }

    /// Sau khi dựng kho mới: đã nạp đúng, hoặc bị bỏ vì kho không có hồ sơ.
    pub(super) fn is_restored(&self, db: &Connection) -> Result<bool, AppError> {
        Ok(self.is_stored(db)? || (!self.is_present(db)? && !self.fits(db)?))
    }

    /// So trước khi nhập. Hồ sơ đã xóa vĩnh viễn ở máy thì dấu không bao giờ nạp được, nên
    /// không coi là khác; hồ sơ chưa có thì còn có thể đến cùng gói.
    pub(super) fn matches(&self, db: &Connection) -> Result<bool, AppError> {
        if self.is_stored(db)? {
            return Ok(true);
        }
        let Some(profile) = self.profile() else {
            return Ok(false);
        };
        let purged = db
            .prepare_cached("SELECT 1 FROM objects WHERE object_id=?1 AND lifecycle='purged_stub'")?
            .exists([profile.as_bytes()])?;
        Ok(purged && !self.is_present(db)?)
    }
}

impl ChapterReview {
    /// Revision đã duyệt ở kho này. Lấy một Doc đã đổi thì N1 ghi đầu của gói bằng ID mới, nên
    /// đầu ở máy được nhận khi đúng cùng nội dung. Ngoài ra không trỏ sang bản khác: thà để
    /// «Chưa duyệt» còn hơn báo sai.
    fn revision_here(&self, db: &Connection) -> Result<Option<Uuid>, AppError> {
        Ok(db
            .prepare_cached(
                "SELECT r.revision_id FROM doc_revisions r JOIN chapter_placements p
                 ON p.context_id=?3 AND p.chapter_id=?4
                 LEFT JOIN doc_heads h ON h.doc_id=r.doc_id AND h.context_id=?3
                   AND h.working_revision_id=r.revision_id
                 WHERE r.doc_id=?1
                   AND (r.revision_id=?2 OR (h.doc_id IS NOT NULL AND r.content_key=?5))
                 ORDER BY r.revision_id=?2 DESC LIMIT 1",
            )?
            .query_row(
                params![
                    self.doc_id.as_bytes(),
                    self.reviewed_revision_id.as_bytes(),
                    self.context_id.as_bytes(),
                    self.chapter_id.as_bytes(),
                    self.reviewed_content_key
                ],
                |row| id_at(row, 0),
            )
            .optional()?)
    }

    pub(super) fn load(
        &self,
        tx: &Transaction<'_>,
        ctx: Option<&ImportLoadContext>,
    ) -> Result<(), AppError> {
        let Some(revision) = self.revision_here(tx)? else {
            return skip(ctx, CHAPTER_REVIEW, self.id);
        };
        tx.prepare_cached(
            "INSERT INTO wiki_chapter_reviews
                (context_id,chapter_id,doc_id,reviewed_revision_id,reviewed_utc_ms)
             VALUES (?1,?2,?3,?4,?5)",
        )?
        .execute(params![
            self.context_id.as_bytes(),
            self.chapter_id.as_bytes(),
            self.doc_id.as_bytes(),
            revision.as_bytes(),
            self.reviewed_utc_ms
        ])?;
        Ok(())
    }

    fn stored(&self, db: &Connection) -> Result<Option<(Uuid, UtcMs)>, AppError> {
        Ok(db
            .prepare_cached(
                "SELECT reviewed_revision_id,reviewed_utc_ms FROM wiki_chapter_reviews
                 WHERE context_id=?1 AND chapter_id=?2 AND doc_id=?3",
            )?
            .query_row(
                params![
                    self.context_id.as_bytes(),
                    self.chapter_id.as_bytes(),
                    self.doc_id.as_bytes()
                ],
                |row| Ok((id_at(row, 0)?, row.get(1)?)),
            )
            .optional()?)
    }

    pub(super) fn is_stored(&self, db: &Connection) -> Result<bool, AppError> {
        let Some((revision, when)) = self.stored(db)? else {
            return Ok(false);
        };
        Ok(when == self.reviewed_utc_ms && self.revision_here(db)? == Some(revision))
    }

    pub(super) fn is_present(&self, db: &Connection) -> Result<bool, AppError> {
        Ok(self.stored(db)?.is_some())
    }

    /// Như `SuggestionMark::is_restored`, với revision đã dọn.
    pub(super) fn is_restored(&self, db: &Connection) -> Result<bool, AppError> {
        Ok(self.is_stored(db)? || (!self.is_present(db)? && self.revision_here(db)?.is_none()))
    }
}

/// Dựng kho mới không có biên nhận từng mục nên chỉ bỏ hàng.
fn skip(ctx: Option<&ImportLoadContext>, kind: &str, id: Uuid) -> Result<(), AppError> {
    if let Some(ctx) = ctx {
        ctx.skip_record(kind, id);
    }
    Ok(())
}

/// Doc được Lấy thì cả nhóm theo gói: gỡ hàng của máy ở đúng Doc đó trước khi nạp.
pub(super) fn clear_taken(
    tx: &Transaction<'_>,
    records: &[Record],
    ctx: Option<&ImportLoadContext>,
) -> Result<(), AppError> {
    let Some(ctx) = ctx else {
        return Ok(());
    };
    let taken: BTreeSet<(Uuid, Uuid)> = records
        .iter()
        .filter_map(|record| match record {
            Record::Mark(row) => Some((row.context_id, row.doc_id)),
            Record::Review(row) => Some((row.context_id, row.doc_id)),
            _ => None,
        })
        .filter(|(_, doc)| ctx.takes_incoming(*doc))
        .collect();
    for (context, doc) in taken {
        for table in ["wiki_suggestion_marks", "wiki_chapter_reviews"] {
            tx.prepare_cached(&format!(
                "DELETE FROM {table} WHERE context_id=?1 AND doc_id=?2"
            ))?
            .execute(params![context.as_bytes(), doc.as_bytes()])?;
        }
    }
    Ok(())
}

/// Các hàng thuộc phạm vi đang chụp, theo thứ tự khóa để hai lượt chụp ra cùng byte.
pub(super) struct ChapterMarks {
    marks: Vec<SuggestionMark>,
    pub reviews: Vec<ChapterReview>,
}

impl ChapterMarks {
    pub(super) fn read(db: &Connection, selection: &PackageSelection) -> Result<Self, AppError> {
        // Ngữ cảnh của Truyện khác không được lộ ra, như liên kết tên.
        let visible = |row: &Row<'_>, scope: usize, doc: Uuid| -> rusqlite::Result<bool> {
            Ok(selection.contains_object(doc)
                && (row.get(scope + 1)? || selection.contains_scope(id_at(row, scope)?)))
        };
        let mut marks = Vec::new();
        let mut query = db.prepare(
            "SELECT m.context_id,m.doc_id,m.suggestion_key,m.mark,m.until_utc_ms,
                c.scope_id,s.scope_kind='library'
             FROM wiki_suggestion_marks m JOIN contexts c USING (context_id)
             JOIN scopes s USING (scope_id) ORDER BY m.context_id,m.doc_id,m.suggestion_key",
        )?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let (context_id, doc_id) = (id_at(row, 0)?, id_at(row, 1)?);
            if visible(row, 5, doc_id)? {
                let suggestion_key: String = row.get(2)?;
                let key = [
                    &context_id.as_bytes()[..],
                    doc_id.as_bytes(),
                    suggestion_key.as_bytes(),
                ];
                let id = derived_id(SUGGESTION_MARK, &key);
                marks.push(SuggestionMark {
                    id,
                    origin_id: id,
                    context_id,
                    doc_id,
                    suggestion_key,
                    mark: row.get(3)?,
                    until_utc_ms: row.get(4)?,
                });
            }
        }
        let mut reviews = Vec::new();
        let mut query = db.prepare(
            "SELECT m.context_id,m.chapter_id,m.doc_id,m.reviewed_revision_id,m.reviewed_utc_ms,
                c.scope_id,s.scope_kind='library',
                (SELECT content_key FROM doc_revisions WHERE revision_id=m.reviewed_revision_id)
             FROM wiki_chapter_reviews m JOIN contexts c USING (context_id)
             JOIN scopes s USING (scope_id) ORDER BY m.context_id,m.chapter_id,m.doc_id",
        )?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let [context_id, chapter_id, doc_id] = [id_at(row, 0)?, id_at(row, 1)?, id_at(row, 2)?];
            if visible(row, 5, doc_id)? && selection.contains_object(chapter_id) {
                let key = [context_id, chapter_id, doc_id];
                reviews.push(ChapterReview {
                    id: derived_id(CHAPTER_REVIEW, &key.each_ref().map(|id| &id.as_bytes()[..])),
                    context_id,
                    chapter_id,
                    doc_id,
                    reviewed_revision_id: id_at(row, 3)?,
                    reviewed_content_key: row.get(7)?,
                    reviewed_utc_ms: row.get(4)?,
                });
            }
        }
        Ok(Self { marks, reviews })
    }

    /// Hồ sơ mà các dấu trỏ tới, để chuyển hướng của hồ sơ đã gộp đi cùng gói.
    pub(super) fn profiles(&self) -> impl Iterator<Item = Uuid> {
        self.marks.iter().filter_map(SuggestionMark::profile)
    }

    /// Các dấu đi cùng gói. Dấu thiếu hồ sơ thì bỏ và nêu hồ sơ thiếu, như liên kết tên.
    pub(super) fn settle(
        &mut self,
        profiles: &BTreeSet<Uuid>,
        endpoints: &mut BTreeSet<ExternalEndpoint>,
    ) -> Vec<SuggestionMark> {
        let mut marks = std::mem::take(&mut self.marks);
        marks.retain(|mark| {
            let missing = mark.profile().filter(|id| !profiles.contains(id));
            if let Some(id) = missing {
                endpoints.insert(ExternalEndpoint {
                    id,
                    kind: PROFILE_KIND.to_owned(),
                    reason: OUTSIDE.to_owned(),
                });
            }
            missing.is_none()
        });
        marks
    }
}

/// Tham chiếu để N1 đổi khi Sao chép. Hồ sơ nằm trong khóa nên đổi ở `SuggestionMark::remap`.
pub(super) fn references(kind: &str) -> &'static [(&'static str, &'static str)] {
    match kind {
        SUGGESTION_MARK => &[("context_id", "context"), ("doc_id", "doc")],
        CHAPTER_REVIEW => &[
            ("context_id", "context"),
            ("chapter_id", "chapter"),
            ("doc_id", "doc"),
        ],
        _ => &[],
    }
}

/// Revision đã duyệt đổi theo bản sao nhưng có thể đã dọn khỏi gói. Khai bắt buộc thì N1 từ chối
/// cả gói, ở cả lúc chụp, thay vì chỉ bỏ một lượt duyệt.
pub(super) const REVIEWED_REVISION: (&str, &str) = ("reviewed_revision_id", "doc_revision");

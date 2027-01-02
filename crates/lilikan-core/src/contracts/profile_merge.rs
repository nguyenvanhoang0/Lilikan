//! Mỗi chủ ghi phần của mình trong cùng giao dịch gộp của Wiki.
use crate::common::{UtcMs, error::AppError, id::OpId};
use rusqlite::{Connection, Params, Transaction, types::ValueRef};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use ts_rs::TS;
use uuid::Uuid;

/// Cả hai chiều dùng ID của lượt gộp gốc.
pub struct ProfileMerge {
    pub op_id: OpId,
    pub scope_id: Uuid,
    pub source: Uuid,
    pub destination: Uuid,
    pub now: UtcMs,
}
/// Nhật ký gộp của Wiki, để mô-đun khác nhận ra phần do chính lượt gộp ghi (P-E36).
pub trait ProfileMergeLog {
    /// ID mọi lượt gộp có hồ sơ được giữ thuộc phạm vi này, kể cả lượt đã hoàn tác.
    fn merge_ids(&self, tx: &Transaction<'_>, scope_id: Uuid) -> Result<Vec<Uuid>, AppError>;
}
/// Cặp trùng trong một ngữ cảnh sau khi M3 đổi đầu quan hệ.
pub struct RelationDuplicate {
    pub context: Uuid,
    pub archived: Uuid,
    pub kept: Uuid,
}

/// Loại của một mục cần tác giả xem lại sau khi gộp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeReviewKind")]
#[serde(rename_all = "snake_case")]
pub enum ReviewKind {
    Relation,
    Proposition,
    RankHolding,
    SkillLearned,
    /// Trường trỏ về chính hồ sơ giữ lại sau khi gộp; ID là hàng giá trị.
    SelfField,
    /// Nhật ký cũ không còn chủ nào nhận ID, hoặc loại do bản sau ghi.
    /// Đọc được cả hai để một nhãn lạ không khóa hoàn tác.
    #[serde(other)]
    Unknown,
}

/// Không có `Ord`: danh sách xếp theo ID trong từng mô-đun, xếp theo loại trước sẽ đổi thứ tự.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeReviewItem")]
pub struct ReviewItem {
    pub kind: ReviewKind,
    pub id: Uuid,
}

/// Số chỗ dùng của hồ sơ nguồn, cùng một kiểu cho xem trước và kết quả gộp.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeCounts")]
pub struct MergeCounts {
    /// Quan hệ đang dùng, gồm cả quan hệ sẽ vào Lưu trữ vì tự trỏ hoặc trùng.
    pub active_relations: u32,
    /// Quan hệ đang ở Lưu trữ.
    pub archived_relations: u32,
    /// Phần của `active_relations` nối thẳng hai hồ sơ, gộp xong thành tự trỏ.
    pub self_relations: u32,
    /// Bậc chuyển được. Bậc trùng mốc với hồ sơ đích ở lại nguồn nên không đếm.
    pub rank_holdings: u32,
    /// Kỹ năng chuyển được, bỏ kỹ năng trùng mốc hoặc hồ sơ đích không học được.
    pub learned_skills: u32,
    /// Mệnh đề khác nhau có hồ sơ là người liên quan, người trong lượt, đáp án hay ghim.
    pub propositions: u32,
    /// Dữ kiện chuyển sang hồ sơ đích, gồm dữ kiện của quan hệ trùng. Không đếm bản ghi đã gỡ.
    pub facts: u32,
    /// Liên kết đã xác nhận trong bản văn còn chỗ đứng.
    pub text_places: u32,
    /// Trường của hồ sơ khác đang trỏ tới.
    pub referring_fields: u32,
    /// Bài viết sẽ chuyển. Bài chưa từng có chữ ở lại nguồn nên không đếm.
    pub bodies: u32,
    /// Phần của `bodies` đang hiện ở nguồn mà sang đích thì khuất vì mục ở đó đang ẩn.
    pub bodies_into_hidden: u32,
}

/// Số đếm và dấu trạng thái mà mỗi chủ góp vào khi đọc trước một lượt gộp.
#[derive(Default)]
pub struct MergeSurvey {
    pub counts: MergeCounts,
    pub duplicates: Vec<RelationDuplicate>,
    /// Loại của hồ sơ đích sau khi gộp, vì lượt gộp thêm loại trước khi gọi các chủ.
    pub destination_types: Vec<String>,
    stamp: Sha256,
}
impl MergeSurvey {
    /// Góp mọi ô của truy vấn vào dấu và trả số hàng. Truy vấn phải có `ORDER BY` ổn định.
    pub fn stamp_rows(
        &mut self,
        conn: &Connection,
        sql: &str,
        params: impl Params,
    ) -> Result<u32, AppError> {
        let mut statement = conn.prepare(sql)?;
        let columns = statement.column_count();
        let mut rows = statement.query(params)?;
        let mut count = 0;
        while let Some(row) = rows.next()? {
            count += 1;
            for index in 0..columns {
                // Kiểu và độ dài đứng trước để hai cách chia ô khác nhau không ra cùng một dấu.
                let (kind, bytes) = match row.get_ref(index)? {
                    ValueRef::Null => (0, vec![]),
                    ValueRef::Integer(n) => (1, n.to_be_bytes().to_vec()),
                    ValueRef::Real(n) => (2, n.to_be_bytes().to_vec()),
                    ValueRef::Text(text) => (3, text.to_vec()),
                    ValueRef::Blob(blob) => (4, blob.to_vec()),
                };
                self.stamp.update([kind]);
                self.stamp.update((bytes.len() as u64).to_be_bytes());
                self.stamp.update(bytes);
            }
        }
        // Chốt số hàng để ranh giới giữa hai truy vấn cũng nằm trong dấu.
        self.stamp.update([5]);
        self.stamp.update(u64::from(count).to_be_bytes());
        Ok(count)
    }

    /// Chốt dấu, kèm số đếm: luật đếm đổi kết quả thì dấu đổi dù không hàng nào đổi.
    pub fn finish(self) -> Result<(MergeCounts, String), AppError> {
        let counts = serde_json::to_vec(&self.counts)
            .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))?;
        let digest = self.stamp.chain_update(counts).finalize();
        let stamp = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok((self.counts, stamp))
    }
}

/// Nhật ký riêng, null khi không cần hoàn tác hàng nào.
pub struct MergePart {
    pub log: Value,
    pub duplicates: Vec<RelationDuplicate>,
    pub needs_review: Vec<ReviewItem>,
}
/// Các loại có ít nhất một hàng của hồ sơ `?1`, giữ thứ tự của `queries`.
pub fn held_kinds(
    tx: &Transaction<'_>,
    profile: Uuid,
    queries: &[(&'static str, &str)],
) -> Result<Vec<&'static str>, AppError> {
    let mut held = Vec::new();
    for (kind, sql) in queries {
        if tx.prepare(sql)?.exists([profile.as_bytes()])? {
            held.push(*kind);
        }
    }
    Ok(held)
}
/// Lỗi từ bất kỳ phần nào hủy toàn bộ giao dịch.
pub trait ProfileMergeHook {
    /// Mã chủ ghi trong danh mục.
    fn part(&self) -> &'static str;
    /// Chỉ đọc: đếm hàng của `source` mà `merge` sẽ chuyển và góp trạng thái hai phía vào dấu.
    /// Số câu SQL không theo số hàng. Đếm cả khi tính năng của mô-đun đang tắt.
    fn survey(
        &self,
        tx: &Transaction<'_>,
        source: Uuid,
        destination: Uuid,
        survey: &mut MergeSurvey,
    ) -> Result<(), AppError>;
    /// Phần chỉ đọc của `merge_relations`, chạy sau `survey` của mọi chủ.
    fn survey_relations(
        &self,
        _tx: &Transaction<'_>,
        _pairs: &[RelationDuplicate],
        _survey: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        Ok(())
    }
    /// Chỉ đọc: các loại hàng hồ sơ đang giữ ở đúng những bảng `merge` chuyển, theo tên ở
    /// [`MergeCounts`]. Khác `survey`, tính cả hàng mà `merge` để lại nguồn. Trả cả khi tính năng tắt.
    fn holdings(&self, tx: &Transaction<'_>, profile: Uuid) -> Result<Vec<&'static str>, AppError>;
    /// Chuyển hàng và trả ảnh cần kiểm trước khi hoàn tác.
    fn merge(&self, tx: &Transaction<'_>, op: &ProfileMerge) -> Result<MergePart, AppError>;
    /// Chạy sau mọi lượt chuyển đầu. Chủ ghi nối ảnh hoàn tác vào nhật ký riêng.
    /// Lỗi từ bước này cũng hủy cả giao dịch.
    fn merge_relations(
        &self,
        _tx: &Transaction<'_>,
        _op: &ProfileMerge,
        _pairs: &[RelationDuplicate],
        _log: &mut Value,
    ) -> Result<Vec<ReviewItem>, AppError> {
        Ok(vec![])
    }
    /// Loại của một ID trong nhật ký cũ, trống khi hàng không còn hoặc không thuộc bảng của mình.
    fn review_kind(
        &self,
        _tx: &Transaction<'_>,
        _id: Uuid,
    ) -> Result<Option<ReviewKind>, AppError> {
        Ok(None)
    }
    /// Chỉ đọc: phạm vi có hàng nào của mình dùng mã trường này không. Hoàn tác hỏi trước khi gỡ
    /// trường do lượt gộp tạo, để không bỏ lại hàng trỏ tới trường đã mất.
    fn uses_field(
        &self,
        _tx: &Transaction<'_>,
        _scope: Uuid,
        _attribute_code: &str,
    ) -> Result<bool, AppError> {
        Ok(false)
    }
    /// Trả conflict.state nếu ảnh sau gộp không còn khớp.
    fn undo(&self, tx: &Transaction<'_>, op: &ProfileMerge, log: &Value) -> Result<(), AppError>;
}

/// Số chỗ ngoài M2 đổi đích trong một lượt nhận chỗ nối.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TakeOverCounts {
    /// Kỹ năng gắn hồ sơ, ở mọi cây của Truyện.
    pub skill_nodes: u32,
}

/// Phần của mô-đun khác khi bản riêng của Truyện thay hồ sơ Dùng chung, và khi Hoàn tác (phiếu P-K41).
/// Tách khỏi [`ProfileMergeHook`] vì lượt gộp hồ sơ không chạy phần này. Chạy cả khi tính năng của
/// mô-đun đang tắt, vì dữ liệu còn đó.
pub trait ProfileTakeOverHook {
    /// Chỉ đọc: cộng vào `counts` số chỗ của `story` mà `move_uses` sẽ đổi. `from` là hồ sơ đang giữ
    /// chỗ kèm mọi ID đã gộp vào nó.
    fn count(
        &self,
        _conn: &Connection,
        _story: Uuid,
        _from: &[Uuid],
        _counts: &mut TakeOverCounts,
    ) -> Result<(), AppError> {
        Ok(())
    }
    /// Đưa các chỗ của `story` từ `from` sang `to`, cho cả hai chiều. Không chạm Truyện khác.
    fn move_uses(
        &self,
        _tx: &Transaction<'_>,
        _story: Uuid,
        _from: &[Uuid],
        _to: Uuid,
        _counts: &mut TakeOverCounts,
    ) -> Result<(), AppError> {
        Ok(())
    }
    /// Chỉ đọc: các loại hàng của bản riêng không đưa về bản chung được, nên chặn Hoàn tác. Loại mà
    /// `move_uses` chuyển thì không kê ở đây.
    fn holdings(
        &self,
        _tx: &Transaction<'_>,
        _profile: Uuid,
    ) -> Result<Vec<&'static str>, AppError> {
        Ok(vec![])
    }
}

//! Mỗi phần chủ đổi tham chiếu của mình khi chữ sang Doc khác, trong cùng giao dịch (P-A99).
//!
//! N3 tạo neo mới ở Doc đích cho từng neo đi theo chữ, rồi mỗi phần trỏ bảng của mình sang neo mới và
//! trả nhật ký để hoàn tác. Dữ liệu được chuyển cả khi mô-đun tắt, để bật lại không mất neo.
use crate::common::{
    UtcMs,
    error::AppError,
    id::{ChapterId, ContextId, DocId},
};
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use ts_rs::TS;
use uuid::Uuid;

/// Một Chương và Doc chính của nó.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextPlace {
    pub chapter_id: ChapterId,
    pub doc_id: DocId,
}

/// Neo đi trọn sang Doc đích. Lần gắn mới là lần 1 của `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedAnchor {
    pub from: Uuid,
    pub to: Uuid,
}

/// Neo vắt qua điểm cắt: ở lại Doc nguồn với biên cuối rút về điểm cắt.
/// `tail` là neo của phần còn lại ở Doc đích, chỉ có khi phần chủ nhận vai đó tiếp nối được.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutAnchor {
    pub anchor_id: Uuid,
    pub binding_no: i64,
    pub tail: Option<Uuid>,
}

/// Lần gắn mà lượt chuyển chữ đặt cho một neo cũ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rebound {
    pub anchor_id: Uuid,
    pub binding_no: i64,
    pub moved: bool,
}

/// Lượt chuyển chữ đã ghi xong nội dung và neo, chờ các phần chủ đổi tham chiếu.
pub struct TextMove<'a> {
    pub context_id: ContextId,
    pub source: TextPlace,
    pub destination: TextPlace,
    pub moved: &'a [MovedAnchor],
    pub cut: &'a [CutAnchor],
    /// Đoạn nguồn có chữ sang đích, kèm ID mới. Đoạn bị cắt đôi có ID mới khác ID cũ.
    pub paragraphs: &'a BTreeMap<String, String>,
    /// Đoạn nguồn bị cắt đôi, còn chữ ở cả hai Doc.
    pub split_paragraph: Option<&'a str>,
    pub now: UtcMs,
}

/// Cột trỏ neo của một bảng. Bảng do phần gọi sở hữu, tên là hằng trong mã.
#[derive(Clone, Copy)]
pub struct AnchorColumn {
    pub table: &'static str,
    pub key: &'static str,
    pub anchor: &'static str,
    /// Trống khi bảng chỉ giữ ID neo.
    pub binding: Option<&'static str>,
}

/// Tham chiếu trước khi đổi, đủ để trả lại nguyên hàng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OldReference {
    pub key: Uuid,
    pub anchor_id: Uuid,
    pub binding_no: Option<i64>,
    /// Neo mà lượt chuyển đã trỏ hàng sang, bằng `anchor_id` khi hàng ở lại.
    pub current: Uuid,
    /// Hàng đã sang Doc đích, trái với hàng ở lại có biên rút ngắn.
    pub moved: bool,
}

impl TextMove<'_> {
    /// Lần gắn mới của từng neo cũ mà lượt này đổi.
    pub fn rebound(&self) -> BTreeMap<Uuid, Rebound> {
        let moved = self.moved.iter().map(|anchor| {
            let to = Rebound {
                anchor_id: anchor.to,
                binding_no: 1,
                moved: true,
            };
            (anchor.from, to)
        });
        let cut = self.cut.iter().map(|anchor| {
            let to = Rebound {
                anchor_id: anchor.anchor_id,
                binding_no: anchor.binding_no,
                moved: false,
            };
            (anchor.anchor_id, to)
        });
        moved.chain(cut).collect()
    }

    /// Trỏ mọi hàng của cột sang lần gắn mới và trả tham chiếu cũ theo thứ tự khóa.
    pub fn repoint(
        &self,
        tx: &Transaction<'_>,
        column: AnchorColumn,
    ) -> Result<Vec<OldReference>, AppError> {
        let rebound = self.rebound();
        let ids: Vec<_> = rebound.keys().collect();
        let mut old = column.read(tx, &ids)?;
        for reference in &mut old {
            if let Some(to) = rebound.get(&reference.anchor_id) {
                reference.current = to.anchor_id;
                reference.moved = to.moved;
                let from = reference.anchor_id;
                column.write(tx, reference.key, from, to.anchor_id, Some(to.binding_no))?;
            }
        }
        Ok(old)
    }
}

impl AnchorColumn {
    /// Hàng đang trỏ các neo đã cho, theo thứ tự khóa.
    pub fn read(
        &self,
        conn: &Connection,
        anchors: &[&Uuid],
    ) -> Result<Vec<OldReference>, AppError> {
        let Self {
            table,
            key,
            anchor,
            binding,
        } = self;
        // Danh sách truyền một tham số để số câu SQL không theo số neo.
        conn.prepare_cached(&format!(
            "SELECT {key}, {anchor}, {} FROM {table}
             WHERE {anchor} IN (SELECT unhex(value) FROM json_each(?1)) ORDER BY {key}",
            binding.unwrap_or("NULL")
        ))?
        .query_map([id_list(anchors)], |row| {
            let anchor_id = Uuid::from_bytes(row.get(1)?);
            Ok(OldReference {
                key: Uuid::from_bytes(row.get(0)?),
                anchor_id,
                binding_no: row.get(2)?,
                current: anchor_id,
                moved: false,
            })
        })?
        .collect::<Result<_, _>>()
        .map_err(AppError::from)
    }

    // Tra theo cả neo đang trỏ: bảng có khóa chính ghép thì cột khóa đứng riêng không có chỉ mục.
    fn write(
        &self,
        tx: &Transaction<'_>,
        id: Uuid,
        from: Uuid,
        to: Uuid,
        binding_no: Option<i64>,
    ) -> Result<(), AppError> {
        let Self {
            table,
            key,
            anchor,
            binding,
        } = self;
        let keys = (id.as_bytes(), from.as_bytes(), to.as_bytes());
        match binding {
            Some(binding) => tx
                .prepare_cached(&format!(
                    "UPDATE {table} SET {anchor} = ?3, {binding} = ?4
                     WHERE {key} = ?1 AND {anchor} = ?2"
                ))?
                .execute(params![keys.0, keys.1, keys.2, binding_no])?,
            None => tx
                .prepare_cached(&format!(
                    "UPDATE {table} SET {anchor} = ?3 WHERE {key} = ?1 AND {anchor} = ?2"
                ))?
                .execute(params![keys.0, keys.1, keys.2])?,
        };
        Ok(())
    }

    /// Trả các hàng về đúng tham chiếu đã ghi trong nhật ký.
    pub fn restore(&self, tx: &Transaction<'_>, old: &[OldReference]) -> Result<(), AppError> {
        for reference in old {
            self.write(
                tx,
                reference.key,
                reference.current,
                reference.anchor_id,
                reference.binding_no,
            )?;
        }
        Ok(())
    }
}

/// Chuỗi JSON của các ID dạng hex, để SQL đổi lại bằng `unhex`.
pub fn id_list<'a>(ids: impl IntoIterator<Item = &'a &'a Uuid>) -> String {
    json!(
        ids.into_iter()
            .map(|id| id.simple().to_string())
            .collect::<Vec<_>>()
    )
    .to_string()
}

/// Số mục mà lượt chia sẽ đụng, để tác giả đọc trước khi chia.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ChapterSplitCounts")]
pub struct SplitCounts {
    /// Cảnh nằm trọn ở nửa sau.
    pub scenes_moved: u32,
    /// Cảnh vắt qua điểm chia, sau lượt chia có phần ở cả hai Chương.
    pub scenes_cut: u32,
    /// Liên kết tên và trích đoạn đi theo nửa sau.
    pub links_moved: u32,
    /// Liên kết tên và trích đoạn vắt qua, ở lại Chương đầu với biên cuối rút ngắn.
    pub links_cut: u32,
    /// Chỗ dùng của ý đi theo nửa sau.
    pub ideas_moved: u32,
    /// Ghi chú đi theo nửa sau.
    pub notes_moved: u32,
    /// Ghi chú và chỗ dùng của ý vắt qua, ở lại Chương đầu.
    pub notes_cut: u32,
    /// Cảnh, tên hay ghi chú đã cần gắn lại từ trước, ở lại Chương đầu.
    pub already_lost: u32,
    /// Việc của mệnh đề gắn cả Chương, ở lại Chương đầu.
    pub propositions_staying: u32,
    /// Điều ghi «Chỉ trong Chương này», ở lại Chương đầu.
    pub only_here_staying: u32,
    /// Quan hệ kéo dài tới hết Chương, được dời biên cuối sang Chương sau.
    pub relations_extended: u32,
    /// Arc, góc nhìn và có mặt ghi cho cả Chương, cả hai Chương cùng có.
    pub shared_by_both: u32,
    /// Bản dịch ở lại Chương đầu và vào Cần rà.
    pub translations_staying: u32,
}

/// Điều cần để đếm trước một lượt chia. Chưa có gì được ghi.
pub struct SplitPreview<'a> {
    pub context_id: ContextId,
    pub source: TextPlace,
    /// Neo đi trọn sang nửa sau, neo vắt qua và neo đã mất từ trước.
    pub moved: &'a [Uuid],
    pub cut: &'a [Uuid],
    pub lost: &'a [Uuid],
}

/// Phần chủ nhận lượt chuyển chữ. Lỗi từ bất kỳ phần nào hủy toàn bộ giao dịch.
pub trait TextMoveHook {
    /// Mã chủ ghi trong danh mục.
    fn part(&self) -> &'static str;

    /// Vai của neo được nối tiếp ở Doc đích khi vắt qua điểm cắt. Vai khác chỉ rút biên cuối.
    fn continuing_roles(&self) -> &'static [&'static str] {
        &[]
    }

    /// Chỉ đọc: góp số mục vào bản xem trước, cả khi mô-đun tắt. Số câu SQL không theo số neo.
    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError>;

    /// Đổi tham chiếu của phần mình và trả nhật ký riêng cho [`Self::undo`].
    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError>;

    /// Trả mọi hàng về như trước `apply`. Bên gọi đã kiểm không gì đổi từ lúc đó, và neo của lượt
    /// chia vẫn còn khi hàm này chạy.
    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError>;
}

/// Đọc nhật ký riêng của một phần. Nhật ký sai dạng trả `db.integrity`.
pub fn read_log<T: serde::de::DeserializeOwned>(log: &Value) -> Result<T, AppError> {
    T::deserialize(log)
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}

/// Ghi nhật ký riêng của một phần.
pub fn write_log(log: &impl Serialize) -> Result<Value, AppError> {
    serde_json::to_value(log)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

/// Đổi số đếm của SQLite sang kiểu của bản xem trước.
pub fn count(value: i64) -> Result<u32, AppError> {
    u32::try_from(value)
        .map_err(|_| AppError::new("internal.bug").with_detail("Split count out of range"))
}

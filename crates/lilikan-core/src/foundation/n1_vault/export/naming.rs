//! Số, dòng đầu và tên tệp Markdown của mọi Chương trong Truyện (P-G29).

use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use rusqlite::{Connection, params};

use super::files::file_name;
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId},
    },
    foundation::n2_library::read_chapters,
};

/// Chỗ đứng của Chương trong Truyện, quyết định tiền tố tên tệp.
enum Place {
    /// Số đang hiện ở trang Truyện.
    Main(i64),
    /// Loại đánh số riêng, kèm tên loại.
    Side(i64, String),
    Unnumbered,
    /// Chương, hoặc Quyển chứa nó, đang ở Lưu trữ nên không có số.
    Archived,
}

pub(in crate::foundation::n1_vault) struct ChapterLabel {
    title: String,
    place: Place,
}

impl ChapterLabel {
    /// Dòng đầu của tệp và của «Sao chép Markdown». Chương chưa tên lấy số thay tên.
    pub(in crate::foundation::n1_vault) fn heading(&self) -> String {
        if !self.title.trim().is_empty() {
            return self.title.clone();
        }
        match &self.place {
            Place::Main(number) => format!("Chương {number}"),
            Place::Side(number, kind) => format!("{kind} {number}"),
            Place::Unnumbered | Place::Archived => "Chưa đặt tên".to_owned(),
        }
    }

    pub(in crate::foundation::n1_vault) fn is_archived(&self) -> bool {
        matches!(self.place, Place::Archived)
    }

    /// Phần đứng trước tên trong tên tệp, đã có dấu nối.
    pub(in crate::foundation::n1_vault) fn prefix(&self) -> String {
        match &self.place {
            Place::Main(number) => format!("{number:03}-"),
            Place::Side(number, _) => format!("NT-{number:03}-"),
            Place::Unnumbered => "KS-".to_owned(),
            Place::Archived => "LT-".to_owned(),
        }
    }
}

/// Nhãn của mọi Chương còn trong Truyện ở nhánh này, theo thứ tự kể, kể cả Chương ở Lưu trữ.
/// Số lấy từ danh sách Chương của N2 nên luôn khớp trang Truyện.
pub(in crate::foundation::n1_vault) fn chapter_labels(
    conn: &Connection,
    context_id: ContextId,
) -> Result<Vec<(ChapterId, ChapterLabel)>, AppError> {
    let numbers: HashMap<_, _> = read_chapters(conn, context_id)?
        .into_iter()
        .map(|chapter| (chapter.chapter_id, chapter.chapter_no))
        .collect();
    let mut stmt = conn.prepare(
        "SELECT c.chapter_id, c.title, k.name, k.numbering = 'own_seq'
         FROM chapter_placements p
         JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN chapter_kinds k ON k.story_id = c.story_id AND k.kind_id = c.kind_id
         JOIN objects o ON o.object_id = c.chapter_id
         WHERE p.context_id = ?1 AND c.detached = 0 AND o.presence = 'present'
         ORDER BY p.sort_key, c.chapter_id",
    )?;
    stmt.query_map(params![context_id.to_bytes()], |row| {
        let id = ChapterId::from_bytes(row.get(0)?);
        let place = match numbers.get(&id) {
            Some(&Some(number)) if row.get(3)? => Place::Side(number, row.get(2)?),
            Some(&Some(number)) => Place::Main(number),
            Some(None) => Place::Unnumbered,
            None => Place::Archived,
        };
        let title = row.get(1)?;
        Ok((id, ChapterLabel { title, place }))
    })?
    .collect::<Result<_, _>>()
    .map_err(Into::into)
}

/// Tên tệp của từng Chương. Xét cả Truyện để một Chương luôn ra cùng tên ở mọi phạm vi xuất.
/// Lỗi đường dẫn quá dài giữ riêng cho Chương gặp nó, không chặn lượt xuất Chương khác.
pub(super) fn file_names(
    directory: &Path,
    labels: &[(ChapterId, ChapterLabel)],
) -> HashMap<ChapterId, Result<String, AppError>> {
    let mut used = HashSet::new();
    // Lần thử kế của mỗi tên gốc, để nhiều Chương chưa tên không dò lại từ đầu.
    let mut copies = HashMap::new();
    labels
        .iter()
        .map(|(id, label)| (*id, unique_name(directory, label, &mut used, &mut copies)))
        .collect()
}

fn unique_name(
    directory: &Path,
    label: &ChapterLabel,
    used: &mut HashSet<String>,
    copies: &mut HashMap<String, usize>,
) -> Result<String, AppError> {
    let (prefix, heading) = (label.prefix(), label.heading());
    let mut name = file_name(directory, &prefix, &heading, "")?;
    let copy = copies.entry(folded(&name)).or_insert(1);
    while !used.insert(folded(&name)) {
        *copy += 1;
        name = file_name(directory, &prefix, &heading, &format!(" ({copy})"))?;
    }
    Ok(name)
}

/// Windows coi hai tên chỉ khác chữ hoa, chữ thường là một tệp.
pub(in crate::foundation::n1_vault) fn folded(name: &str) -> String {
    name.to_lowercase()
}

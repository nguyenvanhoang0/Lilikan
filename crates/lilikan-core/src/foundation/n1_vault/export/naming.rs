//! Số, dòng đầu và tên tệp Markdown của mọi Chương trong Truyện (P-G29).

use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::files::file_name;
use crate::{
    common::{
        core_text::{ExportText, Text, TextLanguage, core_text},
        error::AppError,
        id::{ChapterId, ContextId},
    },
    foundation::{n2_library::read_chapters, n6_framework::configuration::scope_text_language},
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

pub(super) struct ChapterLabel {
    title: String,
    place: Place,
    /// Ngôn ngữ của bài chính; Chương chưa có bài thì theo Truyện.
    language: TextLanguage,
    words: &'static ExportText,
}

impl ChapterLabel {
    /// Dòng đầu của tệp và của «Sao chép Markdown». Chương chưa tên lấy số thay tên.
    pub(super) fn heading(&self) -> String {
        if !self.title.trim().is_empty() {
            return self.title.clone();
        }
        match &self.place {
            Place::Main(number) => self
                .word(&self.words.numbered_chapter)
                .replace("{number}", &number.to_string()),
            Place::Side(number, kind) => format!("{kind} {number}"),
            Place::Unnumbered | Place::Archived => self.word(&self.words.untitled).to_owned(),
        }
    }

    pub(super) fn is_archived(&self) -> bool {
        matches!(self.place, Place::Archived)
    }

    fn prefix(&self) -> String {
        match &self.place {
            Place::Main(number) => format!("{number:03}-"),
            Place::Side(number, _) => {
                format!("{}-{number:03}-", self.word(&self.words.side_prefix))
            }
            Place::Unnumbered => format!("{}-", self.word(&self.words.unnumbered_prefix)),
            Place::Archived => format!("{}-", self.word(&self.words.archived_prefix)),
        }
    }

    fn word(&self, text: &'static Text) -> &'static str {
        text.get(self.language)
    }
}

/// Nhãn của mọi Chương còn trong Truyện ở nhánh này, theo thứ tự kể, kể cả Chương ở Lưu trữ.
/// Số lấy từ danh sách Chương của N2 nên luôn khớp trang Truyện.
pub(super) fn chapter_labels(
    conn: &Connection,
    context_id: ContextId,
) -> Result<Vec<(ChapterId, ChapterLabel)>, AppError> {
    let numbers: HashMap<_, _> = read_chapters(conn, context_id)?
        .into_iter()
        .map(|chapter| (chapter.chapter_id, chapter.chapter_no))
        .collect();
    let words = &core_text()?.export;
    let story: [u8; 16] = conn.query_row(
        "SELECT scope_id FROM contexts WHERE context_id = ?1",
        [context_id.to_bytes()],
        |row| row.get(0),
    )?;
    let story_language = scope_text_language(conn, Uuid::from_bytes(story))?;
    // Bài chính chọn như lượt xuất: `main` đứng đầu theo vị trí rồi ID.
    let mut stmt = conn.prepare(
        "SELECT c.chapter_id, c.title, k.name, k.numbering = 'own_seq',
                (SELECT d.language_tag FROM chapter_docs link JOIN docs d ON d.doc_id = link.doc_id
                 WHERE link.context_id = p.context_id AND link.chapter_id = c.chapter_id
                   AND link.role_code = 'main'
                 ORDER BY link.position, link.doc_id LIMIT 1)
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
        let language: Option<String> = row.get(4)?;
        let label = ChapterLabel {
            title,
            place,
            language: language.map_or(story_language, |tag| TextLanguage::of_tag(&tag)),
            words,
        };
        Ok((id, label))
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
    let unreadable = label.word(&label.words.unreadable_title);
    let mut name = file_name(directory, &prefix, &heading, "", unreadable)?;
    let copy = copies.entry(folded(&name)).or_insert(1);
    while !used.insert(folded(&name)) {
        *copy += 1;
        let suffix = format!(" ({copy})");
        name = file_name(directory, &prefix, &heading, &suffix, unreadable)?;
    }
    Ok(name)
}

/// Windows coi hai tên chỉ khác chữ hoa, chữ thường là một tệp.
pub(super) fn folded(name: &str) -> String {
    name.to_lowercase()
}

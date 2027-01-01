//! N1 · Đọc bản thảo rời (`.docx`, `.md`, `.txt`) và tách Chương, chưa ghi gì vào kho (phiếu P-G34).
//!
//! Hai bước rời nhau để đổi cách tách không phải đọc lại tệp:
//! [`read_manuscript`] đọc tệp thành danh sách khối kèm báo cáo, [`split`] chia khối thành
//! Quyển và Chương. Chương chỉ giữ khoảng khối; cây nội dung của editor dựng từng Chương
//! một bằng [`Manuscript::chapter_content`], để bộ nhớ không giữ hai bản chữ.

mod content;
mod cut;
mod label;
mod legacy;
mod limits;
mod markdown;
mod model;
mod numbers;
mod plain;
mod plan;
mod prefix;
mod quotes;
mod receipt;
mod split;
mod suggest;
mod word;
mod words;

#[cfg(test)]
mod tests;

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

use serde_json::json;
use sha2::{Digest, Sha256};

pub use content::{
    BlankParagraphs, BlockAttrs, DocContent, InlineNode, LinkAttrs, MarkNode, Node,
    blank_paragraphs, merged_content,
};
pub use model::{Loss, Manuscript, ManuscriptFormat, Report};
pub use numbers::{NumberJump, SourceNumber, VolumeNumbers};
pub use quotes::{QuoteStyle, main_quote_style};
pub(in crate::foundation) use receipt::{
    FileImportReceipt, file_import_result, record_file_import,
};
pub use split::{
    ChapterKind, Split, SplitBy, SplitChapter, SplitVolume, split, split_files, split_files_by,
};
pub use suggest::{SplitOption, SplitSuggestion, suggest_split, suggest_split_files};

use self::limits::Limits;
use super::{
    file_errors::with_file_retry,
    import::{archive::ArchiveFile, directory::carried_error},
};
use crate::common::{clock::SystemClock, error::AppError};

/// Đọc một tệp rời ở đường dẫn cục bộ. Tệp nguồn chỉ mở để đọc.
///
/// Lỗi như [`read_manuscript`], cộng lỗi mở và đọc tệp theo P-A23 (`io.permission`, …).
pub fn read_manuscript_file(path: &Path) -> Result<Manuscript, AppError> {
    read_hashed_manuscript_file(path).map(|(manuscript, _)| manuscript)
}

/// Như [`read_manuscript_file`], kèm SHA-256 (hex) của đúng byte vừa đọc, để biết tệp có đổi từ
/// lúc xem trước tới lúc nhập không.
pub fn read_hashed_manuscript_file(path: &Path) -> Result<(Manuscript, String), AppError> {
    let clock = SystemClock::default();
    let file = with_file_retry(&clock, || File::open(path))?;
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut file = ArchiveFile {
        file,
        clock: Some(&clock),
    };
    // Cùng một tệp đang mở cho cả hai lượt, nên đổi tên hay thay tệp ở giữa không làm lệch.
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher).map_err(read_failure)?;
    file.seek(SeekFrom::Start(0)).map_err(read_failure)?;
    let manuscript = read_manuscript(file, &name)?;
    let digest = hasher.finalize();
    let hash = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok((manuscript, hash))
}

/// Đọc một tệp rời; định dạng theo đuôi của `file_name` và phải khớp nội dung.
///
/// Lỗi: `io.unreadable` kèm `detail.reason` (`legacy_doc`, `encrypted`, `wrong_format`,
/// `limit`, `xml_depth`), hoặc `io.legacy_encoding` khi chữ ở bảng mã TCVN3, VNI-Windows.
pub fn read_manuscript(reader: impl Read + Seek, file_name: &str) -> Result<Manuscript, AppError> {
    read_with_limits(reader, file_name, Limits::from_catalog()?)
}

fn read_with_limits(
    mut reader: impl Read + Seek,
    file_name: &str,
    limits: Limits,
) -> Result<Manuscript, AppError> {
    let (stem, extension) = file_name.rsplit_once('.').unwrap_or((file_name, ""));
    let mut magic = Vec::with_capacity(8);
    reader
        .by_ref()
        .take(8)
        .read_to_end(&mut magic)
        .map_err(read_failure)?;
    reader.seek(SeekFrom::Start(0)).map_err(read_failure)?;
    let compound = magic.starts_with(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1");
    match extension.to_ascii_lowercase().as_str() {
        "docx" if compound => Err(compound_reason(reader)?),
        "doc" if compound => Err(rejected("legacy_doc", "Binary Word document")),
        "docx" if magic.starts_with(b"PK") => word::read(reader, stem, limits),
        "md" | "markdown" => {
            markdown::read(&plain::read_text(reader, &magic, limits)?, stem, limits)
        }
        "txt" => plain::read(&plain::read_text(reader, &magic, limits)?, stem, limits),
        _ => Err(rejected(
            "wrong_format",
            "File content does not match its extension",
        )),
    }
}

// `.docx` đặt mật khẩu là tệp OLE có luồng `EncryptedPackage`; còn lại là `.doc` đổi đuôi.
fn compound_reason(mut reader: impl Read) -> Result<AppError, AppError> {
    let needle: Vec<u8> = "EncryptedPackage"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut window = Vec::new();
    loop {
        let read = reader
            .by_ref()
            .take(64 * 1024)
            .read_to_end(&mut window)
            .map_err(read_failure)?;
        if window.windows(needle.len()).any(|part| part == needle) {
            return Ok(rejected("encrypted", "Password protected document"));
        }
        if read == 0 {
            return Ok(rejected("legacy_doc", "Binary Word document"));
        }
        // Giữ phần đuôi để không bỏ sót tên nằm vắt qua hai lượt đọc.
        let keep = window.len().min(needle.len() - 1);
        window.drain(..window.len() - keep);
    }
}

/// `io.unreadable` của tệp rời: `reason` cho màn chọn câu, `message` cho chẩn đoán.
fn rejected(reason: &str, message: impl std::fmt::Display) -> AppError {
    AppError::new("io.unreadable")
        .with_detail(json!({ "reason": reason, "message": message.to_string() }).to_string())
}

// Lỗi đã phân loại (trần, khóa tệp, quyền) giữ nguyên mã; còn lại là tệp hỏng.
fn read_failure(error: io::Error) -> AppError {
    carried_error(&error).unwrap_or_else(|| rejected("wrong_format", error))
}

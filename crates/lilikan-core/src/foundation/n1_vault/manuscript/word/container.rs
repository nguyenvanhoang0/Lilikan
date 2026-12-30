//! Vỏ ZIP của `.docx`. Duyệt thư mục trung tâm bằng đúng bộ kiểm của gói nhập (P-A28);
//! trần chỉ tính trên những phần thật sự đọc, để ảnh nặng không chặn tệp và không che
//! được một phần chữ phình to.

use std::{
    cell::Cell,
    collections::BTreeMap,
    io::{BufReader, Read, Seek, SeekFrom},
    sync::atomic::AtomicBool,
};

use flate2::read::DeflateDecoder;
use zip::ZipArchive;

use super::super::{limits::Limits, read_failure, rejected};
use crate::{
    common::error::AppError,
    foundation::n1_vault::import::{
        ZipProbe,
        archive::{Entry, Metered, archive_error, list_entries, open_index, read_directory},
    },
};

const DISPLAY: &str = "document";
const BUFFER: usize = 64 * 1024;

// Bộ đếm byte dùng chung với gói nhập đòi một cờ hủy; lượt đọc tệp rời chưa có đường hủy.
static NEVER_CANCELLED: AtomicBool = AtomicBool::new(false);

pub(super) struct Container<R> {
    archive: ZipArchive<BufReader<R>>,
    entries: BTreeMap<String, Entry>,
    size: u64,
    limits: Limits,
    // Byte nén của các phần đã mở, và byte giải nén đã đọc từ chúng.
    compressed: u64,
    read: Cell<u64>,
}

impl<R: Read + Seek> Container<R> {
    pub(super) fn open(mut reader: R, limits: Limits) -> Result<Self, AppError> {
        let size = reader.seek(SeekFrom::End(0)).map_err(read_failure)?;
        let mut reader = BufReader::new(reader);
        let mut probe = ZipProbe::default();
        let (start, raw) = read_directory(&mut reader, size, DISPLAY, limits.entries, "entries")
            .map_err(reason)?;
        if raw.iter().any(|entry| entry.is_encrypted()) {
            return Err(rejected("encrypted", "Encrypted ZIP entry"));
        }
        let entries = list_entries(&raw, &mut probe).map_err(reason)?;
        let archive = open_index(reader, DISPLAY, start, &raw, &mut probe).map_err(reason)?;
        Ok(Self {
            archive,
            entries,
            size,
            limits,
            compressed: 0,
            read: Cell::new(0),
        })
    }

    /// Mở một phần; `None` khi tệp không có phần đó.
    pub(super) fn part(&mut self, name: &str) -> Result<Option<BufReader<Metered<'_>>>, AppError> {
        let Some(entry) = self.entries.get(name) else {
            return Ok(None);
        };
        let raw = self
            .archive
            .by_index_raw(entry.index)
            .map_err(|error| reason(archive_error(name, error)))?;
        // Kích thước nén khai trong mục có thể nói dối, nhưng không thể vượt cỡ tệp.
        self.compressed = self
            .compressed
            .saturating_add(raw.compressed_size().min(self.size));
        let cap = self
            .limits
            .bytes
            .min(self.limits.ratio.saturating_mul(self.compressed));
        let inner: Box<dyn Read + '_> = if entry.deflated {
            Box::new(DeflateDecoder::new(raw))
        } else {
            Box::new(raw)
        };
        Ok(Some(BufReader::with_capacity(
            BUFFER,
            Metered {
                inner,
                path: name.to_owned(),
                read: &self.read,
                cap,
                crc: crc32fast::Hasher::new(),
                expected: entry.crc32,
                done: false,
                cancel: &NEVER_CANCELLED,
            },
        )))
    }
}

// Bộ kiểm gói ghi chi tiết bằng chữ; tệp rời cần `reason` để màn nói cách làm tiếp.
fn reason(error: AppError) -> AppError {
    let detail = error.detail.as_deref().unwrap_or_default();
    if error.code != "io.unreadable" || detail.starts_with('{') {
        return error;
    }
    rejected("wrong_format", detail)
}

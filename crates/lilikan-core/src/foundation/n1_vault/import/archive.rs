//! Kiểm gói ZIP theo luồng: duyệt cả thư mục trung tâm trước khi mở mục nào, rồi
//! chuyển các mục cho bộ đọc toàn vẹn dùng chung. Không giải nén ra đĩa.

use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::Path,
};

use flate2::read::DeflateDecoder;
use zip::ZipArchive;

use super::{
    ZipProbe,
    directory::{
        MANIFEST, legacy_if_verified, manifest_from_slice, unreadable, validate_relative_path,
    },
    limits::{Limits, limit_error},
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::package::{
        CodecRegistry, EntrySource, VerifiedPackage, open_package_entries,
    },
};

const CENTRAL_HEADER: &[u8] = b"PK\x01\x02";
const CENTRAL_FIXED: usize = 46;
const UTF8_FLAG: u16 = 1 << 11;
// Bit 0 mã hóa, bit 6 mã hóa mạnh.
const ENCRYPTION_FLAGS: u16 = 1 | 1 << 6;
const STORED: u16 = 0;
const DEFLATED: u16 = 8;

type Archive = ZipArchive<BufReader<File>>;

// Một đầu mục trung tâm, đọc thẳng từ byte của tệp, trước khi crate đổi tên hay cờ.
struct RawEntry {
    name: Vec<u8>,
    flags: u16,
    method: u16,
    crc32: u32,
    disk: u16,
}

struct Entry {
    index: usize,
    crc32: u32,
    deflated: bool,
}

/// Kiểm và mở gói ZIP ở đường dẫn đã chuẩn hóa. Mọi lỗi là `io.unreadable`, trừ
/// `vault.format_newer` và `io.legacy_encoding` như gói thư mục.
pub(super) fn check_zip(
    path: &Path,
    codecs: &CodecRegistry<'_>,
    limits: Limits,
    probe: &mut ZipProbe,
) -> Result<VerifiedPackage, AppError> {
    let display = path.display().to_string();
    let file = File::open(path).map_err(|error| unreadable(&display, error))?;
    let size = file
        .metadata()
        .map_err(|error| unreadable(&display, error))?
        .len();
    // Bản sao tay cầm của cùng tệp để đọc thư mục trung tâm thô; crate luôn đặt lại
    // vị trí tuyệt đối trước mỗi lần đọc.
    let mut central = BufReader::new(
        file.try_clone()
            .map_err(|error| unreadable(&display, error))?,
    );
    let archive =
        ZipArchive::new(BufReader::new(file)).map_err(|error| unreadable(&display, error))?;
    probe.indexed = archive.len();
    if archive.offset() != 0 {
        return Err(unreadable(&display, "Data before the ZIP archive"));
    }
    let start = archive.central_directory_start();
    let raw = read_central_directory(&mut central, start, &display, limits)?;
    let entries = list_entries(&archive, &raw, probe)?;
    if archive.len() != raw.len() {
        return Err(unreadable(
            &display,
            "Central directory entry count mismatch",
        ));
    }
    let mut source = ZipSource {
        archive,
        files: entries
            .keys()
            .filter(|name| !name.ends_with('/'))
            .cloned()
            .collect(),
        entries,
        cap: limits.bytes.min(limits.ratio.saturating_mul(size)),
        read: Cell::new(0),
        opens: 0,
        manifest: None,
    };
    let result = read_package(&mut source, codecs, limits);
    probe.opens = source.opens;
    probe.bytes_read = source.read.get();
    result
}

// Số mục kiểm trước khi xem tên nào; dừng ngay khi vượt trần.
fn read_central_directory(
    reader: &mut BufReader<File>,
    start: u64,
    display: &str,
    limits: Limits,
) -> Result<Vec<RawEntry>, AppError> {
    reader
        .seek(SeekFrom::Start(start))
        .map_err(|error| unreadable(display, error))?;
    let mut entries = Vec::new();
    loop {
        let mut fixed = [0; CENTRAL_FIXED];
        match reader.read_exact(&mut fixed) {
            Ok(()) if fixed.starts_with(CENTRAL_HEADER) => {}
            Ok(()) => break,
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(error) => return Err(unreadable(display, error)),
        }
        if entries.len() as u64 >= limits.files {
            return Err(limit_error(MANIFEST));
        }
        let field = |at: usize| u16::from_le_bytes([fixed[at], fixed[at + 1]]);
        let mut name = vec![0; usize::from(field(28))];
        reader
            .read_exact(&mut name)
            .map_err(|error| unreadable(display, error))?;
        let skip = i64::from(field(30)) + i64::from(field(32));
        reader
            .seek_relative(skip)
            .map_err(|error| unreadable(display, error))?;
        entries.push(RawEntry {
            name,
            flags: field(8),
            method: field(10),
            crc32: u32::from_le_bytes([fixed[16], fixed[17], fixed[18], fixed[19]]),
            disk: field(34),
        });
    }
    Ok(entries)
}

// Lượt duyệt: tên, mã hóa, nhiều đĩa, phương pháp nén, tên trùng. Chưa mở mục nào.
fn list_entries(
    archive: &Archive,
    raw: &[RawEntry],
    probe: &mut ZipProbe,
) -> Result<BTreeMap<String, Entry>, AppError> {
    let mut entries = BTreeMap::new();
    let mut folded = BTreeSet::new();
    for (index, entry) in raw.iter().enumerate() {
        probe.listed = index + 1;
        let name = utf8_name(entry)?;
        let path = name.strip_suffix('/').unwrap_or(name);
        validate_relative_path(path)?;
        if entry.flags & ENCRYPTION_FLAGS != 0 {
            return Err(unreadable(name, "Encrypted ZIP entry"));
        }
        if entry.disk != 0 {
            return Err(unreadable(name, "Multi-disk ZIP entry"));
        }
        if entry.method != STORED && entry.method != DEFLATED {
            return Err(unreadable(
                name,
                format!("Unsupported compression method {}", entry.method),
            ));
        }
        // NTFS không phân biệt hoa thường (MHT-07): hai mục cùng tên gập là trùng.
        if !folded.insert(name.to_lowercase()) {
            return Err(unreadable(name, "Duplicate ZIP entry name"));
        }
        // Crate đổi tên theo trường Unicode Path; chỉ nhận khi tên crate thấy là tên gốc.
        let view = archive
            .by_index_data(index)
            .map_err(|error| unreadable(name, error))?;
        if view.name_raw() != entry.name.as_slice() {
            return Err(unreadable(name, "ZIP entry name is overridden"));
        }
        if view.is_symlink() {
            return Err(unreadable(name, "Unexpected symbolic link"));
        }
        entries.insert(
            name.to_owned(),
            Entry {
                index,
                crc32: entry.crc32,
                deflated: entry.method == DEFLATED,
            },
        );
    }
    Ok(entries)
}

// Tên thuần ASCII, hoặc có cờ UTF-8 và byte là UTF-8 hợp lệ. Không đoán bảng mã.
fn utf8_name(entry: &RawEntry) -> Result<&str, AppError> {
    let flagged = entry.flags & UTF8_FLAG != 0;
    match std::str::from_utf8(&entry.name) {
        Ok(name) if name.is_ascii() || flagged => Ok(name),
        _ => Err(unreadable(
            &entry.name.escape_ascii().to_string(),
            "ZIP entry name is not flagged UTF-8",
        )),
    }
}

fn read_package(
    source: &mut ZipSource,
    codecs: &CodecRegistry<'_>,
    limits: Limits,
) -> Result<VerifiedPackage, AppError> {
    let mut bytes = Vec::new();
    source
        .open(MANIFEST)
        .and_then(|mut reader| reader.read_to_end(&mut bytes))
        .map_err(|error| io_error(MANIFEST, error))?;
    let manifest = manifest_from_slice(&bytes, limits)?;
    for entry in &manifest.files {
        validate_relative_path(&entry.path)?;
    }
    source.manifest = Some(bytes);
    open_package_entries(source, codecs)
        .map_err(|error| legacy_if_verified(|path| source.open(path), &manifest, error))
}

fn io_error(path: &str, error: io::Error) -> AppError {
    match error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<AppError>())
    {
        Some(mapped) => mapped.clone(),
        None => unreadable(path, error),
    }
}

struct ZipSource {
    archive: Archive,
    entries: BTreeMap<String, Entry>,
    files: Vec<String>,
    // Trần chung của byte giải nén: trần byte và tỷ lệ nhân kích thước tệp ZIP.
    cap: u64,
    read: Cell<u64>,
    opens: usize,
    manifest: Option<Vec<u8>>,
}

impl EntrySource for ZipSource {
    fn file_names(&self) -> Vec<String> {
        self.files.clone()
    }

    fn open(&mut self, relative: &str) -> io::Result<Box<dyn Read + '_>> {
        // Manifest đã đọc và đã tính vào trần thì đọc lại từ bộ nhớ.
        if relative == MANIFEST
            && let Some(bytes) = &self.manifest
        {
            return Ok(Box::new(bytes.as_slice()));
        }
        let Some(entry) = self
            .entries
            .get(relative)
            .filter(|_| !relative.ends_with('/'))
        else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Required file missing",
            ));
        };
        self.opens += 1;
        // Đọc byte nén thô rồi tự giải nén: kích thước giải nén khai báo không giới hạn
        // gì ở đây, bộ đếm thấy đúng byte thực ra khỏi bộ giải nén.
        let raw = self
            .archive
            .by_index_raw(entry.index)
            .map_err(io::Error::other)?;
        let inner: Box<dyn Read + '_> = if entry.deflated {
            Box::new(DeflateDecoder::new(raw))
        } else {
            Box::new(raw)
        };
        Ok(Box::new(Metered {
            inner,
            path: relative.to_owned(),
            read: &self.read,
            cap: self.cap,
            crc: crc32fast::Hasher::new(),
            expected: entry.crc32,
            done: false,
        }))
    }
}

// Đếm byte giải nén chung cho cả gói và kiểm CRC khi hết mục.
struct Metered<'a> {
    inner: Box<dyn Read + 'a>,
    path: String,
    read: &'a Cell<u64>,
    cap: u64,
    crc: crc32fast::Hasher,
    expected: u32,
    done: bool,
}

impl Read for Metered<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() || self.done {
            return Ok(0);
        }
        let total = self.read.get();
        // Xin tối đa phần còn lại cộng một byte: vượt trần thì dừng ở đúng byte đó.
        let room = self.cap.saturating_sub(total).saturating_add(1);
        let wanted = usize::try_from(room).map_or(buffer.len(), |room| room.min(buffer.len()));
        let count = self.inner.read(&mut buffer[..wanted])?;
        if count == 0 {
            self.done = true;
            if self.crc.clone().finalize() != self.expected {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "ZIP entry CRC-32 mismatch",
                ));
            }
            return Ok(0);
        }
        let total = total.saturating_add(count as u64);
        self.read.set(total);
        if total > self.cap {
            return Err(io::Error::other(limit_error(&self.path)));
        }
        self.crc.update(&buffer[..count]);
        Ok(count)
    }
}

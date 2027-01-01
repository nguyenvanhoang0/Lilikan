//! Kiểm gói ZIP theo luồng: duyệt cả thư mục trung tâm trước khi mở mục nào, rồi
//! chuyển các mục cho bộ đọc toàn vẹn dùng chung và cho bước dựng vùng tạm.

use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use flate2::read::DeflateDecoder;
use sha2::{Digest, Sha256};
use zip::{ZipArchive, result::ZipError};

use super::{
    ZipProbe,
    directory::{
        INVALID_PATH, MANIFEST, carried_error, legacy_if_verified, manifest_from_slice, unreadable,
        valid_relative_path, validate_relative_path,
    },
    limits::{Limits, limit_error},
};
use crate::{
    common::{clock::Clock, error::AppError},
    foundation::n1_vault::{
        file_errors::with_file_retry,
        package::{
            CodecRegistry, EntrySource, PackageManifest, VerifiedPackage, open_package_entries,
        },
    },
};

const CENTRAL_HEADER: &[u8] = b"PK\x01\x02";
const CENTRAL_FIXED: usize = 46;
const END_HEADER: &[u8] = b"PK\x05\x06";
const END_FIXED: usize = 22;
const ZIP64_LOCATOR: &[u8] = b"PK\x06\x07";
const ZIP64_LOCATOR_FIXED: usize = 20;
const ZIP64_END: &[u8] = b"PK\x06\x06";
const ZIP64_END_FIXED: usize = 56;
const UTF8_FLAG: u16 = 1 << 11;
// Bit 0 mã hóa, bit 6 mã hóa mạnh.
const ENCRYPTION_FLAGS: u16 = 1 | 1 << 6;
const STORED: u16 = 0;
const DEFLATED: u16 = 8;

type Archive<'a> = ZipArchive<BufReader<ArchiveFile<'a>>>;

// Một đầu mục trung tâm, đọc thẳng từ byte của tệp, trước khi crate đổi tên hay cờ.
pub(in crate::foundation::n1_vault) struct RawEntry {
    name: Vec<u8>,
    flags: u16,
    method: u16,
    crc32: u32,
    disk: u16,
}

pub(in crate::foundation::n1_vault) struct Entry {
    pub index: usize,
    pub crc32: u32,
    pub deflated: bool,
}

impl RawEntry {
    pub(in crate::foundation::n1_vault) fn is_encrypted(&self) -> bool {
        self.flags & ENCRYPTION_FLAGS != 0
    }
}

/// Kiểm và mở gói ZIP ở đường dẫn đã chuẩn hóa. Mọi lỗi là `io.unreadable`, trừ
/// `vault.format_newer` và `io.legacy_encoding` như gói thư mục.
pub(super) fn check_zip(
    path: &Path,
    codecs: &CodecRegistry<'_>,
    limits: Limits,
    probe: &mut ZipProbe,
) -> Result<(VerifiedPackage, [u8; 32]), AppError> {
    let cancel = AtomicBool::new(false);
    let mut source = open_zip(path, limits, probe, &cancel, None)?;
    let result = source
        .read_manifest(limits)
        .and_then(|manifest| source.verify(&manifest, codecs));
    probe.opens = source.opens;
    probe.bytes_read = source.read.get();
    result
}

/// Kiểm thư mục trung tâm một lần trước mọi lượt mở nội dung của ZIP.
/// Khi dựng vùng tạm, đồng hồ của lượt nhập dùng để thử lại lỗi khóa theo P-A23.
pub(super) fn open_zip<'a>(
    path: &Path,
    limits: Limits,
    probe: &mut ZipProbe,
    cancel: &'a AtomicBool,
    clock: Option<&'a dyn Clock>,
) -> Result<ZipSource<'a>, AppError> {
    check_cancel(cancel)?;
    let display = path.display().to_string();
    let file = file_io(clock, || {
        #[cfg(test)]
        if clock.is_some() {
            return crate::common::file_ops::open(
                "import.zip_open",
                std::fs::OpenOptions::new().read(true),
                path,
            );
        }
        File::open(path)
    })
    .map_err(|error| io_error(&display, error))?;
    let size = file_io(clock, || file.metadata())
        .map_err(|error| io_error(&display, error))?
        .len();
    // Đọc thư mục trung tâm thô, có trần số mục, trước khi crate lập chỉ mục. Bản sao
    // tay cầm dùng chung tệp; crate luôn đặt lại vị trí tuyệt đối trước mỗi lần đọc.
    let cloned = file_io(clock, || file.try_clone()).map_err(|error| io_error(&display, error))?;
    let mut central = BufReader::new(ArchiveFile {
        file: cloned,
        clock,
    });
    let (start, raw) = read_directory(&mut central, size, &display, limits.files, MANIFEST)?;
    // Lượt duyệt chạy trên danh sách thô: crate gộp tên trùng hệt trong chỉ mục.
    let entries = list_entries(&raw, probe)?;
    let archive = open_index(
        BufReader::new(ArchiveFile { file, clock }),
        &display,
        start,
        &raw,
        probe,
    )?;
    Ok(ZipSource {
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
        cancel,
    })
}

/// Đọc thư mục trung tâm thô: vị trí đầu và mọi đầu mục. Vượt `files` mục thì báo
/// `limit` kèm `label`; dùng chung cho gói nhập và tệp rời (P-G34).
pub(in crate::foundation::n1_vault) fn read_directory<R: Read + Seek>(
    reader: &mut R,
    size: u64,
    display: &str,
    files: u64,
    label: &str,
) -> Result<(u64, Vec<RawEntry>), AppError> {
    let (start, count) = locate_central_directory(reader, size, display)?;
    if count > files {
        return Err(limit_error(label));
    }
    let raw = read_central_directory(reader, start, display, files, label)?;
    if raw.len() as u64 != count {
        return Err(unreadable(
            display,
            "Central directory entry count mismatch",
        ));
    }
    Ok((start, raw))
}

/// Lập chỉ mục của crate cho danh sách đã qua `list_entries` và đối chiếu hai bên.
pub(in crate::foundation::n1_vault) fn open_index<R: Read + Seek>(
    reader: R,
    display: &str,
    start: u64,
    raw: &[RawEntry],
    probe: &mut ZipProbe,
) -> Result<ZipArchive<R>, AppError> {
    let archive = ZipArchive::new(reader).map_err(|error| archive_error(display, error))?;
    probe.indexed = archive.len();
    if archive.offset() != 0
        || archive.central_directory_start() != start
        || archive.len() != raw.len()
    {
        return Err(unreadable(
            display,
            "ZIP central directory location mismatch",
        ));
    }
    check_index(&archive, raw)?;
    Ok(archive)
}

// Bản ghi cuối phải kết thúc đúng ở cuối tệp; có bộ định vị ZIP64 thì dùng bản ghi
// cuối ZIP64. Trả vị trí đầu và số mục khai báo của thư mục trung tâm.
fn locate_central_directory<R: Read + Seek>(
    reader: &mut R,
    size: u64,
    display: &str,
) -> Result<(u64, u64), AppError> {
    let tail_length = size.min((END_FIXED + usize::from(u16::MAX)) as u64);
    let mut tail = vec![0; tail_length as usize];
    read_at(reader, size - tail_length, &mut tail, display)?;
    let Some(at) = (0..tail.len().saturating_sub(END_FIXED - 1))
        .rev()
        .find(|&at| {
            tail[at..].starts_with(END_HEADER)
                && at + END_FIXED + usize::from(le16(&tail, at + 20)) == tail.len()
        })
    else {
        return Err(unreadable(
            display,
            "ZIP end of central directory not found",
        ));
    };
    if le16(&tail, at + 4) != 0 || le16(&tail, at + 6) != 0 {
        return Err(unreadable(display, "Multi-disk ZIP archive"));
    }
    let end = size - tail_length + at as u64;
    if let Some(locator) = end.checked_sub(ZIP64_LOCATOR_FIXED as u64) {
        let mut bytes = [0; ZIP64_LOCATOR_FIXED];
        read_at(reader, locator, &mut bytes, display)?;
        if bytes.starts_with(ZIP64_LOCATOR) {
            let mut record = [0; ZIP64_END_FIXED];
            read_at(reader, le64(&bytes, 8), &mut record, display)?;
            if !record.starts_with(ZIP64_END) {
                return Err(unreadable(
                    display,
                    "ZIP64 end of central directory not found",
                ));
            }
            return Ok((le64(&record, 48), le64(&record, 32)));
        }
    }
    Ok((
        u64::from(le32(&tail, at + 16)),
        u64::from(le16(&tail, at + 10)),
    ))
}

fn read_at<R: Read + Seek>(
    reader: &mut R,
    position: u64,
    buffer: &mut [u8],
    display: &str,
) -> Result<(), AppError> {
    reader
        .seek(SeekFrom::Start(position))
        .and_then(|_| reader.read_exact(buffer))
        .map_err(|error| io_error(display, error))
}

fn le16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn le32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn le64(bytes: &[u8], at: usize) -> u64 {
    let mut word = [0; 8];
    word.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(word)
}

// Liệt kê đầu mục thô; trần số mục chặn cả khi số khai báo ở bản ghi cuối sai.
fn read_central_directory<R: Read + Seek>(
    reader: &mut R,
    start: u64,
    display: &str,
    files: u64,
    label: &str,
) -> Result<Vec<RawEntry>, AppError> {
    reader
        .seek(SeekFrom::Start(start))
        .map_err(|error| io_error(display, error))?;
    let mut entries = Vec::new();
    loop {
        let mut fixed = [0; CENTRAL_FIXED];
        match reader.read_exact(&mut fixed) {
            Ok(()) if fixed.starts_with(CENTRAL_HEADER) => {}
            Ok(()) => break,
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(error) => return Err(io_error(display, error)),
        }
        if entries.len() as u64 >= files {
            return Err(limit_error(label));
        }
        let field = |at: usize| le16(&fixed, at);
        let mut name = vec![0; usize::from(field(28))];
        reader
            .read_exact(&mut name)
            .map_err(|error| io_error(display, error))?;
        let skip = i64::from(field(30)) + i64::from(field(32));
        reader
            .seek_relative(skip)
            .map_err(|error| io_error(display, error))?;
        entries.push(RawEntry {
            name,
            flags: field(8),
            method: field(10),
            crc32: le32(&fixed, 16),
            disk: field(34),
        });
    }
    Ok(entries)
}

// Lượt duyệt: tên, mã hóa, nhiều đĩa, phương pháp nén, tên trùng. Chưa lập chỉ mục,
// chưa mở mục nào.
pub(in crate::foundation::n1_vault) fn list_entries(
    raw: &[RawEntry],
    probe: &mut ZipProbe,
) -> Result<BTreeMap<String, Entry>, AppError> {
    let mut entries = BTreeMap::new();
    let mut folded = BTreeMap::new();
    for (index, entry) in raw.iter().enumerate() {
        probe.listed = index + 1;
        let name = utf8_name(entry)?;
        // Mục thư mục kiểm phần tên trước dấu `/` cuối, báo lỗi bằng tên nguyên văn.
        let path = name.strip_suffix('/').unwrap_or(name);
        if !valid_relative_path(path) {
            return Err(unreadable(name, INVALID_PATH));
        }
        if entry.is_encrypted() {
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
        if let Some(first) = folded.insert(name.to_lowercase(), name) {
            return Err(unreadable(
                name,
                format!("Duplicate ZIP entry name; conflicts with {first}"),
            ));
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

// Chỉ mục của crate cho danh sách đã qua lượt duyệt. Crate đổi tên theo trường Unicode
// Path; chỉ nhận khi tên crate thấy là tên gốc, và không nhận symlink.
fn check_index<R: Read + Seek>(archive: &ZipArchive<R>, raw: &[RawEntry]) -> Result<(), AppError> {
    for (index, entry) in raw.iter().enumerate() {
        let name = entry.name.escape_ascii().to_string();
        let view = archive
            .by_index_data(index)
            .map_err(|error| archive_error(&name, error))?;
        if view.name_raw() != entry.name.as_slice() {
            return Err(unreadable(&name, "ZIP entry name is overridden"));
        }
        if view.is_symlink() {
            return Err(unreadable(&name, "Unexpected symbolic link"));
        }
    }
    Ok(())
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

impl ZipSource<'_> {
    pub(super) fn read_manifest(&mut self, limits: Limits) -> Result<PackageManifest, AppError> {
        let mut bytes = Vec::new();
        self.open(MANIFEST)
            .and_then(|mut reader| reader.read_to_end(&mut bytes))
            .map_err(|error| io_error(MANIFEST, error))?;
        let manifest = manifest_from_slice(&bytes, limits)?;
        for entry in &manifest.files {
            validate_relative_path(&entry.path)?;
        }
        // Thư mục tường minh chỉ hợp lệ khi là cha của một tệp kê khai (quyết định TL §2).
        // Tệp thừa do bộ đọc chung đối chiếu; cả hai trước khi mở nội dung còn lại.
        let parents: BTreeSet<&str> = manifest
            .files
            .iter()
            .flat_map(|entry| {
                entry
                    .path
                    .match_indices('/')
                    .map(|(at, _)| &entry.path[..=at])
            })
            .collect();
        if let Some(stray) = self
            .entries
            .keys()
            .find(|name| name.ends_with('/') && !parents.contains(name.as_str()))
        {
            return Err(unreadable(
                stray,
                "Directory is not a parent of a declared file",
            ));
        }
        self.manifest = Some(bytes);
        Ok(manifest)
    }

    pub(super) fn verify(
        &mut self,
        manifest: &PackageManifest,
        codecs: &CodecRegistry<'_>,
    ) -> Result<(VerifiedPackage, [u8; 32]), AppError> {
        open_package_entries(self, codecs)
            .map_err(|error| legacy_if_verified(|path| self.open(path), manifest, error))
    }

    /// Đối chiếu từng tệp với kê khai theo luồng, không giữ bản ghi nào.
    pub(super) fn verify_files(&mut self, manifest: &PackageManifest) -> Result<(), AppError> {
        let mut present: BTreeSet<String> = self.files.iter().cloned().collect();
        present.remove(MANIFEST);
        for entry in &manifest.files {
            let path = entry.path.as_str();
            if !present.remove(path) {
                return Err(unreadable(path, "Required file missing or declared twice"));
            }
            let mut digest = Sha256::new();
            let bytes = self
                .open(path)
                .and_then(|mut reader| io::copy(&mut reader, &mut digest))
                .map_err(|error| io_error(path, error))?;
            if bytes != entry.bytes || format!("{:x}", digest.finalize()) != entry.sha256 {
                return Err(unreadable(path, "File size or SHA-256 mismatch"));
            }
        }
        if let Some(extra) = present.first() {
            return Err(unreadable(extra, "File is not declared in manifest"));
        }
        Ok(())
    }

    pub(super) fn manifest_bytes(&self) -> &[u8] {
        self.manifest.as_deref().unwrap_or_default()
    }

    pub(super) fn start_copy(&self) {
        // Mỗi lượt kiểm cùng trần cho một bản gói; manifest lấy từ bộ nhớ.
        self.read.set(self.manifest_bytes().len() as u64);
    }
}

// Thử lại ở mỗi thao tác File, trước khi bộ đọc ZIP hoặc bộ giải nén xử lý byte.
fn file_io<T>(
    clock: Option<&dyn Clock>,
    mut operation: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    match clock {
        Some(clock) => with_file_retry(clock, operation).map_err(io::Error::other),
        None => operation(),
    }
}

pub(in crate::foundation::n1_vault) struct ArchiveFile<'a> {
    pub file: File,
    pub clock: Option<&'a dyn Clock>,
}

impl Read for ArchiveFile<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        file_io(self.clock, || self.file.read(buffer))
    }
}

impl Seek for ArchiveFile<'_> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        file_io(self.clock, || self.file.seek(position))
    }
}

pub(in crate::foundation::n1_vault) fn archive_error(path: &str, error: ZipError) -> AppError {
    if let ZipError::Io(io) = &error
        && let Some(error) = carried_error(io)
    {
        return error;
    }
    unreadable(path, error)
}

pub(in crate::foundation::n1_vault) fn io_error(path: &str, error: io::Error) -> AppError {
    carried_error(&error).unwrap_or_else(|| unreadable(path, error))
}

pub(super) fn check_cancel(cancel: &AtomicBool) -> Result<(), AppError> {
    if cancel.load(Ordering::Relaxed) {
        return Err(AppError::new("op.cancelled"));
    }
    Ok(())
}

pub(super) struct ZipSource<'a> {
    archive: Archive<'a>,
    entries: BTreeMap<String, Entry>,
    files: Vec<String>,
    // Trần chung của byte giải nén: trần byte và tỷ lệ nhân kích thước tệp ZIP.
    cap: u64,
    read: Cell<u64>,
    opens: usize,
    manifest: Option<Vec<u8>>,
    cancel: &'a AtomicBool,
}

impl EntrySource for ZipSource<'_> {
    fn file_names(&self) -> Vec<String> {
        self.files.clone()
    }

    fn open(&mut self, relative: &str) -> io::Result<Box<dyn Read + '_>> {
        check_cancel(self.cancel).map_err(io::Error::other)?;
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
        #[cfg(test)]
        crate::common::breakpoint::hit(if relative == MANIFEST {
            "import.zip_manifest_open"
        } else {
            "import.zip_payload_open"
        })
        .map_err(io::Error::other)?;
        self.opens += 1;
        // Đọc byte nén thô rồi tự giải nén: kích thước giải nén khai báo không giới hạn
        // gì ở đây, bộ đếm thấy đúng byte thực ra khỏi bộ giải nén.
        let raw = self
            .archive
            .by_index_raw(entry.index)
            .map_err(|error| io::Error::other(archive_error(relative, error)))?;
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
            cancel: self.cancel,
        }))
    }
}

// Đếm byte giải nén chung cho cả gói và kiểm CRC khi hết mục.
pub(in crate::foundation::n1_vault) struct Metered<'a> {
    pub inner: Box<dyn Read + 'a>,
    pub path: String,
    pub read: &'a Cell<u64>,
    pub cap: u64,
    pub crc: crc32fast::Hasher,
    pub expected: u32,
    pub done: bool,
    pub cancel: &'a AtomicBool,
}

impl Read for Metered<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() || self.done {
            return Ok(0);
        }
        check_cancel(self.cancel).map_err(io::Error::other)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    // Cờ đổi giữa hai lần đọc của bộ kiểm thì byte tiếp theo chưa được đọc.
    #[test]
    fn metered_validation_can_stop_between_reads() {
        let cancel = AtomicBool::new(false);
        let count = Cell::new(0);
        let mut reader = Metered {
            inner: Box::new(&b"two blocks"[..]),
            path: MANIFEST.to_owned(),
            read: &count,
            cap: 10,
            crc: crc32fast::Hasher::new(),
            expected: 0,
            done: false,
            cancel: &cancel,
        };
        let mut block = [0; 3];
        assert_eq!(reader.read(&mut block).unwrap(), block.len());
        cancel.store(true, Ordering::Relaxed);
        let error = reader.read(&mut block).unwrap_err();
        assert_eq!(io_error(MANIFEST, error).code, "op.cancelled");
        assert_eq!(count.get(), 3);
    }
}

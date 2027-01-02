//! Bộ Markdown và tệp «Đọc trước» đặt cạnh các gói, để mở được khi không có Lilikan (17 §7.3, P-A94).
//! Chỉ để đọc: phục hồi không dùng tệp nào ở đây, và lỗi ở đây không làm hỏng lượt sao lưu.

use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Mutex, atomic::AtomicBool},
};

use rusqlite::OptionalExtension;
use unicode_segmentation::UnicodeSegmentation;

use super::{
    Backup, BackupRequest,
    publications::{self, Publication, Source},
    queue::lock,
    runner::check_cancelled,
    support,
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        package::{BACKUP_PACKAGE, PackageScope, StagingIo},
        storage::DbFile,
    },
};
use ledger::{Entry, Shelf};
use plan::Plan;

mod content;
mod documents;
mod files;
mod guide;
mod ledger;
mod numbering;
mod plan;

/// Độ dài tên Truyện, Quyển, kho trong tên thư mục, để tên Chương còn chỗ trong trần đường dẫn.
const FOLDER_TITLE_CHARS: usize = 40;
const DRAFTS: &str = "Bản thảo";
const STANDALONE_DRAFTS: &str = "Bản thảo độc lập";
const UNTITLED: &str = "Chưa đặt tên";

/// Hai kho trong cùng tiến trình có thể dùng chung nơi lưu: chọn tên và ghi phải liền nhau.
static WRITING: Mutex<()> = Mutex::new(());

impl Backup<'_> {
    /// Đưa các tệp đọc được theo kịp gói hiện hành của phạm vi. Chỉ trả `op.cancelled`; lỗi khác bỏ qua vì
    /// gói đã công bố, lượt sao lưu sau sẽ làm lại.
    pub(super) fn refresh_readable(
        &self,
        req: &BackupRequest<'_>,
        source: Source,
        cancel: &AtomicBool,
    ) -> Result<(), AppError> {
        match self.write_readable(req, source, cancel) {
            Err(error) if error.code == "op.cancelled" => Err(error),
            _ => Ok(()),
        }
    }

    fn write_readable(
        &self,
        req: &BackupRequest<'_>,
        source: Source,
        cancel: &AtomicBool,
    ) -> Result<(), AppError> {
        let _writing = lock(&WRITING);
        check_cancelled(cancel)?;
        let io = StagingIo(Some(self.clock));
        let base = support::destination(io, req.destination)?;
        let shelf_root = base.join(support::BACKUP_FOLDER);
        let Some((package, info)) =
            publications::current_publication(io, &support::root(io, &base, source)?)?
        else {
            return Ok(());
        };
        let vault_name = self.vault_name(&base)?;
        let mut shelf = Shelf::open(io, &shelf_root, source.vault_id, &vault_name)?;

        let written = if source.scope == PackageScope::Library {
            self.drop_missing_scopes(&mut shelf, cancel)
        } else {
            self.rewrite_scope(&mut shelf, req, source.scope, &package, &info, cancel)
        };
        if let Err(error) = &written
            && error.code == "op.cancelled"
        {
            return written;
        }
        self.note_library(&mut shelf, req, &base)?;
        shelf.write_guide(&vault_name, cancel)?;
        written
    }

    /// Dựng lại các tệp của một Truyện hay bản thảo độc lập từ chính gói vừa công bố.
    fn rewrite_scope(
        &self,
        shelf: &mut Shelf<'_>,
        req: &BackupRequest<'_>,
        scope: PackageScope,
        package: &Path,
        info: &Publication,
        cancel: &AtomicBool,
    ) -> Result<(), AppError> {
        let previous = shelf.take(scope);
        if let Some(entry) = &previous
            && entry.followed == Some(info.generation.id)
        {
            shelf.ledger.entries.extend(previous);
            return Ok(());
        }
        let mut entry = previous.unwrap_or_else(|| Entry::new(scope));
        entry.followed = None;
        let result =
            content::read(shelf.io, &package.join(BACKUP_PACKAGE), scope).and_then(|text| {
                entry.title.clone_from(&text.title);
                entry.local_time = self.local_time(req, info)?;
                entry.directory = shelf.relative(package)?;
                let plan = Plan::new(shelf, &entry, text, cancel)?;
                entry.folder = plan.folder;
                entry.skipped = plan.skipped;
                entry.has_working = plan.has_working;
                entry.has_translation = plan.has_translation;
                // Ghi ý định trước: bị ngắt giữa chừng thì lượt sau vẫn nhận ra tệp nào do Lilikan ghi.
                files::intend(&mut entry.files, &plan.targets);
                shelf.ledger.entries.push(entry.clone());
                shelf.save()?;
                shelf.take(scope);
                let complete = shelf
                    .files()
                    .apply(&mut entry.files, &plan.targets, cancel)?;
                entry.followed = (complete && !plan.blocked).then_some(info.generation.id);
                Ok(())
            });
        shelf.take(scope);
        // Chưa đọc được gói lần nào thì chưa có gì để nêu ở «Đọc trước».
        if !entry.directory.is_empty() {
            shelf.ledger.entries.push(entry);
        }
        shelf.save()?;
        result
    }

    /// Lượt Toàn Thư viện dọn tệp của Truyện đã xóa và bản thảo đã vào Truyện: gói của chính chúng không
    /// chạy nữa nên không lượt nào khác dọn được.
    fn drop_missing_scopes(
        &self,
        shelf: &mut Shelf<'_>,
        cancel: &AtomicBool,
    ) -> Result<(), AppError> {
        let mut gone = Vec::new();
        for entry in &shelf.ledger.entries {
            if self.is_gone(entry.scope)? {
                gone.push(entry.scope);
            }
        }
        let mut result = Ok(());
        for mut entry in std::mem::take(&mut shelf.ledger.entries) {
            if result.is_ok() && gone.contains(&entry.scope) {
                match shelf.files().apply(&mut entry.files, &[], cancel) {
                    Ok(true) => continue,
                    Ok(false) => {}
                    Err(error) => result = Err(error),
                }
            }
            shelf.ledger.entries.push(entry);
        }
        shelf.save()?;
        result
    }

    /// Truyện đã xóa vĩnh viễn, hoặc bản thảo không còn là mục riêng ở Thư viện.
    fn is_gone(&self, scope: PackageScope) -> Result<bool, AppError> {
        match support::scope_title(self.vault, scope) {
            Ok(_) => Ok(false),
            Err(error) if error.code == "notfound.object" => Ok(true),
            Err(error) => Err(error),
        }
    }

    /// Dòng của gói Toàn Thư viện, kể cả gói có từ trước khi có tệp «Đọc trước».
    fn note_library(
        &self,
        shelf: &mut Shelf<'_>,
        req: &BackupRequest<'_>,
        base: &Path,
    ) -> Result<(), AppError> {
        let source = support::source(self.vault, PackageScope::Library)?;
        let root = support::root(shelf.io, base, source)?;
        shelf.take(PackageScope::Library);
        if let Some((directory, info)) = publications::current_publication(shelf.io, &root)? {
            let entry = Entry {
                local_time: self.local_time(req, &info)?,
                directory: shelf.relative(&directory)?,
                ..Entry::new(PackageScope::Library)
            };
            shelf.ledger.entries.push(entry);
        }
        Ok(())
    }

    /// Tên thư mục kho, không phải tên nơi lưu: nơi lưu có thể là ổ USB chung của nhiều kho.
    fn vault_name(&self, destination: &Path) -> Result<String, AppError> {
        let folder: Option<String> = self.vault.read(DbFile::Workspace, |conn| {
            Ok(conn
                .query_row(
                    "SELECT vault_folder FROM vault_info WHERE singleton = 1",
                    [],
                    |row| row.get(0),
                )
                .optional()?
                .flatten())
        })?;
        let folder = folder.as_deref().map_or(destination, Path::new);
        Ok(folder.file_name().map_or_else(
            // Kho đặt ngay ở gốc ổ đĩa thì không có tên thư mục.
            || "Kho Lilikan".to_owned(),
            |name| name.to_string_lossy().into_owned(),
        ))
    }

    /// Giờ của bản theo lịch của máy lúc sao lưu.
    fn local_time(&self, req: &BackupRequest<'_>, info: &Publication) -> Result<String, AppError> {
        let seconds = info.published_utc_ms.div_euclid(1_000) + i64::from(req.tz_offset_min) * 60;
        self.vault.read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT strftime('%H:%M ngày %d/%m/%Y', ?1, 'unixepoch')",
                [seconds],
                |row| row.get(0),
            )?)
        })
    }
}

/// Đường dẫn tương đối, ngăn bằng `/`, tới băm của những nội dung Lilikan đã ghi hoặc sắp ghi vào đó.
type Files = BTreeMap<String, Vec<String>>;

/// Cắt ở ranh giới chữ đọc được, không tách dấu khỏi chữ.
fn short_title(title: &str) -> String {
    let mut short = String::new();
    let mut length = 0;
    for cluster in title.trim().graphemes(true) {
        length += cluster.chars().count();
        if length > FOLDER_TITLE_CHARS {
            break;
        }
        short.push_str(cluster);
    }
    short
}

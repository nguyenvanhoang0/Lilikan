//! Tệp tạm của lượt xuất gói bị ngắt khi app tắt hay sập (P-C50). Nơi tệp được nhớ ở dữ liệu máy, không ở kho, vì
//! kho chỉ đọc cũng xuất được; lần mở app sau đọc lại và dọn.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use lilikan_core::foundation::n1_vault::export::temporary_name;
use uuid::Uuid;

const NOTES: &str = "package-exports";

/// Lời nhắn về một lượt đang chạy. Lượt kết thúc và tệp tạm đã dọn thì bỏ lời nhắn.
pub(super) struct Note {
    file: PathBuf,
    temporary: PathBuf,
}

/// Ghi nơi tệp tạm trước khi tệp đó ra đời. Không ghi được thì vẫn xuất: chỉ mất việc dọn hộ khi app sập.
pub(super) fn note_temporary(data: &Path, job_id: Uuid, temporary: &Path) -> Option<Note> {
    let notes = data.join(NOTES);
    let file = notes.join(job_id.to_string());
    fs::create_dir_all(&notes).ok()?;
    fs::write(&file, temporary.to_str()?).ok()?;
    Some(Note {
        file,
        temporary: temporary.to_path_buf(),
    })
}

impl Drop for Note {
    fn drop(&mut self) {
        if is_gone(&self.temporary) {
            let _ = fs::remove_file(&self.file);
        }
    }
}

fn is_gone(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

/// Dọn tệp tạm của các lượt bị ngắt ở lần chạy trước. Danh sách đọc ngay, trước khi có lượt xuất mới; phần dọn
/// trả về để chạy ở luồng khác, vì nơi lưu có thể là ổ chậm. Ổ đang rút ra thì giữ lời nhắn cho lần sau.
pub(crate) fn clean_interrupted_exports(data: &Path) -> impl FnOnce() + Send + 'static {
    let notes: Vec<_> = fs::read_dir(data.join(NOTES))
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .collect();
    move || {
        for note in notes {
            clean(&note);
        }
    }
}

fn clean(note: &Path) {
    let expected = note
        .file_name()
        .and_then(|name| Uuid::parse_str(name.to_str()?).ok())
        .map(temporary_name);
    let Some(temporary) = fs::read_to_string(note).ok().map(PathBuf::from) else {
        return;
    };
    // Chỉ xóa đúng tên do lượt xuất đặt, để lời nhắn hỏng không xóa nhầm tệp của tác giả.
    let ours = expected.is_some_and(|name| temporary.file_name() == Some(name.as_ref()));
    if ours && fs::symlink_metadata(&temporary).is_ok_and(|found| found.is_file()) {
        let _ = fs::remove_file(&temporary);
    }
    let folder_present = temporary.parent().is_some_and(Path::is_dir);
    if !ours || (folder_present && is_gone(&temporary)) {
        let _ = fs::remove_file(note);
    }
}

//! Dọn bản chụp lúc sập WebView2 để lại trong thư mục dữ liệu của nó (P-G42).

use std::{
    fs,
    path::Path,
    time::{Duration, SystemTime},
};

/// Xóa bản chụp cũ hơn `retention`. Tệp đang bị giữ hoặc không đọc được thì để lại cho lần mở sau.
pub(super) fn remove_expired(directory: &Path, now: SystemTime, retention: Duration) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let expired = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("dmp"))
            // `DirEntry::metadata` không đi theo liên kết.
            && entry
                .metadata()
                .ok()
                .filter(fs::Metadata::is_file)
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|modified| now.duration_since(modified).ok())
                .is_some_and(|age| age > retention);
        if expired {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-G42 ca P3: chỉ bản chụp quá hạn bị xóa; tệp khác, thư mục và thư mục chưa có thì bỏ qua.
    #[test]
    fn g42_removes_only_expired_dumps() {
        let directory = tempfile::tempdir().unwrap();
        let retention = Duration::from_secs(14 * 24 * 60 * 60);
        let now = SystemTime::now();
        let old = now - retention - Duration::from_secs(1);
        let write = |name: &str, modified| {
            let file = fs::File::create(directory.path().join(name)).unwrap();
            file.set_modified(modified).unwrap();
        };
        write("old.dmp", old);
        write("fresh.dmp", now - retention + Duration::from_secs(60));
        write("future.dmp", now + Duration::from_secs(60));
        write("metadata", old);
        fs::create_dir(directory.path().join("folder.dmp")).unwrap();

        remove_expired(directory.path(), now, retention);
        remove_expired(&directory.path().join("missing"), now, retention);

        let mut left: Vec<_> = fs::read_dir(directory.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(left, ["folder.dmp", "fresh.dmp", "future.dmp", "metadata"]);
    }
}

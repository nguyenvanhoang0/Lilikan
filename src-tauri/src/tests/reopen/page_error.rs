//! Công bố lỗi của trang cho tiến trình cha: một lần, đủ câu, giữ lỗi đầu.

use std::{
    fs::File,
    io::{self, ErrorKind, Write},
    path::Path,
};

use tempfile::NamedTempFile;

/// Công bố lỗi của `role`. Đã có lỗi trước thì giữ lỗi đó, vì đó là lỗi gốc.
pub(super) fn publish(data: &Path, role: &str, message: &str) {
    publish_with(data, role, |file| file.write_all(message.as_bytes())).unwrap();
}

/// Câu lỗi trong payload của sự kiện; payload không phải chuỗi JSON thì giữ nguyên.
pub(super) fn message(payload: &str) -> String {
    serde_json::from_str(payload).unwrap_or_else(|_| payload.to_owned())
}

/// Nhận hàm ghi để ca thử giữ được người ghi giữa chừng. Trả `true` nếu lượt này công bố được.
fn publish_with(
    data: &Path,
    role: &str,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<bool> {
    // Cùng thư mục để đổi tên một lần; tên riêng từng lượt, không kết thúc bằng `-error`.
    let mut temporary = NamedTempFile::with_suffix_in(".tmp", data)?;
    write(temporary.as_file_mut())?;
    match temporary.persist_noclobber(data.join(format!("{role}-error"))) {
        Ok(_) => Ok(true),
        Err(lost) if lost.error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(failed) => Err(failed.error),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        io::Write,
        sync::{Barrier, mpsc},
        thread,
    };

    use super::{super::fixture::test_directory, super::process::page_error, *};

    fn names(data: &Path) -> Vec<String> {
        fs::read_dir(data)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    }

    // Nghiệm thu P-B93, ca 1: người ghi bị giữ giữa hai phần thì bên đọc chưa thấy lỗi.
    #[test]
    fn b37_page_error_is_hidden_until_it_is_complete() {
        let (_desktop, data) = test_directory();
        let directory = data.path();
        thread::scope(|scope| {
            let (half_written, held) = mpsc::channel();
            // Nằm trong scope: ca đỏ giữa chừng thì đầu gửi bị hủy và người ghi tự thoát.
            let (release, released) = mpsc::channel::<()>();
            let writer = scope.spawn(move || {
                publish_with(directory, "a", |file| {
                    file.write_all(b"original ")?;
                    file.flush()?;
                    half_written.send(()).unwrap();
                    let _ = released.recv();
                    file.write_all(b"page error")
                })
            });
            held.recv().unwrap();
            assert_eq!(page_error(), None);
            assert!(!names(directory).iter().any(|name| name.ends_with("-error")));
            release.send(()).unwrap();
            assert!(writer.join().unwrap().unwrap());
        });
        assert_eq!(page_error().as_deref(), Some("original page error"));
    }

    // Nghiệm thu P-B93, ca 2: lỗi sau không che lỗi gốc và không làm ca đỏ.
    #[test]
    fn b37_page_error_keeps_the_first_of_two_errors() {
        let data = tempfile::tempdir().unwrap();
        publish(data.path(), "a", "first");
        publish(data.path(), "a", "second");
        assert_eq!(
            fs::read_to_string(data.path().join("a-error")).unwrap(),
            "first"
        );
        assert_eq!(names(data.path()), ["a-error"]);
    }

    // Nghiệm thu P-B93, ca 2: hai luồng cùng công bố, mỗi lượt đúng một luồng thắng.
    #[test]
    fn b37_page_error_has_one_winner_when_two_threads_race() {
        const ROUNDS: usize = 300;
        let data = tempfile::tempdir().unwrap();
        let start = Barrier::new(2);
        let race = |text: &'static str| {
            let (data, start) = (data.path(), &start);
            move || -> Vec<io::Result<bool>> {
                (0..ROUNDS)
                    .map(|round| {
                        publish_with(data, &format!("a{round}"), |file| {
                            let (head, tail) = text.split_at(text.len() / 2);
                            file.write_all(head.as_bytes())?;
                            file.write_all(tail.as_bytes())?;
                            start.wait();
                            Ok(())
                        })
                    })
                    .collect()
            }
        };
        let texts = ["left page error", "right page error"];
        let (left, right) = thread::scope(|scope| {
            let left = scope.spawn(race(texts[0]));
            let right = scope.spawn(race(texts[1]));
            (left.join().unwrap(), right.join().unwrap())
        });
        for (round, won) in left.into_iter().zip(right).enumerate() {
            let winner = match (won.0.unwrap(), won.1.unwrap()) {
                (true, false) => texts[0],
                (false, true) => texts[1],
                both => panic!("round {round}: winners {both:?}"),
            };
            let published = fs::read_to_string(data.path().join(format!("a{round}-error")));
            assert_eq!(published.unwrap(), winner, "round {round}");
        }
        assert_eq!(
            names(data.path()).len(),
            ROUNDS,
            "no temporary file remains"
        );
    }

    // Nghiệm thu P-B93, ca 3: lưu câu lỗi đã giải mã; payload lạ thì giữ nguyên.
    #[test]
    fn b37_page_error_message_is_decoded() {
        assert_eq!(
            message(r#""vault_open: \"io.unreadable\"""#),
            r#"vault_open: "io.unreadable""#
        );
        assert_eq!(message("not json"), "not json");
    }
}

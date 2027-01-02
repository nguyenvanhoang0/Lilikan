//! Nội dung tệp «Đọc trước»: đây là gì, phục hồi thế nào, mục nào ở thư mục nào. Không có chữ của bản thảo.

use super::{UNTITLED, ledger::Entry};
use crate::foundation::n1_vault::package::PackageScope;

pub(super) fn text(vault_name: &str, folder: &str, entries: &[Entry]) -> String {
    let has_library = entries
        .iter()
        .any(|entry| entry.scope == PackageScope::Library);
    let mut lines = vec![
        format!("Đây là bản sao lưu kho «{}» của Lilikan, phần mềm viết truyện.", one_line(vault_name)),
        String::new(),
        "CHỈ CẦN ĐỌC HAY CHÉP CHỮ".to_owned(),
        format!("Mở thư mục «{folder}» ở cạnh tệp này. Mỗi Chương là một tệp .md, mở được bằng Notepad, không cần cài Lilikan."),
        "Sửa các tệp đó không đổi gì trong Lilikan. Tệp bạn đã sửa được giữ nguyên; lần sao lưu sau ghi bản mới sang tên khác.".to_owned(),
    ];
    if entries.iter().any(|entry| entry.has_working) {
        lines.push(
            "Tên có «(đang viết v2)» là phiên bản đang viết, khác với bản chính ở tệp bên cạnh."
                .to_owned(),
        );
    }
    if entries.iter().any(|entry| entry.has_translation) {
        lines.push("Tên có mã ngôn ngữ như «(EN)» là bản dịch của Chương đó.".to_owned());
    }
    lines.extend([String::new(), "PHỤC HỒI".to_owned()]);
    lines.push(
        if has_library {
            "Cài Lilikan, bấm «Phục hồi từ bản sao lưu…», rồi chọn thư mục đang chứa thư mục «backup» này."
        } else {
            "Ở đây mới có gói của từng Truyện. Cài Lilikan, tạo kho mới, rồi dùng «Nhập gói» để đưa từng Truyện vào."
        }
        .to_owned(),
    );
    lines.extend([String::new(), "BẢN MỚI NHẤT CỦA TỪNG MỤC".to_owned()]);

    let mut entries: Vec<_> = entries
        .iter()
        .map(|entry| {
            let (group, name) = match entry.scope {
                PackageScope::Library => (0, "Cả Thư viện".to_owned()),
                PackageScope::Story(_) => (1, titled(&entry.title, "Truyện chưa đặt tên")),
                PackageScope::LibraryItem(_) => {
                    (2, format!("Bản thảo: {}", titled(&entry.title, UNTITLED)))
                }
            };
            (group, name, entry)
        })
        .collect();
    entries.sort_by(|left, right| {
        (left.0, &left.1, &left.2.directory).cmp(&(right.0, &right.1, &right.2.directory))
    });
    for (_, name, entry) in entries {
        lines.push(format!(
            "{name} · bản lúc {} · thư mục {}",
            entry.local_time, entry.directory
        ));
        if entry.skipped > 0 {
            lines.push(format!(
                "    {} tệp .md không ghi được vì đường dẫn quá dài. Chữ vẫn có đủ trong bản sao lưu.",
                entry.skipped
            ));
        }
    }
    lines.push(String::new());
    lines.join("\r\n")
}

/// UTF-8 có dấu BOM để Notepad cũ đọc đúng tiếng Việt.
pub(super) fn encode(text: &str) -> Vec<u8> {
    format!("\u{feff}{text}").into_bytes()
}

fn titled(title: &str, untitled: &str) -> String {
    let title = one_line(title);
    if title.is_empty() {
        untitled.to_owned()
    } else {
        title
    }
}

/// Một mục đúng một dòng, kể cả khi tên dán từ nơi khác mang ký tự xuống dòng.
fn one_line(title: &str) -> String {
    title
        .split(|character: char| character.is_whitespace() || character.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

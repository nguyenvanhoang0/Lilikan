//! Ngôn ngữ mà mốc và lần đăng đang thuộc về, sau khi Doc của chúng có thể đã đổi ngôn ngữ (P-G24).
//!
//! `language_tag` của hàng là ngôn ngữ lúc ghi và không sửa lại. Hàng gắn Doc đi theo Doc, nên mọi phép
//! lọc theo ngôn ngữ dùng các biểu thức ở đây thay cho cột đó. Đối số là bí danh bảng cố định trong mã.

use crate::{common::language::primary_sql, foundation::n2_library::main_language_unless_sql};

/// Ngôn ngữ của lần đăng: theo Doc chính nó gắn, không có Doc chính thì Doc đầu tiên. Lần gỡ không gắn
/// bản nên theo lần đăng mà nó thay. Lần chưa gắn bản chỉ có ngôn ngữ lúc ghi.
pub(super) fn record_language_sql(record: &str) -> String {
    let bound = |publication: &str| {
        format!(
            "(SELECT d.language_tag FROM pub_record_revisions r JOIN docs d ON d.doc_id = r.doc_id
              LEFT JOIN chapter_docs cd ON cd.context_id = {record}.context_id
                   AND cd.doc_id = r.doc_id AND cd.role_code = 'main'
              WHERE r.publication_id = {record}.{publication}
              ORDER BY cd.doc_id IS NULL, r.position LIMIT 1)"
        )
    };
    format!(
        "coalesce({}, {}, {record}.language_tag)",
        bound("publication_id"),
        bound("replaces_publication_id")
    )
}

/// Ngôn ngữ dùng khi sửa hay gắn bản cho một lần đăng đã có. Lần chưa gắn bản mà không Doc nào của
/// Chương còn mang ngôn ngữ lúc ghi thì theo Doc chính: Doc đó đã đổi ngôn ngữ sau khi ghi.
pub(super) fn editable_language_sql(record: &str) -> String {
    let language = record_language_sql(record);
    format!(
        "CASE WHEN {record}.unbound = 1 THEN coalesce({}, {language}) ELSE {language} END",
        main_language_unless_sql(record, &format!("{record}.language_tag"))
    )
}

/// Điều kiện SQL: `language` cùng ngôn ngữ với tham số `?2`.
pub(super) fn in_language_sql(language: &str) -> String {
    format!("{} = {}", primary_sql(language), primary_sql("?2"))
}

/// Điều kiện SQL: lần đăng thuộc ngôn ngữ ở `?2`, hoặc được ghi ở ngôn ngữ đó khi không Doc nào của Chương
/// còn mang nó. Vế sau chặn ghi trùng cho Chương đã đổi ngôn ngữ, vì trang vẫn gửi ngôn ngữ của Truyện.
pub(super) fn recorded_in_sql(record: &str) -> String {
    format!(
        "({} OR ({} AND {} IS NOT NULL))",
        in_language_sql(&record_language_sql(record)),
        in_language_sql(&format!("{record}.language_tag")),
        main_language_unless_sql(record, "?2")
    )
}

/// Điều kiện SQL cho trang Tiến độ, trang đọc theo ngôn ngữ của Truyện ở tham số `page`. Chương không có
/// Doc nào ở ngôn ngữ đó thì trang theo Doc chính của Chương, để Chương đã đổi ngôn ngữ không mất mốc.
/// `IS TRUE` vì vế Doc chính trống khi Chương còn Doc ở ngôn ngữ của trang.
pub(super) fn on_page_sql(row: &str, language: &str, page: &str) -> String {
    format!(
        "(({} IN ({}, {})) IS TRUE)",
        primary_sql(language),
        primary_sql(page),
        primary_sql(&main_language_unless_sql(row, page))
    )
}

//! Số Chương hiện cho tác giả. Mọi câu SQL đánh số dùng chung đoạn ở đây (P-G69).

/// Phần cộng thêm của dãy chính: số đầu của Truyện trừ 1. `$story` là biểu thức SQL cho `story_id`.
/// Cùng thứ tự lớp với N6 đọc `lib.first_chapter_no`: tự đặt, bộ đã nhận, mặc định danh mục là 1.
macro_rules! main_offset_sql {
    ($story:literal) => {
        concat!(
            "coalesce((SELECT CAST(value AS INTEGER) FROM scope_settings
                       WHERE target_id = ",
            $story,
            " AND setting_key = 'lib.first_chapter_no'),
                      (SELECT CAST(value AS INTEGER) FROM story_received_defaults
                       WHERE story_id = ",
            $story,
            " AND setting_key = 'lib.first_chapter_no'), 1) - 1"
        )
    };
}

/// Số trong dãy của loại Chương: dãy chính bắt đầu từ số đầu của Truyện, dãy riêng từ 1, loại không đánh số thì
/// NULL. Câu gọi đặt tên `k` cho `chapter_kinds` và khai hai cửa sổ: `story` theo thứ tự kể, `kind` theo từng loại.
macro_rules! chapter_no_sql {
    ($story:literal) => {
        concat!(
            "CASE k.numbering
               WHEN 'main_seq' THEN COUNT(*) FILTER (WHERE k.numbering = 'main_seq') OVER story + ",
            $crate::foundation::n2_library::main_offset_sql!($story),
            "
               WHEN 'own_seq' THEN COUNT(*) OVER kind
             END"
        )
    };
}

pub(crate) use {chapter_no_sql, main_offset_sql};

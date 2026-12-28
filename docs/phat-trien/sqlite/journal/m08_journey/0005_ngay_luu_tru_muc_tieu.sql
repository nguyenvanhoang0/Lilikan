-- Lilikan · journal.sqlite3 · dãy m08_journey · 0005
-- Chủ: M8 · P-M75. Ngày địa phương tác giả bỏ mục tiêu. Từ chính ngày này không còn chỉ tiêu.
-- Bảng đoạn giữ nguyên khi Lưu trữ vì khoảng ngày rỗng đang là ký hiệu của đoạn chờ.

ALTER TABLE journey_goals ADD COLUMN archived_day TEXT;

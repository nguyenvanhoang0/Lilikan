-- Lilikan · workspace.sqlite3 · dãy m09_pub · 0004
-- Chủ M9. Số Chương lúc ghi lần đăng (P-G88): `recorded_series` là `main` cho dãy chính, mã loại Chương cho dãy
-- riêng. Cả hai cùng trống khi không biết: lần đăng có từ trước, Chương không đánh số hay đang ở Lưu trữ.
ALTER TABLE pub_records ADD COLUMN recorded_series TEXT;
ALTER TABLE pub_records ADD COLUMN recorded_chapter_no INTEGER;

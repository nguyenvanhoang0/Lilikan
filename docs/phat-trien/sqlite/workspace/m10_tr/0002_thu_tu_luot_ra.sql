-- Lilikan · workspace.sqlite3 · dãy m10_tr · 0002
-- Chủ M10 · Đối chiếu bản dịch. Thứ tự ghi trong cùng liên kết: giờ máy có thể lùi, rowid không đi theo gói.
ALTER TABLE tr_reviews ADD COLUMN write_order INTEGER NOT NULL DEFAULT 0;

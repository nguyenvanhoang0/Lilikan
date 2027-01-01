-- Lilikan · workspace.sqlite3 · dãy m10_tr · 0003
-- Chủ M10 · Đối chiếu bản dịch. Lượt bỏ đánh dấu đã gỡ liên kết này; hoàn tác thì cả hai cột trống lại (P-G25).
ALTER TABLE tr_sources ADD COLUMN cleared_op_id BLOB CHECK (cleared_op_id IS NULL OR length(cleared_op_id) = 16);
ALTER TABLE tr_sources ADD COLUMN cleared_utc_ms INTEGER;

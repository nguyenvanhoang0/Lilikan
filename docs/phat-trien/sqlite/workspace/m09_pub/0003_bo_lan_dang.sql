-- Lilikan · workspace.sqlite3 · dãy m09_pub · 0003
-- Chủ M9. Bỏ lần ghi nhầm là xóa mềm: hàng và khóa ngoại tới bản đã đăng còn nguyên, nên Hoàn tác được
-- và bản đó không bị dọn. `batch_id` là mã của lượt ghi nhiều Chương, trống ở lần ghi lẻ.
ALTER TABLE pub_records ADD COLUMN voided_utc_ms INTEGER;
ALTER TABLE pub_records ADD COLUMN batch_id BLOB CHECK (batch_id IS NULL OR length(batch_id) = 16);
CREATE INDEX ix_pub_records_batch ON pub_records (batch_id) WHERE batch_id IS NOT NULL;

-- Lilikan · workspace.sqlite3 · dãy nen · 0022
-- P-G61. `batch_id` là mã của lượt đặt nhãn nhiều Chương, trống ở nhãn đặt lẻ.
-- Hàng đầu của lượt có `progress_id` bằng mã lượt, nên bản sao của Truyện khi nhập gói có mã lượt riêng.
ALTER TABLE work_progress ADD COLUMN batch_id BLOB CHECK (batch_id IS NULL OR length(batch_id) = 16);
CREATE INDEX ix_work_progress_batch ON work_progress (batch_id) WHERE batch_id IS NOT NULL;

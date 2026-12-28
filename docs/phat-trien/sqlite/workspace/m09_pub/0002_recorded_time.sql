-- Lilikan · workspace.sqlite3 · dãy m09_pub · 0002
-- Chủ M9. Giữ NULL cho lịch sử chưa biết giờ ghi và độ lệch ngày đăng.
ALTER TABLE pub_records ADD COLUMN recorded_utc_ms INTEGER;
ALTER TABLE pub_records ADD COLUMN tz_offset_min INTEGER CHECK (tz_offset_min BETWEEN -840 AND 840);

-- Lilikan · workspace.sqlite3 · dãy m07_moc · 0003
-- Chủ: M7 · Dữ kiện theo mốc. P-M63. Giờ tác giả gỡ bản ghi, trống là đang dùng.
-- Gỡ chỉ đánh dấu: hàng ở lại cho Lịch sử thay đổi và lấy lại được.

ALTER TABLE moc_fact_states ADD COLUMN removed_utc_ms INTEGER;

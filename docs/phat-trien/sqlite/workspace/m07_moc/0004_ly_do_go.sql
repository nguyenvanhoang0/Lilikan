-- Lilikan · workspace.sqlite3 · dãy m07_moc · 0004
-- Chủ: M7 · Dữ kiện theo mốc. P-G71. Vì sao bản ghi bị gỡ: author (tác giả gỡ), undo (hoàn tác lượt ghi),
-- move (chuyển mốc làm khoảng không còn phủ đâu). Trống là đang dùng, hoặc gỡ trước phiếu này nên không rõ.
-- Chỉ author làm chỗ trống mang dấu «trống do gỡ». Tập còn tăng nên không có CHECK IN.

ALTER TABLE moc_fact_states ADD COLUMN removed_reason_code TEXT;

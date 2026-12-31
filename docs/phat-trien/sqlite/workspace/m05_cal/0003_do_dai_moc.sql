-- Lilikan · workspace.sqlite3 · dãy m05_cal · 0003
-- Chủ M5 · P-G07. Độ dài (phút) của bậc nhỏ nhất tác giả đã nhập ở mốc đầu và mốc cuối của cảnh:
-- «ngày 278» dài 1.440 phút, «năm 812» dài trọn năm đó. Trống là mốc chính xác tới phút.
-- Hàng có từ trước để trống, đọc như cũ. Lưu ở đây để so hai mốc mà không phải đọc lịch.
ALTER TABLE cal_scene_times ADD COLUMN start_length_min REAL CHECK (start_length_min > 0);
ALTER TABLE cal_scene_times ADD COLUMN end_length_min REAL CHECK (end_length_min > 0);

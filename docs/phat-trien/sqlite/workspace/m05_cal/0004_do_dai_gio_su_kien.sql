-- Lilikan · workspace.sqlite3 · dãy m05_cal · 0004
-- Chủ M5 · P-G84. Như 0003, cho giờ của sự kiện và hai mốc gốc của Truyện: độ dài (phút) của bậc nhỏ
-- nhất tác giả đã nhập, trống là mốc chính xác tới phút. Hàng có từ trước để trống, đọc như cũ.
ALTER TABLE cal_world_points ADD COLUMN length_min REAL CHECK (length_min > 0);
ALTER TABLE cal_story_origins ADD COLUMN world_start_length_min REAL CHECK (world_start_length_min > 0);
ALTER TABLE cal_story_origins ADD COLUMN narrator_length_min REAL CHECK (narrator_length_min > 0);
-- Cách nhập của mốc gốc, cùng mã với cal_world_points.coordinate_kind: 'calendar' là ngày của lịch,
-- trống là theo phút. Mốc có từ trước để trống, nên sửa lịch không dời nó.
ALTER TABLE cal_story_origins ADD COLUMN world_start_coordinate_kind TEXT;
ALTER TABLE cal_story_origins ADD COLUMN narrator_coordinate_kind TEXT;

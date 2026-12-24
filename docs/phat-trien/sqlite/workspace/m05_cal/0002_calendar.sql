-- Lilikan · M5 · P-M46
-- Mỗi ngữ cảnh có nhiều mạch nhưng chỉ một dòng chính.
CREATE UNIQUE INDEX ux_cal_world_lines_main ON cal_world_lines(context_id) WHERE line_kind = 'main';
ALTER TABLE cal_namings ADD COLUMN leap_after INTEGER;
ALTER TABLE cal_namings ADD COLUMN name TEXT;

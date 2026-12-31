-- Lilikan · workspace.sqlite3 · m03_rel · 0007
-- P-G06. Khoảng «Trước truyện»: đã kết thúc trước Chương đầu. Khi bật thì hai đầu là `unknown`,
-- nên theo CHECK của 0003 cũng không có Chương, cảnh hay giờ. Khoảng cũ giữ nguyên nghĩa.
ALTER TABLE rel_spans ADD COLUMN before_story INTEGER NOT NULL DEFAULT 0
  CHECK (before_story = 0 OR (before_story = 1 AND start_mode = 'unknown' AND end_mode = 'unknown'));

-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0007
-- Chủ M2 · Wiki. Trường giữ được nhiều điều cùng lúc ở Dữ kiện theo mốc (P-G14), chỉ cho kiểu Chữ.
-- Trường đã có giữ một giá trị.

ALTER TABLE wiki_attribute_defs ADD COLUMN many INTEGER NOT NULL DEFAULT 0
  CHECK (many IN (0, 1) AND (many = 0 OR value_kind = 'text'));

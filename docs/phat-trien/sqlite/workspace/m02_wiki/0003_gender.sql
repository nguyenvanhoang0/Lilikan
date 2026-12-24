-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0003
-- Chủ M2 · Wiki. Lựa chọn cũ giữ mã trống, kể cả khi trùng tên mặc định.

ALTER TABLE wiki_attribute_options ADD COLUMN builtin_code TEXT;
CREATE UNIQUE INDEX wiki_attribute_options_builtin_code
  ON wiki_attribute_options(scope_id, attribute_code, builtin_code)
  WHERE builtin_code IS NOT NULL;

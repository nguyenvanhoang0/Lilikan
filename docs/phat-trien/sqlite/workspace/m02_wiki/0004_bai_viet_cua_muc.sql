-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0004
-- Chủ: M2 · Wiki. Mỗi mục của hồ sơ có tối đa một Doc loại `body`, trống khi chưa viết.

ALTER TABLE wiki_sections ADD COLUMN body_doc_id BLOB REFERENCES docs (doc_id);
CREATE UNIQUE INDEX wiki_sections_body_doc
  ON wiki_sections (body_doc_id)
  WHERE body_doc_id IS NOT NULL;

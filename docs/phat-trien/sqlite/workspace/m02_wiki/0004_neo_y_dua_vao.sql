-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0004
-- Chủ M2 · Wiki. Phần của ý đã đưa vào hồ sơ là một neo trên Doc nội dung của ý (09 M2 §2). Neo trống là cả ý.

ALTER TABLE wiki_adoptions ADD COLUMN source_anchor_id BLOB REFERENCES text_anchors (anchor_id);
CREATE INDEX ix_wiki_adoptions_source_anchor ON wiki_adoptions (source_anchor_id);

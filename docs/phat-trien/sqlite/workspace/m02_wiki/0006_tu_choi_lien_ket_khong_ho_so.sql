-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0006
-- Chủ M2 · Wiki. Từ chối nghĩa là «không phải ai trong số này» nên không gắn hồ sơ nào (P-M93).
-- Thứ tự cột giữ như 0001. SQLite không bỏ được NOT NULL tại chỗ nên phải dựng lại bảng.

ALTER TABLE wiki_text_links RENAME TO wiki_text_links_old;
CREATE TABLE wiki_text_links (
  link_id        BLOB    PRIMARY KEY CHECK (length(link_id) = 16),
  profile_id     BLOB    REFERENCES wiki_profiles (profile_id),
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  anchor_id      BLOB    NOT NULL,
  binding_no     INTEGER NOT NULL,
  name_id        BLOB    REFERENCES wiki_names (name_id),
  confirm_code   TEXT    NOT NULL CHECK (confirm_code IN ('confirmed', 'rejected')),
  created_utc_ms INTEGER NOT NULL,
  UNIQUE (anchor_id, binding_no),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((confirm_code = 'confirmed') = (profile_id IS NOT NULL)),
  CHECK (name_id IS NULL OR profile_id IS NOT NULL)
) STRICT;
INSERT INTO wiki_text_links (link_id, profile_id, context_id, anchor_id, binding_no, name_id, confirm_code, created_utc_ms)
SELECT link_id,
       CASE confirm_code WHEN 'confirmed' THEN profile_id END,
       context_id,
       anchor_id,
       binding_no,
       CASE confirm_code WHEN 'confirmed' THEN name_id END,
       confirm_code,
       created_utc_ms
FROM wiki_text_links_old;
DROP TABLE wiki_text_links_old;
CREATE INDEX ix_wiki_text_links_name ON wiki_text_links (name_id);
CREATE INDEX ix_wiki_text_links_context ON wiki_text_links (context_id);
CREATE INDEX ix_wiki_text_links_profile ON wiki_text_links (profile_id);

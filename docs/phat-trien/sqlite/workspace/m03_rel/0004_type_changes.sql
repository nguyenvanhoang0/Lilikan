-- Lilikan · workspace.sqlite3 · m03_rel · 0004
-- Chủ M3 · Nhật ký chuyển loại theo lượt lưu trữ.
-- Bản ghi quan hệ chỉ duy nhất trong một ngữ cảnh.
CREATE TABLE rel_type_changes (
  op_id        BLOB NOT NULL REFERENCES archive_ops (op_id),
  context_id   BLOB NOT NULL,
  relation_id  BLOB NOT NULL,
  from_type_id BLOB NOT NULL REFERENCES rel_types (type_id),
  to_type_id   BLOB NOT NULL REFERENCES rel_types (type_id),
  reversed     INTEGER NOT NULL CHECK (reversed IN (0, 1)),
  old_variant  TEXT,
  PRIMARY KEY (op_id, context_id, relation_id),
  FOREIGN KEY (context_id, relation_id) REFERENCES rel_relations (context_id, relation_id) ON DELETE CASCADE
) STRICT;
CREATE INDEX ix_rel_type_changes_relation ON rel_type_changes (context_id, relation_id);
CREATE INDEX ix_rel_type_changes_from ON rel_type_changes (from_type_id);
CREATE INDEX ix_rel_type_changes_to ON rel_type_changes (to_type_id);

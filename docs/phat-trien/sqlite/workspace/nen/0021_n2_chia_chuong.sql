-- Lilikan · workspace.sqlite3 · dãy nen · 0021
-- P-A99. Chia một Chương thành hai. Chủ: N2 (`structure_ops`, `structure_op_items`), N4 (`doc_pins`).
-- Bỏ CHECK tập mã của `op_kind`, `reason_code`: tập còn tăng, mã mới là `chapter_split`, `before_split`.
-- Giữ rowid để không đổi thứ tự các lượt đã ghi.
ALTER TABLE structure_op_items RENAME TO structure_op_items_old;
ALTER TABLE structure_ops RENAME TO structure_ops_old;
DROP INDEX ix_structure_ops_undo_of_op;
DROP INDEX ix_structure_ops_context;
DROP INDEX ix_structure_op_items_object_objectk;

CREATE TABLE structure_ops (
  op_id           BLOB    PRIMARY KEY CHECK (length(op_id) = 16),
  operation_id    BLOB    NOT NULL UNIQUE,
  context_id      BLOB    NOT NULL REFERENCES contexts (context_id),
  op_kind         TEXT    NOT NULL CHECK (op_kind <> ''),
  undo_of_op_id   BLOB    REFERENCES structure_ops (op_id),
  recorded_utc_ms INTEGER NOT NULL
) STRICT;
INSERT INTO structure_ops (rowid, op_id, operation_id, context_id, op_kind, undo_of_op_id, recorded_utc_ms)
SELECT rowid, op_id, operation_id, context_id, op_kind, undo_of_op_id, recorded_utc_ms FROM structure_ops_old;

CREATE TABLE structure_op_items (
  op_id       BLOB NOT NULL REFERENCES structure_ops (op_id),
  item_no     INTEGER NOT NULL,
  object_id   BLOB NOT NULL,
  object_kind TEXT NOT NULL,
  before      TEXT CHECK (before IS NULL OR json_valid(before)),
  after       TEXT CHECK (after IS NULL OR json_valid(after)),
  neighbors   TEXT CHECK (neighbors IS NULL OR json_valid(neighbors)),
  PRIMARY KEY (op_id, item_no),
  FOREIGN KEY (object_id, object_kind) REFERENCES objects (object_id, kind)
) STRICT;
INSERT INTO structure_op_items (rowid, op_id, item_no, object_id, object_kind, before, after, neighbors)
SELECT rowid, op_id, item_no, object_id, object_kind, before, after, neighbors FROM structure_op_items_old;

DROP TABLE structure_op_items_old;
DROP TABLE structure_ops_old;
CREATE INDEX ix_structure_ops_undo_of_op ON structure_ops (undo_of_op_id);
CREATE INDEX ix_structure_ops_context ON structure_ops (context_id);
CREATE INDEX ix_structure_op_items_object_objectk ON structure_op_items (object_id, object_kind);

-- `before_split` giữ mốc ngay trước lúc chia, `reason_ref` là ID Chương sau.
ALTER TABLE doc_pins RENAME TO doc_pins_old;
CREATE TABLE doc_pins (
  revision_id    BLOB    NOT NULL REFERENCES doc_revisions (revision_id),
  reason_code    TEXT    NOT NULL CHECK (reason_code <> ''),
  reason_part    TEXT    NOT NULL,
  reason_ref     BLOB    NOT NULL DEFAULT x'' CHECK (length(reason_ref) IN (0, 16)),
  note           TEXT,
  pinned_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (revision_id, reason_code, reason_ref)
) STRICT;
INSERT INTO doc_pins (rowid, revision_id, reason_code, reason_part, reason_ref, note, pinned_utc_ms)
SELECT rowid, revision_id, reason_code, reason_part, reason_ref, note, pinned_utc_ms FROM doc_pins_old;
DROP TABLE doc_pins_old;

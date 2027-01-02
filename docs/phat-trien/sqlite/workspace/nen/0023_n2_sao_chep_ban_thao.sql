-- Lilikan · workspace.sqlite3 · dãy nen · 0023
-- P-G44. Sao chép bản thảo. Chủ: N2.

-- Dấu nguồn của bản sao, chỉ để hiện. Không có khóa ngoại tới tài liệu hay mốc gốc: gốc được dọn lịch sử, xóa,
-- hay nằm ngoài gói thì bản sao vẫn đủ dữ liệu. `story_title` trống khi gốc ở Thư viện.
CREATE TABLE doc_origins (
  doc_id             BLOB    PRIMARY KEY REFERENCES docs (doc_id),
  origin_doc_id      BLOB    NOT NULL CHECK (length(origin_doc_id) = 16),
  origin_revision_id BLOB    NOT NULL CHECK (length(origin_revision_id) = 16),
  doc_title          TEXT    NOT NULL,
  story_title        TEXT,
  copied_utc_ms      INTEGER NOT NULL
) STRICT;

-- Bỏ CHECK tập mã của `op_kind`: tập còn tăng, mã mới là `doc_copy`. P-A99 dựng lại đúng hai bảng này ở `0021`,
-- kết quả như nhau dù tệp nào chạy trước. Giữ rowid để không đổi thứ tự các lượt đã ghi.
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

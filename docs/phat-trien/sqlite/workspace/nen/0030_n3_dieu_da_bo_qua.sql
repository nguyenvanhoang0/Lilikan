-- Lilikan · workspace.sqlite3 · dãy nen · 0030
-- Chủ: N3 · Soạn thảo
-- Điều tác giả đã bỏ qua ở cột Kiểm tra (P-A78). ID là op_id của lệnh thêm.
-- Khóa so do giao diện đưa, giữ nguyên chuỗi; tiền tố của khóa đã phân loại nên không có cột mã quy tắc.

CREATE TABLE check_dismissals (
  dismissal_id   BLOB    PRIMARY KEY CHECK (length(dismissal_id) = 16),
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  scope_code     TEXT    NOT NULL,                        -- here, doc, story
  doc_id         BLOB    REFERENCES docs (doc_id),        -- trống khi và chỉ khi phạm vi là story
  check_key      TEXT    NOT NULL,
  paragraph_ids  TEXT    NOT NULL CHECK (json_valid(paragraph_ids)),  -- mảng xếp tăng dần, không trùng
  title          TEXT    NOT NULL,
  detail         TEXT    NOT NULL,
  created_utc_ms INTEGER NOT NULL,
  CHECK ((scope_code = 'story') = (doc_id IS NULL))
) STRICT;

-- Cùng một điều chỉ có một dòng. SQLite coi hai ô trống là khác nhau nên phạm vi story cần chỉ mục riêng.
CREATE UNIQUE INDEX ux_check_dismissals_doc
  ON check_dismissals (context_id, doc_id, scope_code, check_key, paragraph_ids) WHERE doc_id IS NOT NULL;
CREATE UNIQUE INDEX ux_check_dismissals_story
  ON check_dismissals (context_id, check_key, paragraph_ids) WHERE doc_id IS NULL;
CREATE INDEX ix_check_dismissals_doc ON check_dismissals (doc_id);

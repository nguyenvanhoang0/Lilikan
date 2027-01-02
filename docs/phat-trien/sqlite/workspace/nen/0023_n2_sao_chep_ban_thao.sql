-- Lilikan · workspace.sqlite3 · dãy nen · 0023
-- P-G44. Sao chép bản thảo. Chủ: N2. Mã lượt `doc_copy` ghi được nhờ `0021` đã bỏ CHECK ở `structure_ops`.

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

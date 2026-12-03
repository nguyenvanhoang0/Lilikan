-- Lilikan · workspace.sqlite3 · dãy nen · 0006
-- Chủ: N1 · Kho và dữ liệu
-- Ghi chú tại Chương (quyết định 02/12, XN-02): “gửi đọc thử” và “góp ý” là cách gọi khác của ghi chú tại Chương,
-- do tác giả thêm thủ công. Không có hệ gói gửi riêng; bản đã gửi (nếu tác giả ghi) được ghim bằng doc_pins
-- với lý do 'sent' hoặc 'feedback'. Ghi chú gắn đoạn khi đang viết vẫn là doc_notes (N3).

CREATE TABLE chapter_notes (
  note_id        BLOB    PRIMARY KEY CHECK (length(note_id) = 16),
  context_id     BLOB    NOT NULL,
  chapter_id     BLOB    NOT NULL,
  note_kind      TEXT    NOT NULL DEFAULT 'note' CHECK (note_kind <> '' AND note_kind NOT GLOB '*[^a-z0-9_]*'),  -- mã mở: [ma_mo] chapter_note
  from_name      TEXT,                          -- người đọc thử, người góp ý (tác giả nhập)
  doc_id         BLOB,                          -- bản tác giả ghi là đã gửi hoặc được góp ý (tùy chọn)
  revision_id    BLOB,
  anchor_id      BLOB,                          -- đoạn được nhắc tới (tùy chọn)
  binding_no     INTEGER,
  body           TEXT    NOT NULL,
  state          TEXT    NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'done', 'declined')),
  noted_day      TEXT,                          -- ngày nhận góp ý theo tác giả nhập (YYYY-MM-DD)
  created_utc_ms INTEGER NOT NULL,
  updated_utc_ms INTEGER NOT NULL,
  FOREIGN KEY (context_id, chapter_id) REFERENCES chapter_placements (context_id, chapter_id),
  FOREIGN KEY (doc_id, revision_id) REFERENCES doc_revisions (doc_id, revision_id),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((doc_id IS NULL) = (revision_id IS NULL)),
  CHECK ((anchor_id IS NULL) = (binding_no IS NULL))
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại và tra cứu
CREATE INDEX ix_chapter_notes_chapter ON chapter_notes (context_id, chapter_id, state);
CREATE INDEX ix_chapter_notes_doc_revision ON chapter_notes (doc_id, revision_id);
CREATE INDEX ix_chapter_notes_anchor_binding_no ON chapter_notes (anchor_id, binding_no);

-- Gieo từ thứ tự mà các đầu đọc N4 dùng trước khi có khóa bền.
DROP TRIGGER doc_revisions_immutable;
ALTER TABLE doc_revisions ADD COLUMN write_seq INTEGER NOT NULL DEFAULT 1 CHECK (write_seq > 0);
WITH ranked AS (
  SELECT revision_id, row_number() OVER (ORDER BY rowid) AS seq FROM doc_revisions
)
UPDATE doc_revisions AS revision
SET write_seq = ranked.seq
FROM ranked
WHERE ranked.revision_id = revision.revision_id;

CREATE UNIQUE INDEX doc_revisions_doc_write_seq ON doc_revisions (doc_id, write_seq);
CREATE INDEX doc_revisions_write_seq ON doc_revisions (write_seq);

CREATE TRIGGER doc_revisions_immutable BEFORE UPDATE ON doc_revisions
BEGIN SELECT RAISE(ABORT, 'doc_revisions: revision bất biến'); END;

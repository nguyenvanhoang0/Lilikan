-- P-B44: ghi chú cũ không có mã thao tác. SQLite cho phép nhiều NULL.
ALTER TABLE journey_session_notes ADD COLUMN op_id BLOB CHECK (op_id IS NULL OR length(op_id) = 16);
CREATE UNIQUE INDEX journey_session_notes_op_id ON journey_session_notes(op_id) WHERE op_id IS NOT NULL;

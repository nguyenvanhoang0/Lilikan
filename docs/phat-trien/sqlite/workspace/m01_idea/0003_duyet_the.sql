-- M1 · Lượt dở chỉ thuộc máy này. ID ý và phạm vi không giữ đối tượng khi dọn kho.
CREATE TABLE local_idea_review_sessions (
  session_id BLOB PRIMARY KEY CHECK(length(session_id)=16),
  scope_id BLOB NOT NULL UNIQUE,
  lifecycle_code TEXT NOT NULL,
  tag_id BLOB,
  search_text TEXT,
  position INTEGER NOT NULL DEFAULT 0,
  total INTEGER NOT NULL,
  last_op_id BLOB NOT NULL,
  CHECK(position BETWEEN 0 AND total)
) STRICT;

CREATE TABLE local_idea_review_cards (
  session_id BLOB NOT NULL REFERENCES local_idea_review_sessions ON DELETE CASCADE,
  position INTEGER NOT NULL,
  idea_id BLOB NOT NULL,
  PRIMARY KEY(session_id, position)
) STRICT;

-- Các vị trí tự bỏ qua không có bước. Bước cuối là vị trí lớn nhất còn lại.
CREATE TABLE local_idea_review_steps (
  session_id BLOB NOT NULL,
  position INTEGER NOT NULL,
  idea_id BLOB NOT NULL,
  action TEXT NOT NULL,
  previous_code TEXT NOT NULL,
  post_state TEXT NOT NULL,
  PRIMARY KEY(session_id, position),
  FOREIGN KEY(session_id, position) REFERENCES local_idea_review_cards ON DELETE CASCADE
) STRICT;

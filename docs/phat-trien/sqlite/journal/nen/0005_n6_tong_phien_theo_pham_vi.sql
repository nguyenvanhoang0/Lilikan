-- Lilikan · journal.sqlite3 · dãy nen · 0005
-- Chủ: N6 · Thời lượng từng phạm vi trong ngày của phiên viết đã khép (P-C20).
-- Giữ nguyên phiên cũ chưa tách phạm vi. NULL là thiếu căn cứ sau ngắt.

CREATE TABLE act_session_day_scope_totals (
  session_id BLOB    NOT NULL,
  day        TEXT    NOT NULL,
  scope_kind TEXT    NOT NULL CHECK (scope_kind IN ('all', 'story', 'standalone')),
  scope_id   BLOB    NOT NULL CHECK (length(scope_id) = CASE scope_kind WHEN 'all' THEN 0 ELSE 16 END),
  active_ms  INTEGER CHECK (active_ms >= 0),
  PRIMARY KEY (session_id, day, scope_kind, scope_id),
  FOREIGN KEY (session_id, day) REFERENCES act_session_day_totals (session_id, day)
) STRICT;

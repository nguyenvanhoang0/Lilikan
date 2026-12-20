-- Lilikan · journal.sqlite3 · dãy nen · 0004
-- Chủ: N6 · Tổng phiên viết đã khép, độc lập với hạn giữ quãng (P-C17).
-- NULL là thiếu căn cứ độ phủ; 0 là đã đo nhưng không có thời lượng tích cực.

CREATE TABLE act_session_day_totals (
  session_id BLOB    NOT NULL REFERENCES act_sessions (session_id),
  day        TEXT    NOT NULL,
  active_ms  INTEGER CHECK (active_ms >= 0),
  PRIMARY KEY (session_id, day)
) STRICT;

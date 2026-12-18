-- Lilikan · journal.sqlite3 · dãy m08_journey · 0002
-- Chủ: M8 · Giữ số đã cấp kể cả khi phiên không còn ghi chú.

CREATE TABLE journey_session_note_counters (
  session_id   BLOB    PRIMARY KEY REFERENCES act_sessions (session_id),
  last_note_no INTEGER NOT NULL
) STRICT;

INSERT INTO journey_session_note_counters (session_id, last_note_no)
SELECT session_id, MAX(note_no)
FROM journey_session_notes
GROUP BY session_id;

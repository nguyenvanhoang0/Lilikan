-- Lilikan · workspace.sqlite3 · dãy m06_prop · 0008
-- P-G54. Các đáp án mà người trong lượt Chứng kiến, Bằng chứng đã thấy, khi mệnh đề có từ hai đáp án cuối.
-- Lượt không có hàng ở đây nghĩa là thấy đủ mọi đáp án cuối, nên lượt có trước giữ nguyên nghĩa.
-- answer_version là phiên bản lúc ghi, như leans_version của prop_turns; so đáp án chỉ bằng answer_id.
CREATE TABLE prop_turn_seen_answers (
  context_id     BLOB    NOT NULL,
  proposition_id BLOB    NOT NULL,
  turn_id        BLOB    NOT NULL REFERENCES prop_turns (turn_id),
  answer_id      BLOB    NOT NULL,
  answer_version INTEGER NOT NULL,
  PRIMARY KEY (context_id, proposition_id, turn_id, answer_id),
  FOREIGN KEY (context_id, proposition_id, answer_id, answer_version)
    REFERENCES prop_answers (context_id, proposition_id, answer_id, answer_version)
) STRICT;
CREATE INDEX ix_prop_turn_seen_answers_turn ON prop_turn_seen_answers (turn_id);
CREATE INDEX ix_prop_turn_seen_answers_context_proposition_answer_answerv
  ON prop_turn_seen_answers (context_id, proposition_id, answer_id, answer_version);

-- Lilikan · workspace.sqlite3 · dãy m06_prop · 0001
-- Chủ: M6 · Mệnh đề. Tiền tố: prop_. Cần Wiki (người tham gia là hồ sơ, trỏ qua objects).
-- Timeline tắt: lượt theo Chương chứa cảnh; bật lại về đúng cảnh. Ai biết, tin sai theo mốc thuộc M7.
-- Hợp đồng chi tiết lượt, đáp án: D-03; luật điểm kết thúc R01–R25 theo A8.

-- Mệnh đề; ID cũng là ID đối tượng (kind = 'prop_proposition').
CREATE TABLE prop_propositions (
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  proposition_id   BLOB    NOT NULL REFERENCES objects (object_id),
  question         TEXT    NOT NULL,
  start_chapter_id BLOB    REFERENCES chapters (chapter_id),
  start_scene_id   BLOB,
  start_scene_kind TEXT,
  status           TEXT    NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
  closed_reason    TEXT,
  created_utc_ms   INTEGER NOT NULL,
  PRIMARY KEY (context_id, proposition_id),
  FOREIGN KEY (start_scene_id, start_scene_kind) REFERENCES objects (object_id, kind),
  CHECK (start_chapter_id IS NOT NULL OR start_scene_id IS NOT NULL)
) STRICT;

-- Đáp án có phiên bản; nhóm đáp án theo group_key.
CREATE TABLE prop_answers (
  context_id     BLOB    NOT NULL,
  proposition_id BLOB    NOT NULL,
  answer_id      BLOB    NOT NULL,
  answer_version INTEGER NOT NULL DEFAULT 1 CHECK (answer_version >= 1),
  answer_text    TEXT    NOT NULL,
  group_key      TEXT,
  is_final       INTEGER NOT NULL DEFAULT 0 CHECK (is_final IN (0, 1)),
  created_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (context_id, proposition_id, answer_id, answer_version),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id)
) STRICT;

CREATE TABLE prop_participants (
  context_id     BLOB NOT NULL,
  proposition_id BLOB NOT NULL,
  subject_id     BLOB NOT NULL,
  subject_kind   TEXT NOT NULL,
  role_code      TEXT NOT NULL CHECK (role_code IN ('asker', 'knower', 'subject', 'witness')),
  PRIMARY KEY (context_id, proposition_id, subject_id, role_code),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id),
  FOREIGN KEY (subject_id, subject_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Lượt: một cảnh (hoặc cả Chương khi chưa chia cảnh) một lượt.
CREATE TABLE prop_turns (
  turn_id         BLOB    PRIMARY KEY CHECK (length(turn_id) = 16),
  context_id      BLOB    NOT NULL,
  proposition_id  BLOB    NOT NULL,
  chapter_id      BLOB    REFERENCES chapters (chapter_id),       -- Chương chứa lượt, luôn có để dùng khi Timeline tắt
  scene_id        BLOB,
  scene_kind      TEXT,
  sort            INTEGER NOT NULL,
  implication     TEXT,
  leans_answer_id BLOB,
  leans_version   INTEGER,
  hidden          INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  orphan_code     TEXT    NOT NULL DEFAULT 'none' CHECK (orphan_code IN ('none', 'scene_deleted', 'scene_moved')),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id),
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (context_id, proposition_id, leans_answer_id, leans_version)
    REFERENCES prop_answers (context_id, proposition_id, answer_id, answer_version),
  CHECK (chapter_id IS NOT NULL OR scene_id IS NOT NULL)
) STRICT;

-- Điểm kết thúc theo luật.
CREATE TABLE prop_endpoints (
  context_id      BLOB NOT NULL,
  proposition_id  BLOB NOT NULL,
  rule_code       TEXT NOT NULL,
  endpoint_turn_id BLOB REFERENCES prop_turns (turn_id),
  state           TEXT NOT NULL CHECK (state IN ('pending', 'reached', 'broken')),
  PRIMARY KEY (context_id, proposition_id, rule_code),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id)
) STRICT;

-- Mẫu lượt (Nâng cao).
CREATE TABLE prop_turn_templates (
  template_id BLOB PRIMARY KEY CHECK (length(template_id) = 16),
  scope_id    BLOB NOT NULL REFERENCES scopes (scope_id),
  name        TEXT NOT NULL,
  spec        TEXT NOT NULL CHECK (json_valid(spec))
) STRICT;

-- Ghim mệnh đề lên mục “Ai biết gì” của hồ sơ.
CREATE TABLE prop_pins (
  context_id     BLOB    NOT NULL,
  proposition_id BLOB    NOT NULL,
  profile_id     BLOB    NOT NULL,
  profile_kind   TEXT    NOT NULL,
  sort           INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (context_id, proposition_id, profile_id),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id),
  FOREIGN KEY (profile_id, profile_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_prop_propositions_start_scene_start_scenek ON prop_propositions (start_scene_id, start_scene_kind);
CREATE INDEX ix_prop_propositions_start_chapter ON prop_propositions (start_chapter_id);
CREATE INDEX ix_prop_propositions_proposition ON prop_propositions (proposition_id);
CREATE INDEX ix_prop_participants_subject_subjectk ON prop_participants (subject_id, subject_kind);
CREATE INDEX ix_prop_turns_context_proposition_leans_answer_leans_version ON prop_turns (context_id, proposition_id, leans_answer_id, leans_version);
CREATE INDEX ix_prop_turns_scene_scenek ON prop_turns (scene_id, scene_kind);
CREATE INDEX ix_prop_turns_chapter ON prop_turns (chapter_id);
CREATE INDEX ix_prop_endpoints_endpoint_turn ON prop_endpoints (endpoint_turn_id);
CREATE INDEX ix_prop_turn_templates_scope ON prop_turn_templates (scope_id);
CREATE INDEX ix_prop_pins_profile_profilek ON prop_pins (profile_id, profile_kind);

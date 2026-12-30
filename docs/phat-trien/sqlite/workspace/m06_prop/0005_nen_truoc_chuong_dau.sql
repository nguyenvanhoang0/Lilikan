-- Lilikan · workspace.sqlite3 · dãy m06_prop · 0005
-- P-K03. Mệnh đề và lượt đứng ở «Nền», trước Chương đầu. CHECK cũ buộc có Chương hoặc cảnh nên phải
-- dựng lại hai bảng cha. Đổi tên bảng cha làm khóa ngoại của mọi bảng con chuyển theo bảng cũ, nên
-- dựng lại cả sáu bảng con. Chép từ cha tới con, xóa từ con tới cha: không lúc nào có hàng mồ côi.
-- ORDER BY rowid giữ thứ tự tạo, vì app suy sort tự gán từ thứ tự đó.
-- Nền là cờ riêng, không suy từ hai ID trống: hàng mất chỗ do lỗi không được lặng lẽ thành Nền.

ALTER TABLE prop_closings RENAME TO prop_closings_old;
ALTER TABLE prop_endpoints RENAME TO prop_endpoints_old;
ALTER TABLE prop_turn_people RENAME TO prop_turn_people_old;
ALTER TABLE prop_turns RENAME TO prop_turns_old;
ALTER TABLE prop_pins RENAME TO prop_pins_old;
ALTER TABLE prop_participants RENAME TO prop_participants_old;
ALTER TABLE prop_answers RENAME TO prop_answers_old;
ALTER TABLE prop_propositions RENAME TO prop_propositions_old;

CREATE TABLE prop_propositions (
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  proposition_id   BLOB    NOT NULL REFERENCES objects (object_id),
  question         TEXT    NOT NULL,
  start_chapter_id BLOB    REFERENCES chapters (chapter_id),
  start_scene_id   BLOB,
  start_scene_kind TEXT,
  start_before_story INTEGER NOT NULL DEFAULT 0 CHECK (start_before_story IN (0, 1)),
  status           TEXT    NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
  closed_reason    TEXT,
  created_utc_ms   INTEGER NOT NULL,
  PRIMARY KEY (context_id, proposition_id),
  FOREIGN KEY (start_scene_id, start_scene_kind) REFERENCES objects (object_id, kind),
  CHECK ((start_before_story = 1) = (start_chapter_id IS NULL AND start_scene_id IS NULL))
) STRICT;
INSERT INTO prop_propositions (
    context_id, proposition_id, question, start_chapter_id, start_scene_id, start_scene_kind,
    status, closed_reason, created_utc_ms
)
SELECT
    context_id, proposition_id, question, start_chapter_id, start_scene_id, start_scene_kind,
    status, closed_reason, created_utc_ms
FROM prop_propositions_old ORDER BY rowid;

CREATE TABLE prop_answers (
  context_id          BLOB    NOT NULL,
  proposition_id      BLOB    NOT NULL,
  answer_id           BLOB    NOT NULL,
  answer_version      INTEGER NOT NULL DEFAULT 1 CHECK (answer_version >= 1),
  answer_text         TEXT    NOT NULL,
  group_key           TEXT,
  is_final            INTEGER NOT NULL DEFAULT 0 CHECK (is_final IN (0, 1)),
  created_utc_ms      INTEGER NOT NULL,
  answer_profile_id   BLOB,
  answer_profile_kind TEXT,
  PRIMARY KEY (context_id, proposition_id, answer_id, answer_version),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id),
  FOREIGN KEY (answer_profile_id, answer_profile_kind) REFERENCES objects (object_id, kind),
  CHECK ((answer_profile_id IS NULL) = (answer_profile_kind IS NULL))
) STRICT;
INSERT INTO prop_answers (
    context_id, proposition_id, answer_id, answer_version, answer_text, group_key, is_final,
    created_utc_ms, answer_profile_id, answer_profile_kind
)
SELECT
    context_id, proposition_id, answer_id, answer_version, answer_text, group_key, is_final,
    created_utc_ms, answer_profile_id, answer_profile_kind
FROM prop_answers_old ORDER BY rowid;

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
INSERT INTO prop_participants (
    context_id, proposition_id, subject_id, subject_kind, role_code
)
SELECT
    context_id, proposition_id, subject_id, subject_kind, role_code
FROM prop_participants_old ORDER BY rowid;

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
INSERT INTO prop_pins (
    context_id, proposition_id, profile_id, profile_kind, sort
)
SELECT
    context_id, proposition_id, profile_id, profile_kind, sort
FROM prop_pins_old ORDER BY rowid;

CREATE TABLE prop_turns (
  turn_id                    BLOB    PRIMARY KEY CHECK (length(turn_id) = 16),
  context_id                 BLOB    NOT NULL,
  proposition_id             BLOB    NOT NULL,
  chapter_id                 BLOB    REFERENCES chapters (chapter_id),
  scene_id                   BLOB,
  scene_kind                 TEXT,
  before_story               INTEGER NOT NULL DEFAULT 0 CHECK (before_story IN (0, 1)),
  sort                       INTEGER NOT NULL,
  implication                TEXT,
  leans_answer_id            BLOB,
  leans_version              INTEGER,
  hidden                     INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  orphan_code                TEXT    NOT NULL DEFAULT 'none',
  orphan_hidden              INTEGER NOT NULL DEFAULT 0 CHECK (orphan_hidden IN (0, 1)),
  turn_kind                  TEXT    NOT NULL DEFAULT 'say',
  answer_negated             INTEGER NOT NULL DEFAULT 0 CHECK (answer_negated IN (0, 1)),
  implied_proposition_id     BLOB,
  implied_answer_id          BLOB,
  implied_answer_version     INTEGER,
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id),
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (context_id, proposition_id, leans_answer_id, leans_version)
    REFERENCES prop_answers (context_id, proposition_id, answer_id, answer_version),
  FOREIGN KEY (context_id, implied_proposition_id, implied_answer_id, implied_answer_version)
    REFERENCES prop_answers (context_id, proposition_id, answer_id, answer_version),
  CHECK ((before_story = 1) = (chapter_id IS NULL AND scene_id IS NULL)),
  CHECK (answer_negated = 0 OR leans_answer_id IS NOT NULL),
  CHECK ((implied_proposition_id IS NULL) = (implied_answer_id IS NULL)),
  CHECK ((implied_proposition_id IS NULL) = (implied_answer_version IS NULL))
) STRICT;
INSERT INTO prop_turns (
    turn_id, context_id, proposition_id, chapter_id, scene_id, scene_kind, sort, implication,
    leans_answer_id, leans_version, hidden, orphan_code, orphan_hidden, turn_kind,
    answer_negated, implied_proposition_id, implied_answer_id, implied_answer_version
)
SELECT
    turn_id, context_id, proposition_id, chapter_id, scene_id, scene_kind, sort, implication,
    leans_answer_id, leans_version, hidden, orphan_code, orphan_hidden, turn_kind,
    answer_negated, implied_proposition_id, implied_answer_id, implied_answer_version
FROM prop_turns_old ORDER BY rowid;

CREATE TABLE prop_turn_people (
  turn_id       BLOB    NOT NULL REFERENCES prop_turns (turn_id),
  subject_id    BLOB,
  subject_kind  TEXT,
  is_reader     INTEGER NOT NULL DEFAULT 0 CHECK (is_reader IN (0, 1)),
  role_code     TEXT    NOT NULL,
  reaction_code TEXT,
  FOREIGN KEY (subject_id, subject_kind) REFERENCES objects (object_id, kind),
  CHECK ((is_reader = 1) = (subject_id IS NULL)),
  CHECK ((subject_id IS NULL) = (subject_kind IS NULL))
) STRICT;
INSERT INTO prop_turn_people (
    turn_id, subject_id, subject_kind, is_reader, role_code, reaction_code
)
SELECT
    turn_id, subject_id, subject_kind, is_reader, role_code, reaction_code
FROM prop_turn_people_old ORDER BY rowid;

CREATE TABLE prop_endpoints (
  context_id       BLOB NOT NULL,
  proposition_id   BLOB NOT NULL,
  rule_code        TEXT NOT NULL,
  endpoint_turn_id BLOB REFERENCES prop_turns (turn_id),
  state            TEXT NOT NULL CHECK (state IN ('pending', 'reached', 'broken')),
  PRIMARY KEY (context_id, proposition_id, rule_code),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id)
) STRICT;
INSERT INTO prop_endpoints (
    context_id, proposition_id, rule_code, endpoint_turn_id, state
)
SELECT
    context_id, proposition_id, rule_code, endpoint_turn_id, state
FROM prop_endpoints_old ORDER BY rowid;

CREATE TABLE prop_closings (
  context_id     BLOB    NOT NULL,
  proposition_id BLOB    NOT NULL,
  chapter_id     BLOB    REFERENCES chapters (chapter_id),
  scene_id       BLOB,
  scene_kind     TEXT,
  kind_code      TEXT    NOT NULL,
  final_answers  TEXT    NOT NULL CHECK (json_valid(final_answers)),
  closed_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (context_id, proposition_id),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id),
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind),
  CHECK (chapter_id IS NOT NULL OR scene_id IS NOT NULL),
  CHECK ((scene_id IS NULL) = (scene_kind IS NULL))
) STRICT;
INSERT INTO prop_closings (
    context_id, proposition_id, chapter_id, scene_id, scene_kind, kind_code, final_answers,
    closed_utc_ms
)
SELECT
    context_id, proposition_id, chapter_id, scene_id, scene_kind, kind_code, final_answers,
    closed_utc_ms
FROM prop_closings_old ORDER BY rowid;

DROP TABLE prop_closings_old;
DROP TABLE prop_endpoints_old;
DROP TABLE prop_turn_people_old;
DROP TABLE prop_turns_old;
DROP TABLE prop_pins_old;
DROP TABLE prop_participants_old;
DROP TABLE prop_answers_old;
DROP TABLE prop_propositions_old;

-- Chỉ mục của tám bảng, như trước.
CREATE INDEX ix_prop_answers_profile_profilek ON prop_answers (answer_profile_id, answer_profile_kind);
CREATE INDEX ix_prop_closings_chapter ON prop_closings (chapter_id);
CREATE INDEX ix_prop_closings_scene_scenek ON prop_closings (scene_id, scene_kind);
CREATE INDEX ix_prop_endpoints_endpoint_turn ON prop_endpoints (endpoint_turn_id);
CREATE INDEX ix_prop_participants_subject_subjectk ON prop_participants (subject_id, subject_kind);
CREATE INDEX ix_prop_pins_profile_profilek ON prop_pins (profile_id, profile_kind);
CREATE INDEX ix_prop_propositions_proposition ON prop_propositions (proposition_id);
CREATE INDEX ix_prop_propositions_start_chapter ON prop_propositions (start_chapter_id);
CREATE INDEX ix_prop_propositions_start_scene_start_scenek ON prop_propositions (start_scene_id, start_scene_kind);
CREATE INDEX ix_prop_turn_people_subject_subjectk ON prop_turn_people (subject_id, subject_kind);
CREATE UNIQUE INDEX ux_prop_turn_people_reader ON prop_turn_people (turn_id, role_code) WHERE is_reader = 1;
CREATE UNIQUE INDEX ux_prop_turn_people_turn_subject_role ON prop_turn_people (turn_id, subject_id, role_code);
CREATE INDEX ix_prop_turns_chapter ON prop_turns (chapter_id);
CREATE INDEX ix_prop_turns_context_implied ON prop_turns (context_id, implied_proposition_id, implied_answer_id, implied_answer_version);
CREATE INDEX ix_prop_turns_context_proposition_leans_answer_leans_version ON prop_turns (context_id, proposition_id, leans_answer_id, leans_version);
CREATE INDEX ix_prop_turns_scene_scenek ON prop_turns (scene_id, scene_kind);

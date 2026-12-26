-- Lilikan · workspace.sqlite3 · dãy m06_prop · 0002
-- Chủ: M6 · Mệnh đề. Phiếu P-M41: loại lượt, người trong lượt, ngụ ý, đáp án lấy từ hồ sơ.
-- Khóa ngoại ghép không thêm được bằng ADD COLUMN nên dựng lại prop_answers, prop_turns và bảng con
-- prop_endpoints. Đổi tên cả ba trước rồi chép từ cha tới con, xóa từ con tới cha: không lúc nào có
-- hàng mồ côi, nên chạy được khi foreign_keys đang bật. Cột cũ giữ nguyên tên, kiểu và nghĩa.
-- Mã của turn_kind, role_code, reaction_code theo [m06.prop] ở danh_muc_ma.toml; app kiểm, không CHECK IN.

ALTER TABLE prop_endpoints RENAME TO prop_endpoints_old;
ALTER TABLE prop_turns RENAME TO prop_turns_old;
ALTER TABLE prop_answers RENAME TO prop_answers_old;

-- ===== 1. Đáp án: thêm hồ sơ nguồn (A8 §4–5). Đổi tên hồ sơ không đổi answer_text đã lưu.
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
INSERT INTO prop_answers (context_id, proposition_id, answer_id, answer_version, answer_text, group_key, is_final, created_utc_ms)
SELECT context_id, proposition_id, answer_id, answer_version, answer_text, group_key, is_final, created_utc_ms
FROM prop_answers_old;

-- ===== 2. Lượt: thêm loại, cờ «Không phải X» và ngụ ý. leans_* là đáp án mà lượt nói ra.
-- Cột chữ implication cũ giữ nguyên, không dùng.
CREATE TABLE prop_turns (
  turn_id                    BLOB    PRIMARY KEY CHECK (length(turn_id) = 16),
  context_id                 BLOB    NOT NULL,
  proposition_id             BLOB    NOT NULL,
  chapter_id                 BLOB    REFERENCES chapters (chapter_id),
  scene_id                   BLOB,
  scene_kind                 TEXT,
  sort                       INTEGER NOT NULL,
  implication                TEXT,
  leans_answer_id            BLOB,
  leans_version              INTEGER,
  hidden                     INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  orphan_code                TEXT    NOT NULL DEFAULT 'none' CHECK (orphan_code IN ('none', 'scene_deleted', 'scene_moved')),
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
  CHECK (chapter_id IS NOT NULL OR scene_id IS NOT NULL),
  CHECK (answer_negated = 0 OR leans_answer_id IS NOT NULL),
  CHECK ((implied_proposition_id IS NULL) = (implied_answer_id IS NULL)),
  CHECK ((implied_proposition_id IS NULL) = (implied_answer_version IS NULL))
) STRICT;
INSERT INTO prop_turns (turn_id, context_id, proposition_id, chapter_id, scene_id, scene_kind, sort, implication, leans_answer_id, leans_version, hidden, orphan_code)
SELECT turn_id, context_id, proposition_id, chapter_id, scene_id, scene_kind, sort, implication, leans_answer_id, leans_version, hidden, orphan_code
FROM prop_turns_old;

-- ===== 3. Điểm kết thúc: không đổi, chỉ trỏ lại prop_turns mới.
CREATE TABLE prop_endpoints (
  context_id       BLOB NOT NULL,
  proposition_id   BLOB NOT NULL,
  rule_code        TEXT NOT NULL,
  endpoint_turn_id BLOB REFERENCES prop_turns (turn_id),
  state            TEXT NOT NULL CHECK (state IN ('pending', 'reached', 'broken')),
  PRIMARY KEY (context_id, proposition_id, rule_code),
  FOREIGN KEY (context_id, proposition_id) REFERENCES prop_propositions (context_id, proposition_id)
) STRICT;
INSERT INTO prop_endpoints (context_id, proposition_id, rule_code, endpoint_turn_id, state)
SELECT context_id, proposition_id, rule_code, endpoint_turn_id, state
FROM prop_endpoints_old;

DROP TABLE prop_endpoints_old;
DROP TABLE prop_turns_old;
DROP TABLE prop_answers_old;

-- ===== 4. Người trong lượt: hồ sơ hoặc Độc giả (is_reader = 1, hồ sơ trống).
-- Bảng STRICT không cho cột trống trong PRIMARY KEY nên khóa bằng hai chỉ mục duy nhất.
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
CREATE UNIQUE INDEX ux_prop_turn_people_turn_subject_role ON prop_turn_people (turn_id, subject_id, role_code);
CREATE UNIQUE INDEX ux_prop_turn_people_reader ON prop_turn_people (turn_id, role_code) WHERE is_reader = 1;
CREATE INDEX ix_prop_turn_people_subject_subjectk ON prop_turn_people (subject_id, subject_kind);

-- ===== 5. Chỉ mục cho cột khóa ngoại: dựng lại các chỉ mục của 0001, thêm cột mới.
CREATE INDEX ix_prop_turns_context_proposition_leans_answer_leans_version ON prop_turns (context_id, proposition_id, leans_answer_id, leans_version);
CREATE INDEX ix_prop_turns_scene_scenek ON prop_turns (scene_id, scene_kind);
CREATE INDEX ix_prop_turns_chapter ON prop_turns (chapter_id);
CREATE INDEX ix_prop_endpoints_endpoint_turn ON prop_endpoints (endpoint_turn_id);
CREATE INDEX ix_prop_turns_context_implied ON prop_turns (context_id, implied_proposition_id, implied_answer_id, implied_answer_version);
CREATE INDEX ix_prop_answers_profile_profilek ON prop_answers (answer_profile_id, answer_profile_kind);

-- Lilikan · workspace.sqlite3 · dãy m07_moc · 0001
-- Chủ: M7 · Dữ kiện theo mốc. Tiền tố: moc_. Cần Wiki và Timeline; trỏ qua objects tới hồ sơ, cảnh,
-- quan hệ (M3), mệnh đề (M6), sự kiện (M5). Mỗi lớp hiện khi mô-đun nguồn bật; dữ liệu giữ khi tắt.
--
-- Biên mốc dùng chung bộ cột *_mode:
--   chapter    → *_chapter_id
--   scene      → *_scene_id
--   anchor     → *_anchor_id, *_binding_no
--   world      → *_world_min (giá trị đã giải; khi Lịch tắt không dùng)
--   event      → *_event_id, *_event_edge (before | after | during), đọc lần đặt đã chốt
--   unknown | ongoing
-- Khoảng xác định là [bắt đầu, kết thúc).

-- Trạng thái, thuộc tính của hồ sơ theo mốc (WIKI-07).
CREATE TABLE moc_fact_states (
  fact_id           BLOB    PRIMARY KEY CHECK (length(fact_id) = 16),
  context_id        BLOB    NOT NULL REFERENCES contexts (context_id),
  profile_id        BLOB    NOT NULL,
  profile_kind      TEXT    NOT NULL,
  attribute_code    TEXT    NOT NULL,
  value             TEXT    NOT NULL CHECK (json_valid(value)),
  start_mode        TEXT    NOT NULL CHECK (start_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown')),
  start_chapter_id  BLOB    REFERENCES chapters (chapter_id),
  start_scene_id    BLOB    REFERENCES objects (object_id),
  start_anchor_id   BLOB,
  start_binding_no  INTEGER,
  start_world_min   REAL,
  start_event_id    BLOB    REFERENCES objects (object_id),
  start_event_edge  TEXT    CHECK (start_event_edge IN ('before', 'after', 'during')),
  end_mode          TEXT    NOT NULL CHECK (end_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown', 'ongoing')),
  end_chapter_id    BLOB    REFERENCES chapters (chapter_id),
  end_scene_id      BLOB    REFERENCES objects (object_id),
  end_anchor_id     BLOB,
  end_binding_no    INTEGER,
  end_world_min     REAL,
  end_event_id      BLOB    REFERENCES objects (object_id),
  end_event_edge    TEXT    CHECK (end_event_edge IN ('before', 'after', 'during')),
  basis_code        TEXT    NOT NULL CHECK (basis_code IN ('author', 'event', 'anchor')),
  evidence_id       BLOB    REFERENCES relation_evidence (evidence_id),
  created_utc_ms    INTEGER NOT NULL,
  FOREIGN KEY (profile_id, profile_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (start_anchor_id, start_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  FOREIGN KEY (end_anchor_id, end_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no)
) STRICT;

-- Quan hệ tại mốc: lớp trên quan hệ của M3 (thái độ, cầm giữ đổi theo mốc).
CREATE TABLE moc_relation_states (
  state_id         BLOB    PRIMARY KEY CHECK (length(state_id) = 16),
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  relation_id      BLOB    NOT NULL,
  relation_kind    TEXT    NOT NULL DEFAULT 'rel_relation' CHECK (relation_kind = 'rel_relation'),
  value            TEXT    NOT NULL CHECK (json_valid(value)),
  start_mode       TEXT    NOT NULL CHECK (start_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown')),
  start_chapter_id BLOB    REFERENCES chapters (chapter_id),
  start_scene_id   BLOB    REFERENCES objects (object_id),
  start_world_min  REAL,
  start_event_id   BLOB    REFERENCES objects (object_id),
  start_event_edge TEXT    CHECK (start_event_edge IN ('before', 'after', 'during')),
  end_mode         TEXT    NOT NULL CHECK (end_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown', 'ongoing')),
  end_chapter_id   BLOB    REFERENCES chapters (chapter_id),
  end_scene_id     BLOB    REFERENCES objects (object_id),
  end_world_min    REAL,
  end_event_id     BLOB    REFERENCES objects (object_id),
  end_event_edge   TEXT    CHECK (end_event_edge IN ('before', 'after', 'during')),
  evidence_id      BLOB    REFERENCES relation_evidence (evidence_id),
  FOREIGN KEY (relation_id, relation_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Bản chất, vỏ bọc, sự thật về một chủ thể; có thể nối mệnh đề của M6.
CREATE TABLE moc_claims (
  context_id       BLOB NOT NULL REFERENCES contexts (context_id),
  claim_id         BLOB NOT NULL,
  subject_id       BLOB NOT NULL,
  subject_kind     TEXT NOT NULL,
  proposition_id   BLOB,
  proposition_kind TEXT,
  claim_kind       TEXT NOT NULL CHECK (claim_kind IN ('essence', 'cover', 'fact')),
  truth_code       TEXT NOT NULL CHECK (truth_code IN ('true', 'false', 'unknown')),
  canon_code       TEXT NOT NULL DEFAULT 'canon' CHECK (canon_code IN ('canon', 'source_canon', 'hypothetical')),
  statement        TEXT NOT NULL,
  PRIMARY KEY (context_id, claim_id),
  FOREIGN KEY (subject_id, subject_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (proposition_id, proposition_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Ai biết, tin, nghi, giả vờ (họ 14, TM-01).
CREATE TABLE moc_knowledge (
  knowledge_id     BLOB PRIMARY KEY CHECK (length(knowledge_id) = 16),
  context_id       BLOB NOT NULL,
  claim_id         BLOB NOT NULL,
  knower_id        BLOB NOT NULL,
  knower_kind      TEXT NOT NULL,
  belief_code      TEXT NOT NULL CHECK (belief_code IN ('knows', 'believes', 'suspects', 'disbelieves', 'forgot', 'pretends')),
  from_mode        TEXT NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'anchor', 'world', 'event', 'unknown')),
  from_chapter_id  BLOB REFERENCES chapters (chapter_id),
  from_scene_id    BLOB REFERENCES objects (object_id),
  from_anchor_id   BLOB,
  from_binding_no  INTEGER,
  from_world_min   REAL,
  evidence_id      BLOB REFERENCES relation_evidence (evidence_id),
  FOREIGN KEY (context_id, claim_id) REFERENCES moc_claims (context_id, claim_id),
  FOREIGN KEY (knower_id, knower_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (from_anchor_id, from_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no)
) STRICT;

-- Mốc tiết lộ cho người đọc hoặc nhân vật; mức Chưa, Một phần, Đã tiết lộ.
CREATE TABLE moc_reveals (
  reveal_id        BLOB PRIMARY KEY CHECK (length(reveal_id) = 16),
  context_id       BLOB NOT NULL,
  claim_id         BLOB NOT NULL,
  scene_id         BLOB REFERENCES objects (object_id),
  scene_part_id    BLOB,
  anchor_id        BLOB,
  binding_no       INTEGER,
  audience_code    TEXT NOT NULL CHECK (audience_code IN ('reader', 'character')),
  audience_id      BLOB,
  audience_kind    TEXT,
  reveal_level     TEXT NOT NULL CHECK (reveal_level IN ('none', 'partial', 'full')),
  revealed_content TEXT,
  FOREIGN KEY (context_id, claim_id) REFERENCES moc_claims (context_id, claim_id),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  FOREIGN KEY (audience_id, audience_kind) REFERENCES objects (object_id, kind),
  CHECK ((audience_code = 'character') = (audience_id IS NOT NULL))
) STRICT;

-- Mốc đang thử khi dời sự kiện (TM-02): xem ảnh hưởng trước khi chốt.
CREATE TABLE moc_trials (
  trial_id         BLOB    PRIMARY KEY CHECK (length(trial_id) = 16),
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  event_id         BLOB    NOT NULL,
  event_kind       TEXT    NOT NULL DEFAULT 'cal_event' CHECK (event_kind = 'cal_event'),
  state            TEXT    NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'committed', 'discarded')),
  created_utc_ms   INTEGER NOT NULL,
  decided_utc_ms   INTEGER,
  FOREIGN KEY (event_id, event_kind) REFERENCES objects (object_id, kind)
) STRICT;

CREATE TABLE moc_trial_effects (
  trial_id    BLOB NOT NULL REFERENCES moc_trials (trial_id) ON DELETE CASCADE,
  effect_no   INTEGER NOT NULL,
  target_kind TEXT NOT NULL CHECK (target_kind IN ('fact', 'relation_state', 'knowledge', 'reveal')),
  target_id   BLOB NOT NULL,
  before      TEXT CHECK (before IS NULL OR json_valid(before)),
  after       TEXT CHECK (after IS NULL OR json_valid(after)),
  follows     INTEGER NOT NULL DEFAULT 1 CHECK (follows IN (0, 1)),
  PRIMARY KEY (trial_id, effect_no)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_moc_fact_states_end_anchor_end_binding_no ON moc_fact_states (end_anchor_id, end_binding_no);
CREATE INDEX ix_moc_fact_states_start_anchor_start_binding_no ON moc_fact_states (start_anchor_id, start_binding_no);
CREATE INDEX ix_moc_fact_states_profile_profilek ON moc_fact_states (profile_id, profile_kind);
CREATE INDEX ix_moc_fact_states_evidence ON moc_fact_states (evidence_id);
CREATE INDEX ix_moc_fact_states_end_event ON moc_fact_states (end_event_id);
CREATE INDEX ix_moc_fact_states_end_scene ON moc_fact_states (end_scene_id);
CREATE INDEX ix_moc_fact_states_end_chapter ON moc_fact_states (end_chapter_id);
CREATE INDEX ix_moc_fact_states_start_event ON moc_fact_states (start_event_id);
CREATE INDEX ix_moc_fact_states_start_scene ON moc_fact_states (start_scene_id);
CREATE INDEX ix_moc_fact_states_start_chapter ON moc_fact_states (start_chapter_id);
CREATE INDEX ix_moc_fact_states_context ON moc_fact_states (context_id);
CREATE INDEX ix_moc_relation_states_relation_relationk ON moc_relation_states (relation_id, relation_kind);
CREATE INDEX ix_moc_relation_states_evidence ON moc_relation_states (evidence_id);
CREATE INDEX ix_moc_relation_states_end_event ON moc_relation_states (end_event_id);
CREATE INDEX ix_moc_relation_states_end_scene ON moc_relation_states (end_scene_id);
CREATE INDEX ix_moc_relation_states_end_chapter ON moc_relation_states (end_chapter_id);
CREATE INDEX ix_moc_relation_states_start_event ON moc_relation_states (start_event_id);
CREATE INDEX ix_moc_relation_states_start_scene ON moc_relation_states (start_scene_id);
CREATE INDEX ix_moc_relation_states_start_chapter ON moc_relation_states (start_chapter_id);
CREATE INDEX ix_moc_relation_states_context ON moc_relation_states (context_id);
CREATE INDEX ix_moc_claims_proposition_propositionk ON moc_claims (proposition_id, proposition_kind);
CREATE INDEX ix_moc_claims_subject_subjectk ON moc_claims (subject_id, subject_kind);
CREATE INDEX ix_moc_knowledge_from_anchor_from_binding_no ON moc_knowledge (from_anchor_id, from_binding_no);
CREATE INDEX ix_moc_knowledge_knower_knowerk ON moc_knowledge (knower_id, knower_kind);
CREATE INDEX ix_moc_knowledge_context_claim ON moc_knowledge (context_id, claim_id);
CREATE INDEX ix_moc_knowledge_evidence ON moc_knowledge (evidence_id);
CREATE INDEX ix_moc_knowledge_from_scene ON moc_knowledge (from_scene_id);
CREATE INDEX ix_moc_knowledge_from_chapter ON moc_knowledge (from_chapter_id);
CREATE INDEX ix_moc_reveals_audience_audiencek ON moc_reveals (audience_id, audience_kind);
CREATE INDEX ix_moc_reveals_anchor_binding_no ON moc_reveals (anchor_id, binding_no);
CREATE INDEX ix_moc_reveals_context_claim ON moc_reveals (context_id, claim_id);
CREATE INDEX ix_moc_reveals_scene ON moc_reveals (scene_id);
CREATE INDEX ix_moc_trials_event_eventk ON moc_trials (event_id, event_kind);
CREATE INDEX ix_moc_trials_context ON moc_trials (context_id);

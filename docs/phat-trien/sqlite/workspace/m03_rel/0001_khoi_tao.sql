-- Lilikan · workspace.sqlite3 · dãy m03_rel · 0001
-- Chủ: M3 · Quan hệ và thế giới. Tiền tố: rel_. Cần Wiki; hai đầu quan hệ là hồ sơ, trỏ qua objects.
-- Khoảng hiệu lực theo lịch là tính năng kết hợp của M3 (cần Lịch); lớp quan hệ tại mốc thuộc M7.
-- Mô hình theo đặc tả 30/11 §4 (16 họ, ba tầng); danh mục họ nằm trong app.

-- Mốc dùng chung cho biên khoảng: mode quyết định cột nào có giá trị.
--   chapter · scene · calendar (phút thế giới) · unknown · ongoing

-- Loại quan hệ: tên ngược và cờ tính chất; loại có sẵn builtin = 1. Xóa loại đi qua Lưu trữ (QH-01).
CREATE TABLE rel_types (
  type_id        BLOB    PRIMARY KEY CHECK (length(type_id) = 16) REFERENCES objects (object_id),
  scope_id       BLOB    NOT NULL REFERENCES scopes (scope_id),
  family_no      INTEGER NOT NULL CHECK (family_no BETWEEN 1 AND 16),
  name           TEXT    NOT NULL,
  inverse_name   TEXT,
  from_types     TEXT    NOT NULL CHECK (json_valid(from_types)),
  to_types       TEXT    NOT NULL CHECK (json_valid(to_types)),
  directed       INTEGER NOT NULL DEFAULT 1 CHECK (directed IN (0, 1)),
  half_edge      INTEGER NOT NULL DEFAULT 0 CHECK (half_edge IN (0, 1)),     -- thái độ: mỗi chiều một nửa cạnh
  important      INTEGER NOT NULL DEFAULT 0 CHECK (important IN (0, 1)),
  max_count      INTEGER CHECK (max_count IS NULL OR max_count >= 1),
  must_coexist   INTEGER NOT NULL DEFAULT 0 CHECK (must_coexist IN (0, 1)),
  acyclic        INTEGER NOT NULL DEFAULT 0 CHECK (acyclic IN (0, 1)),
  transitive     INTEGER NOT NULL DEFAULT 0 CHECK (transitive IN (0, 1)),
  min_age_gap    INTEGER,
  variants       TEXT    CHECK (variants IS NULL OR json_valid(variants)),   -- ruột / nuôi…
  builtin        INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  created_utc_ms INTEGER NOT NULL
) STRICT;

-- Quan hệ; relation_id cũng là ID đối tượng (kind = 'rel_relation') để mệnh đề, căn cứ, lớp theo mốc trỏ tới.
CREATE TABLE rel_relations (
  context_id      BLOB    NOT NULL REFERENCES contexts (context_id),
  relation_id     BLOB    NOT NULL REFERENCES objects (object_id),
  type_id         BLOB    NOT NULL REFERENCES rel_types (type_id),
  source_id       BLOB    NOT NULL,
  source_kind     TEXT    NOT NULL,
  target_id       BLOB    NOT NULL,
  target_kind     TEXT    NOT NULL,
  variant         TEXT,
  scope_note      TEXT,
  important       INTEGER CHECK (important IN (0, 1)),             -- NULL: theo loại
  secret          INTEGER NOT NULL DEFAULT 0 CHECK (secret IN (0, 1)),   -- an: ai biết đọc ở M7
  is_real         INTEGER NOT NULL DEFAULT 1 CHECK (is_real IN (0, 1)),  -- 0: chỉ có trong niềm tin của ai đó
  proposition_id  BLOB,
  proposition_kind TEXT,
  created_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (context_id, relation_id),
  FOREIGN KEY (source_id, source_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (proposition_id, proposition_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Khoảng hiệu lực [bắt đầu, kết thúc) theo Chương, cảnh hoặc lịch.
CREATE TABLE rel_spans (
  span_id          BLOB    PRIMARY KEY CHECK (length(span_id) = 16),
  context_id       BLOB    NOT NULL,
  relation_id      BLOB    NOT NULL,
  start_mode       TEXT    NOT NULL CHECK (start_mode IN ('chapter', 'scene', 'calendar', 'unknown', 'ongoing')),
  start_chapter_id BLOB    REFERENCES chapters (chapter_id),
  start_scene_id   BLOB    REFERENCES objects (object_id),
  start_world_min  REAL,
  end_mode         TEXT    NOT NULL CHECK (end_mode IN ('chapter', 'scene', 'calendar', 'unknown', 'ongoing')),
  end_chapter_id   BLOB    REFERENCES chapters (chapter_id),
  end_scene_id     BLOB    REFERENCES objects (object_id),
  end_world_min    REAL,
  note             TEXT,
  FOREIGN KEY (context_id, relation_id) REFERENCES rel_relations (context_id, relation_id) ON DELETE CASCADE,
  CHECK ((start_mode = 'chapter') = (start_chapter_id IS NOT NULL)),
  CHECK ((start_mode = 'scene') = (start_scene_id IS NOT NULL)),
  CHECK ((start_mode = 'calendar') = (start_world_min IS NOT NULL)),
  CHECK ((end_mode = 'chapter') = (end_chapter_id IS NOT NULL)),
  CHECK ((end_mode = 'scene') = (end_scene_id IS NOT NULL)),
  CHECK ((end_mode = 'calendar') = (end_world_min IS NOT NULL))
) STRICT;

-- Cách đi và số ngày của quan hệ “đường đi tới”.
CREATE TABLE rel_route_costs (
  context_id  BLOB NOT NULL,
  relation_id BLOB NOT NULL,
  travel_mode TEXT NOT NULL,          -- đi bộ, ngựa, ngự kiếm…
  days        REAL NOT NULL CHECK (days >= 0),
  requires    TEXT CHECK (requires IS NULL OR json_valid(requires)),  -- điều kiện, vd. cảnh giới
  PRIMARY KEY (context_id, relation_id, travel_mode),
  FOREIGN KEY (context_id, relation_id) REFERENCES rel_relations (context_id, relation_id) ON DELETE CASCADE
) STRICT;

-- Bảng giáp ranh trên hồ sơ nơi chốn (QH-02), dữ liệu cho bản đồ suy ra.
CREATE TABLE rel_adjacency (
  context_id   BLOB NOT NULL REFERENCES contexts (context_id),
  place_a_id   BLOB NOT NULL,
  place_a_kind TEXT NOT NULL,
  place_b_id   BLOB NOT NULL,
  place_b_kind TEXT NOT NULL,
  direction    TEXT CHECK (direction IN ('n', 'ne', 'e', 'se', 's', 'sw', 'w', 'nw')),
  barrier      TEXT,
  a_is_center  INTEGER NOT NULL DEFAULT 0 CHECK (a_is_center IN (0, 1)),
  state        TEXT NOT NULL DEFAULT 'declared' CHECK (state IN ('declared', 'inferred_pending', 'confirmed')),
  PRIMARY KEY (context_id, place_a_id, place_b_id),
  FOREIGN KEY (place_a_id, place_a_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (place_b_id, place_b_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Hệ cấp bậc: áp cho một loại hồ sơ; bậc lớn, bậc con, tên gọi theo bối cảnh.
CREATE TABLE rel_rank_systems (
  system_id      BLOB    PRIMARY KEY CHECK (length(system_id) = 16) REFERENCES objects (object_id),
  scope_id       BLOB    NOT NULL REFERENCES scopes (scope_id),
  name           TEXT    NOT NULL,
  applies_to     TEXT    NOT NULL,            -- type_code của hồ sơ
  context_names  TEXT    CHECK (context_names IS NULL OR json_valid(context_names)),
  created_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE rel_ranks (
  system_id      BLOB    NOT NULL REFERENCES rel_rank_systems (system_id),
  rank_id        TEXT    NOT NULL,
  parent_rank_id TEXT,
  name           TEXT,
  name_pattern   TEXT,
  sub_spec       TEXT    CHECK (sub_spec IS NULL OR json_valid(sub_spec)),   -- { so: n, mau } | { ds }
  sort           INTEGER NOT NULL,
  PRIMARY KEY (system_id, rank_id),
  FOREIGN KEY (system_id, parent_rank_id) REFERENCES rel_ranks (system_id, rank_id),
  CHECK (name IS NOT NULL OR name_pattern IS NOT NULL)
) STRICT;

-- Bậc theo mốc: hồ sơ ở bậc nào từ lúc nào (chỉ so trong cùng hệ).
CREATE TABLE rel_rank_holdings (
  holding_id       BLOB    PRIMARY KEY CHECK (length(holding_id) = 16),
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  system_id        BLOB    NOT NULL,
  rank_id          TEXT    NOT NULL,
  sub_no           INTEGER,
  holder_id        BLOB    NOT NULL,
  holder_kind      TEXT    NOT NULL,
  from_mode        TEXT    NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'calendar', 'unknown')),
  from_chapter_id  BLOB    REFERENCES chapters (chapter_id),
  from_scene_id    BLOB    REFERENCES objects (object_id),
  from_world_min   REAL,
  FOREIGN KEY (system_id, rank_id) REFERENCES rel_ranks (system_id, rank_id),
  FOREIGN KEY (holder_id, holder_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Luật nối hai hệ (họ 12), viết ra; hệ thống không tự suy hai hệ bằng nhau.
CREATE TABLE rel_rank_links (
  link_id     BLOB PRIMARY KEY CHECK (length(link_id) = 16),
  system_a_id BLOB NOT NULL REFERENCES rel_rank_systems (system_id),
  system_b_id BLOB NOT NULL REFERENCES rel_rank_systems (system_id),
  name        TEXT NOT NULL,
  rule        TEXT NOT NULL CHECK (json_valid(rule))
) STRICT;

-- Cây kỹ năng: gốc chung, nhánh; điều kiện học (tất cả / một trong).
CREATE TABLE rel_skill_trees (
  tree_id        BLOB    PRIMARY KEY CHECK (length(tree_id) = 16) REFERENCES objects (object_id),
  scope_id       BLOB    NOT NULL REFERENCES scopes (scope_id),
  name           TEXT    NOT NULL,
  created_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE rel_skill_nodes (
  tree_id        BLOB NOT NULL REFERENCES rel_skill_trees (tree_id),
  node_id        TEXT NOT NULL,
  name           TEXT NOT NULL,
  profile_id     BLOB,                  -- kỹ năng có hồ sơ Wiki riêng (tùy chọn)
  profile_kind   TEXT,
  is_branch_root INTEGER NOT NULL DEFAULT 0 CHECK (is_branch_root IN (0, 1)),
  color          TEXT,
  sort           INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (tree_id, node_id),
  FOREIGN KEY (profile_id, profile_kind) REFERENCES objects (object_id, kind)
) STRICT;

CREATE TABLE rel_skill_prereqs (
  tree_id          BLOB NOT NULL,
  node_id          TEXT NOT NULL,
  requires_node_id TEXT NOT NULL,
  mode             TEXT NOT NULL CHECK (mode IN ('all', 'any')),
  PRIMARY KEY (tree_id, node_id, requires_node_id),
  FOREIGN KEY (tree_id, node_id) REFERENCES rel_skill_nodes (tree_id, node_id),
  FOREIGN KEY (tree_id, requires_node_id) REFERENCES rel_skill_nodes (tree_id, node_id)
) STRICT;

-- Đã học kỹ năng theo mốc.
CREATE TABLE rel_skill_learned (
  context_id      BLOB NOT NULL REFERENCES contexts (context_id),
  tree_id         BLOB NOT NULL,
  node_id         TEXT NOT NULL,
  learner_id      BLOB NOT NULL,
  learner_kind    TEXT NOT NULL,
  from_mode       TEXT NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'calendar', 'unknown')),
  from_chapter_id BLOB REFERENCES chapters (chapter_id),
  from_scene_id   BLOB REFERENCES objects (object_id),
  from_world_min  REAL,
  PRIMARY KEY (context_id, tree_id, node_id, learner_id),
  FOREIGN KEY (tree_id, node_id) REFERENCES rel_skill_nodes (tree_id, node_id),
  FOREIGN KEY (learner_id, learner_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Mục tiêu (họ 16) và cam kết (họ 15), Nâng cao.
CREATE TABLE rel_goals (
  goal_id          BLOB    PRIMARY KEY CHECK (length(goal_id) = 16),
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  holder_id        BLOB    NOT NULL,
  holder_kind      TEXT    NOT NULL,
  wanted_type_id   BLOB    NOT NULL REFERENCES rel_types (type_id),
  wanted_target_id BLOB    NOT NULL,
  wanted_target_kind TEXT  NOT NULL,
  from_mode        TEXT    NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'calendar', 'unknown')),
  from_chapter_id  BLOB    REFERENCES chapters (chapter_id),
  from_scene_id    BLOB    REFERENCES objects (object_id),
  from_world_min   REAL,
  note             TEXT,
  FOREIGN KEY (holder_id, holder_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (wanted_target_id, wanted_target_kind) REFERENCES objects (object_id, kind)
) STRICT;

CREATE TABLE rel_commitments (
  commitment_id      BLOB PRIMARY KEY CHECK (length(commitment_id) = 16),
  context_id         BLOB NOT NULL REFERENCES contexts (context_id),
  from_id            BLOB NOT NULL,
  from_kind          TEXT NOT NULL,
  to_id              BLOB NOT NULL,
  to_kind            TEXT NOT NULL,
  content            TEXT NOT NULL,
  ends_when_prop_id  BLOB,
  ends_when_prop_kind TEXT,
  state              TEXT NOT NULL DEFAULT 'kept' CHECK (state IN ('kept', 'done', 'broken')),
  FOREIGN KEY (from_id, from_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (to_id, to_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (ends_when_prop_id, ends_when_prop_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Phần suy ra không lưu; chỉ lưu quyết định của tác giả với từng kết quả suy ra hoặc gợi ý.
CREATE TABLE rel_inference_marks (
  context_id          BLOB    NOT NULL REFERENCES contexts (context_id),
  rule_code           TEXT    NOT NULL,
  result_key          TEXT    NOT NULL,
  decision            TEXT    NOT NULL CHECK (decision IN ('accepted', 'dismissed', 'exception')),
  created_relation_id BLOB,
  decided_utc_ms      INTEGER NOT NULL,
  PRIMARY KEY (context_id, rule_code, result_key),
  FOREIGN KEY (context_id, created_relation_id) REFERENCES rel_relations (context_id, relation_id)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_rel_types_scope ON rel_types (scope_id);
CREATE INDEX ix_rel_relations_proposition_propositionk ON rel_relations (proposition_id, proposition_kind);
CREATE INDEX ix_rel_relations_target_targetk ON rel_relations (target_id, target_kind);
CREATE INDEX ix_rel_relations_source_sourcek ON rel_relations (source_id, source_kind);
CREATE INDEX ix_rel_relations_type ON rel_relations (type_id);
CREATE INDEX ix_rel_relations_relation ON rel_relations (relation_id);
CREATE INDEX ix_rel_spans_context_relation ON rel_spans (context_id, relation_id);
CREATE INDEX ix_rel_spans_end_scene ON rel_spans (end_scene_id);
CREATE INDEX ix_rel_spans_end_chapter ON rel_spans (end_chapter_id);
CREATE INDEX ix_rel_spans_start_scene ON rel_spans (start_scene_id);
CREATE INDEX ix_rel_spans_start_chapter ON rel_spans (start_chapter_id);
CREATE INDEX ix_rel_adjacency_place_b_place_bk ON rel_adjacency (place_b_id, place_b_kind);
CREATE INDEX ix_rel_adjacency_place_a_place_ak ON rel_adjacency (place_a_id, place_a_kind);
CREATE INDEX ix_rel_rank_systems_scope ON rel_rank_systems (scope_id);
CREATE INDEX ix_rel_ranks_system_parent_rank ON rel_ranks (system_id, parent_rank_id);
CREATE INDEX ix_rel_rank_holdings_holder_holderk ON rel_rank_holdings (holder_id, holder_kind);
CREATE INDEX ix_rel_rank_holdings_system_rank ON rel_rank_holdings (system_id, rank_id);
CREATE INDEX ix_rel_rank_holdings_from_scene ON rel_rank_holdings (from_scene_id);
CREATE INDEX ix_rel_rank_holdings_from_chapter ON rel_rank_holdings (from_chapter_id);
CREATE INDEX ix_rel_rank_holdings_context ON rel_rank_holdings (context_id);
CREATE INDEX ix_rel_rank_links_system_b ON rel_rank_links (system_b_id);
CREATE INDEX ix_rel_rank_links_system_a ON rel_rank_links (system_a_id);
CREATE INDEX ix_rel_skill_trees_scope ON rel_skill_trees (scope_id);
CREATE INDEX ix_rel_skill_nodes_profile_profilek ON rel_skill_nodes (profile_id, profile_kind);
CREATE INDEX ix_rel_skill_prereqs_tree_requires_node ON rel_skill_prereqs (tree_id, requires_node_id);
CREATE INDEX ix_rel_skill_learned_learner_learnerk ON rel_skill_learned (learner_id, learner_kind);
CREATE INDEX ix_rel_skill_learned_tree_node ON rel_skill_learned (tree_id, node_id);
CREATE INDEX ix_rel_skill_learned_from_scene ON rel_skill_learned (from_scene_id);
CREATE INDEX ix_rel_skill_learned_from_chapter ON rel_skill_learned (from_chapter_id);
CREATE INDEX ix_rel_goals_wanted_target_wanted_targetk ON rel_goals (wanted_target_id, wanted_target_kind);
CREATE INDEX ix_rel_goals_holder_holderk ON rel_goals (holder_id, holder_kind);
CREATE INDEX ix_rel_goals_from_scene ON rel_goals (from_scene_id);
CREATE INDEX ix_rel_goals_from_chapter ON rel_goals (from_chapter_id);
CREATE INDEX ix_rel_goals_wanted_type ON rel_goals (wanted_type_id);
CREATE INDEX ix_rel_goals_context ON rel_goals (context_id);
CREATE INDEX ix_rel_commitments_ends_when_prop_ends_when_propk ON rel_commitments (ends_when_prop_id, ends_when_prop_kind);
CREATE INDEX ix_rel_commitments_to_tok ON rel_commitments (to_id, to_kind);
CREATE INDEX ix_rel_commitments_from_fromk ON rel_commitments (from_id, from_kind);
CREATE INDEX ix_rel_commitments_context ON rel_commitments (context_id);
CREATE INDEX ix_rel_inference_marks_context_created_relation ON rel_inference_marks (context_id, created_relation_id);

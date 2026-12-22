-- Lilikan · workspace.sqlite3 · m03_rel · 0003
-- Chủ M3 · Quan hệ trực tiếp và khoảng tồn tại.
-- Dựng lại các bảng lá để đổi tập giá trị CHECK, giữ nguyên phút và ID.

ALTER TABLE rel_types ADD COLUMN max_side TEXT CHECK (max_side IN ('source', 'target'));
ALTER TABLE rel_types ADD COLUMN builtin_code TEXT;
CREATE UNIQUE INDEX ux_rel_types_builtin ON rel_types (scope_id, builtin_code) WHERE builtin_code IS NOT NULL;

ALTER TABLE rel_spans RENAME TO rel_spans_old;
CREATE TABLE rel_spans (
  span_id          BLOB    PRIMARY KEY CHECK (length(span_id) = 16),
  context_id       BLOB    NOT NULL,
  relation_id      BLOB    NOT NULL,
  start_mode       TEXT    NOT NULL CHECK (start_mode IN ('chapter', 'scene', 'world', 'unknown', 'ongoing')),
  start_chapter_id BLOB    REFERENCES chapters (chapter_id),
  start_scene_id   BLOB    REFERENCES objects (object_id),
  start_world_min  REAL,
  end_mode         TEXT    NOT NULL CHECK (end_mode IN ('chapter', 'scene', 'world', 'unknown', 'ongoing')),
  end_chapter_id   BLOB    REFERENCES chapters (chapter_id),
  end_scene_id     BLOB    REFERENCES objects (object_id),
  end_world_min    REAL,
  note             TEXT,
  FOREIGN KEY (context_id, relation_id) REFERENCES rel_relations (context_id, relation_id) ON DELETE CASCADE,
  CHECK ((start_mode = 'chapter') = (start_chapter_id IS NOT NULL)),
  CHECK ((start_mode = 'scene') = (start_scene_id IS NOT NULL)),
  CHECK ((start_mode = 'world') = (start_world_min IS NOT NULL)),
  CHECK ((end_mode = 'chapter') = (end_chapter_id IS NOT NULL)),
  CHECK ((end_mode = 'scene') = (end_scene_id IS NOT NULL)),
  CHECK ((end_mode = 'world') = (end_world_min IS NOT NULL))
) STRICT;
INSERT INTO rel_spans (span_id, context_id, relation_id, start_mode, start_chapter_id, start_scene_id, start_world_min, end_mode, end_chapter_id, end_scene_id, end_world_min, note)
SELECT span_id,
       context_id,
       relation_id,
       CASE start_mode WHEN 'calendar' THEN 'world' ELSE start_mode END,
       start_chapter_id,
       start_scene_id,
       start_world_min,
       CASE end_mode WHEN 'calendar' THEN 'world' ELSE end_mode END,
       end_chapter_id,
       end_scene_id,
       end_world_min,
       note
FROM rel_spans_old;
DROP TABLE rel_spans_old;
CREATE INDEX ix_rel_spans_context_relation ON rel_spans (context_id, relation_id);
CREATE INDEX ix_rel_spans_end_scene ON rel_spans (end_scene_id);
CREATE INDEX ix_rel_spans_end_chapter ON rel_spans (end_chapter_id);
CREATE INDEX ix_rel_spans_start_scene ON rel_spans (start_scene_id);
CREATE INDEX ix_rel_spans_start_chapter ON rel_spans (start_chapter_id);

ALTER TABLE rel_rank_holdings RENAME TO rel_rank_holdings_old;
CREATE TABLE rel_rank_holdings (
  holding_id       BLOB    PRIMARY KEY CHECK (length(holding_id) = 16),
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  system_id        BLOB    NOT NULL,
  rank_id          TEXT    NOT NULL,
  sub_no           INTEGER,
  holder_id        BLOB    NOT NULL,
  holder_kind      TEXT    NOT NULL,
  from_mode        TEXT    NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'world', 'unknown')),
  from_chapter_id  BLOB    REFERENCES chapters (chapter_id),
  from_scene_id    BLOB    REFERENCES objects (object_id),
  from_world_min   REAL,
  FOREIGN KEY (system_id, rank_id) REFERENCES rel_ranks (system_id, rank_id),
  FOREIGN KEY (holder_id, holder_kind) REFERENCES objects (object_id, kind)
) STRICT;
INSERT INTO rel_rank_holdings (holding_id, context_id, system_id, rank_id, sub_no, holder_id, holder_kind, from_mode, from_chapter_id, from_scene_id, from_world_min)
SELECT holding_id,
       context_id,
       system_id,
       rank_id,
       sub_no,
       holder_id,
       holder_kind,
       CASE from_mode WHEN 'calendar' THEN 'world' ELSE from_mode END,
       from_chapter_id,
       from_scene_id,
       from_world_min
FROM rel_rank_holdings_old;
DROP TABLE rel_rank_holdings_old;
CREATE INDEX ix_rel_rank_holdings_holder_holderk ON rel_rank_holdings (holder_id, holder_kind);
CREATE INDEX ix_rel_rank_holdings_system_rank ON rel_rank_holdings (system_id, rank_id);
CREATE INDEX ix_rel_rank_holdings_from_scene ON rel_rank_holdings (from_scene_id);
CREATE INDEX ix_rel_rank_holdings_from_chapter ON rel_rank_holdings (from_chapter_id);
CREATE INDEX ix_rel_rank_holdings_context ON rel_rank_holdings (context_id);

ALTER TABLE rel_skill_learned RENAME TO rel_skill_learned_old;
CREATE TABLE rel_skill_learned (
  context_id      BLOB NOT NULL REFERENCES contexts (context_id),
  tree_id         BLOB NOT NULL,
  node_id         TEXT NOT NULL,
  learner_id      BLOB NOT NULL,
  learner_kind    TEXT NOT NULL,
  from_mode       TEXT NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'world', 'unknown')),
  from_chapter_id BLOB REFERENCES chapters (chapter_id),
  from_scene_id   BLOB REFERENCES objects (object_id),
  from_world_min  REAL,
  PRIMARY KEY (context_id, tree_id, node_id, learner_id),
  FOREIGN KEY (tree_id, node_id) REFERENCES rel_skill_nodes (tree_id, node_id),
  FOREIGN KEY (learner_id, learner_kind) REFERENCES objects (object_id, kind)
) STRICT;
INSERT INTO rel_skill_learned (context_id, tree_id, node_id, learner_id, learner_kind, from_mode, from_chapter_id, from_scene_id, from_world_min)
SELECT context_id,
       tree_id,
       node_id,
       learner_id,
       learner_kind,
       CASE from_mode WHEN 'calendar' THEN 'world' ELSE from_mode END,
       from_chapter_id,
       from_scene_id,
       from_world_min
FROM rel_skill_learned_old;
DROP TABLE rel_skill_learned_old;
CREATE INDEX ix_rel_skill_learned_learner_learnerk ON rel_skill_learned (learner_id, learner_kind);
CREATE INDEX ix_rel_skill_learned_tree_node ON rel_skill_learned (tree_id, node_id);
CREATE INDEX ix_rel_skill_learned_from_scene ON rel_skill_learned (from_scene_id);
CREATE INDEX ix_rel_skill_learned_from_chapter ON rel_skill_learned (from_chapter_id);

ALTER TABLE rel_goals RENAME TO rel_goals_old;
CREATE TABLE rel_goals (
  goal_id          BLOB    PRIMARY KEY CHECK (length(goal_id) = 16),
  context_id       BLOB    NOT NULL REFERENCES contexts (context_id),
  holder_id        BLOB    NOT NULL,
  holder_kind      TEXT    NOT NULL,
  wanted_type_id   BLOB    NOT NULL REFERENCES rel_types (type_id),
  wanted_target_id BLOB    NOT NULL,
  wanted_target_kind TEXT  NOT NULL,
  from_mode        TEXT    NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'world', 'unknown')),
  from_chapter_id  BLOB    REFERENCES chapters (chapter_id),
  from_scene_id    BLOB    REFERENCES objects (object_id),
  from_world_min   REAL,
  note             TEXT,
  FOREIGN KEY (holder_id, holder_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (wanted_target_id, wanted_target_kind) REFERENCES objects (object_id, kind)
) STRICT;
INSERT INTO rel_goals (goal_id, context_id, holder_id, holder_kind, wanted_type_id, wanted_target_id, wanted_target_kind, from_mode, from_chapter_id, from_scene_id, from_world_min, note)
SELECT goal_id,
       context_id,
       holder_id,
       holder_kind,
       wanted_type_id,
       wanted_target_id,
       wanted_target_kind,
       CASE from_mode WHEN 'calendar' THEN 'world' ELSE from_mode END,
       from_chapter_id,
       from_scene_id,
       from_world_min,
       note
FROM rel_goals_old;
DROP TABLE rel_goals_old;
CREATE INDEX ix_rel_goals_wanted_target_wanted_targetk ON rel_goals (wanted_target_id, wanted_target_kind);
CREATE INDEX ix_rel_goals_holder_holderk ON rel_goals (holder_id, holder_kind);
CREATE INDEX ix_rel_goals_from_scene ON rel_goals (from_scene_id);
CREATE INDEX ix_rel_goals_from_chapter ON rel_goals (from_chapter_id);
CREATE INDEX ix_rel_goals_wanted_type ON rel_goals (wanted_type_id);
CREATE INDEX ix_rel_goals_context ON rel_goals (context_id);

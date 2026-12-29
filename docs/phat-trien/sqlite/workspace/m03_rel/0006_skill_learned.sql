-- P-M55: một kỹ năng có nhiều hàng theo mốc, gồm cả hàng ghi mất. Mỗi mốc một hàng.
ALTER TABLE rel_skill_learned RENAME TO rel_skill_learned_old;
CREATE TABLE rel_skill_learned (
  learn_id        BLOB    PRIMARY KEY CHECK (length(learn_id) = 16),
  context_id      BLOB    NOT NULL REFERENCES contexts (context_id),
  tree_id         BLOB    NOT NULL,
  node_id         TEXT    NOT NULL,
  learner_id      BLOB    NOT NULL,
  learner_kind    TEXT    NOT NULL,
  from_mode       TEXT    NOT NULL CHECK (from_mode IN ('chapter', 'scene', 'world', 'unknown')),
  from_chapter_id BLOB    REFERENCES chapters (chapter_id),
  from_scene_id   BLOB    REFERENCES objects (object_id),
  from_world_min  REAL,
  lost            INTEGER NOT NULL DEFAULT 0 CHECK (lost IN (0, 1)),
  FOREIGN KEY (tree_id, node_id) REFERENCES rel_skill_nodes (tree_id, node_id),
  FOREIGN KEY (learner_id, learner_kind) REFERENCES objects (object_id, kind),
  CHECK ((from_mode = 'chapter') = (from_chapter_id IS NOT NULL)),
  CHECK ((from_mode = 'scene') = (from_scene_id IS NOT NULL)),
  CHECK ((from_mode = 'world') = (from_world_min IS NOT NULL))
) STRICT;
INSERT INTO rel_skill_learned (learn_id, context_id, tree_id, node_id, learner_id, learner_kind, from_mode, from_chapter_id, from_scene_id, from_world_min)
SELECT randomblob(16),
       context_id,
       tree_id,
       node_id,
       learner_id,
       learner_kind,
       from_mode,
       from_chapter_id,
       from_scene_id,
       from_world_min
FROM rel_skill_learned_old;
DROP TABLE rel_skill_learned_old;
CREATE INDEX ix_rel_skill_learned_learner_learnerk ON rel_skill_learned (learner_id, learner_kind);
CREATE INDEX ix_rel_skill_learned_tree_node ON rel_skill_learned (tree_id, node_id);
CREATE INDEX ix_rel_skill_learned_from_scene ON rel_skill_learned (from_scene_id);
CREATE INDEX ix_rel_skill_learned_from_chapter ON rel_skill_learned (from_chapter_id);

CREATE UNIQUE INDEX ux_rel_skill_learned_start ON rel_skill_learned (
  context_id, tree_id, node_id, learner_id, from_mode,
  ifnull(from_chapter_id, x''), ifnull(from_scene_id, x''), ifnull(from_world_min, -1)
);

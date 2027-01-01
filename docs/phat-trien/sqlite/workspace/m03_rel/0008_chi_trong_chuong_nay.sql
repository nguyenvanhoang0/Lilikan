-- Lilikan · workspace.sqlite3 · m03_rel · 0008
-- P-G48. «Chỉ trong Chương này»: hàng có cờ thắng ở đúng Chương của mốc, nơi khác bỏ qua. Hàng cũ là 0.
ALTER TABLE rel_rank_holdings ADD COLUMN only_here INTEGER NOT NULL DEFAULT 0
  CHECK (only_here = 0 OR (only_here = 1 AND from_mode = 'chapter'));
ALTER TABLE rel_skill_learned ADD COLUMN only_here INTEGER NOT NULL DEFAULT 0
  CHECK (only_here = 0 OR (only_here = 1 AND from_mode = 'chapter'));

-- Mỗi mốc một hàng thường, và mỗi Chương thêm một hàng có cờ.
DROP INDEX ux_rel_rank_holdings_start;
CREATE UNIQUE INDEX ux_rel_rank_holdings_start ON rel_rank_holdings (
  context_id, system_id, holder_id, from_mode,
  ifnull(from_chapter_id, x''), ifnull(from_scene_id, x''), ifnull(from_world_min, -1), only_here
);
DROP INDEX ux_rel_skill_learned_start;
CREATE UNIQUE INDEX ux_rel_skill_learned_start ON rel_skill_learned (
  context_id, tree_id, node_id, learner_id, from_mode,
  ifnull(from_chapter_id, x''), ifnull(from_scene_id, x''), ifnull(from_world_min, -1), only_here
);

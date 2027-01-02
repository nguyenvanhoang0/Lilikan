// Cột Ẩn khi tắt của P-E10. Nguồn phụ thuộc loại việc, không phụ thuộc mô-đun gửi.
export const KINDS = [
  ["rule_hit", "kt", null],
  ["wiki_duplicate", "kt", "wiki.prof"],
  ["moc_shift_impact", "wt", "wiki.time"],
  ["rel_shift_impact", "wt", "wiki.rel"],
  ["prop_shift_impact", "wt", "wiki.prop"],
  ["moc_unresolved", "wt", "wiki.time"],
  ["anchor_relink", "gl", "tl.lin"],
  ["turn_orphaned", "gl", "wiki.prop"],
  ["idea_target_relink", "gl", "idea.quick"],
  ["route_merge_broken", "gl", null],
  ["scene_missing_time", "tl", ["tl.world", "tl.cal"]],
  ["calendar_link_hidden", "tl", "tl.cal"],
  ["wiki_ref_purged", "xh", "wiki.prof"],
  ["wiki_ref_outside_package", "ng", "wiki.prof"],
  ["shared_ref_missing", "ng", null],
  ["asset_missing", "ng", null],
  ["wiki_candidate", "gy", "wiki.prof"],
  ["wiki_chapter_review", "gy", "wiki.prof"],
  ["tr_review_needed", "bd", "lang.pair"],
  ["note_open", "gc", null],
] as const;
export type Source = (typeof KINDS)[number][1];
export const SOURCES = [...new Set(KINDS.map(([, source]) => source))];
export const FEATURES = [
  ...new Set(KINDS.flatMap(([, , key]) => (key ? [key] : [])).flat()),
];
export const kindOf = (name: string) => KINDS.find(([kind]) => kind === name);

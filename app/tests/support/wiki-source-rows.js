// Nguồn mẫu của hồ sơ «Ông Sáu», dùng chung cho ca màn và ca so cầu mẫu với lõi (phiếu P-K20).
export const id = (i) =>
  "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
export const STORY = id(10);
export const PROFILE = id(21);
export const DOC = { context_id: id(11), doc_id: id(12) };

export const profile = (extra = {}) => ({
  id: PROFILE,
  scope_id: STORY,
  title: "Ông Sáu",
  summary: "Lái đò",
  type_codes: ["character"],
  types: [
    { code: "character", name: "Nhân vật", hidden: false, builtin: true },
  ],
  archived: false,
  shared: false,
  aliases: [],
  other_names: [],
  tags: [],
  updated_utc_ms: 0,
  redirected_from: null,
  sections: [],
  suggestions: [],
  ...extra,
});
const boundary = (offset) => ({ paragraph_id: "p8", offset });
export const source = (i, extra = {}) => ({
  citation_id: id(100 + i),
  target: { kind: "profile", profile_id: PROFILE },
  anchor_id: id(200 + i),
  doc: DOC,
  doc_title: "Cầu Bến Gió",
  story_id: STORY,
  story_title: "Mùa gió chướng",
  chapter: { chapter_id: id(13), number: 12 },
  archived: false,
  excerpt: "mất ngón út bàn tay trái",
  place: { paragraph_no: 8, span: { start: boundary(0), end: boundary(24) } },
  ...extra,
});

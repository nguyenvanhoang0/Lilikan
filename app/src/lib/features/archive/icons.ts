// Nét vẽ biểu tượng của từng loại mục, trong khung 24 × 24 (A20, hằng `IC`).
import type { GroupCode } from "./archive";

const DOC = "M7 3h7l5 5v13H7V3ZM14 3v5h5M10 13h6M10 17h6";
const TIMELINE = "M4 6h10M4 12h16M4 18h7M17 4v4M11 10v4M14 16v4";

export const ICONS: Record<GroupCode, string> = {
  story: "M4 5h6v15H4zM10 5h5v15h-5zM15.5 6l4 1-3.4 13.4-4-1",
  volume: "M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3V4ZM5 17a3 3 0 0 1 3-3h11",
  chapter: "M12 3 3 8l9 5 9-5-9-5ZM3 13l9 5 9-5",
  doc: DOC,
  chapter_doc: DOC,
  unknown: DOC,
  doc_version:
    "M6 3v12M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM18 9a9 9 0 0 1-9 9",
  wiki_profile:
    "M12 12a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7ZM5 20a7 7 0 0 1 14 0",
  wiki_tag: "M3 12V4h8l10 10-8 8L3 12ZM7.5 8h.01",
  tl_timeline: TIMELINE,
  anchor: TIMELINE,
  tl_scene: "M4 5h16v14H4zM4 9h16M8 5v4M12 5v4M16 5v4",
  prop_proposition: "M4 5h16v11H9l-5 4zM12 8v3M12 13.2v.1",
  idea: "M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.7.7 1 1.5 1 2.5h6c0-1 .3-1.8 1-2.5A6 6 0 0 0 12 3Z",
  asset: "M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15 9.5h.01",
  chapter_note: "M5 4h14v12l-4 4H5V4ZM15 20v-4h4M9 9h6M9 13h4",
};

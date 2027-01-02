// Giá trị và danh mục thiết lập của ba nhóm Giao diện, Phím tắt, Trợ giúp (phiếu P-B77).
import {
  DEFAULT_TYPING,
  type TypingSettings,
} from "../../editor/typing-settings";
import type { StatusItem } from "./status-codes";
import { DEFAULT_SHELF_PAGE_SIZE } from "../library/library-adapter";
import { foldVi } from "../../text/fold-vi";
import {
  DEFAULT_EDITOR_FONT,
  DEFAULT_EDITOR_FONT_SIZE,
  DEFAULT_THEME,
  DEFAULT_SCROLLBAR,
  type SCROLLBARS,
  type Theme,
  type EditorFont,
  type EditorFontSize,
} from "../../ui/token/appearance";

export const GROUPS = [
  "look",
  "write",
  "tools",
  "keys",
  "data",
  "help",
] as const;
export type Group = (typeof GROUPS)[number];

export const NAV_POSITIONS = ["left", "right", "top"] as const;
export const LIBRARY_VIEWS = ["auto", "list", "grid"] as const;
export const PAGE_SIZES = ["12", "24", "48"] as const;
export const PAGE_TARGETS = ["page", "tab"] as const;
// Cùng hai giá trị `frameGap` của dải tab (phiếu P-B63).
export const FRAME_GAPS = ["gap", "line"] as const;
export {
  readStatusItems,
  STATUS_ITEMS,
  writeStatusItems,
  type StatusItem,
} from "./status-codes";

export interface AppearanceValues extends TypingSettings {
  readonly theme: Theme;
  readonly scrollbar: (typeof SCROLLBARS)[number];
  readonly navPosition: (typeof NAV_POSITIONS)[number];
  readonly libraryView: (typeof LIBRARY_VIEWS)[number];
  readonly pageSize: (typeof PAGE_SIZES)[number];
  readonly pageTarget: (typeof PAGE_TARGETS)[number];
  readonly frameGap: (typeof FRAME_GAPS)[number];
  readonly statusItems: Readonly<Record<StatusItem, boolean>>;
  // Nhóm Soạn thảo (phiếu P-E57): `ed.font`, `ed.font_size`, `ed.chapter_length`; phần gõ chữ ở `TypingSettings`.
  readonly font: EditorFont;
  readonly fontSize: EditorFontSize;
  readonly chapterLength: number;
  // `ed.restore_tabs`: mở lại tab và khung của lần trước (phiếu P-E68).
  readonly restoreTabs: boolean;
}

// Độ dài Chương dự kiến, tính bằng tiếng.
export const CHAPTER_LENGTH = { min: 100, max: 50_000 } as const;
export const isChapterLength = (value: unknown): value is number =>
  Number.isInteger(value) &&
  Number(value) >= CHAPTER_LENGTH.min &&
  Number(value) <= CHAPTER_LENGTH.max;

// `id` trùng `data-setting` của dòng chứa điều khiển; không có `id` thì mở nhóm và focus vào tiêu đề nhóm.
export interface SettingEntry {
  readonly group: Group;
  readonly labelKey: string;
  readonly id?: string;
  // Các chữ hay gõ mà tên không có.
  readonly wordsKey?: string;
}

// Trang mà một mục Trợ giúp mở được. `keys`, `data` là nhóm của Cài đặt.
export type HelpPage = "archive" | "data" | "features" | "keys";

export interface HelpTopic {
  readonly id: string;
  // `version`: sao chép dòng phiên bản ngay trên trang.
  readonly page: Exclude<HelpPage, "keys"> | "version";
}

// Sáu mục cho người không rành máy (phiếu P-F70, ca 6).
export const HELP_TOPICS: readonly HelpTopic[] = [
  { id: "backup_place", page: "data" },
  { id: "recover_text", page: "archive" },
  { id: "other_machine", page: "data" },
  { id: "more_tools", page: "features" },
  { id: "report_problem", page: "version" },
  { id: "your_data", page: "data" },
];

const row = (group: Group, id: string): SettingEntry => ({
  group,
  id,
  labelKey: `settings_general.${group}.${id}`,
});

export const SETTING_ENTRIES: readonly SettingEntry[] = [
  row("look", "theme"),
  row("look", "scrollbar"),
  row("look", "nav_position"),
  row("look", "library_view"),
  row("look", "page_size"),
  row("look", "status_items"),
  row("look", "page_target"),
  row("look", "frame_gap"),
  // Cả nhóm chỉ có ở màn mẫu; các dòng có `id` là của bản thật (P-E57).
  { group: "write", labelKey: "settings_general.group.write" },
  { group: "write", id: "font", labelKey: "settings_writing.font.label" },
  { group: "write", id: "font_size", labelKey: "settings_writing.size.label" },
  {
    group: "write",
    id: "spellcheck",
    labelKey: "settings_writing.spellcheck.label",
  },
  {
    group: "write",
    id: "auto_pair",
    labelKey: "settings_writing.auto_pair.label",
  },
  {
    group: "write",
    id: "quote_style",
    labelKey: "settings_writing.quote_style.label",
  },
  {
    group: "write",
    id: "chapter_length",
    labelKey: "settings_writing.chapter_length.label",
  },
  row("write", "restore_tabs"),
  ...["new_story", "journey", "loose_drafts"].map((id) => ({
    ...row("tools", id),
    wordsKey: "settings_general.tools.words",
  })),
  { group: "keys", id: "filter", labelKey: "settings_general.group.keys" },
  { group: "data", labelKey: "settings_general.group.data" },
  row("help", "guide"),
  row("help", "feature_library"),
  row("help", "shortcuts"),
  ...HELP_TOPICS.map(({ id }) => row("help", id)),
  row("help", "font_license"),
  row("help", "software_license"),
];

// So không phân biệt dấu, cả tên thiết lập lẫn tên nhóm như bảng A22.
export function findSettings(
  query: string,
  label: (key: string) => string,
): readonly SettingEntry[] {
  const needle = foldVi(query.trim());
  return SETTING_ENTRIES.filter((entry) =>
    foldVi(
      [
        entry.labelKey,
        `settings_general.group.${entry.group}`,
        ...(entry.wordsKey ? [entry.wordsKey] : []),
      ]
        .map(label)
        .join(" "),
    ).includes(needle),
  );
}

export interface SoftwareLicense {
  readonly name: string;
  // Trống với phần ghi tay không có số phiên bản riêng.
  readonly version: string;
  readonly license: string;
  readonly texts: readonly string[];
  // Gói không kèm văn bản: `texts` là văn bản chuẩn của giấy phép.
  readonly synthesized?: boolean;
  // Địa chỉ mã nguồn, bắt buộc với MPL-2.0.
  readonly source?: string;
  // Địa chỉ điều khoản của phần không phải mã nguồn mở (phiếu P-F70).
  readonly terms?: string;
}
export const DEFAULT_APPEARANCE: AppearanceValues = {
  theme: DEFAULT_THEME,
  scrollbar: DEFAULT_SCROLLBAR,
  navPosition: "left",
  libraryView: "auto",
  pageSize: `${DEFAULT_SHELF_PAGE_SIZE}`,
  pageTarget: "page",
  frameGap: "gap",
  restoreTabs: true,
  statusItems: {
    words: true,
    chars: false,
    paragraph: true,
    version: true,
    language: true,
    review_queue: true,
    chapter_goal: false,
    today_goal: false,
    ideas: false,
    session_time: false,
    edit_right: true,
    main_version: true,
    last_backup: false,
  },
  font: DEFAULT_EDITOR_FONT,
  fontSize: DEFAULT_EDITOR_FONT_SIZE,
  ...DEFAULT_TYPING,
  chapterLength: 2000,
};

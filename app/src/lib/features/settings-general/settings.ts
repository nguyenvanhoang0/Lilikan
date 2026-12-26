// Giá trị và danh mục thiết lập của ba nhóm Giao diện, Phím tắt, Trợ giúp (phiếu P-B77).
import { foldVi } from "../../text/fold-vi";
import type { SCROLLBARS, Theme } from "../../ui/token/appearance";

export const GROUPS = ["look", "write", "keys", "data", "help"] as const;
export type Group = (typeof GROUPS)[number];

export const NAV_POSITIONS = ["left", "right", "top"] as const;
export const LIBRARY_VIEWS = ["auto", "list", "grid"] as const;
export const PAGE_SIZES = ["12", "24", "48"] as const;
export const PAGE_TARGETS = ["page", "tab"] as const;
// Cùng hai giá trị `frameGap` của dải tab (phiếu P-B63).
export const FRAME_GAPS = ["gap", "line"] as const;
// Thứ tự của bảng A0, hàng «Mục trên thanh trạng thái».
export const STATUS_ITEMS = [
  "words",
  "chars",
  "paragraph",
  "version",
  "language",
  "review_queue",
  "chapter_goal",
  "ideas",
  "session_time",
  "edit_right",
  "main_version",
  "last_backup",
] as const;
export type StatusItem = (typeof STATUS_ITEMS)[number];

export interface AppearanceValues {
  readonly theme: Theme;
  readonly scrollbar: (typeof SCROLLBARS)[number];
  readonly navPosition: (typeof NAV_POSITIONS)[number];
  readonly libraryView: (typeof LIBRARY_VIEWS)[number];
  readonly pageSize: (typeof PAGE_SIZES)[number];
  readonly pageTarget: (typeof PAGE_TARGETS)[number];
  readonly frameGap: (typeof FRAME_GAPS)[number];
  readonly statusItems: Readonly<Record<StatusItem, boolean>>;
}

// `id` trùng `data-setting` của dòng chứa điều khiển; không có `id` thì mở nhóm và focus vào tiêu đề nhóm.
export interface SettingEntry {
  readonly group: Group;
  readonly labelKey: string;
  readonly id?: string;
}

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
  { group: "write", labelKey: "settings_general.group.write" },
  { group: "keys", id: "filter", labelKey: "settings_general.group.keys" },
  { group: "data", labelKey: "settings_general.group.data" },
  row("help", "guide"),
  row("help", "shortcuts"),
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
      `${label(entry.labelKey)} ${label(`settings_general.group.${entry.group}`)}`,
    ).includes(needle),
  );
}

export interface SoftwareLicense {
  readonly name: string;
  readonly license: string;
}

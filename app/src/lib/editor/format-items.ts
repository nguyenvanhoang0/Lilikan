// Nút của thanh định dạng và mục menu tương ứng (phiếu P-B75; A0, khối «Thanh định dạng»).
import { t } from "../i18n/translate";
import type { FormatCommand, FormatSnapshot } from "./format";

export const TOOLS = [
  "undo",
  "redo",
  "style",
  "bold",
  "italic",
  "insert",
  "extra",
  "search",
] as const;
export type Tool = (typeof TOOLS)[number];

// Nét vẽ của A0 (`EP`).
export const FORMAT_ICONS = {
  undo: "M8 8H4V4M4 8c4-5 12-4 15 1 3 5-.5 11-6.5 11H10",
  redo: "M16 8h4V4M20 8C16 3 8 4 5 9c-3 5 .5 11 6.5 11H14",
  bold: "M6 4h7a4 4 0 0 1 0 8H6Zm0 8h8a4 4 0 0 1 0 8H6Z",
  italic: "M11 4h8M5 20h8M15 4 9 20",
  brackets: "M8 4c-2 2-3 5-3 8s1 6 3 8M16 4c2 2 3 5 3 8s-1 6-3 8",
  insert: "M12 5v14M5 12h14",
  search:
    "M15.6 15.6 21 21M17.6 10.8a6.8 6.8 0 1 1-13.6 0 6.8 6.8 0 0 1 13.6 0Z",
  more: "M5 12h.01M12 12h.01M19 12h.01",
} as const;

export interface FormatEntry {
  readonly id: string;
  readonly label: string;
  // Vắng thì mục mở thanh tìm.
  readonly command?: FormatCommand;
  readonly key?: string;
  readonly role: "menuitem" | "menuitemradio" | "menuitemcheckbox";
  readonly checked?: boolean;
  readonly disabled: boolean;
  // Ký hiệu trang trí đứng trước nhãn.
  readonly glyph?: string;
}

export interface FormatGroup {
  readonly id: Tool | "symbols" | "brackets";
  // Tiêu đề nhóm; chỉ nhóm lưới ký hiệu có.
  readonly heading?: string;
  readonly entries: readonly FormatEntry[];
}

const STYLES = [
  { level: null, key: "studio.format.style_paragraph" },
  { level: 2, key: "studio.format.style_heading_1" },
  { level: 3, key: "studio.format.style_heading_2" },
] as const;

// Thứ tự theo Hợp đồng của phiếu.
export const SYMBOLS = [
  ["✦", "studio.format.symbol_star"],
  ["…", "studio.format.symbol_ellipsis"],
  ["→", "studio.format.symbol_arrow"],
  ["—", "studio.format.symbol_dash"],
  ["«", "studio.format.symbol_guillemet_open"],
  ["»", "studio.format.symbol_guillemet_close"],
  ["“", "studio.format.symbol_double_open"],
  ["”", "studio.format.symbol_double_close"],
  ["‘", "studio.format.symbol_single_open"],
  ["’", "studio.format.symbol_single_close"],
] as const;

// Dấu bọc vùng chọn, thứ tự theo T2 §3.
const BRACKETS = [
  ["(", ")", "studio.selection.bracket_round"],
  ["[", "]", "studio.selection.bracket_square"],
  ["“", "”", "studio.selection.bracket_double"],
  ["«", "»", "studio.selection.bracket_guillemet"],
  ["— ", " —", "studio.selection.bracket_dash"],
] as const;

export function bracketGroup(disabled: boolean): FormatGroup {
  return {
    id: "brackets",
    entries: BRACKETS.map(([open, close, key]) => ({
      id: key,
      label: t(key),
      command: { type: "wrap", open, close },
      role: "menuitem",
      disabled,
    })),
  };
}

// Tên kiểu của vùng chọn; các khối khác kiểu thì là tên chung của menu.
export function styleName(level: FormatSnapshot["level"]): string {
  const style = STYLES.find((item) => item.level === level);
  return t(style?.key ?? "studio.format.style");
}

// Nút sửa làm được lúc này không; Tìm luôn làm được.
export function isToolDisabled(tool: Tool, state: FormatSnapshot): boolean {
  if (tool === "search") return false;
  if (tool === "undo") return !state.editable || !state.canUndo;
  if (tool === "redo") return !state.editable || !state.canRedo;
  return !state.editable;
}

// Mục menu của một nút: nội dung menu «Kiểu đoạn», «Chèn», và của nút bị dồn vào ⋯.
export function groupsOf(tool: Tool, state: FormatSnapshot): FormatGroup[] {
  const disabled = isToolDisabled(tool, state);
  switch (tool) {
    case "undo":
    case "redo":
      return [
        {
          id: tool,
          entries: [
            {
              id: tool,
              label: t(`studio.format.${tool}`),
              key: t(`studio.format.${tool}_key`),
              command: { type: tool },
              role: "menuitem",
              disabled,
            },
          ],
        },
      ];
    case "bold":
    case "italic":
      return [
        {
          id: tool,
          entries: [
            {
              id: tool,
              label: t(`studio.format.${tool}`),
              key: t(`studio.format.${tool}_key`),
              command: { type: tool },
              role: "menuitemcheckbox",
              checked: state[tool],
              disabled,
            },
          ],
        },
      ];
    case "style":
      return [
        {
          id: tool,
          entries: STYLES.map(({ level, key }) => ({
            id: key,
            label: t(key),
            command: { type: "style", level },
            role: "menuitemradio",
            checked: state.level === level,
            disabled,
          })),
        },
      ];
    case "insert":
      return [
        {
          id: tool,
          entries: [
            {
              id: "sceneBreak",
              label: t("studio.format.scene_break"),
              command: { type: "sceneBreak" },
              role: "menuitem",
              disabled,
              glyph: "✦",
            },
          ],
        },
        {
          id: "symbols",
          heading: t("studio.format.symbols"),
          entries: SYMBOLS.map(([symbol, key]) => ({
            id: symbol,
            label: t(key),
            command: { type: "symbol", symbol },
            role: "menuitem",
            disabled,
            glyph: symbol,
          })),
        },
      ];
    case "extra":
      return [
        {
          id: tool,
          heading: t("studio.format.extra_heading"),
          entries: [
            {
              id: "underline",
              label: t("studio.format.underline"),
              key: t("studio.format.underline_key"),
              command: { type: "underline" },
              role: "menuitemcheckbox",
              checked: state.underline,
              disabled,
            },
            {
              id: "strike",
              label: t("studio.format.strike"),
              command: { type: "strike" },
              role: "menuitemcheckbox",
              checked: state.strike,
              disabled,
            },
            {
              id: "link",
              label: t("studio.format.link"),
              key: t("studio.format.link_key"),
              command: { type: "link" },
              role: "menuitem",
              disabled,
            },
            {
              id: "clear",
              label: t("studio.format.clear"),
              command: { type: "clear" },
              role: "menuitem",
              disabled,
            },
          ],
        },
      ];
    case "search":
      return [
        {
          id: tool,
          entries: [
            {
              id: tool,
              label: t("studio.format.search_label"),
              key: t("studio.format.search_key"),
              role: "menuitem",
              disabled,
            },
          ],
        },
      ];
  }
}

// Số phần đầu tiên còn nằm trên thanh khi chỗ chứa rộng `available`; phần còn lại dồn vào ⋯ rộng `more`.
export function fitCount(
  widths: readonly number[],
  gap: number,
  more: number,
  available: number,
): number {
  const total = (count: number) =>
    widths.slice(0, count).reduce((sum, width) => sum + width, 0) +
    gap * Math.max(0, count - 1);
  if (total(widths.length) <= available) return widths.length;
  let count = widths.length - 1;
  while (count > 0 && total(count) + gap + more > available) count -= 1;
  return count;
}

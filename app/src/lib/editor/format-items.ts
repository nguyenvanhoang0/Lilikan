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
  "search",
] as const;
export type Tool = (typeof TOOLS)[number];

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
  readonly id: Tool | "symbols";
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

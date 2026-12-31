// Chọn chủ đề và kiểu trình bày bằng thuộc tính trên :root (phiếu P-B02).
// Giá trị là mã của danh_muc_ma.toml (`ui.theme`, `ui.layout_style`, `ui.scrollbar`, `ed.font`, `ed.font_size`).

export const THEMES = [
  "sys",
  "sang",
  "nga",
  "dong_co",
  "giay_am",
  "dark",
] as const;
export type Theme = (typeof THEMES)[number];

export const LAYOUT_STYLES = ["paper", "floating", "flat"] as const;
export type LayoutStyle = (typeof LAYOUT_STYLES)[number];

export const SCROLLBARS = ["thin", "hover", "hide"] as const;

export const EDITOR_FONTS = ["serif", "segoe", "system"] as const;
export type EditorFont = (typeof EDITOR_FONTS)[number];

export const EDITOR_FONT_SIZES = [
  "small",
  "medium",
  "large",
  "xlarge",
] as const;
export type EditorFontSize = (typeof EDITOR_FONT_SIZES)[number];

// Mặc định theo cột mac_dinh của danh mục.
export const DEFAULT_THEME: Theme = "sys";
export const DEFAULT_LAYOUT_STYLE: LayoutStyle = "paper";
export const DEFAULT_SCROLLBAR = "thin";
export const DEFAULT_EDITOR_FONT: EditorFont = "serif";
export const DEFAULT_EDITOR_FONT_SIZE: EditorFontSize = "medium";

// Đổi thuộc tính là đủ: biến CSS đổi theo bộ chọn, không cần tải lại trang.
export function applyAppearance(
  theme: Theme,
  layoutStyle: LayoutStyle,
  root: HTMLElement = document.documentElement,
): void {
  root.dataset.chuDe = theme;
  root.dataset.kieu = layoutStyle;
}

export function applyScrollbar(
  value: string,
  root: HTMLElement = document.documentElement,
): void {
  root.dataset.sb =
    SCROLLBARS.find((mode) => mode === value) ?? DEFAULT_SCROLLBAR;
}

// Chỉ đổi biến chữ của vùng viết: editor đang mở không dựng lại, nên con trỏ và chữ đang ghép còn nguyên (P-E57).
export function applyEditorText(
  font: EditorFont,
  size: EditorFontSize,
  root: HTMLElement = document.documentElement,
): void {
  root.dataset.edFont = font;
  root.dataset.edFontSize = size;
}

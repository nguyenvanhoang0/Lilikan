// Chọn chủ đề và kiểu trình bày bằng thuộc tính trên :root (phiếu P-B02).
// Giá trị là mã của danh_muc_ma.toml (`ui.theme`, `ui.layout_style`), không phải định danh tự đặt.

// Các chủ đề đã có token. `nga`, `dong_co` của danh mục chưa có token: xem Bàn giao P-B02.
export const THEMES = ["sys", "giay_am", "dark"] as const;
export type Theme = (typeof THEMES)[number];

export const LAYOUT_STYLES = ["paper", "floating", "flat"] as const;
export type LayoutStyle = (typeof LAYOUT_STYLES)[number];

// Mặc định theo cột mac_dinh của danh mục.
export const DEFAULT_THEME: Theme = "sys";
export const DEFAULT_LAYOUT_STYLE: LayoutStyle = "paper";

// Đổi thuộc tính là đủ: biến CSS đổi theo bộ chọn, không cần tải lại trang.
export function applyAppearance(
  theme: Theme,
  layoutStyle: LayoutStyle,
  root: HTMLElement = document.documentElement,
): void {
  root.dataset.chuDe = theme;
  root.dataset.kieu = layoutStyle;
}

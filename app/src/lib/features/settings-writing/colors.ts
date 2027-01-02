import type { ColorCode } from "./lists";

// Màu thẻ theo A22, có mã riêng cho từng chủ đề ở `tokens.css` (phiếu P-F42).
export const COLOR_TOKENS: Readonly<Record<ColorCode, string>> = {
  green: "var(--color-card-green)",
  blue: "var(--color-card-blue)",
  ochre: "var(--color-card-ochre)",
  brick: "var(--color-card-brick)",
  purple: "var(--color-card-purple)",
  default: "var(--color-card-default)",
};

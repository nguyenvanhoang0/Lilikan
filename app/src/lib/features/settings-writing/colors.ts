import type { ColorCode } from "./lists";

// Chưa có token màu thẻ (phiếu P-B78, nợ hình): mượn token gần nhất, nên Xanh lam và Tím chưa đúng sắc.
export const COLOR_TOKENS: Readonly<Record<ColorCode, string>> = {
  green: "var(--color-accent)",
  blue: "var(--color-rail)",
  ochre: "var(--color-find-current)",
  brick: "var(--color-error)",
  purple: "var(--color-logo-dot)",
  default: "var(--color-text-muted)",
};

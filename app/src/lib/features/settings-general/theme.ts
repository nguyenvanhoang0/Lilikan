import {
  applyAppearance,
  DEFAULT_LAYOUT_STYLE,
  LAYOUT_STYLES,
  type Theme,
} from "../../ui/token/appearance";

// Áp thử chủ đề, giữ kiểu trình bày đang áp: dưới 1.024 px vỏ đã đổi sang Phẳng.
export function applyTheme(theme: Theme): void {
  const current = document.documentElement.dataset.kieu;
  applyAppearance(
    theme,
    LAYOUT_STYLES.find((style) => style === current) ?? DEFAULT_LAYOUT_STYLE,
  );
}

// Lựa chọn của khối Quy ước biên tập và Chữ. Màn này chưa nối `cfg_local_get`, `cfg_local_set` (P-E57), nên các giá trị
// dưới đây chỉ sống trong bộ nhớ.
import {
  DEFAULT_AUTO_PAIR,
  DEFAULT_QUOTE_STYLE,
  type QuoteStyle,
} from "../../editor/auto-pair";

export const FONT_CODES = ["serif", "segoe", "system"] as const;
export const SIZE_CODES = ["small", "medium", "large"] as const;

export interface WritingChoices {
  readonly highlightRoles: boolean;
  readonly font: (typeof FONT_CODES)[number];
  readonly size: (typeof SIZE_CODES)[number];
  readonly autoPair: boolean;
  readonly quoteStyle: QuoteStyle;
}

export const INITIAL_CHOICES: WritingChoices = {
  highlightRoles: false,
  font: "serif",
  size: "medium",
  autoPair: DEFAULT_AUTO_PAIR,
  quoteStyle: DEFAULT_QUOTE_STYLE,
};

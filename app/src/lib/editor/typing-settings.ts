// Thiết lập gõ chữ `ed.spellcheck`, `ed.auto_pair`, `ed.quote_style` (phiếu P-E57) đi thẳng từ vỏ app tới mọi vùng viết:
// khung Soạn thảo và bài hồ sơ nằm dưới nhiều tầng thành phần không cần biết các thiết lập này.
import { getContext, setContext } from "svelte";
import {
  DEFAULT_AUTO_PAIR,
  DEFAULT_QUOTE_STYLE,
  type QuoteStyle,
} from "./auto-pair";

// `not_vi` của danh mục («Trừ bản tiếng Việt») là việc của P-F79; tới lúc đó đọc ra thì coi như tắt.
export const SPELLCHECK_MODES = ["off", "all"] as const;
export type SpellcheckMode = (typeof SPELLCHECK_MODES)[number];

export interface TypingSettings {
  readonly spellcheck: SpellcheckMode;
  readonly autoPair: boolean;
  readonly quoteStyle: QuoteStyle;
}

const KEY = Symbol("typing-settings");

// Gạch chân chính tả tắt: tên riêng tiếng Việt và tên tự đặt bị gạch đỏ khắp trang (MD-140).
export const DEFAULT_TYPING: TypingSettings = {
  spellcheck: "off",
  autoPair: DEFAULT_AUTO_PAIR,
  quoteStyle: DEFAULT_QUOTE_STYLE,
};

export function provideTyping(read: () => TypingSettings): void {
  setContext(KEY, read);
}

export function typingSettings(): () => TypingSettings {
  return (
    getContext<(() => TypingSettings) | undefined>(KEY) ??
    (() => DEFAULT_TYPING)
  );
}

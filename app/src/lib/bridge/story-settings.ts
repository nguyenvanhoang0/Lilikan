// Ba thiết lập riêng của một Truyện (phiếu P-G69, P-U06): ngôn ngữ, kiểu ngoặc kép và số của Chương đầu tiên. Đọc, ghi qua
// `cfg_scope_get`, `cfg_scope_set`, và báo cho màn đang mở khi vừa đổi.
import { createSubscriber } from "svelte/reactivity";
import {
  DEFAULT_QUOTE_STYLE,
  QUOTE_STYLES,
  type QuoteStyle,
} from "../editor/auto-pair";
import type { OpId } from "../types/gen/OpId";
import type { StoryId } from "../types/gen/StoryId";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import type { WritingCommands } from "./commands";

export const LANGUAGE_KEY = "lang.default";
export const QUOTE_STYLE_KEY = "ed.quote_style";
export const FIRST_CHAPTER_KEY = "lib.first_chapter_no";
// Mặc định của danh mục; lõi cũng dùng khi giá trị rỗng.
export const DEFAULT_LANGUAGE = "vi";
// Cùng giới hạn với `MAX_FIRST_CHAPTER_NO` của lõi.
export const MAX_FIRST_CHAPTER = 99_999;

export interface StorySetting<T> {
  readonly value: T;
  // Giá trị riêng đang đặt ở Truyện; `null` khi đang theo bộ đã nhận hoặc theo máy. Hoàn tác gửi lại đúng giá trị này.
  readonly own: T | null;
}

export interface StorySettings {
  // Thẻ BCP 47 của bài mới trong Truyện.
  readonly language: StorySetting<string>;
  readonly quoteStyle: StorySetting<QuoteStyle>;
  readonly firstChapter: StorySetting<number>;
}

export async function readStorySettings(
  commands: Pick<WritingCommands, "cfgScopeGet">,
  id: StoryId,
): Promise<StorySettings> {
  const { settings } = await commands.cfgScopeGet({
    target: { kind: "story", id },
  });
  function setting<T>(key: string, parse: (value: JsonValue) => T) {
    const entry = settings[key];
    const value = parse(entry?.value ?? null);
    return { value, own: entry?.source.kind === "scope" ? value : null };
  }
  return {
    language: setting(LANGUAGE_KEY, (value) =>
      typeof value === "string" && value !== "" ? value : DEFAULT_LANGUAGE,
    ),
    quoteStyle: setting(
      QUOTE_STYLE_KEY,
      (value) =>
        QUOTE_STYLES.find((style) => style === value) ?? DEFAULT_QUOTE_STYLE,
    ),
    firstChapter: setting(FIRST_CHAPTER_KEY, (value) =>
      typeof value === "number" ? value : 1,
    ),
  };
}

let changes = 0;
let notify: () => void = () => undefined;
const subscribe = createSubscriber((update) => {
  notify = update;
  return () => {
    notify = () => undefined;
  };
});

// Tăng sau mỗi lượt đổi. Đọc trong `$effect` thì effect đó chạy lại, kể cả khi lượt đổi là Hoàn tác bấm từ màn khác.
export function storySettingsVersion(): number {
  subscribe();
  return changes;
}

export async function writeStorySetting(
  commands: Pick<WritingCommands, "cfgScopeSet">,
  op_id: OpId,
  id: StoryId,
  key: typeof LANGUAGE_KEY | typeof QUOTE_STYLE_KEY | typeof FIRST_CHAPTER_KEY,
  value: JsonValue,
): Promise<void> {
  try {
    await commands.cfgScopeSet({
      op_id,
      target: { kind: "story", id },
      key,
      value,
    });
  } finally {
    // Lượt báo lỗi có thể đã tới kho, nên màn đang mở cũng đọc lại.
    changes += 1;
    notify();
  }
}

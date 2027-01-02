// Ngôn ngữ, kiểu ngoặc kép và số của Chương đầu tiên theo Truyện trong cầu mẫu (phiếu P-G69, P-U06), cùng thứ tự lớp với N6: tự đặt,
// bộ đã nhận lúc tạo, máy (chỉ kiểu ngoặc), danh mục. `app/tests/fixtures/p-g69` giữ hai bên trả giống nhau.
import { QUOTE_STYLES } from "../editor/auto-pair";
import type { CfgScopeGetRes } from "../types/gen/CfgScopeGetRes";
import type { CfgScopeSetReq } from "../types/gen/CfgScopeSetReq";
import type { ScopeSource } from "../types/gen/ScopeSource";
import type { StoryId } from "../types/gen/StoryId";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import {
  DEFAULT_LANGUAGE,
  FIRST_CHAPTER_KEY,
  LANGUAGE_KEY,
  MAX_FIRST_CHAPTER,
  QUOTE_STYLE_KEY,
} from "./story-settings";

type Values = Record<string, JsonValue>;

export interface SampleStorySettings {
  own: Record<string, Values>;
  // Truyện của bộ mẫu không có mục, như Truyện có từ trước P-G69.
  received: Record<string, Values>;
}

export const emptyStorySettings = (): SampleStorySettings => ({
  own: {},
  received: {},
});

const CATALOG: Values = {
  [LANGUAGE_KEY]: DEFAULT_LANGUAGE,
  [QUOTE_STYLE_KEY]: "curly",
  [FIRST_CHAPTER_KEY]: 1,
};

function accepts(key: string, value: JsonValue): boolean {
  if (key === LANGUAGE_KEY)
    return (
      typeof value === "string" && /^[a-z]{2,3}(-[a-z0-9]{2,8})*$/i.test(value)
    );
  if (key === QUOTE_STYLE_KEY)
    return QUOTE_STYLES.some((style) => style === value);
  return (
    typeof value === "number" &&
    Number.isInteger(value) &&
    value >= 0 &&
    value <= MAX_FIRST_CHAPTER
  );
}

// Trường bị lõi từ chối, hoặc `null` khi yêu cầu hợp lệ.
export function refusedField({
  key,
  target,
  value,
}: CfgScopeSetReq): "key" | "target" | "value" | null {
  if (!Object.hasOwn(CATALOG, key)) return "key";
  // Lõi còn nhận ngôn ngữ riêng của Quyển; chưa màn nào gọi nên cầu mẫu chưa có.
  if (target.kind !== "story") return "target";
  if (value === null) return null;
  return accepts(key, value) ? null : "value";
}

export function sampleStorySettings(
  state: SampleStorySettings,
  // Giá trị đã đặt ở máy; `null` khi máy còn theo danh mục.
  machine: (key: string) => JsonValue,
) {
  function effective(
    story: StoryId | null,
    key: string,
  ): CfgScopeGetRes["settings"][string] {
    const from = (value: JsonValue, source: ScopeSource) => ({ value, source });
    if (story !== null) {
      const own = state.own[story]?.[key];
      if (own !== undefined)
        return from(own, {
          kind: "scope",
          target: { kind: "story", id: story },
        });
      const received = state.received[story]?.[key];
      if (received !== undefined)
        return from(received, { kind: "received", target: story });
    }
    const local = key === QUOTE_STYLE_KEY ? machine(key) : null;
    return local === null
      ? from(CATALOG[key] ?? null, { kind: "catalog" })
      : from(local, { kind: "local", target: "library" });
  }

  return {
    effective,
    all: (story: StoryId | null): CfgScopeGetRes["settings"] =>
      Object.fromEntries(
        Object.keys(CATALOG).map((key) => [key, effective(story, key)]),
      ),
    firstNumber: (story: StoryId): number =>
      Number(effective(story, FIRST_CHAPTER_KEY).value),
    // Truyện mới, hoặc Truyện trống được mở lại, chụp lại bộ mặc định.
    receive(story: StoryId): void {
      state.received[story] = {
        // Lõi lấy ngôn ngữ giao diện; `ui.lang` là «sys» vẫn là tiếng Việt tới khi có P-U05.
        [LANGUAGE_KEY]: machine("ui.lang") === "en" ? "en" : DEFAULT_LANGUAGE,
        [QUOTE_STYLE_KEY]: effective(null, QUOTE_STYLE_KEY).value,
        [FIRST_CHAPTER_KEY]: 1,
      };
    },
    set(story: StoryId, key: string, value: JsonValue): void {
      const own = { ...state.own[story] };
      if (value === null) delete own[key];
      else own[key] = value;
      if (Object.keys(own).length > 0) state.own[story] = own;
      else delete state.own[story];
    },
    touched: (story: StoryId): boolean => state.own[story] !== undefined,
  };
}

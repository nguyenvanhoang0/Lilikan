// Lựa chọn lúc mới mở Tìm kiếm. Tách khỏi `results.ts` vì bộ thử nạp tệp này trong Node, nơi bộ dịch không chạy được.
import type { SearchPreferences } from "./results";

export const PAGE_SIZES = [25, 50, 100] as const;

export function initialSearch(): SearchPreferences {
  return {
    query: "",
    aliasProfile: null,
    scope: { kind: "story", key: null },
    preferCurrentDraft: false,
    override: null,
    level: "basic",
    unit: "chapter",
    sort: "story",
    size: PAGE_SIZES[0],
    filters: {},
  };
}

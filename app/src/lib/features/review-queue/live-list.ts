// Danh sách một trạng thái. Con trỏ của lõi đi theo lô, độc lập với trang đang vẽ.
import type { AppCommands } from "../../bridge/app-commands";
import type { StoryId } from "../../types/gen/StoryId";
import type { ReviewCursor } from "../../types/gen/ReviewCursor";
import type { LibReviewItem } from "../../types/gen/LibReviewItem";
import type { ReviewCount } from "../../types/gen/ReviewCount";
import { FEATURES, KINDS, kindOf, SOURCES } from "./kinds";
import {
  DEFAULT_PAGE_SIZE,
  type ReviewState,
  type ReviewSource,
} from "./queue";

export interface Selection {
  state: ReviewState;
  source: ReviewSource | "";
  page: number;
}
export async function readList(
  app: AppCommands,
  story: StoryId,
  view: Selection,
) {
  const { source, state } = view;
  const enabled = await app.features.read(
    { kind: "story", id: story },
    FEATURES,
  );
  const hidden = (name: string) => {
    const key = kindOf(name)?.[2];
    if (!key) return false;
    return typeof key === "string"
      ? !enabled[key]
      : key.every((k) => !enabled[k]);
  };
  const belongs = (name: string) => !source || kindOf(name)?.[1] === source;
  const base = { scope_id: story, state, after: null };
  let counts: ReviewCount[] = [];
  let kinds: string[] = source
    ? KINDS.map(([name]) => name).filter(belongs)
    : [];
  let exhausted = false;
  if (FEATURES.some((key) => !enabled[key])) {
    ({ counts } = await app.libReviewList({
      ...base,
      limit: 1,
      item_kinds: [],
    }));
    kinds = counts
      .map((c) => c.item_kind)
      .filter((name) => !hidden(name) && belongs(name));
    // Danh sách rỗng gửi xuống lõi có nghĩa là mọi loại, kể cả loại đang ẩn.
    exhausted = !kinds.length;
  }
  let items: LibReviewItem[] = [];
  let after: ReviewCursor | null = null;
  async function fetchBatch() {
    const result = await app.libReviewList({
      ...base,
      limit: 200,
      item_kinds: kinds,
      after,
    });
    if (!after) counts = result.counts;
    items = items.concat(result.items);
    after = result.next;
    exhausted = !after;
  }
  if (!exhausted) await fetchBatch();
  const total = counts.reduce(
    (n, c) => n + (!hidden(c.item_kind) && belongs(c.item_kind) ? c.count : 0),
    0,
  );
  const hiddenCount =
    state === "open"
      ? counts.reduce((n, c) => n + (hidden(c.item_kind) ? c.count : 0), 0)
      : 0;
  const sources = SOURCES.filter(
    (s) =>
      s === source ||
      counts.some(
        (c) =>
          c.count > 0 && !hidden(c.item_kind) && kindOf(c.item_kind)?.[1] === s,
      ),
  );
  const pages = Math.max(1, Math.ceil(total / DEFAULT_PAGE_SIZE));
  return {
    total,
    hiddenCount,
    sources,
    pages,
    async page(requested: number) {
      const page = Math.min(requested, pages);
      const end = page * DEFAULT_PAGE_SIZE;
      while (!exhausted && items.length < end) await fetchBatch();
      return { page, rows: items.slice(end - DEFAULT_PAGE_SIZE, end) };
    },
  };
}

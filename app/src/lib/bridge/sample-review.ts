// Cùng thứ tự và con trỏ với lib_review_list. Đếm trước khi lọc loại.
import type { LibReviewItem } from "../types/gen/LibReviewItem";
import type { LibReviewListReq } from "../types/gen/LibReviewListReq";
import type { LibReviewListRes } from "../types/gen/LibReviewListRes";

export function reviewPage(
  rows: LibReviewItem[],
  req: LibReviewListReq,
): LibReviewListRes {
  const { scope_id, state, item_kinds, after, limit } = req;
  const counts = new Map<string, number>();
  const matching = rows
    .filter((row) => {
      if (
        row.state !== state ||
        (scope_id !== null && row.scope_id !== scope_id)
      )
        return false;
      if (!after)
        counts.set(row.item_kind, (counts.get(row.item_kind) ?? 0) + 1);
      if (item_kinds?.length && !item_kinds.includes(row.item_kind))
        return false;
      return (
        !after ||
        row.created_utc_ms < after.created_utc_ms ||
        (row.created_utc_ms === after.created_utc_ms &&
          row.item_id > after.item_id)
      );
    })
    .sort(
      (a, b) =>
        b.created_utc_ms - a.created_utc_ms || (a.item_id < b.item_id ? -1 : 1),
    );
  const items = matching.slice(0, limit);
  const last = items.at(-1);
  return {
    items: structuredClone(items),
    counts: Array.from(counts, ([item_kind, count]) => ({ item_kind, count })),
    next:
      matching.length > limit && last
        ? { item_id: last.item_id, created_utc_ms: last.created_utc_ms }
        : null,
  };
}

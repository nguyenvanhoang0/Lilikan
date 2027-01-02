import { t } from "../../i18n/translate";
import type { LibReviewItem } from "../../types/gen/LibReviewItem";
import { kindOf, type Source } from "./kinds";
import type { ReviewNeed, ReviewState } from "./queue";

export const sourceLabel = (key: Source | "other") =>
  t(`review_queue.source.${key === "kt" ? "check" : key}`);
const dates = new Intl.DateTimeFormat("vi-VN", {
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
});
const destinations = new Map([
  ["doc", "review_queue.action.doc"],
  ["chapter", "review_queue.action.chapter"],
  ["volume", "review_queue.action.volume"],
  ["prop_proposition", "review_queue.action.proposition"],
]);
// M6 gom mọi mệnh đề đổi nhãn vào một việc; mệnh đề đầu là đích mở (phiếu P-E51).
export function shiftedPropositions({
  item_kind,
  payload,
}: LibReviewItem): readonly { readonly turn_id: string | null }[] {
  if (
    item_kind !== "prop_shift_impact" ||
    !payload ||
    typeof payload !== "object" ||
    Array.isArray(payload) ||
    !Array.isArray(payload.propositions)
  )
    return [];
  return payload.propositions.map((item) => ({
    turn_id:
      item &&
      typeof item === "object" &&
      !Array.isArray(item) &&
      typeof item.turn_id === "string"
        ? item.turn_id
        : null,
  }));
}
export function present(
  row: LibReviewItem,
  state: ReviewState,
  unreachable: boolean,
) {
  const {
    item_kind,
    payload,
    target_title,
    target_presence,
    target_id,
    target_kind,
  } = row;
  const kind = kindOf(item_kind);
  const source: Source | "other" = kind?.[1] ?? "other";
  const name = target_title.trim();
  let title = t(`review_queue.kind.${kind?.[0] ?? "unknown"}`);
  // M4 gửi mảng các chỗ còn cần gắn. Không suy ra số chỗ từ các mã đối tượng của M2/M7.
  if (item_kind === "anchor_relink" && Array.isArray(payload)) {
    const count = payload.filter(
      (p) =>
        p &&
        typeof p === "object" &&
        !Array.isArray(p) &&
        typeof p.scene_part_id === "string" &&
        typeof p.anchor_role === "string",
    ).length;
    if (count) title = t("review_queue.row.parts", { title, count });
  }
  if (
    item_kind === "shared_ref_missing" &&
    payload &&
    typeof payload === "object" &&
    !Array.isArray(payload)
  ) {
    const key = payload.object_kind;
    if (key === "wiki_profile" || key === "idea" || key === "doc")
      title = t(`review_queue.shared.${key}`);
  }
  const shifted = shiftedPropositions(row).length;
  if (shifted) title = t("review_queue.row.propositions", { count: shifted });
  if (!kind && name) title = t("review_queue.row.named", { title, name });
  const subject =
    target_presence === "missing" && !name
      ? t("review_queue.row.gone")
      : target_presence === "archived" && !name
        ? t("review_queue.row.stored")
        : target_presence === "missing" || target_presence === "archived"
          ? t(`review_queue.row.${target_presence}`, {
              title: name,
            })
          : (kind && name) || row.story_title;
  const action =
    target_presence === "active" && target_id && target_kind && !unreachable
      ? destinations.get(target_kind)
      : null;
  const need: ReviewNeed =
    source === "gl"
      ? "relink"
      : item_kind === "scene_missing_time"
        ? "time"
        : "review";
  return {
    item_id: row.item_id,
    title,
    subject,
    source_part: source,
    state,
    need,
    action: action ? t(action) : "",
    place: "",
    guide: "",
    source_label: t("review_queue.row.date", {
      source: sourceLabel(source),
      date: dates.format(row.created_utc_ms),
    }),
  } as const;
}

// Ý tưởng quanh vùng viết (phiếu P-B69): kiểu, bộ lọc Phạm vi và phím mở ô ghi ý. Không phụ thuộc giao diện.
import type { IdeaDetail } from "../../types/gen/IdeaDetail";
import type { IdeaTag } from "../../types/gen/IdeaTag";

export const LIFECYCLES = ["new", "keep", "later"] as const;
export type Lifecycle = (typeof LIFECYCLES)[number];
export type UseCode = "reference" | "planned" | "used";

export interface IdeaUse {
  readonly target_id: string;
  readonly target_label: string;
  readonly use_code: UseCode;
}

export interface Idea extends Readonly<
  Pick<IdeaDetail, "id" | "scope_id" | "title" | "body" | "archived">
> {
  readonly lifecycle_code: Lifecycle;
  readonly updated_utc_ms: number;
  readonly tags: readonly IdeaTag[];
  readonly uses: readonly IdeaUse[];
}

export type TargetKind = "story" | "volume" | "chapter" | "draft";

export interface AttachTarget {
  readonly id: string;
  readonly kind: TargetKind;
  readonly label: string;
}

export const SCOPE_FILTERS = ["all", "free", "story", "draft"] as const;
export type ScopeFilter = (typeof SCOPE_FILTERS)[number];

// Nơi đang viết: Truyện đang mở và Chương (hoặc bản thảo) đang mở.
export interface WritingPlace {
  readonly story_id: string;
  readonly target_id: string;
}

export function filterByScope(
  ideas: readonly Idea[],
  filter: ScopeFilter,
  place: WritingPlace,
): Idea[] {
  return ideas.filter((idea) => {
    if (idea.archived) return false;
    if (filter === "all") return true;
    if (filter === "draft") return isAttached(idea, place.target_id);
    return (idea.scope_id === place.story_id) === (filter === "story");
  });
}

export function isAttached(idea: Idea, targetId: string): boolean {
  return idea.uses.some((use) => use.target_id === targetId);
}

// Chữ sẽ lưu của ô một dòng; ô chỉ có khoảng trắng thì không có gì để lưu.
export function ideaText(value: string): string | undefined {
  return value.trim() || undefined;
}

// `busy`: chưa ghi được, ô phải giữ chữ. `pending`: nơi gọi giữ chữ và tự báo kết quả (phiếu P-E29).
export type SaveOutcome = "saved" | "busy" | "pending";

type KeyPress = Pick<
  KeyboardEvent,
  "key" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey"
> &
  Partial<Pick<KeyboardEvent, "code">>;

export function isQuickIdeaKey(event: KeyPress): boolean {
  return (
    // Đang ghép chữ thì trình duyệt báo phím là «Process», chỉ còn mã phím.
    (event.key.toLowerCase() === "i" ||
      (event.key === "Process" && event.code === "KeyI")) &&
    event.ctrlKey &&
    event.shiftKey &&
    !event.altKey &&
    !event.metaKey
  );
}

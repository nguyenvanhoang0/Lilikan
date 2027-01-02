// Lựa chọn của ô «Trong» (phiếu P-F43).
import type { ScopeKind, ScopeOption } from "../../bridge/search";
import type { StoryId } from "../../types/gen/StoryId";

export interface ScopeChoice {
  kind: ScopeKind;
  // Mục tác giả tự chọn; trống thì theo nơi vừa mở Tìm kiếm.
  key: string | null;
  // Quyển, Chương đã chọn ở lần mở trước: chỉ dùng lại khi chỗ đang viết còn nằm trong đó, không tự sang Quyển hay
  // Chương khác (phiếu P-F39, ca 15).
  was?: string | null;
  storyId?: StoryId;
}

export const storyOf = ({ owner }: ScopeOption): StoryId | undefined =>
  owner?.kind === "story" ? owner.id : undefined;

export function choiceOf(option: ScopeOption): ScopeChoice {
  return { kind: option.kind, key: option.key, storyId: storyOf(option) };
}

export function pickScope(
  options: readonly ScopeOption[],
  { kind, key, was, storyId }: ScopeChoice,
  preferDraft: boolean,
): ScopeOption | undefined {
  const first = (test: (option: ScopeOption) => boolean) => options.find(test);
  const isStory = (option: ScopeOption) => option.kind === "story";
  return (
    first((option) => option.key === key) ??
    (preferDraft ? first((option) => option.kind === "draft") : undefined) ??
    // Quyển hay Truyện đã chọn không còn thì về Truyện chứa nó.
    (storyId
      ? first((option) => isStory(option) && storyOf(option) === storyId)
      : undefined) ??
    first(
      (option) =>
        option.kind === kind &&
        (kind === "library" ||
          (option.current === true &&
            (kind === "story" || kind === "draft" || option.key === was))),
    ) ??
    first((option) => isStory(option) && option.current === true) ??
    first(isStory) ??
    options[0]
  );
}

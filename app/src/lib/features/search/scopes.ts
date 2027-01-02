// Lựa chọn của ô «Trong» (phiếu P-F43).
import type { ScopeKind, ScopeOption } from "../../bridge/search";
import type { StoryId } from "../../types/gen/StoryId";

export interface ScopeChoice {
  kind: ScopeKind;
  // Mục tác giả tự chọn; trống thì theo nơi vừa mở Tìm kiếm.
  key: string | null;
  storyId?: StoryId;
}

export const storyOf = ({ owner }: ScopeOption): StoryId | undefined =>
  owner?.kind === "story" ? owner.id : undefined;

export function choiceOf(option: ScopeOption): ScopeChoice {
  return { kind: option.kind, key: option.key, storyId: storyOf(option) };
}

export function pickScope(
  options: readonly ScopeOption[],
  { kind, key, storyId }: ScopeChoice,
  preferDraft: boolean,
): ScopeOption | undefined {
  const first = (test: (option: ScopeOption) => boolean) => options.find(test);
  const isStory = (option: ScopeOption) => option.kind === "story";
  return (
    first((option) => option.key === key) ??
    // Đã chọn Thư viện thì mở lại từ một nháp rời vẫn là Thư viện (phiếu P-U04, ca 7).
    (preferDraft && kind !== "library"
      ? first((option) => option.kind === "draft")
      : undefined) ??
    // Quyển hay Truyện đã chọn không còn thì về Truyện chứa nó.
    (storyId
      ? first((option) => isStory(option) && storyOf(option) === storyId)
      : undefined) ??
    first(
      (option) =>
        option.kind === kind && (kind === "library" || option.current === true),
    ) ??
    first((option) => isStory(option) && option.current === true) ??
    first(isStory) ??
    options[0]
  );
}

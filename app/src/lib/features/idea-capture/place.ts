// Nơi đang viết của ô ghi ý và cột Ý tưởng (phiếu P-E29), đổi từ chỗ của Doc trong Soạn thảo.
import { t } from "../../i18n/translate";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { StoryId } from "../../types/gen/StoryId";
import type { DocHome } from "../../workspace/studio-context";

export interface CapturePlace {
  // Truyện đang mở; bản thảo không thuộc Truyện thì là Thư viện.
  readonly scope_id: string;
  readonly story_id: StoryId | null;
  // Tên nơi chứa, để báo khi ý không gắn vào đâu.
  readonly scope_label: string;
  readonly target_id: string;
  readonly kind: "chapter" | "draft";
  readonly label: string;
}

export function placeOf(
  doc: DocTarget,
  { place, chapters }: DocHome,
  library: string | undefined,
): CapturePlace | undefined {
  if (!place) return undefined;
  const scope_id = place.story_id ?? library;
  if (scope_id === undefined) return undefined;
  const scope_label =
    place.story_id === null
      ? t("idea_capture.live.library")
      : place.story_title || t("library.story.untitled");
  const home = { scope_id, story_id: place.story_id, scope_label };
  if (place.kind === "draft")
    return {
      ...home,
      kind: "draft",
      target_id: doc.doc_id,
      label: place.title || t("ideas.target.untitled.draft"),
    };
  const number = chapters?.find(
    ({ chapter_id }) => chapter_id === place.chapter_id,
  )?.chapter_no;
  return {
    ...home,
    kind: "chapter",
    target_id: place.chapter_id,
    label:
      typeof number === "number"
        ? t("library.chapter.number", { number })
        : place.title || t("library.chapter.untitled"),
  };
}

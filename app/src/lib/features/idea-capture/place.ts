// Nơi đang viết của ô ghi ý và cột Ý tưởng (phiếu P-E29), đổi từ chỗ của Doc trong Soạn thảo.
import { t } from "../../i18n/translate";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { StoryId } from "../../types/gen/StoryId";
import type { CapturePlace } from "../../workspace/idea-capture.svelte";
import { draftStandIn } from "../../text/draft-stand-in";
import type { DocHome } from "../../workspace/studio-context";

// `scope_id` là Truyện đang mở; bản thảo không thuộc Truyện thì là Thư viện.
export interface WritingCapturePlace extends CapturePlace {
  readonly story_id: StoryId | null;
  readonly kind: "chapter" | "draft";
  readonly target: { readonly target_id: string; readonly label: string };
}

export function placeOf(
  doc: DocTarget,
  { place, chapters, openingLine }: DocHome,
  library: string | undefined,
): WritingCapturePlace | undefined {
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
      target: {
        target_id: doc.doc_id,
        label: place.title || draftStandIn(openingLine ?? ""),
      },
    };
  const number = chapters?.find(
    ({ chapter_id }) => chapter_id === place.chapter_id,
  )?.chapter_no;
  return {
    ...home,
    kind: "chapter",
    target: {
      target_id: place.chapter_id,
      label:
        typeof number === "number"
          ? t("library.chapter.number", { number })
          : place.title || t("library.chapter.untitled"),
    },
  };
}

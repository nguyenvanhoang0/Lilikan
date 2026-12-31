// Chữ của dòng «Nguồn» ở đầu hồ sơ (phiếu P-K20).
import { t } from "../../i18n/translate";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { WikiCitation } from "../../types/gen/WikiCitation";
import type { WikiCitationListRes } from "../../types/gen/WikiCitationListRes";

export interface SourceLine {
  readonly id: string;
  readonly text: string;
  readonly excerpt?: string;
  // Bản văn mở được khi bấm; trống khi đang ở Lưu trữ hoặc nguồn là một ý.
  readonly target?: DocTarget;
}

function placeText(source: WikiCitation): string {
  const { chapter, doc_title, place } = source;
  const doc =
    chapter?.number != null
      ? t("wiki_browse.sources.chapter", { number: chapter.number })
      : doc_title ||
        t(
          chapter
            ? "wiki_browse.sources.untitled_chapter"
            : "wiki_browse.sources.untitled",
        );
  return place
    ? t("wiki_browse.sources.paragraph", { doc, number: place.paragraph_no })
    : t("wiki_browse.sources.changed", { doc });
}

// Chỉ nguồn của cả hồ sơ; nguồn của trường đứng cạnh trường (P-F53).
export function sourceLines(
  { texts, ideas }: WikiCitationListRes,
  storyId: string | null,
): SourceLine[] {
  return [
    ...texts
      .filter(({ target }) => target.kind === "profile")
      .map((source) => {
        let text = placeText(source);
        if (source.story_id !== storyId && source.story_title)
          text = t("wiki_browse.sources.in_story", {
            text,
            story: source.story_title,
          });
        if (source.archived) text = t("wiki_browse.sources.archived", { text });
        return {
          id: source.citation_id,
          text,
          excerpt: source.excerpt,
          target: source.archived ? undefined : source.doc,
        };
      }),
    ...ideas.map(({ adoption_id, excerpt }) => ({
      id: adoption_id,
      text: t("wiki_browse.sources.idea"),
      excerpt: excerpt ?? undefined,
    })),
  ];
}

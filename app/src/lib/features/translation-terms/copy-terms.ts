// Phần tính thuần của «Lấy từ Truyện khác…» (phiếu P-G91).
import { t } from "../../i18n/translate";
import type { OpId } from "../../types/gen/OpId";
import type { TrTermCopyFrom } from "../../types/gen/TrTermCopyFrom";
import type { TrTermCopyRes } from "../../types/gen/TrTermCopyRes";
import type { TrTermCopyStory } from "../../types/gen/TrTermCopyStory";
import type { TrTermPair } from "../../types/gen/TrTermPair";
import { namesText, shortPair } from "./labels";
import { pairKey, samePair } from "./terms";

// Lượt vừa lấy, để báo và hoàn tác.
export interface CopiedTerms {
  readonly op_id: OpId;
  readonly pair: TrTermPair;
  readonly title: string;
  readonly result: TrTermCopyRes;
}

export interface CopyRow {
  readonly id: string;
  readonly label: string;
  readonly title: string;
  // Trống khi không chọn được, kèm `reason`.
  readonly from?: TrTermCopyFrom;
  readonly reason?: string;
}

// Các dòng của hộp chọn Truyện. Bảng đang mở chưa có cặp nào thì mỗi cặp của Truyện kia là một dòng.
export function copyRows(
  stories: readonly TrTermCopyStory[],
  pair: TrTermPair | null,
): CopyRow[] {
  return stories.flatMap(
    ({ story_id, title: name, archived, pairs }): CopyRow[] => {
      const title = name || t("library.story.untitled");
      const label = archived
        ? t("translation_terms.copy.archived_story", { story: title })
        : title;
      const usable = pairs.filter(
        (item) => item.approved > 0 && (!pair || samePair(item, pair)),
      );
      if (usable.length === 0)
        return [
          {
            id: story_id,
            label,
            title,
            reason: pair
              ? t("translation_terms.copy.no_terms", { pair: shortPair(pair) })
              : t("translation_terms.copy.no_terms_any"),
          },
        ];
      return usable.map(({ source_lang, target_lang }) => {
        const from = { story_id, pair: { source_lang, target_lang } };
        return {
          id: `${story_id}/${pairKey(from.pair)}`,
          label: pair
            ? label
            : t("translation_terms.copy.story_pair", {
                story: label,
                pair: shortPair(from.pair),
              }),
          title,
          from,
        };
      });
    },
  );
}

// Mỗi ý là một câu trọn, nên nối bằng khoảng trắng.
export function copiedText({ title, result }: CopiedTerms): string {
  const { terms, linked, untouched } = result;
  return [
    t("translation_terms.toast.copied", { count: terms, story: title }),
    ...(linked
      ? [t("translation_terms.toast.copied_linked", { count: linked })]
      : []),
    ...(untouched.length
      ? [
          t("translation_terms.toast.copied_existing", {
            names: namesText(untouched),
          }),
        ]
      : []),
  ].join(" ");
}

export function uncopiedText({ terms, untouched }: TrTermCopyRes): string {
  return [
    t("translation_terms.toast.uncopied", { count: terms }),
    ...(untouched.length
      ? [
          t("translation_terms.toast.uncopied_kept", {
            names: namesText(untouched),
          }),
        ]
      : []),
  ].join(" ");
}

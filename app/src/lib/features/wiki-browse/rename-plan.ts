// Chữ và lựa chọn của phần thay chữ trong hộp «Đổi tên» (phiếu P-F21). Chỗ thay được do `wiki_profile_rename_preview`
// trả; ở đây chỉ nhóm, đếm và gọi tên.
import { tagKey } from "../../bridge/tag-key";
import { t } from "../../i18n/translate";
import type { WikiRenameChoice } from "../../types/gen/WikiRenameChoice";
import type { WikiRenameDoc } from "../../types/gen/WikiRenameDoc";
import type { WikiRenameDocPlaces } from "../../types/gen/WikiRenameDocPlaces";
import type { WikiRenameSkipReason } from "../../types/gen/WikiRenameSkipReason";
import type { WikiRenameSkipped } from "../../types/gen/WikiRenameSkipped";

// Chỗ thay theo Quyển, gập sẵn (A20 mục 2).
export interface PlaceGroup {
  readonly key: string;
  readonly label: string;
  readonly docs: readonly WikiRenameDocPlaces[];
}

// Điều tác giả đã chọn trong hộp, đủ để gửi và để viết câu báo.
export interface RenamePlan {
  readonly title: string;
  readonly keepOld: boolean;
  // Tên được thay trong bài.
  readonly old: string;
  // Chỉ thay chữ của tên cũ còn sót, tên hồ sơ đã đúng.
  readonly textOnly: boolean;
  readonly places: WikiRenameChoice[];
  // Chỗ thay được mà lượt này để lại; vắng khi chưa đọc được danh sách.
  readonly left?: number;
}

const NUMBER = new Intl.NumberFormat("vi-VN");
export const formatCount = (count: number): string => NUMBER.format(count);

export function docName({ chapter_no, chapter_id, title }: WikiRenameDoc) {
  const named = title.trim();
  if (chapter_no === null)
    return (
      named ||
      t(
        chapter_id === null
          ? "wiki_browse.sources.untitled"
          : "wiki_browse.sources.untitled_chapter",
      )
    );
  const number = t("wiki_browse.sources.chapter", { number: chapter_no });
  return named
    ? t("wiki_browse.rename.chapter", { number, title: named })
    : number;
}

// Hồ sơ Dùng chung có chỗ ở nhiều Truyện thì nhãn nhóm kèm tên Truyện.
export function placeGroups(
  docs: readonly WikiRenameDocPlaces[],
): PlaceGroup[] {
  const stories = new Set(docs.map(({ doc }) => doc.story_id));
  const groups = new Map<
    string,
    { label: string; docs: WikiRenameDocPlaces[] }
  >();
  for (const item of docs) {
    const { story_id, story_title, volume_title } = item.doc;
    const key = JSON.stringify([story_id, volume_title]);
    const volume = volume_title ?? t("wiki_browse.rename.no_volume");
    const group = groups.get(key) ?? {
      label:
        stories.size > 1
          ? t("wiki_browse.rename.story_volume", { story: story_title, volume })
          : volume,
      docs: [],
    };
    group.docs.push(item);
    groups.set(key, group);
  }
  return [...groups].map(([key, group]) => ({ key, ...group }));
}

export const countPlaces = (
  docs: readonly WikiRenameDocPlaces[],
  dropped: ReadonlySet<string>,
): number =>
  docs.reduce(
    (sum, { places }) =>
      sum + places.filter(({ anchor_id }) => !dropped.has(anchor_id)).length,
    0,
  );

export function chosenPlaces(
  docs: readonly WikiRenameDocPlaces[],
  dropped: ReadonlySet<string>,
): WikiRenameChoice[] {
  return docs.flatMap(({ doc, revision_id, places }) => {
    const anchor_ids = places
      .map(({ anchor_id }) => anchor_id)
      .filter((id) => !dropped.has(id));
    if (anchor_ids.length === 0) return [];
    const { context_id, doc_id } = doc;
    return [{ context_id, doc_id, expected_rev: revision_id, anchor_ids }];
  });
}

// Vài tên đầu, phần còn lại thành số, để câu không dài theo số Chương.
const NAMED = 3;
function listed(names: readonly string[]): string {
  const unique = [...new Set(names)];
  const first = unique.slice(0, NAMED).join(", ");
  return unique.length <= NAMED
    ? first
    : t("wiki_browse.rename.more", {
        names: first,
        count: formatCount(unique.length - NAMED),
      });
}

const REASONS: readonly WikiRenameSkipReason[] = [
  "other_name",
  "lost",
  "archived",
  "wiki_off",
];

// Mỗi lý do một câu: số chỗ, và tên gọi hay nơi có chỗ đó.
export function skippedLines(
  skipped: readonly WikiRenameSkipped[],
  reasons = REASONS,
): string[] {
  return reasons.flatMap((reason) => {
    const found = skipped.filter((item) => item.reason === reason);
    if (found.length === 0) return [];
    const names = listed(
      found.map(({ doc, text }) =>
        reason === "other_name"
          ? t("wiki_browse.rename.quoted", { name: text.trim() })
          : reason === "wiki_off"
            ? doc.story_title
            : docName(doc),
      ),
    );
    return [
      t(`wiki_browse.rename.skipped.${reason}`, {
        count: formatCount(found.length),
        names,
      }),
    ];
  });
}

// Các tên khác đang ghi trong bài, mỗi tên một lần, theo thứ tự gặp.
export function otherNames(skipped: readonly WikiRenameSkipped[]): string[] {
  const names = new Map<string, string>();
  for (const { reason, text } of skipped) {
    const key = tagKey(text);
    if (reason === "other_name" && key !== "" && !names.has(key))
      names.set(key, text.trim());
  }
  return [...names.values()];
}

export const behindLine = (
  docs: readonly WikiRenameDoc[],
  old: string,
): string | undefined =>
  docs.length === 0
    ? undefined
    : t("wiki_browse.rename.main_behind", {
        count: formatCount(docs.length),
        old,
        names: listed(docs.map(docName)),
      });

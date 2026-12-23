// Chữ ghép từ dữ liệu của hai màn cấu trúc (phiếu P-B79).
import { t } from "../../i18n/translate";
import type { VolumeId } from "../../types/gen/VolumeId";
import {
  numberChapters,
  numberRanges,
  type ChapterNumbers,
  type NumberChange,
} from "./renumber";
import { isPublished } from "./stages";
import type {
  ChapterKind,
  Structure,
  StructureChapter,
  TargetVolume,
} from "./structure";

// «Chương 12», «Ngoại truyện 1», hoặc tên loại khi loại đó không đánh số.
export function chapterLabel(
  kinds: readonly ChapterKind[],
  chapter: StructureChapter,
  number: number | null,
): string {
  const kind = kinds.find((item) => item.kind_id === chapter.kind_id);
  if (number === null) return kind?.name ?? t("structure.chapter.unnumbered");
  if (kind?.numbering === "own_seq")
    return t("structure.chapter.own", { kind: kind.name, number });
  return t("structure.chapter.main", { number });
}

export function volumeShort(structure: Structure, id: VolumeId): string {
  const index = structure.volumes.findIndex((item) => item.volume_id === id);
  return t("structure.volume.number", { number: index + 1 });
}

export function volumeLabel(structure: Structure, id: TargetVolume): string {
  if (id === null) return t("structure.volume.outside");
  if (id === "new")
    return t("structure.volume.new_number", {
      number: structure.volumes.length + 1,
    });
  const volume = structure.volumes.find((item) => item.volume_id === id);
  const short = volumeShort(structure, id);
  return volume?.title
    ? t("structure.volume.titled", { volume: short, title: volume.title })
    : short;
}

export function rangeText(numbers: readonly number[]): string {
  return numberRanges(numbers)
    .map(([from, to]) =>
      from === to ? String(from) : t("structure.range", { from, to }),
    )
    .join(", ");
}

// «Chương 4–6, Ngoại truyện 1»: các Chương trong danh sách, dãy chính gộp thành đoạn.
export function chaptersText(
  kinds: readonly ChapterKind[],
  items: readonly { chapter: StructureChapter; number: number | null }[],
): string {
  const main = new Set(
    kinds
      .filter((kind) => kind.numbering === "main_seq")
      .map((kind) => kind.kind_id),
  );
  const numbers = items.flatMap(({ chapter, number }) =>
    main.has(chapter.kind_id) && number !== null ? [number] : [],
  );
  const others = items
    .filter(({ chapter }) => !main.has(chapter.kind_id))
    .map(({ chapter, number }) => chapterLabel(kinds, chapter, number));
  return [
    ...(numbers.length
      ? [t("structure.chapter.main", { number: rangeText(numbers) })]
      : []),
    ...others,
  ].join(", ");
}

// Chương đã đăng bị đổi số làm việc: bản đã đăng vẫn giữ số cũ.
export function keptText(
  kinds: readonly ChapterKind[],
  changes: readonly NumberChange[],
): string {
  const kept = changes.filter(
    (item) => item.from !== item.to && isPublished(item.chapter),
  );
  if (kept.length === 0) return t("structure.preview.keep_none");
  return t("structure.preview.keep", {
    chapters: chaptersText(
      kinds,
      kept.map(({ chapter, from }) => ({ chapter, number: from })),
    ),
  });
}

export function numbersOf(structure: Structure): ChapterNumbers {
  return numberChapters(structure.chapters, structure.kinds);
}

export function wordsText(count: number | null): string {
  return count === null || count === 0
    ? t("structure.words.none")
    : t("structure.words.count", { count: count.toLocaleString("vi-VN") });
}

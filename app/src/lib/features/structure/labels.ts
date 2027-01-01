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
  MoveDone,
  SavedRevision,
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

const volumeNumber = (structure: Structure, id: VolumeId) =>
  structure.volumes.findIndex((item) => item.volume_id === id) + 1;

export function volumeShort(structure: Structure, id: VolumeId): string {
  return t("structure.volume.number", { number: volumeNumber(structure, id) });
}

// `newNumber`: số mà Quyển mới sẽ mang; không có thì Quyển mới ở cuối danh sách.
export function volumeLabel(
  structure: Structure,
  id: TargetVolume,
  newNumber = structure.volumes.length + 1,
): string {
  if (id === null) return t("structure.volume.outside");
  if (id === "new")
    return t("structure.volume.new_number", { number: newNumber });
  const volume = structure.volumes.find((item) => item.volume_id === id);
  return volume?.title
    ? t("structure.volume.titled", {
        volume: volumeShort(structure, id),
        title: volume.title,
      })
    : t("structure.volume.full_untitled", {
        number: volumeNumber(structure, id),
      });
}

// Tên Quyển để báo sau khi ghi: Quyển trống được lõi mở lại thì gọi đúng tên nó, không gọi là Quyển mới.
export function reachedVolume(
  structure: Structure,
  { reused_volume_id: reused }: MoveDone,
  chosen: string,
): string {
  if (reused === undefined) return chosen;
  return structure.volumes.some((item) => item.volume_id === reused)
    ? volumeLabel(structure, reused)
    : t("structure.volume.reused");
}

// «Sau Chương 5 · Bến cũ (Quyển 1)», chỗ đứng trong thứ tự kể của cả Truyện; Chương ngoài Quyển không có phần ngoặc.
export function afterText(
  structure: Structure,
  { volume_id }: StructureChapter,
  chapter: string,
): string {
  return volume_id === null
    ? t("structure.drop.after", { chapter })
    : t("structure.place.after_in", {
        chapter,
        volume: volumeShort(structure, volume_id),
      });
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

// Chương đã đăng bị đổi số làm việc: bản đã đăng vẫn giữ số cũ. Thứ tự kể gộp thêm thời gian thế giới của cảnh
// vào cùng một dòng, như A21.
export function keptText(
  kinds: readonly ChapterKind[],
  changes: readonly NumberChange[],
  use: "keep" | "keep_order",
): string {
  const kept = changes.filter(
    (item) => item.from !== item.to && isPublished(item.chapter),
  );
  if (kept.length === 0) return t(`structure.preview.${use}_none`);
  return t(`structure.preview.${use}`, {
    chapters: chaptersText(
      kinds,
      kept.map(({ chapter, from }) => ({ chapter, number: from })),
    ),
  });
}

export function numbersOf(structure: Structure): ChapterNumbers {
  return numberChapters(
    structure.chapters,
    structure.kinds,
    structure.first_chapter_no,
  );
}

const SAVED_AT = new Intl.DateTimeFormat("vi", {
  hour: "2-digit",
  minute: "2-digit",
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
  hourCycle: "h23",
});

// Kho không có số bản nên bản lưu được gọi bằng giờ lưu. `null` là bản không còn.
export function savedText(revision: SavedRevision): string {
  if (revision.saved_utc_ms === null) return t("structure.revision.older");
  const parts = SAVED_AT.formatToParts(revision.saved_utc_ms);
  const part = (type: Intl.DateTimeFormatPartTypes) =>
    parts.find((item) => item.type === type)?.value ?? "";
  return t("structure.revision.saved", {
    time: `${part("hour")}:${part("minute")}`,
    date: `${part("day")}/${part("month")}/${part("year")}`,
  });
}

export function wordsText(count: number | null): string {
  return count === null || count === 0
    ? t("structure.words.none")
    : t("structure.words.count", { count: count.toLocaleString("vi-VN") });
}

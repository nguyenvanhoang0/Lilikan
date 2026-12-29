// Câu chữ của Lưu trữ, xóa và khôi phục, ghép từ dữ liệu và khóa dịch (phiếu P-B80).
import { t } from "../../i18n/translate";
import {
  countAll,
  type ArchiveRow,
  type Group,
  type GroupCode,
  type VolumeRef,
} from "./archive";
import type { GroupLine } from "./group-line";
import { ICONS } from "./icons";

export const volumeShort = (number: number): string =>
  t("archive.volume_short", { number });

// Quyển chưa đặt tên thì chỉ ghi số.
export const volumeName = (volume: VolumeRef): string =>
  volume.title === ""
    ? volumeShort(volume.number)
    : t("archive.volume_name", { number: volume.number, title: volume.title });

const GROUP_KEYS: Partial<Record<GroupCode, string>> = {
  anchor: "archive.group.anchor",
  chapter_doc: "archive.group.chapter_doc",
  chapter_note: "archive.group.chapter_note",
};

export const kindName = (code: GroupCode): string =>
  t(GROUP_KEYS[code] ?? `archive.kind.${code}`);

export const groupLines = (groups: readonly Group[]): GroupLine[] =>
  groups.map(({ code, count }) => ({
    icon: ICONS[code],
    title: kindName(code),
    value: String(count),
  }));

export const rowName = (row: ArchiveRow): string =>
  row.kind === "volume"
    ? volumeName({ number: row.number ?? 0, title: row.name })
    : row.name;

// Số Chương liền nhau viết gọn «28–31», rời nhau thì kể từng số.
export function rangeText(numbers: readonly number[]): string {
  const first = numbers[0] ?? 0;
  const last = numbers.at(-1) ?? first;
  if (numbers.length > 2 && last - first === numbers.length - 1)
    return `${String(first)}–${String(last)}`;
  return numbers.join(", ");
}

export function placeText(row: ArchiveRow): string {
  if (row.place !== null) return row.place;
  const story = row.story_title ?? "";
  if (row.kind === "volume") return story;
  if (row.volume)
    return t("archive.place.volume", { story, volume: volumeName(row.volume) });
  return row.kind === "chapter"
    ? t("archive.place.outside_volume")
    : t("archive.place.story_drafts", { story });
}

// `today` và `day` theo dạng YYYY-MM-DD.
export function dayText(day: string, today: string): string {
  return day === today
    ? t("archive.today")
    : day.split("-").toReversed().join("/");
}

// «Chương 12 · Cầu Bến Gió và 9 mục đi kèm», hoặc chỉ tên khi không có gì đi kèm.
export function withAttached(name: string, count: number): string {
  return count > 0 ? t("archive.with_attached", { name, count }) : name;
}

export function restoredText(row: ArchiveRow, outsideVolume: boolean): string {
  const story = row.story_title ?? "";
  const name = withAttached(
    row.bare ? t("archive.quoted", { name: rowName(row) }) : rowName(row),
    countAll(row.attached),
  );
  if (row.kind === "volume")
    return row.after === null
      ? t("archive.toast.restored", { name, place: story })
      : t("archive.toast.restored_after", {
          name,
          place: story,
          after: volumeShort(row.after),
        });
  if (outsideVolume || row.volume === null)
    return t("archive.toast.restored", {
      name,
      place:
        row.kind === "chapter"
          ? t("archive.place.chapters_outside", { story })
          : placeText({ ...row, volume: null }),
    });
  if (row.number !== null)
    return t("archive.toast.restored_position", {
      name,
      place: volumeShort(row.volume.number),
      position: row.number,
    });
  return t("archive.toast.restored", { name, place: placeText(row) });
}

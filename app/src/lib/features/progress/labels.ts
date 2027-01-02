// Chữ ghép từ dữ liệu của màn Tiến độ (phiếu P-B73), dùng chung cho danh sách và hộp.
import { t } from "../../i18n/translate";
import {
  formatDay,
  type ProgressChapter,
  type ProgressVolume,
  type PublicationRecord,
} from "./progress";
import { recordedNumber } from "./recorded-number";
import type { RecordChoice } from "./record-choice";

const LANGUAGES = new Intl.DisplayNames("vi", { type: "language" });

export const chapterName = (
  chapter: Pick<ProgressChapter, "chapter_no" | "title">,
): string => {
  const { chapter_no: number, title } = chapter;
  if (title.trim() === "")
    return number === null
      ? t("progress.chapter_unnamed")
      : t("progress.chapter_untitled", { number });
  return number === null ? title : t("progress.chapter", { number, title });
};

// Số Quyển theo thứ tự của `volumes`; Quyển chưa đặt tên vẫn có số để nhận ra.
export function volumeName(
  volumes: readonly ProgressVolume[],
  volumeId: string | null,
): string {
  const index = volumes.findIndex((item) => item.volume_id === volumeId);
  const volume = volumes[index];
  if (!volume) return t("progress.no_volume");
  const { title } = volume;
  const number = index + 1;
  return title.trim() === ""
    ? t("progress.volume_untitled", { number })
    : t("progress.volume", { number, title });
}

export const languageName = (tag: string): string => LANGUAGES.of(tag) ?? tag;

const twoDigits = (value: number): string => String(value).padStart(2, "0");

// Ngày ngắn 01/12 và giờ 21:40 theo múi giờ của máy.
export function shortDay(ms: number): string {
  return formatDay(ms).slice(0, 5);
}

export function choiceLabel(choice: RecordChoice): string {
  const { version_no: number, saved_utc_ms } = choice;
  const suffix = choice.confirmed ? "_confirmed" : "";
  if (saved_utc_ms === null)
    return choice.confirmed
      ? t("progress.dialog.version_confirmed", { number })
      : t("progress.version", { number });
  const date = new Date(saved_utc_ms);
  return t(`progress.dialog.saved${suffix}`, {
    number,
    day: shortDay(saved_utc_ms),
    time: `${twoDigits(date.getHours())}:${twoDigits(date.getMinutes())}`,
  });
}

export function recordLabel(
  record: PublicationRecord,
  update: boolean,
): string {
  if (record.record_kind !== "unpublish" && record.revision_id === null)
    return t(`progress.record.unbound${update ? "_update" : ""}`, {
      day: shortDay(record.published_utc_ms),
    });
  return t(`progress.record.${update ? "update" : record.record_kind}`, {
    day: formatDay(record.published_utc_ms),
  });
}

// «Chương 12 lúc đăng»; `null` khi không có gì cần nói.
export function recordedLabel(
  record: PublicationRecord,
  currentNo: number | null,
): string | null {
  const recorded = recordedNumber(record, currentNo);
  if (!recorded) return null;
  const { sequence, name, number, late_day: day } = recorded;
  const label = t(`progress.recorded.${sequence}`, { name, number });
  return day === null
    ? t("progress.recorded.published", { label })
    : t("progress.recorded.late", { label, day });
}

// Chữ ghép từ dữ liệu của màn Tiến độ (phiếu P-B73), dùng chung cho danh sách và hộp.
import { t } from "../../i18n/translate";
import {
  formatDay,
  type ProgressChapter,
  type PublicationRecord,
} from "./progress";
import type { RecordChoice } from "./record-choice";

const LANGUAGES = new Intl.DisplayNames("vi", { type: "language" });

export const chapterName = (
  chapter: Pick<ProgressChapter, "chapter_no" | "title">,
): string =>
  chapter.chapter_no === null
    ? chapter.title
    : t("progress.chapter", {
        number: chapter.chapter_no,
        title: chapter.title,
      });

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

export function recordLabel(record: PublicationRecord): string {
  if (record.record_kind !== "unpublish" && record.revision_id === null)
    return t("progress.record.unbound", {
      day: shortDay(record.published_utc_ms),
    });
  return t(`progress.record.${record.record_kind}`, {
    day: formatDay(record.published_utc_ms),
  });
}

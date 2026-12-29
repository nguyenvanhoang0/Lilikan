// Chữ ghép từ dữ liệu của màn Tiến độ (phiếu P-B73), dùng chung cho danh sách và hộp.
import { t } from "../../i18n/translate";
import {
  formatDay,
  type ProgressChapter,
  type PublicationRecord,
} from "./progress";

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

export function recordLabel(record: PublicationRecord): string {
  if (record.record_kind !== "unpublish" && record.revision_id === null)
    return t("progress.record.unbound");
  return t(`progress.record.${record.record_kind}`, {
    day: formatDay(record.published_utc_ms),
  });
}

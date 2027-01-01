// Chữ số liệu của Truyện và Quyển (phiếu P-B03, ca D01-1): `null` là chưa có số liệu, khác với số 0.
import { MAX_FIRST_CHAPTER } from "../../bridge/story-settings";
import { t } from "../../i18n/translate";

const NUMBER_FORMAT = new Intl.NumberFormat("vi-VN");

export function wordCountText(count: number | null): string {
  return count === null
    ? t("library.count.words_unknown")
    : t("library.count.words", { count: NUMBER_FORMAT.format(count) });
}

export function chapterCountText(count: number): string {
  return t("library.count.chapters", { count: NUMBER_FORMAT.format(count) });
}

export function volumeCountText(count: number): string {
  return t("library.count.volumes", { count: NUMBER_FORMAT.format(count) });
}

// «41» hay «41–60»: các số liền nhau của `count` Chương trong dãy chính.
export function chapterRange(first: number, count: number): string {
  return count <= 1 ? String(first) : `${first}–${first + count - 1}`;
}

// Số của Chương đầu tiên (phiếu P-G69): số nguyên từ 0, dấu chấm ngăn hàng nghìn cũng được. Sai thì `null`.
export function parseFirstChapter(text: string): number | null {
  const trimmed = text.trim();
  if (!/^(?:\d+|\d{1,3}(?:\.\d{3})+)$/.test(trimmed)) return null;
  const number = Number(trimmed.replaceAll(".", ""));
  return number <= MAX_FIRST_CHAPTER ? number : null;
}

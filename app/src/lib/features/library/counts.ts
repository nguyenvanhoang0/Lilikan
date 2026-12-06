// Chữ số liệu của Truyện và Quyển (phiếu P-B03, ca D01-1): `null` là chưa có số liệu, khác với số 0.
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

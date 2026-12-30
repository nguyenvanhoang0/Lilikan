// Chữ của một phiên bản (phiếu P-B82; A24 mục 2).
import { t } from "../../i18n/translate";
import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";

const CLOCK = new Intl.DateTimeFormat("vi", {
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});
const DAY = new Intl.DateTimeFormat("vi", {
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
});

export const versionNumber = ({ version_no }: DocVersionInfo): string =>
  t("versions.panel.version", { number: version_no });

// Bản có nhãn đúng bằng số bản thì chỉ ghi số một lần.
export function versionName(version: DocVersionInfo): string {
  const number = versionNumber(version);
  const label = version.label?.trim() ?? "";
  return label === "" || label === number
    ? number
    : t("versions.panel.named", { version: number, label });
}

export function createdText({ created_utc_ms }: DocVersionInfo): string {
  const date = new Date(created_utc_ms);
  return t("versions.panel.time", {
    date: DAY.format(date),
    time: CLOCK.format(date),
  });
}

export function momentText(utcMs: number): string {
  const date = new Date(utcMs);
  return t("versions.marks.time", {
    date: DAY.format(date),
    time: CLOCK.format(date),
  });
}

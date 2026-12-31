// Chữ của một phiên bản (phiếu P-B82; A24 mục 2).
import { t } from "../../i18n/translate";
import type { CheckpointInfo } from "../../types/gen/CheckpointInfo";
import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";

const CLOCK = new Intl.DateTimeFormat("vi", {
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});
const PRECISE = new Intl.DateTimeFormat("vi", {
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
  hourCycle: "h23",
});
const DAY = new Intl.DateTimeFormat("vi", {
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
});

export const versionNumber = ({ version_no }: DocVersionInfo): string =>
  t("versions.panel.version", { number: version_no });

// Tên tác giả gõ cho phiên bản. Gõ đúng bằng số bản thì coi như không có, để số chỉ hiện một lần.
export function versionLabel(version: DocVersionInfo): string {
  const label = version.label?.trim() ?? "";
  return label === versionNumber(version) ? "" : label;
}

export function versionName(version: DocVersionInfo): string {
  const number = versionNumber(version);
  const label = versionLabel(version);
  return label === ""
    ? number
    : t("versions.panel.named", { version: number, label });
}

// «01/12»; năm khác thì ghi đủ ngày.
export function dayMonth(utcMs: number): string {
  const date = new Date(utcMs);
  const text = DAY.format(date);
  return date.getFullYear() === new Date().getFullYear()
    ? text.slice(0, "29/12".length)
    : text;
}

// Lúc của một việc trong ngày hôm nay thì chỉ có giờ; ngày khác thì thêm ngày.
export function shortMoment(utcMs: number, seconds = false): string {
  const date = new Date(utcMs);
  const time = (seconds ? PRECISE : CLOCK).format(date);
  return DAY.format(date) === DAY.format(Date.now())
    ? time
    : t("versions.marks.day_time", {
        date: DAY.format(date).slice(0, "29/12".length),
        time,
      });
}

// Cùng cách ghi với «Sửa lần cuối», để lượt tạo và sửa trong ngày đứng chung một dòng. Năm khác thì ghi đủ ngày.
export function createdText({ created_utc_ms }: DocVersionInfo): string {
  const date = new Date(created_utc_ms);
  return date.getFullYear() === new Date().getFullYear()
    ? t("versions.panel.created", { time: shortMoment(created_utc_ms) })
    : t("versions.panel.time", {
        date: DAY.format(date),
        time: CLOCK.format(date),
      });
}

// Tên của các mốc trong một phiên bản, theo mã mốc. Không đánh số: app tự dọn mốc cũ nên số sẽ trỏ sang mốc khác. Hai mốc
// cùng phút thì cả hai thêm giây.
export function markNames(
  version: DocVersionInfo,
  marks: readonly CheckpointInfo[],
): ReadonlyMap<string, string> {
  const minutes = marks.map((mark) => shortMoment(mark.created_utc_ms));
  return new Map(
    marks.map((mark, index) => {
      const minute = minutes[index] ?? "";
      const alone = minutes.indexOf(minute) === minutes.lastIndexOf(minute);
      return [
        mark.checkpoint_id,
        t("versions.marks.name", {
          version: versionNumber(version),
          time: alone ? minute : shortMoment(mark.created_utc_ms, true),
        }),
      ];
    }),
  );
}

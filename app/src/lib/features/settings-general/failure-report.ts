// Phần lỗi của lời «Báo lỗi» (phiếu P-F88, ca 20): mỗi lần lưu, sao lưu, phục hồi lỗi thành một dòng chữ đọc được. Chỉ
// có giờ, độ dài và mã lỗi, không có tên, chữ của truyện hay đường dẫn.
import { t } from "../../i18n/translate";
import type { DiagFailureLine } from "../../types/gen/DiagFailureLine";
import { PARAMS } from "../../types/gen/params";

const stamp = new Intl.DateTimeFormat("vi-VN", {
  day: "2-digit",
  month: "2-digit",
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});

function moment(utcMs: number): string {
  const parts = Object.fromEntries(
    stamp.formatToParts(utcMs).map(({ type, value }) => [type, value]),
  );
  return `${parts.day}/${parts.month} ${parts.hour}:${parts.minute}`;
}

function duration(ms: number): string {
  const seconds = Math.round(ms / 1000);
  if (seconds < 1) return t("settings_general.report.under_second");
  if (seconds < 60)
    return t("settings_general.report.seconds", { count: seconds });
  return t("settings_general.report.minutes", {
    count: Math.round(seconds / 60),
  });
}

// Không đọc được sổ lỗi thì nói rõ, không viết như thể máy chưa có lỗi nào.
export const unreadReport = (version: string): string =>
  [version, t("settings_general.report.unread")].join("\n");

// `version` là dòng phiên bản mà nút «Báo lỗi» vẫn chép; máy chưa ghi lỗi nào thì nói vậy.
export function failureReport(
  version: string,
  failures: readonly DiagFailureLine[],
): string {
  const lines = failures.map(({ kind, code, duration_ms, recorded_utc_ms }) =>
    t("settings_general.report.line", {
      moment: moment(recorded_utc_ms),
      what: t(`settings_general.report.${kind}`, {
        duration: duration(duration_ms),
      }),
      code,
    }),
  );
  return [
    version,
    ...(lines.length > 0
      ? lines
      : [
          t("settings_general.report.none", {
            days: PARAMS.chan_doan.giu_chan_doan,
          }),
        ]),
  ].join("\n");
}

// Phần lỗi của lời «Báo lỗi» (phiếu P-F88, ca 20; P-U02): mỗi lần lưu, sao lưu, phục hồi lỗi, mỗi lần giao diện sập hay
// treo và mỗi lượt mở app không đóng êm thành một dòng chữ đọc được. Chỉ có giờ, độ dài và mã lỗi, không có tên, chữ
// của truyện hay đường dẫn.
import { t } from "../../i18n/translate";
import type { CfgDiagReportGetRes } from "../../types/gen/CfgDiagReportGetRes";
import type { DiagFailureLine } from "../../types/gen/DiagFailureLine";
import type { DiagRunLine } from "../../types/gen/DiagRunLine";
import { PARAMS } from "../../types/gen/params";

const stamp = new Intl.DateTimeFormat("vi-VN", {
  day: "2-digit",
  month: "2-digit",
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});

function moment(utcMs: number): { day: string; time: string } {
  const parts = Object.fromEntries(
    stamp.formatToParts(utcMs).map(({ type, value }) => [type, value]),
  );
  return {
    day: `${parts.day}/${parts.month}`,
    time: `${parts.hour}:${parts.minute}`,
  };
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

// Câu cho máy chưa ghi gì, dùng cho cả chữ được chép lẫn câu hiện trên màn.
export const emptyReport = (): string =>
  t("settings_general.report.none", { days: PARAMS.chan_doan.giu_chan_doan });

export const isEmptyReport = ({
  failures,
  runs,
}: CfgDiagReportGetRes): boolean => failures.length + runs.length === 0;

function failureLine(line: DiagFailureLine): string {
  const { day, time } = moment(line.recorded_utc_ms);
  // Lần giao diện sập hay treo không có độ dài, và chữ đã nói đủ nên không kèm mã.
  if (line.kind === "ui_recovery")
    return t("settings_general.report.event", {
      moment: `${day} ${time}`,
      what: t(`settings_general.report.ui_recovery.${line.code}`),
    });
  return t("settings_general.report.line", {
    moment: `${day} ${time}`,
    what: t(`settings_general.report.${line.kind}`, {
      duration: duration(line.duration_ms),
    }),
    code: line.code,
  });
}

// Chỉ biết giờ bắt đầu của lượt mở, nên câu nói rõ để không bị đọc thành giờ app tắt.
function runLine({ outcome, started_utc_ms }: DiagRunLine): string {
  return t("settings_general.report.run", {
    ...moment(started_utc_ms),
    what: t(`settings_general.report.run.${outcome}`),
  });
}

// `version` là dòng phiên bản mà nút «Báo lỗi» vẫn chép; máy chưa ghi lỗi nào thì nói vậy. Cũ trước.
export function failureReport(
  version: string,
  report: CfgDiagReportGetRes,
): string {
  if (isEmptyReport(report)) return [version, emptyReport()].join("\n");
  const lines = [
    ...report.failures.map((line) => ({
      at: line.recorded_utc_ms,
      text: failureLine(line),
    })),
    ...report.runs.map((line) => ({
      at: line.started_utc_ms,
      text: runLine(line),
    })),
  ].sort((a, b) => a.at - b.at);
  return [version, ...lines.map(({ text }) => text)].join("\n");
}

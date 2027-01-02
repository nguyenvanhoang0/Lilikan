// Việc xuất và nhập đang chạy hoặc vừa dừng lúc tác giả ở màn khác, cho ô ở góc dưới (phiếu P-F42, hàng 2b).
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { SlotWork } from "../../shell/work-slot";
import { exportSession } from "./export-session";
import { importSession } from "./import-session";
import { jobActive, type TransferJob } from "./transfer";

type Screen = "export-markdown" | "import-package";

// Chữ và dấu trên ô; `null` khi không còn gì để báo.
function notice(
  job: TransferJob,
  unresolved: number,
): Pick<SlotWork, "label" | "state"> | null {
  const named = (key: string, params = {}) =>
    t(`transfer.slot.${key}`, { job: job.title, ...params });
  if (job.checkError) return { label: named("unread"), state: "pending" };
  if (jobActive(job)) return { label: job.title, state: "running" };
  if (job.phase === "failed")
    return { label: named("failed"), state: "failed" };
  // Tác giả tự bấm Hủy nên không cần báo.
  if (job.phase === "cancelled") return null;
  return unresolved > 0
    ? { label: named("unresolved", { count: unresolved }), state: "pending" }
    : { label: named("done"), state: "up_to_date" };
}

export function transferWork(
  app: AppCommands,
  open: (screen: Screen) => void,
): SlotWork[] {
  const exporting = exportSession(app);
  const importing = importSession(app);
  const works = [
    { screen: "export-markdown", away: exporting.away, unresolved: 0 },
    {
      screen: "import-package",
      away: importing.away,
      unresolved: importing.state.result?.unresolved.length ?? 0,
    },
  ] as const;
  return works.flatMap(({ screen, away, unresolved }) => {
    const shown = away && notice(away.job, unresolved);
    return shown
      ? [
          {
            ...shown,
            order: away.order,
            action: t("transfer.slot.reopen"),
            open: () => open(screen),
          },
        ]
      : [];
  });
}

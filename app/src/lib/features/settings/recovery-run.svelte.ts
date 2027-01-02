// Nối lại hoặc dựng lại thư mục kho chạy nền (phiếu P-F42, Phần 2 hàng 2b2). Vỏ app giữ một đối tượng, nên việc bắt
// đầu ở Cài đặt hay ở Soạn thảo đều còn thẻ và ô ở góc dưới khi sang màn khác. Màn Chưa mở kho không dùng: ở đó chưa
// có chỗ nào để viết tiếp.
import type { BackupRecoveryCommands } from "../../bridge/backup-commands";
import { t } from "../../i18n/translate";
import type { SlotWork } from "../../shell/work-slot";
import { unansweredSubmission } from "./backup-text";
import { JobRun, type Job } from "./job-run.svelte";

export type RecoveryKind = "relink" | "rebuild";

interface RecoveryIntent {
  kind: RecoveryKind;
  folder: string;
}

// Mỗi lúc chỉ có một lượt, nên lượt chưa có câu trả lời cũng chỉ có một.
const KEY = "recovery";

export class RecoveryRun {
  readonly run = new JobRun<RecoveryIntent>();
  minimized = $state(false);
  readonly pending = $derived(this.run.busy || this.run.polling !== null);
  readonly shown = $derived(this.run.job !== null && !this.minimized);
  // Chưa biết lõi đã nhận lượt này chưa (MHT-06). Còn cả khi đã đóng thẻ.
  #unanswered: Job<RecoveryIntent> | null = null;
  readonly #commands: BackupRecoveryCommands;

  constructor(commands: BackupRecoveryCommands) {
    this.#commands = commands;
  }

  // Ô ở góc dưới khi thẻ đã thu gọn.
  readonly work = $derived.by((): SlotWork | null => {
    const { job, unread, order } = this.run;
    if (job === null || !this.minimized) return null;
    const { kind } = job.intent;
    const title = t(`settings.recovery.job.${kind}`);
    const open = () => {
      this.minimized = false;
      if (!unread) this.run.askNow();
    };
    const say = (label: string, state: SlotWork["state"]) => ({
      label,
      state,
      order,
      open,
    });
    if (unread)
      return say(t("settings.recovery.unread", { job: title }), "pending");
    if (job.status.error)
      return say(t(`settings.recovery.failed.${kind}`), "failed");
    return job.status.phase === "done"
      ? say(
          t(`settings.recovery.${kind === "relink" ? "relinked" : "rebuilt"}`),
          "up_to_date",
        )
      : say(title, "running");
  });

  // Còn lượt chưa có câu trả lời thì không hỏi chỗ mới: cùng loại thì gửi lại đúng lượt đó, khác loại thì hiện lại
  // thẻ của nó. Trả `false` khi không có lượt nào như vậy.
  async resume(kind: RecoveryKind): Promise<boolean> {
    const waiting = this.#unanswered;
    if (waiting === null) return false;
    if (waiting.intent.kind === kind) await this.submit(waiting.intent);
    else {
      this.run.job = waiting;
      this.minimized = false;
    }
    return true;
  }

  async submit(intent: RecoveryIntent): Promise<void> {
    if (this.pending) return;
    this.minimized = false;
    await this.run.submit(
      KEY,
      this.run.attempt(KEY, intent),
      ({ intent: { kind, folder }, opId }) =>
        kind === "relink"
          ? this.#commands.vaultFolderRelink({
              vault_folder: folder,
              op_id: opId,
            })
          : this.#commands.vaultRebuildFolder({
              destination: folder,
              op_id: opId,
            }),
    );
    const { job } = this.run;
    const error = job?.status.error;
    this.#unanswered = job && error && unansweredSubmission(error) ? job : null;
  }

  minimize(): void {
    this.minimized = true;
    this.run.slowDown();
  }

  // Gọi trong `$effect` ở nơi luôn có mặt; trả hàm ngừng hỏi.
  poll(jobId: string, onconnected: (folder: string) => void): () => void {
    return this.run.poll(
      jobId,
      (req) => this.#commands.vaultJobStatus(req),
      (_, { phase, receipt }) => {
        if (phase !== "done") return;
        if (receipt?.vault_folder) onconnected(receipt.vault_folder);
        // Thư mục cũ vừa trở lại nên không có gì để nối.
        else this.run.job = null;
      },
      () => undefined,
      // Lỗi đọc không bao giờ mở hộp: tác giả có thể đang viết.
      { minimized: () => this.minimized, quiet: () => true },
    );
  }
}

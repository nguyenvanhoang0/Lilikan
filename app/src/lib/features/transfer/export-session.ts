// Việc xuất Markdown của kho đang mở (phiếu P-B97). Nằm ngoài thành phần vì rời màn thì việc vẫn chạy và quay lại
// phải thấy đúng thẻ đó; đổi kho thì bỏ hết và ngừng hỏi tiến độ.
import { createSubscriber } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import { newOpId } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import type { AppError } from "../../types/gen/AppError";
import type { VaultExportReq } from "../../types/gen/VaultExportReq";
import type { VaultJobStatusRes } from "../../types/gen/VaultJobStatusRes";
import { Presence } from "./presence";
import {
  jobActive,
  readsAgain,
  type ExportRequest,
  type ExportResult,
  type TransferJob,
} from "./transfer";

type Command = Omit<VaultExportReq, "op_id" | "replace_existing">;

interface ExportState {
  readonly vault: string | null;
  readonly directory: string | null;
  // Lựa chọn trên màn của lượt đang hiện, để mở lại màn thấy đúng biểu mẫu.
  readonly form: ExportRequest | null;
  readonly job: TransferJob | null;
  readonly result: ExportResult | null;
}

interface Run {
  readonly request: VaultExportReq;
  jobId: string | null;
  // Chưa biết lượt gửi tới đâu: gửi lại phải dùng `op_id` cũ (MHT-06).
  unanswered: boolean;
  cancelling: boolean;
}

function asAppError(reason: unknown): AppError {
  return isAppError(reason)
    ? reason
    : { code: "internal.bug", retry: false, detail: null, fields: null };
}

// Biên nhận của lõi: khóa nào trống thì lõi không ghi.
function receiptDetails(
  receipt: VaultJobStatusRes["receipt"],
): Pick<ExportResult, "files" | "leftovers" | "archived"> {
  const { file_name, leftover_files, archived_count } =
    receipt !== null && typeof receipt === "object" && !Array.isArray(receipt)
      ? receipt
      : {};
  return {
    files: typeof file_name === "string" ? [file_name] : [],
    leftovers: Array.isArray(leftover_files)
      ? leftover_files.filter((file) => typeof file === "string")
      : [],
    archived: typeof archived_count === "number" ? archived_count : 0,
  };
}

export class ExportSession {
  readonly #app: AppCommands;
  #current: ExportState;
  #run: Run | null = null;
  #picking = false;
  readonly #presence = new Presence();
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  constructor(app: AppCommands) {
    this.#app = app;
    this.#current = this.#empty();
  }

  get state(): ExportState {
    this.#subscribe();
    return this.#live();
  }

  // Việc mà ô ở góc dưới phải nói tới: màn này đang đóng và tác giả chưa thấy kết quả (phiếu P-F42).
  get away(): { readonly job: TransferJob; readonly order: number } | null {
    const { job } = this.state;
    return job !== null && this.#presence.away(jobActive(job))
      ? { job, order: this.#presence.order }
      : null;
  }

  // Màn vừa mở.
  enter(): void {
    this.#presence.enter();
    this.#notify();
  }

  start(form: ExportRequest, name: string, command: Command): void {
    if (jobActive(this.#live().job)) return;
    const request = { ...command, op_id: newOpId(), replace_existing: false };
    this.#update({ form });
    void this.#send(request, t("studio.export.job_title", { title: name }));
  }

  // Nút của thẻ lỗi: việc còn chạy thì chỉ hỏi lại tiến độ, chưa có trả lời thì gửi lại đúng lượt đó, việc đã kết
  // thúc thì là lượt mới.
  retry(): void {
    const { job } = this.#live();
    if (job?.checkError) {
      this.#checkAgain();
      return;
    }
    if (jobActive(job)) return;
    if (this.#run === null) {
      this.dismiss();
      void this.pickDirectory();
    } else this.#resend(this.#run.unanswered ? {} : { op_id: newOpId() });
  }

  replace(): void {
    this.#resend({ op_id: newOpId(), replace_existing: true });
  }

  async cancel(): Promise<void> {
    this.#live();
    const run = this.#run;
    if (run === null || run.cancelling) return;
    run.cancelling = true;
    this.#patchJob({ cancelError: null });
    // Lõi chưa nhận việc thì chưa có gì để hủy; `#send` hủy ngay khi có mã việc.
    if (run.jobId === null) return;
    try {
      await this.#app.vaultJobCancel({ job_id: run.jobId, op_id: newOpId() });
    } catch (reason) {
      if (this.#stale(run)) return;
      // Việc còn chạy và thẻ còn theo dõi nó, nên tác giả bấm Hủy lại được.
      run.cancelling = false;
      if (jobActive(this.#live().job))
        this.#patchJob({ cancelError: asAppError(reason) });
      return;
    }
    // Đang thôi hỏi tiến độ thì phải hỏi tiếp mới biết việc đã dừng.
    if (!this.#stale(run)) this.#checkAgain();
  }

  async pickDirectory(): Promise<void> {
    if (this.#picking || jobActive(this.#live().job)) return;
    this.#picking = true;
    const { vault } = this.#live();
    try {
      const directory = await this.#app.pickFolder();
      if (this.#live().vault === vault && directory !== null)
        this.#update({ directory });
    } catch (reason) {
      if (this.#live().vault !== vault) return;
      this.#run = null;
      this.#update({
        job: {
          title: t("transfer.export.title"),
          phase: "failed",
          item_count: 0,
          error: asAppError(reason),
        },
      });
    } finally {
      this.#picking = false;
    }
  }

  dismiss(): void {
    if (jobActive(this.#live().job)) return;
    this.#run = null;
    this.#update({ job: null });
  }

  // Đóng khung kết quả: lần mở màn sau bắt đầu từ biểu mẫu.
  finish(): void {
    this.dismiss();
    this.#update({ result: null });
  }

  // Rời màn: kết quả đã xem và đã đóng thẻ thì không hiện lại.
  leave(): void {
    this.#presence.leave();
    if (this.#live().job === null) this.#update({ result: null });
    else this.#notify();
  }

  #empty(): ExportState {
    return {
      vault: this.#app.vaultFolder(),
      directory: null,
      form: null,
      job: null,
      result: null,
    };
  }

  // Trạng thái của kho đang mở; kho khác thì trạng thái cũ bị bỏ ngay ở lần đọc đầu tiên.
  #live(): ExportState {
    if (this.#current.vault !== this.#app.vaultFolder()) {
      this.#run = null;
      this.#current = this.#empty();
    }
    return this.#current;
  }

  #update(changes: Partial<ExportState>): void {
    this.#current = { ...this.#live(), ...changes };
    if (changes.job && !jobActive(changes.job)) this.#presence.stopped();
    this.#notify();
  }

  #patchJob(changes: Partial<TransferJob>): void {
    const { job } = this.#live();
    if (job !== null) this.#update({ job: { ...job, ...changes } });
  }

  // Hỏi tiếp tiến độ của đúng việc cũ, khi lượt hỏi trước đã dừng vì lỗi.
  #checkAgain(): void {
    const run = this.#run;
    if (!run?.jobId || !this.#live().job?.checkError) return;
    this.#patchJob({ checkError: null });
    void this.#follow(run, run.jobId);
  }

  #resend(changes: Partial<VaultExportReq>): void {
    const { job } = this.#live();
    if (this.#run === null || job === null || jobActive(job)) return;
    void this.#send({ ...this.#run.request, ...changes }, job.title);
  }

  #stale(run: Run): boolean {
    this.#live();
    return this.#run !== run;
  }

  async #send(request: VaultExportReq, title: string): Promise<void> {
    const run: Run = {
      request,
      jobId: null,
      unanswered: false,
      cancelling: false,
    };
    this.#run = run;
    this.#presence.started();
    this.#update({
      job: { title, phase: "queued", item_count: 0, error: null },
      result: null,
    });
    try {
      const submission = await this.#app.vaultExport(request);
      if (this.#stale(run)) return;
      if (submission.status === "cancelled") {
        this.#run = null;
        this.#update({ job: null });
        return;
      }
      run.jobId = submission.job_id;
      if (run.cancelling) {
        run.cancelling = false;
        await this.cancel();
      }
      await this.#follow(run, submission.job_id);
    } catch (reason) {
      if (this.#stale(run)) return;
      const error = asAppError(reason);
      run.unanswered = error.code === "op.timeout";
      const { job } = this.#live();
      if (job) this.#update({ job: { ...job, phase: "failed", error } });
    }
  }

  // Hỏi tiến độ theo `[goi] chu_ky_hoi_tien_do` tới khi việc kết thúc, kể cả khi màn đã đóng. Lượt hỏi lỗi không
  // nói gì về việc: bận thì hỏi lại, còn lại thì dừng hỏi và để tác giả bấm «Kiểm tra lại».
  async #follow(run: Run, jobId: string): Promise<void> {
    let busyReads = 0;
    while (!this.#stale(run)) {
      let status: VaultJobStatusRes;
      try {
        status = await this.#app.vaultJobStatus({ job_id: jobId });
        busyReads = 0;
      } catch (reason) {
        if (this.#stale(run)) return;
        const checkError = asAppError(reason);
        busyReads += 1;
        if (!readsAgain(checkError, busyReads)) {
          this.#patchJob({ checkError });
          return;
        }
        await this.#presence.pause();
        continue;
      }
      const { job } = this.#live();
      if (this.#stale(run) || job === null) return;
      const { phase, item_count, error } = status;
      const active = phase === "queued" || phase === "running";
      this.#patchJob({
        phase,
        item_count,
        error,
        cancelError: active ? job.cancelError : null,
      });
      if (phase === "done")
        this.#update({
          result: {
            directory: run.request.directory ?? "",
            count: item_count,
            ...receiptDetails(status.receipt),
            truncated: false,
          },
        });
      if (!active) return;
      await this.#presence.pause();
    }
  }
}

const sessions = new WeakMap<AppCommands, ExportSession>();

// Một phiên cho mỗi bộ lệnh, tức là một cho cả lần chạy app.
export function exportSession(app: AppCommands): ExportSession {
  let session = sessions.get(app);
  if (session === undefined) {
    session = new ExportSession(app);
    sessions.set(app, session);
  }
  return session;
}

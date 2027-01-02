// Việc xuất Markdown (phiếu P-B97) hoặc gói Truyện (phiếu P-A90) của kho đang mở, mỗi lúc một việc. Nằm ngoài thành
// phần vì rời màn thì việc vẫn chạy và quay lại phải thấy đúng thẻ đó; đổi kho thì bỏ hết và ngừng hỏi tiến độ.
import { createSubscriber } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import { newOpId } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import type { AppError } from "../../types/gen/AppError";
import type { StoryId } from "../../types/gen/StoryId";
import type { VaultExportReq } from "../../types/gen/VaultExportReq";
import type { VaultJobStatusRes } from "../../types/gen/VaultJobStatusRes";
import type { VaultPackageExportReq } from "../../types/gen/VaultPackageExportReq";
import { PARAMS } from "../../types/gen/params";
import {
  jobActive,
  readsAgain,
  type ExportForm,
  type ExportResult,
  type TransferJob,
} from "./transfer";

type Command = Omit<VaultExportReq, "op_id" | "replace_existing">;
type Request =
  | { readonly kind: "markdown"; readonly req: VaultExportReq }
  | { readonly kind: "package"; readonly req: VaultPackageExportReq };
type Changes = Partial<Pick<VaultExportReq, "op_id" | "replace_existing">>;

interface ExportState {
  readonly vault: string | null;
  readonly directory: string | null;
  readonly form: ExportForm | null;
  readonly job: TransferJob | null;
  readonly result: ExportResult | null;
  // «Mở thư mục» vừa không thành.
  readonly folderError: AppError | null;
}

interface Run {
  readonly request: Request;
  // Nơi lưu của việc: thư mục đã gửi, hoặc tệp gói mà hộp lưu của lõi trả về.
  target: string;
  jobId: string | null;
  // Tác giả đã đồng ý thay tệp ở `target`, ở hộp của app hay hộp lưu của Windows.
  replaces: boolean;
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
): Omit<ExportResult, "directory" | "count" | "truncated" | "job_id"> {
  const { file_name, leftover_files, archived_count, size_bytes } =
    receipt !== null && typeof receipt === "object" && !Array.isArray(receipt)
      ? receipt
      : {};
  return {
    files: typeof file_name === "string" ? [file_name] : [],
    leftovers: Array.isArray(leftover_files)
      ? leftover_files.filter((file) => typeof file === "string")
      : [],
    archived: typeof archived_count === "number" ? archived_count : 0,
    ...(typeof size_bytes === "number" ? { size_bytes } : {}),
  };
}

// Thư mục chứa tệp gói; gốc ổ giữ dấu gạch («D:\»).
function folderOf(path: string): string {
  const folder = path.replace(/[\\/][^\\/]*$/u, "");
  return folder.endsWith(":") ? `${folder}\\` : folder;
}

// Lượt mới của gói: để trống đường dẫn thì lõi mở hộp lưu.
function packageRequest(storyId: string): Request {
  const story_id = storyId as StoryId;
  return {
    kind: "package",
    req: { op_id: newOpId(), story_id, path: null, replace_existing: false },
  };
}

// Lượt gửi lại. Gói đã được lõi nhận thì gửi đúng tệp đã chọn kèm lời đồng ý thay, không mở lại hộp lưu và không hỏi
// lại (phiếu P-C50).
function resent({ request, target, replaces }: Run, changes: Changes): Request {
  return request.kind === "package"
    ? {
        kind: "package",
        req: {
          ...request.req,
          path: target || null,
          replace_existing: replaces,
          ...changes,
        },
      }
    : { kind: "markdown", req: { ...request.req, ...changes } };
}

export class ExportSession {
  readonly #app: AppCommands;
  #current: ExportState;
  #run: Run | null = null;
  #picking = false;
  // Lượt xuất gói mà lõi đã nhận và chưa biết kết cục. Đổi kho thì thẻ mất nhưng lõi vẫn ghi tiếp (phiếu P-C50).
  #packageJob: string | null = null;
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

  start(form: ExportForm, name: string, command: Command): void {
    if (jobActive(this.#live().job)) return;
    const req = { ...command, op_id: newOpId(), replace_existing: false };
    this.#update({ form });
    void this.#send(
      { kind: "markdown", req },
      t("studio.export.job_title", { title: name }),
    );
  }

  // Lõi mở hộp lưu tệp của Windows nên lượt gửi không kèm đường dẫn.
  startPackage(form: ExportForm, name: string): void {
    if (jobActive(this.#live().job)) return;
    this.#update({ form });
    void this.#send(
      packageRequest(form.story_id),
      t("transfer.package.job_title", { title: name }),
    );
  }

  // Nút chọn nơi khác của thẻ lỗi gói: mở lại hộp lưu tệp.
  chooseAgain(): void {
    const { form, job } = this.#live();
    if (this.#run?.request.kind !== "package" || form === null || job === null)
      return;
    if (!jobActive(job))
      void this.#send(packageRequest(form.story_id), job.title);
  }

  async showFolder(): Promise<void> {
    const { result } = this.#live();
    if (result?.job_id === undefined) return;
    this.#update({ folderError: null });
    try {
      await this.#app.vaultJobFolderShow({ job_id: result.job_id });
    } catch (reason) {
      if (this.#live().result === result)
        this.#update({ folderError: asAppError(reason) });
    }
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

  get hasPackage(): boolean {
    return this.#packageJob !== null;
  }

  // Cửa sổ sắp đóng: còn gói đang ghi dở hay không. Hỏi lõi vì việc của kho trước không còn ai theo dõi.
  async packageRunning(): Promise<boolean> {
    const jobId = this.#packageJob;
    if (jobId === null) return false;
    const running = await this.#app.vaultJobStatus({ job_id: jobId }).then(
      ({ phase }) => phase === "queued" || phase === "running",
      // Không hỏi được thì không giữ cửa sổ: tệp tạm được dọn ở lần mở sau.
      () => false,
    );
    if (!running && this.#packageJob === jobId) this.#packageJob = null;
    return running;
  }

  // Dừng lượt đang ghi rồi chờ lõi dọn xong tệp tạm.
  async stopPackage(): Promise<void> {
    const jobId = this.#packageJob;
    if (jobId === null) return;
    await this.#app
      .vaultJobCancel({ job_id: jobId, op_id: newOpId() })
      .catch(() => undefined);
    while (await this.packageRunning()) await this.#pause();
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
    if (this.#live().job === null) this.#update({ result: null });
  }

  #empty(): ExportState {
    return {
      vault: this.#app.vaultFolder(),
      directory: null,
      form: null,
      job: null,
      result: null,
      folderError: null,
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

  #resend(changes: Changes): void {
    const { job } = this.#live();
    const run = this.#run;
    if (run === null || job === null || jobActive(job)) return;
    void this.#send(resent(run, changes), job.title);
  }

  #stale(run: Run): boolean {
    this.#live();
    return this.#run !== run;
  }

  async #send(request: Request, title: string): Promise<void> {
    const run: Run = {
      request,
      target:
        (request.kind === "package"
          ? request.req.path
          : request.req.directory) ?? "",
      jobId: null,
      replaces: request.req.replace_existing,
      unanswered: false,
      cancelling: false,
    };
    this.#run = run;
    this.#update({
      job: {
        title,
        phase: "queued",
        item_count: 0,
        error: null,
        package: request.kind === "package",
      },
      result: null,
      folderError: null,
    });
    try {
      const submission =
        request.kind === "package"
          ? await this.#sendPackage(run, request.req)
          : await this.#app.vaultExport(request.req);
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

  // Nhớ tệp mà hộp lưu trả về, và việc đang ghi kể cả khi thẻ của nó đã mất.
  async #sendPackage(run: Run, req: VaultPackageExportReq) {
    const submission = await this.#app.vaultPackageExport(req);
    if (submission.status === "accepted") {
      run.target = submission.path;
      run.replaces = submission.replace_existing;
      this.#packageJob = submission.job_id;
    }
    return submission;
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
        await this.#pause();
        continue;
      }
      const { job } = this.#live();
      if (this.#stale(run) || job === null) return;
      const { phase, item_count, error } = status;
      const active = phase === "queued" || phase === "running";
      if (!active && this.#packageJob === jobId) this.#packageJob = null;
      this.#patchJob({
        phase,
        item_count,
        error,
        cancelError: active ? job.cancelError : null,
      });
      if (phase === "done")
        this.#update({
          result: {
            directory:
              run.request.kind === "package"
                ? folderOf(run.target)
                : run.target,
            count: item_count,
            job_id: jobId,
            ...receiptDetails(status.receipt),
            truncated: false,
          },
        });
      if (!active) return;
      await this.#pause();
    }
  }

  #pause(): Promise<void> {
    return new Promise((resolve) =>
      setTimeout(resolve, PARAMS.goi.chu_ky_hoi_tien_do),
    );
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

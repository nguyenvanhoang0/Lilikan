// Lượt nhập gói của kho đang mở (phiếu P-E28). Nằm ngoài thành phần như `ExportSession`: rời màn thì việc vẫn chạy và
// quay lại thấy đúng thẻ đó; đổi kho thì bỏ hết, kể cả gói đang xem trước.
import { createSubscriber } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import type { AppError } from "../../types/gen/AppError";
import type { OpId } from "../../types/gen/OpId";
import type { VaultImportSource } from "../../types/gen/VaultImportSource";
import type { VaultJobStatusRes } from "../../types/gen/VaultJobStatusRes";
import { foundPackage, importPreview, importResult } from "./import-source";
import { Presence } from "./presence";
import {
  jobActive,
  readsAgain,
  type FoundPackages,
  type ImportForm,
  type ImportPreview,
  type ImportRequest,
  type ImportResult,
  type TransferJob,
} from "./transfer";

interface ImportState {
  readonly vault: string | null;
  readonly checking: boolean;
  // Lỗi khi kiểm gói, chưa có việc nào.
  readonly error: AppError | null;
  // Thư mục vừa chọn không phải gói: các gói nhận ra bên trong.
  readonly found: FoundPackages | null;
  readonly preview: ImportPreview | null;
  readonly form: ImportForm | null;
  readonly job: TransferJob | null;
  readonly result: ImportResult | null;
}

interface Package {
  readonly path: string;
  readonly preview: ImportPreview;
}

interface Run {
  readonly opId: OpId;
  // Lõi gắn `op_id` với đúng gói và bộ lựa chọn này; khác đi thì phải là `op_id` mới.
  readonly key: string;
  readonly package: Package;
  readonly request: ImportRequest;
  jobId: string | null;
  cancelling: boolean;
}

function asAppError(reason: unknown): AppError {
  return isAppError(reason)
    ? reason
    : { code: "internal.bug", retry: false, detail: null, fields: null };
}

export class ImportSession {
  readonly #app: AppCommands;
  #current: ImportState;
  #package: Package | null = null;
  #run: Run | null = null;
  // Loại hộp chọn vừa dùng, để «Chọn tệp khác…» mở lại đúng loại đó.
  #source: VaultImportSource = "zip";
  // Lượt kiểm gói đang chờ; lượt khác hay đổi kho thì kết quả của nó bị bỏ.
  #check: symbol | null = null;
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

  get state(): ImportState {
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

  pick(source: VaultImportSource): void {
    this.#source = source;
    void this.#preview(null, source);
  }

  // Xem trước một gói trong danh sách vừa dò. Gói đó hỏng thì danh sách còn đó để chọn gói khác.
  choose(path: string): void {
    void this.#preview(path, "zip");
  }

  // Chọn gói khác thay gói đang xem; hủy hộp thì về bước đầu.
  pickAgain(): void {
    void this.#preview(null, this.#source);
  }

  // Kiểm lại đúng gói đang xem, không mở hộp chọn.
  recheck(): void {
    this.#live();
    if (this.#package) void this.#preview(this.#package.path, "zip");
  }

  start(request: ImportRequest, form: ImportForm): void {
    const { job } = this.#live();
    if (job?.checkError) {
      this.#checkAgain();
      return;
    }
    const picked = this.#package;
    if (jobActive(job) || picked === null) return;
    const key = JSON.stringify([
      picked.path,
      Object.entries(request.decisions).sort(([a], [b]) => (a < b ? -1 : 1)),
      request.allow_partial,
    ]);
    // Chạy lại sau khi hủy hay chưa có trả lời: cùng `op_id` để lõi làm tiếp phần còn lại.
    const opId = this.#run?.key === key ? this.#run.opId : newOpId();
    const run: Run = {
      opId,
      key,
      package: picked,
      request,
      jobId: null,
      cancelling: false,
    };
    this.#run = run;
    this.#presence.started();
    this.#update({
      form,
      result: null,
      job: {
        title: t("transfer.import.job_title", {
          file: picked.preview.file_name,
        }),
        phase: "queued",
        item_count: 0,
        error: null,
      },
    });
    void this.#send(run);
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
      run.cancelling = false;
      if (jobActive(this.#live().job))
        this.#patchJob({ cancelError: asAppError(reason) });
      return;
    }
    // Đang thôi hỏi tiến độ thì phải hỏi tiếp mới biết việc đã dừng.
    if (!this.#stale(run)) this.#checkAgain();
  }

  // Đóng thẻ; các lựa chọn và `op_id` ở lại để chạy tiếp.
  dismiss(): void {
    if (!jobActive(this.#live().job)) this.#update({ job: null });
  }

  // Về bước chọn gói.
  reset(): void {
    if (jobActive(this.#live().job)) return;
    this.#check = null;
    this.#package = null;
    this.#run = null;
    this.#current = this.#empty();
    this.#notify();
  }

  // Rời màn: việc dở thì giữ, còn kết quả đã xem thì không hiện lại.
  leave(): void {
    this.#presence.leave();
    const { job } = this.#live();
    if (job === null || job.phase === "done") this.reset();
    else this.#notify();
  }

  #empty(): ImportState {
    return {
      vault: this.#app.vaultFolder(),
      checking: false,
      error: null,
      found: null,
      preview: null,
      form: null,
      job: null,
      result: null,
    };
  }

  // Trạng thái của kho đang mở; kho khác thì trạng thái cũ bị bỏ ngay ở lần đọc đầu tiên.
  #live(): ImportState {
    if (this.#current.vault !== this.#app.vaultFolder()) {
      this.#check = null;
      this.#package = null;
      this.#run = null;
      this.#current = this.#empty();
    }
    return this.#current;
  }

  #update(changes: Partial<ImportState>): void {
    this.#current = { ...this.#live(), ...changes };
    if (changes.job && !jobActive(changes.job)) this.#presence.stopped();
    this.#notify();
  }

  #patchJob(changes: Partial<TransferJob>): void {
    const { job } = this.#live();
    if (job !== null) this.#update({ job: { ...job, ...changes } });
  }

  async #preview(
    path: string | null,
    source: VaultImportSource,
  ): Promise<void> {
    const { checking, job } = this.#live();
    if (checking || jobActive(job)) return;
    const found = path === null ? null : this.#current.found;
    this.reset();
    const check = Symbol("package check");
    this.#check = check;
    this.#update({ checking: true, found });
    const dropped = () => {
      this.#live();
      return this.#check !== check;
    };
    try {
      const res = await this.#app.vaultImportPreview({
        op_id: newOpId(),
        package_path: path,
        source,
      });
      if (dropped()) return;
      if (res.status === "cancelled") {
        this.#update({ checking: false });
        return;
      }
      if (res.status === "found") {
        const { packages, other_library } = res;
        this.#update({
          checking: false,
          found: { packages: packages.map(foundPackage), other_library },
        });
        return;
      }
      const preview = importPreview(res);
      this.#package = { path: res.package_path, preview };
      this.#update({ checking: false, preview });
    } catch (reason) {
      if (!dropped())
        this.#update({ checking: false, error: asAppError(reason) });
    }
  }

  // Hỏi tiếp tiến độ của đúng việc cũ, khi lượt hỏi trước đã dừng vì lỗi.
  #checkAgain(): void {
    const run = this.#run;
    if (!run?.jobId || !this.#live().job?.checkError) return;
    this.#patchJob({ checkError: null });
    void this.#follow(run, run.jobId);
  }

  #stale(run: Run): boolean {
    this.#live();
    return this.#run !== run;
  }

  async #send(run: Run): Promise<void> {
    try {
      const submission = await this.#app.vaultImport({
        op_id: run.opId,
        package_path: run.package.path,
        decisions: { ...run.request.decisions },
        allow_partial: run.request.allow_partial,
      });
      if (this.#stale(run)) return;
      if (submission.status === "cancelled") {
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
      if (!this.#stale(run))
        this.#patchJob({ phase: "failed", error: asAppError(reason) });
    }
  }

  // Hỏi tiến độ tới khi việc kết thúc, kể cả khi màn đã đóng. Lượt hỏi lỗi không nói gì về việc: bận thì hỏi lại, còn
  // lại thì dừng hỏi và để tác giả bấm «Kiểm tra lại».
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
      // Thẻ báo xong cùng lúc với kết quả, để số trên thẻ và trên khung là một.
      const result =
        status.phase === "done"
          ? await importResult(
              this.#app,
              run.package.preview,
              run.request,
              status.receipt,
            )
          : null;
      const { job } = this.#live();
      if (this.#stale(run) || job === null) return;
      const { phase, item_count, error } = status;
      const active = phase === "queued" || phase === "running";
      this.#update({
        result,
        job: {
          ...job,
          phase,
          item_count,
          error,
          cancelError: active ? job.cancelError : null,
        },
      });
      if (!active) return;
      await this.#presence.pause();
    }
  }
}

const sessions = new WeakMap<AppCommands, ImportSession>();

// Một phiên cho mỗi bộ lệnh, tức là một cho cả lần chạy app.
export function importSession(app: AppCommands): ImportSession {
  let session = sessions.get(app);
  if (session === undefined) {
    session = new ImportSession(app);
    sessions.set(app, session);
  }
  return session;
}

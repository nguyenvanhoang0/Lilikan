// Lượt nhập bản thảo của kho đang mở (phiếu P-F66): tệp đang xem trước, phần tác giả chỉnh và việc nền. Nằm ngoài thành
// phần như `ImportSession`: rời màn giữa chừng thì phần đã chỉnh và việc đang chạy còn đó; đổi kho thì bỏ hết.
import { createSubscriber } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { AppError } from "../../types/gen/AppError";
import type { FileImportDestination } from "../../types/gen/FileImportDestination";
import type { FileImportPreview } from "../../types/gen/FileImportPreview";
import type { FileImportSplit } from "../../types/gen/FileImportSplit";
import type { OpId } from "../../types/gen/OpId";
import type { StoryId } from "../../types/gen/StoryId";
import type { VaultFileImportReq } from "../../types/gen/VaultFileImportReq";
import type { VaultJobStatusRes } from "../../types/gen/VaultJobStatusRes";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
import { PARAMS } from "../../types/gen/params";
import {
  carriedEdits,
  edited,
  NO_EDITS,
  sameSplit,
  type ManuscriptEdits,
} from "./manuscript";
import {
  destinationOf,
  emptyTarget,
  STORY_END,
  type TargetForm,
} from "./manuscript-target";
import { jobActive, readsAgain, type TransferJob } from "./transfer";

interface ManuscriptState {
  readonly vault: string | null;
  // Đang mở hộp chọn tệp hoặc đang đọc tệp.
  readonly reading: boolean;
  // Lỗi của lượt đọc gần nhất; `preview` là bản của lượt đọc được trước đó.
  readonly error: AppError | null;
  // Các tệp của lượt đọc lỗi đó, để nói tệp nào hỏng; trống khi chưa biết.
  readonly errorPaths: readonly string[];
  readonly preview: FileImportPreview | null;
  // Cách tách đang chọn trên màn; khác `preview.split` khi lượt đọc chưa xong hoặc ô chữ còn trống.
  readonly split: FileImportSplit | null;
  readonly edits: ManuscriptEdits;
  readonly target: TargetForm;
  // Tệp đã đổi sau khi xem trước và danh sách vừa được đọc lại.
  readonly changed: boolean;
  readonly job: TransferJob | null;
}

// Phần màn tính từ các hàng đang hiện.
export interface ManuscriptOrder extends Pick<
  VaultFileImportReq,
  "edits" | "order" | "volume_titles"
> {
  readonly destination: FileImportDestination;
  readonly chapters: number;
  readonly drafts: number;
}

interface Run {
  readonly req: VaultFileImportReq;
  readonly order: ManuscriptOrder;
  jobId: string | null;
  cancelling: boolean;
}

interface Receipt {
  readonly story_id: StoryId;
  readonly first_chapter_id: string | null;
}

function asAppError(reason: unknown): AppError {
  return isAppError(reason)
    ? reason
    : { code: "internal.bug", retry: false, detail: null, fields: null };
}

function receiptOf(value: JsonValue | null): Receipt | null {
  return value !== null &&
    typeof value === "object" &&
    !Array.isArray(value) &&
    typeof value.story_id === "string"
    ? (value as unknown as Receipt)
    : null;
}

export class ManuscriptSession {
  readonly #app: AppCommands;
  #current: ManuscriptState;
  #run: Run | null = null;
  // Lựa chọn «Bỏ dòng trống» tác giả đã đổi; `null` là theo gợi ý.
  #dropBlank: boolean | null = null;
  // Lượt đọc đang chờ; lượt chọn tệp khác hay đổi kho thì kết quả của nó bị bỏ.
  #read: symbol | null = null;
  // Lựa chọn đổi trong lúc đang đọc: đọc thêm một lượt theo lựa chọn mới nhất.
  #readAgain = false;
  #shown = false;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  constructor(app: AppCommands) {
    this.#app = app;
    this.#current = this.#empty(null);
  }

  get state(): ManuscriptState {
    this.#subscribe();
    return this.#live();
  }

  // Mở màn. Trả `false` khi chưa có gì để hiện, tức là phải chọn tệp. Mở từ ⋯ của một Truyện thì Truyện đó là đích, kể
  // cả khi tệp đang xem dở.
  enter(storyId: StoryId | null): boolean {
    this.#shown = true;
    const { preview, reading, job, target } = this.#live();
    if (preview !== null || reading) {
      if (storyId !== null && storyId !== target.storyId && !jobActive(job))
        this.setTarget({ storyId, place: null });
      return true;
    }
    this.#update({ target: emptyTarget(storyId), error: null });
    return false;
  }

  // Rời màn: chưa chỉnh gì và không có việc dở thì lần sau chọn tệp lại từ đầu.
  leave(): void {
    this.#shown = false;
    const { job, edits } = this.#live();
    if (job === null && !edited(edits)) this.#reset();
  }

  // Mở hộp chọn tệp. Hủy hộp thì giữ bản đang xem và trả `false`.
  async pick(): Promise<boolean> {
    const before = this.#live();
    if (before.reading || jobActive(before.job)) return true;
    const read = Symbol("manuscript read");
    this.#read = read;
    this.#readAgain = false;
    this.#update({ reading: true, error: null });
    try {
      const res = await this.#app.vaultFileImportPreview({
        op_id: newOpId(),
        paths: null,
        split: null,
        drop_blank_paragraphs: null,
        skip_volumes: false,
        destination: this.#destination(),
      });
      if (this.#dropped(read)) return true;
      if (res.status === "cancelled") {
        this.#update({ reading: false });
        return this.#current.preview !== null;
      }
      // Tệp vừa chọn hỏng thì tệp đang xem, cùng phần đã chỉnh, vẫn còn đó.
      if (res.status === "refused") {
        this.#update({
          reading: false,
          error: res.error,
          errorPaths: res.paths,
        });
        return true;
      }
      this.#dropBlank = null;
      this.#run = null;
      this.#update({
        reading: false,
        preview: res,
        split: res.split,
        edits: NO_EDITS,
        target: emptyTarget(before.target.storyId),
        changed: false,
        job: null,
      });
      // Đích đổi trong lúc hộp chọn còn mở.
      if (this.#readAgain) void this.#refresh();
    } catch (reason) {
      if (!this.#dropped(read))
        this.#update({
          reading: false,
          error: asAppError(reason),
          errorPaths: [],
        });
    }
    return true;
  }

  setSplit(split: FileImportSplit): void {
    this.#update({ split });
    if (split.by === "line_prefix" && split.prefix.trim() === "") return;
    void this.#refresh();
  }

  setDropBlank(drop: boolean): void {
    this.#dropBlank = drop;
    void this.#refresh();
  }

  setTarget(change: Partial<TargetForm>): void {
    const { target } = this.#live();
    this.#update({ target: { ...target, ...change } });
    // Lõi báo tên đã có theo Truyện đích.
    if (change.storyId !== undefined && change.storyId !== target.storyId)
      void this.#refresh();
  }

  edit(edits: ManuscriptEdits): void {
    this.#update({ edits });
  }

  // Đọc lại các tệp đang xem, theo đúng lựa chọn trên màn.
  reread(): void {
    void this.#refresh();
  }

  start(order: ManuscriptOrder): void {
    const { job, preview } = this.#live();
    if (jobActive(job) || preview === null) return;
    const { chapters, drafts, ...sent } = order;
    const run: Run = {
      req: {
        // Lượt trước chưa có trả lời thì gửi lại đúng lượt đó (MHT-06).
        op_id: this.#unanswered(order) ?? newOpId(),
        files: preview.files,
        split: preview.split,
        drop_blank_paragraphs: preview.drop_blank_paragraphs,
        skip_volumes: false,
        ...sent,
      },
      order,
      jobId: null,
      cancelling: false,
    };
    this.#run = run;
    this.#update({
      changed: false,
      job: {
        title: t("transfer.manuscript.job_title"),
        phase: "queued",
        item_count: chapters + drafts,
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
    if (!this.#stale(run)) this.checkAgain();
  }

  // Hỏi tiếp tiến độ của đúng việc cũ, khi lượt hỏi trước đã dừng vì lỗi.
  checkAgain(): void {
    const run = this.#run;
    if (!run?.jobId || !this.#live().job?.checkError) return;
    this.#patchJob({ checkError: null });
    void this.#follow(run, run.jobId);
  }

  dismiss(): void {
    if (!jobActive(this.#live().job)) this.#update({ job: null });
  }

  #empty(storyId: StoryId | null): ManuscriptState {
    return {
      vault: this.#app.vaultFolder(),
      reading: false,
      error: null,
      errorPaths: [],
      preview: null,
      split: null,
      edits: NO_EDITS,
      target: emptyTarget(storyId),
      changed: false,
      job: null,
    };
  }

  #reset(): void {
    this.#read = null;
    this.#readAgain = false;
    this.#run = null;
    this.#dropBlank = null;
    this.#current = this.#empty(null);
    this.#notify();
  }

  // Trạng thái của kho đang mở; kho khác thì trạng thái cũ bị bỏ ngay ở lần đọc đầu tiên.
  #live(): ManuscriptState {
    if (this.#current.vault !== this.#app.vaultFolder()) {
      this.#read = null;
      this.#readAgain = false;
      this.#run = null;
      this.#dropBlank = null;
      this.#current = this.#empty(null);
    }
    return this.#current;
  }

  #update(changes: Partial<ManuscriptState>): void {
    this.#current = { ...this.#live(), ...changes };
    this.#notify();
  }

  #patchJob(changes: Partial<TransferJob>): void {
    const { job } = this.#live();
    if (job !== null) this.#update({ job: { ...job, ...changes } });
  }

  #dropped(read: symbol): boolean {
    this.#live();
    return this.#read !== read;
  }

  // Đích gửi kèm lượt xem trước chỉ để lõi đối chiếu các Chương của Truyện đó, nên chưa cần chỗ đặt, tên và số.
  #destination(): FileImportDestination {
    return destinationOf(this.#current.target, STORY_END, {
      title: "",
      language: null,
      first: null,
      quote: null,
    });
  }

  // Mỗi lúc một lượt đọc, và lượt cuối luôn theo lựa chọn mới nhất: gõ nhanh thì không chồng lượt, danh sách không lùi về
  // lựa chọn cũ.
  async #refresh(): Promise<void> {
    const { preview, reading } = this.#live();
    if (reading) {
      this.#readAgain = true;
      return;
    }
    if (preview === null) return;
    const read = Symbol("manuscript read");
    this.#read = read;
    this.#update({ reading: true });
    do {
      this.#readAgain = false;
      const before = this.#current;
      const blank =
        before.split?.by === "line_prefix" && before.split.prefix.trim() === "";
      try {
        const res = await this.#app.vaultFileImportPreview({
          op_id: newOpId(),
          paths: preview.files.map(({ path }) => path),
          split: blank ? preview.split : before.split,
          drop_blank_paragraphs: this.#dropBlank,
          skip_volumes: false,
          destination: this.#destination(),
        });
        if (this.#dropped(read)) return;
        const { preview: shown, edits } = this.#current;
        if (res.status === "ready" && shown !== null)
          this.#update({
            error: null,
            preview: res,
            edits: carriedEdits(shown, edits, res),
            changed:
              this.#current.changed ||
              res.files.some(
                ({ sha256 }, index) => sha256 !== shown.files[index]?.sha256,
              ),
          });
      } catch (reason) {
        if (this.#dropped(read)) return;
        this.#update({
          error: asAppError(reason),
          errorPaths: preview.files.map(({ path }) => path),
        });
      }
      // Tác giả có thể đổi lựa chọn trong lúc chờ; TypeScript không thấy phép gán đó.
    } while (this.#readAgain as boolean);
    this.#update({ reading: false });
  }

  #stale(run: Run): boolean {
    this.#live();
    return this.#run !== run;
  }

  #unanswered(order: ManuscriptOrder): OpId | null {
    const run = this.#run;
    const { job, preview } = this.#current;
    return run !== null &&
      run.jobId === null &&
      job?.error?.code === "op.timeout" &&
      JSON.stringify(run.order) === JSON.stringify(order) &&
      JSON.stringify(run.req.files) === JSON.stringify(preview?.files) &&
      preview !== null &&
      sameSplit(run.req.split, preview.split)
      ? run.req.op_id
      : null;
  }

  async #send(run: Run): Promise<void> {
    try {
      const submission = await this.#app.vaultFileImport(run.req);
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
      if (!this.#stale(run)) this.#fail(asAppError(reason));
    }
  }

  // Tệp đổi sau khi xem trước: đọc lại và giữ phần chỉnh còn áp được, thay vì chỉ báo lỗi.
  #fail(error: AppError): void {
    if (error.code === "conflict.stale") {
      this.#update({ job: null, changed: true });
      void this.#refresh();
    } else this.#patchJob({ phase: "failed", error });
  }

  // Hỏi tiến độ tới khi việc kết thúc, kể cả khi màn đã đóng, như `ImportSession`.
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
      if (this.#stale(run)) return;
      const { phase, error } = status;
      if (phase === "done") {
        this.#finish(run, receiptOf(status.receipt));
        return;
      }
      if (phase === "failed" && error !== null) {
        this.#fail(error);
        return;
      }
      const active = phase === "queued" || phase === "running";
      const cancelError = active ? this.#current.job?.cancelError : null;
      this.#patchJob({ phase, error, cancelError });
      if (!active) return;
      await this.#pause();
    }
  }

  // Xong: tới Truyện vừa nhận khi tác giả còn ở màn này; đã sang chỗ khác thì chỉ báo.
  #finish({ req, order }: Run, receipt: Receipt | null): void {
    const shown = this.#shown;
    this.#reset();
    const { chapters, drafts } = order;
    const last =
      receipt?.first_chapter_id == null
        ? undefined
        : () => void openLast(this.#app, receipt, chapters);
    showToast({
      message:
        chapters === 0
          ? t("transfer.manuscript.done_drafts", { drafts })
          : drafts === 0
            ? t("transfer.manuscript.done", { chapters })
            : t("transfer.manuscript.done_both", { chapters, drafts }),
      onview: last,
      viewLabel: t("transfer.manuscript.open_last"),
      onundo: () => void discard(this.#app, req.op_id, newOpId()),
      undoLabel: t("transfer.manuscript.discard"),
    });
    if (shown && receipt !== null)
      this.#app.navigate({ page: "story", storyId: receipt.story_id });
  }

  #pause(): Promise<void> {
    return new Promise((resolve) =>
      setTimeout(resolve, PARAMS.goi.chu_ky_hoi_tien_do),
    );
  }
}

// Chương cuối của lượt nhập: các Chương của lượt đứng liền nhau từ Chương đầu mà biên nhận nêu.
async function openLast(
  app: AppCommands,
  { story_id, first_chapter_id }: Receipt,
  count: number,
): Promise<void> {
  try {
    const [story, { chapters }] = await Promise.all([
      app.libStoryGet({ story_id }),
      app.libChapterList({
        story_id,
        context_id: null,
        scope: "story",
        volume_id: null,
      }),
    ]);
    const first = chapters.findIndex(
      ({ chapter_id }) => chapter_id === first_chapter_id,
    );
    const doc_id = first < 0 ? null : chapters[first + count - 1]?.doc_id;
    if (doc_id) {
      const target = { context_id: story.context_id, doc_id };
      app.navigate({ page: "studio", target });
      return;
    }
  } catch {
    // Đọc lỗi cũng như không còn Chương đó: báo rồi để tác giả tự mở ở trang Truyện.
  }
  showToast({ message: t("transfer.manuscript.open_last_failed") });
}

let discards = 0;
let notifyDiscard: () => void = () => undefined;
const subscribeDiscard = createSubscriber((update) => {
  notifyDiscard = update;
  return () => {
    notifyDiscard = () => undefined;
  };
});

// Tăng sau mỗi lượt bỏ; trang Truyện đang mở đọc lại theo số này.
export function manuscriptDiscards(): number {
  subscribeDiscard();
  return discards;
}

const DISCARD_REFUSED: Readonly<Record<string, string>> = {
  "conflict.state": "transfer.manuscript.discard_changed",
  "conflict.edit_rights": "transfer.manuscript.discard_editing",
  "notfound.archived": "transfer.manuscript.discard_gone",
};

// Gửi lại cùng `op_id` khi lượt trước lỗi (MHT-06).
async function discard(
  app: AppCommands,
  import_id: OpId,
  op_id: OpId,
): Promise<void> {
  try {
    await app.vaultFileImportDiscard({ op_id, import_id });
    showToast({
      message: t("transfer.manuscript.discarded"),
      onview: () =>
        app.navigate({
          page: "feature",
          id: "archive",
          params: new URLSearchParams(),
        }),
    });
  } catch (reason) {
    const { code } = asAppError(reason);
    const refused = DISCARD_REFUSED[code];
    showToast({
      message: t(refused ?? "transfer.manuscript.discard_failed"),
      // Lượt đã cất hết, hay bị từ chối vì đã sửa, thì gửi lại cũng vậy.
      ...(refused === undefined || code === "conflict.edit_rights"
        ? {
            onundo: () => void discard(app, import_id, op_id),
            undoLabel: t("transfer.manuscript.discard"),
          }
        : {}),
    });
  } finally {
    // Lượt báo lỗi có thể đã tới kho.
    discards += 1;
    notifyDiscard();
  }
}

const sessions = new WeakMap<AppCommands, ManuscriptSession>();

// Một phiên cho mỗi bộ lệnh, tức là một cho cả lần chạy app.
export function manuscriptSession(app: AppCommands): ManuscriptSession {
  let session = sessions.get(app);
  if (session === undefined) {
    session = new ManuscriptSession(app);
    sessions.set(app, session);
  }
  return session;
}

// Vòng tự lưu của Studio (phiếu P-B05, 17 §5.2). Ngưng gõ `[luu] tu_luu_lang` thì ghi; gõ liên tục vẫn ghi
// sau `[luu] tu_luu_toi_da`; đổi đích, lưu tay và đóng thì chốt ngay (`ghi_khi_doi_dich`).
// Mỗi đích một hàng đợi: lượt chưa có kết quả được gửi lại nguyên văn, cùng `op_id`, trước mọi lượt mới (MHT-06).
// Mỗi lượt chờ tối đa `[luu] cho_ket_qua_toi_da`; quá hạn coi như chưa có kết quả (Hợp đồng §2).
// Dấu thao tác (P-B14) đi theo nội dung chứa chúng: gom vào lượt lưu kế, chỉ báo khi lượt đó thành công với
// revision mới; lượt lỗi không gửi lại được trả dấu về phần chưa lưu; bỏ phần chưa lưu thì bỏ dấu.
import type { EditMark } from "../editor/activity-marks";
import { isAppError } from "../bridge/gen/commands";
import type { AppError } from "../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../types/gen/codes";
import type { DocTarget } from "../types/gen/DocTarget";
import type { EdDocSaveReq } from "../types/gen/EdDocSaveReq";
import type { EdDocSaveRes } from "../types/gen/EdDocSaveRes";
import type { OpId } from "../types/gen/OpId";
import { PARAMS } from "../types/gen/params";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";

const { cho_ket_qua_toi_da, gui_lai_toi_da, tu_luu_lang, tu_luu_toi_da } =
  PARAMS.luu;

export type SaveKind = EdDocSaveReq["save_kind"];
// Hợp đồng lỗi: từ chối bằng `AppError` như wrapper bridge `edDocSave` (lỗi IPC thành `internal.bug`).
export type SaveDoc = (req: EdDocSaveReq) => Promise<EdDocSaveRes>;

export interface AutosaveOptions {
  readonly target: DocTarget;
  readonly paneId: string;
  // Mốc làm việc lúc mở Doc; mỗi lần lưu xong thành `expected_rev` của lần kế.
  readonly revision: string;
  readonly save: SaveDoc;
  // Kết quả thành công đã được vòng lưu chấp nhận (phản hồi trùng cùng `op_id` đã bị loại), kèm yêu cầu của nó.
  readonly onSaved?: (revision: string, req: EdDocSaveReq) => void;
  // Dấu của nội dung vừa ghi bền, theo thứ tự: chỉ khi lượt lưu chứa chúng tạo revision mới (Hợp đồng §2).
  readonly onMarks?: (revision: string, marks: readonly EditMark[]) => void;
  readonly onError?: (error: AppError) => void;
}

// Lời từ chối ngoài hợp đồng `SaveDoc` coi như lỗi IPC: cùng ánh xạ `internal.bug` của bridge, để bên nối
// luôn nhận `AppError` khi vòng lưu dừng.
export function toAppError(error: unknown): AppError {
  if (isAppError(error)) return error;
  return {
    code: ERROR_CODE["internal.bug"],
    retry: ERROR_RETRY["internal.bug"],
    detail: error instanceof Error ? error.message : null,
    fields: null,
  };
}

// Lỗi chưa chắc là kết quả của lõi (IPC hỏng thành `internal.bug`) hoặc lỗi cho phép thử lại: gửi lại cùng lượt.
export function canResend(error: AppError): boolean {
  return error.retry || error.code === "internal.bug";
}

// Kết quả của lượt chờ quá hạn, để phân biệt với lỗi do lõi trả.
export const TIMED_OUT = Symbol("timed out");

// Chờ kết quả của một lượt tối đa `cho_ket_qua_toi_da`. Phản hồi muộn bị bỏ qua; lõi chống trùng theo `op_id`.
export function withDeadline<T>(
  attempt: Promise<T>,
): Promise<T | typeof TIMED_OUT> {
  let timer: ReturnType<typeof setTimeout> | null = null;
  const deadline = new Promise<typeof TIMED_OUT>((resolve) => {
    timer = setTimeout(() => {
      resolve(TIMED_OUT);
    }, cho_ket_qua_toi_da);
  });
  return Promise.race([attempt, deadline]).finally(() => {
    if (timer !== null) clearTimeout(timer);
  });
}

// Lượt quá hạn thành `op.timeout` (có thể thử lại); chọn mã này là câu hỏi B05-Q16.
function timeoutError(): AppError {
  return {
    code: ERROR_CODE["op.timeout"],
    retry: ERROR_RETRY["op.timeout"],
    detail: "ed_doc_save gave no result in time",
    fields: null,
  };
}

// Yêu cầu lưu đã gửi mà chưa có kết quả. Việc chờ kết quả gắn với yêu cầu, không với từng lượt gửi:
// thành công đầu tiên của bất kỳ lượt nào cùng `op_id` kết thúc yêu cầu (Hợp đồng §2).
interface PendingSave {
  readonly req: EdDocSaveReq;
  // Dấu của các giao dịch có trong nội dung của lượt này.
  readonly marks: readonly EditMark[];
  // Xong khi yêu cầu kết thúc: kết quả thành công, hoặc `null` khi vòng lưu bỏ yêu cầu. Mọi nhánh chờ
  // của các lượt gửi đều treo vào Promise này, nên được giải phóng cùng lúc yêu cầu kết thúc.
  readonly settled: Promise<EdDocSaveRes | null>;
  readonly settle: (res: EdDocSaveRes | null) => void;
}

function pendingSave(
  req: EdDocSaveReq,
  marks: readonly EditMark[],
): PendingSave {
  let settle: (res: EdDocSaveRes | null) => void = () => undefined;
  const settled = new Promise<EdDocSaveRes | null>((resolve) => {
    settle = resolve;
  });
  return { req, marks, settled, settle };
}

export class Autosave {
  readonly #options: AutosaveOptions;
  #revision: string;
  #dirty: JsonValue | null = null;
  // Dấu của phần chưa gửi lưu (`#dirty`), theo thứ tự.
  #dirtyMarks: EditMark[] = [];
  // Lượt đã gửi mà chưa nhận kết quả; giữ nguyên `op_id` và nội dung để gửi lại.
  #pending: PendingSave | null = null;
  // Số lần đã gửi lại lượt đang chờ.
  #resends = 0;
  #failed: AppError | null = null;
  // Lượt đã làm dừng vòng lưu, giữ để `retry` gửi lại đúng `op_id` của nó.
  #failedSave: PendingSave | null = null;
  #firstChangeAt: number | null = null;
  #idleTimer: ReturnType<typeof setTimeout> | null = null;
  #maxTimer: ReturnType<typeof setTimeout> | null = null;
  #chain: Promise<void> = Promise.resolve();

  constructor(options: AutosaveOptions) {
    this.#options = options;
    this.#revision = options.revision;
  }

  get revision(): string {
    return this.#revision;
  }

  // Có chữ chưa ghi bền (kể cả lượt đang chờ gửi lại).
  get hasUnsaved(): boolean {
    return this.#dirty !== null || this.#pending !== null;
  }

  // Editor báo nội dung đã chốt IME, kèm dấu của các giao dịch dẫn tới nội dung đó.
  change(content: JsonValue, marks: readonly EditMark[] = []): void {
    this.#dirty = content;
    this.#dirtyMarks.push(...marks);
    if (this.#failed !== null) return;
    if (this.#idleTimer !== null) clearTimeout(this.#idleTimer);
    this.#idleTimer = setTimeout(() => this.#autoFlush(), tu_luu_lang);
    if (this.#firstChangeAt === null) {
      this.#firstChangeAt = Date.now();
      this.#maxTimer = setTimeout(() => this.#autoFlush(), tu_luu_toi_da);
    }
  }

  // Chốt ngay và trả mốc làm việc sau cùng. Lỗi không gửi lại được làm dừng vòng lưu, chữ vẫn giữ trong bộ nhớ.
  flush(kind: SaveKind): Promise<string> {
    this.#clearTimers();
    const run = this.#chain.then(() => this.#drain(kind));
    this.#chain = run.catch(() => undefined);
    return run.then(() => this.#revision);
  }

  // Tác giả bấm Thử lại sau khi vòng lưu đã dừng (phiếu P-E26): gửi lại đúng lượt lỗi, cùng `op_id` vì lượt đó có thể
  // đã ghi mà mất phản hồi, rồi tới phần gõ thêm.
  retry(): Promise<string> {
    const failed = this.#failedSave;
    if (this.#failed !== null && failed !== null) {
      this.#failed = null;
      this.#failedSave = null;
      this.#pending = pendingSave(failed.req, failed.marks);
      if (this.#dirty === failed.req.content) this.#dirty = null;
      this.#dirtyMarks = this.#dirtyMarks.slice(failed.marks.length);
      // `#drain` cộng một khi gửi lại lượt đang chờ: lượt bấm này là lượt đầu.
      this.#resends = -1;
    }
    return this.flush("manual");
  }

  // Bỏ vòng lưu. Phần chưa gửi lưu không còn được ghi, nên dấu của nó cũng bỏ (17 §5.2 bất biến 2).
  dispose(): void {
    this.#clearTimers();
    this.#dirtyMarks = [];
  }

  #autoFlush(): void {
    this.flush("auto").catch(() => undefined);
  }

  #clearTimers(): void {
    if (this.#idleTimer !== null) clearTimeout(this.#idleTimer);
    if (this.#maxTimer !== null) clearTimeout(this.#maxTimer);
    this.#idleTimer = null;
    this.#maxTimer = null;
    this.#firstChangeAt = null;
  }

  async #drain(kind: SaveKind): Promise<void> {
    // eslint-disable-next-line @typescript-eslint/only-throw-error -- Giữ nguyên AppError của lượt lỗi cho bên gọi.
    if (this.#failed !== null) throw this.#failed;
    if (this.#pending !== null) {
      this.#resends += 1;
      await this.#send(this.#pending);
    }
    if (this.#dirty === null) return;
    const pending = pendingSave(
      {
        op_id: crypto.randomUUID() as OpId,
        context_id: this.#options.target.context_id,
        doc_id: this.#options.target.doc_id,
        pane_id: this.#options.paneId,
        expected_rev: this.#revision,
        save_kind: kind,
        content: this.#dirty,
      },
      this.#dirtyMarks,
    );
    this.#dirty = null;
    this.#dirtyMarks = [];
    this.#pending = pending;
    this.#resends = 0;
    await this.#send(pending);
  }

  async #send(pending: PendingSave): Promise<void> {
    for (;;) {
      let timedOut = false;
      try {
        const attempt = this.#options.save(pending.req);
        attempt.then(
          (res) => {
            this.#complete(pending, res);
          },
          () => undefined,
        );
        // Lỗi chỉ tính cho lượt đang chờ; thành công của mọi lượt đi qua `pending.settled`.
        const failure = attempt.then(() => pending.settled);
        const result = await withDeadline(
          Promise.race([pending.settled, failure]),
        );
        if (result === TIMED_OUT) {
          timedOut = true;
          // eslint-disable-next-line @typescript-eslint/only-throw-error -- Quá hạn đi chung nhánh lỗi với AppError.
          throw timeoutError();
        }
        return;
      } catch (rejection) {
        // Một lượt khác cùng `op_id` đã thành công trong lúc chờ: yêu cầu đã xong.
        if (this.#pending !== pending) return;
        const error = toAppError(rejection);
        if (canResend(error) && this.#resends < gui_lai_toi_da) {
          if (timedOut) {
            // Quá hạn: gửi lại ngay nguyên lượt, cùng `op_id`, tính vào `gui_lai_toi_da`.
            this.#resends += 1;
            continue;
          }
          // Lượt kế (nhịp tự lưu hoặc lượt chốt) gửi lại trước; yêu cầu vẫn chờ kết quả của mọi lượt.
          this.#idleTimer ??= setTimeout(() => this.#autoFlush(), tu_luu_lang);
        } else {
          // Hết lượt gửi lại hoặc lỗi không gửi lại được: dừng vòng lưu, giữ chữ, báo lỗi một lần.
          this.#pending = null;
          pending.settle(null);
          this.#dirty ??= pending.req.content;
          // Nội dung của lượt này quay về phần chưa lưu (hoặc nằm trong bản mới hơn): dấu đi theo, giữ thứ tự.
          this.#dirtyMarks = [...pending.marks, ...this.#dirtyMarks];
          this.#failed = error;
          this.#failedSave = pending;
          this.#options.onError?.(error);
        }
        // eslint-disable-next-line @typescript-eslint/only-throw-error -- Bên gọi `flush` nhận AppError như bridge.
        throw error;
      }
    }
  }

  // Kết quả thành công đầu tiên của yêu cầu đang chờ. Yêu cầu đã kết thúc (đã nhận, hoặc đã bỏ) thì bỏ qua.
  #complete(pending: PendingSave, res: EdDocSaveRes): void {
    if (this.#pending !== pending) return;
    this.#pending = null;
    pending.settle(res);
    this.#revision = res.revision_id;
    this.#options.onSaved?.(res.revision_id, pending.req);
    // Lưu không đổi revision (nội dung tương đương) không gửi dấu.
    if (
      pending.marks.length > 0 &&
      res.revision_id !== pending.req.expected_rev
    ) {
      this.#options.onMarks?.(res.revision_id, pending.marks);
    }
  }
}

// Vòng tự lưu của Studio (phiếu P-B05, 17 §5.2). Ngưng gõ `[luu] tu_luu_lang` thì ghi; gõ liên tục vẫn ghi
// sau `[luu] tu_luu_toi_da`; đổi đích, lưu tay và đóng thì chốt ngay (`ghi_khi_doi_dich`).
// Mỗi đích một hàng đợi: lượt chưa có kết quả được gửi lại nguyên văn, cùng `op_id`, trước mọi lượt mới (MHT-06).
// Mỗi lượt chờ tối đa `[luu] cho_ket_qua_toi_da`; quá hạn coi như chưa có kết quả (Hợp đồng §2).
// Lỗi cho phép thử lại không làm vòng lưu dừng (phiếu P-E93): lượt lỗi được hẹn gửi lại sau
// `[luu] thu_lai_khi_loi_dau`, mỗi lần lỗi tiếp gấp đôi tới `thu_lai_khi_loi_tran`, tới khi lưu được. Quá hạn thì gửi
// ngay `gui_lai_toi_da` lần rồi mới vào nhịp đó. Trong lúc ấy phần gõ thêm chỉ chờ, không kéo lượt kế về sớm.
// Dấu thao tác (P-B14) đi theo nội dung chứa chúng: gom vào lượt lưu kế, chỉ báo khi lượt đó thành công với
// revision mới; lượt lỗi không gửi lại được trả dấu về phần chưa lưu; bỏ phần chưa lưu thì bỏ dấu.
// Mốc cuối phiên (phiếu P-F44) chỉ dành cho bản do chính phiên này ghi ra. Phiên chưa ghi ra bản nào thì lượt chốt đi
// bằng `auto`: lõi so nội dung, nên gõ rồi hoàn tác hết không gắn mốc cho bản của phiên trước. Sau đó `markEnd` gắn mốc.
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

const {
  cho_ket_qua_toi_da,
  gui_lai_toi_da,
  thu_lai_khi_loi_dau,
  thu_lai_khi_loi_tran,
  tu_luu_lang,
  tu_luu_toi_da,
} = PARAMS.luu;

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
  // Chưa lưu được: từ lượt lỗi thứ hai liền nhau khi còn tự thử lại (một lần cho mỗi mã lỗi), hoặc ngay khi vòng lưu
  // dừng. Chi tiết ở `failure`.
  readonly onError?: (error: AppError) => void;
}

// Chuỗi lượt lưu lỗi liền nhau, tới khi lưu được.
export interface SaveFailure {
  // Giờ của lượt lỗi đầu tiên trong chuỗi.
  readonly since: number;
  // Còn tự thử lại; `false` là vòng lưu đã dừng, chờ tác giả.
  readonly retrying: boolean;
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
  // Số lần đã gửi lại nhanh lượt đang chờ (quá hạn, `internal.bug`).
  #resends = 0;
  // Số lần đã hẹn gửi lại theo nhịp thưa; khác 0 là đang trong nhịp đó.
  #paced = 0;
  // Hẹn riêng của lượt lỗi: chỉ lượt chốt, bấm Thử lại, lưu được hoặc bỏ phiên mới xóa.
  #retryTimer: ReturnType<typeof setTimeout> | null = null;
  // Số lượt lỗi liền nhau, giờ của lượt đầu và mã đã báo khi còn thử lại.
  #misses = 0;
  #failingSince = 0;
  #reported: string | null = null;
  #disposed = false;
  // Nội dung của bản sau cùng do phiên này ghi ra; `null` là phiên chưa ghi ra bản nào.
  #written: JsonValue | null = null;
  // Bản sau cùng đã có lượt `session_end`.
  #marked: string | null = null;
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

  // Chuỗi lỗi đang kéo dài; `null` khi lượt gần nhất không lỗi.
  get failure(): SaveFailure | null {
    return this.#misses === 0
      ? null
      : { since: this.#failingSince, retrying: this.#failed === null };
  }

  // Editor báo nội dung đã chốt IME, kèm dấu của các giao dịch dẫn tới nội dung đó.
  change(content: JsonValue, marks: readonly EditMark[] = []): void {
    this.#dirty = content;
    this.#dirtyMarks.push(...marks);
    // Đang trong nhịp thử lại: lượt lỗi đi trước, phần này theo sau nó.
    if (this.#failed !== null || this.#paced > 0) return;
    this.#scheduleAuto();
  }

  #scheduleAuto(): void {
    if (this.#idleTimer !== null) clearTimeout(this.#idleTimer);
    this.#idleTimer = setTimeout(() => this.#autoFlush(), tu_luu_lang);
    if (this.#firstChangeAt === null) {
      this.#firstChangeAt = Date.now();
      this.#maxTimer = setTimeout(() => this.#autoFlush(), tu_luu_toi_da);
    }
  }

  // Chốt ngay và trả mốc làm việc sau cùng, kể cả khi đang hẹn thử lại. Lỗi thì chữ vẫn giữ trong bộ nhớ: lỗi cho phép
  // thử lại có hẹn mới, lỗi khác làm dừng vòng lưu.
  flush(kind: SaveKind): Promise<string> {
    this.#clearTimers();
    const run = this.#chain.then(() => {
      // Bỏ hẹn khi tới lượt, không phải lúc gọi: lượt đứng trước có thể vừa lỗi và vừa hẹn.
      this.#cancelRetry();
      return this.#drain(kind);
    });
    this.#chain = run.catch(() => undefined);
    return run.then(() => this.#revision);
  }

  // Gắn mốc cuối phiên cho bản đã ghi bền, sau khi `flush("session_end")` xong. Chữ đã an toàn nên chỉ gửi một lượt, hết
  // hạn chờ hay lỗi thì bỏ: không báo «chưa lưu», không giữ tác giả lại.
  async markEnd(): Promise<void> {
    if (this.#written === null || this.#marked === this.#revision) return;
    this.#marked = this.#revision;
    try {
      await withDeadline(
        this.#options.save(this.#request("session_end", this.#written)),
      );
    } catch {
      // Phiên này có thể thiếu mốc; chữ không bị ảnh hưởng.
    }
  }

  #request(kind: SaveKind, content: JsonValue): EdDocSaveReq {
    return {
      op_id: crypto.randomUUID() as OpId,
      context_id: this.#options.target.context_id,
      doc_id: this.#options.target.doc_id,
      pane_id: this.#options.paneId,
      expected_rev: this.#revision,
      save_kind: kind,
      content,
    };
  }

  // Tác giả bấm Thử lại (phiếu P-E26). Đang hẹn thì gửi ngay; vòng lưu đã dừng thì gửi lại đúng lượt lỗi, cùng `op_id`
  // vì lượt đó có thể đã ghi mà mất phản hồi, rồi tới phần gõ thêm.
  retry(): Promise<string> {
    const failed = this.#failedSave;
    if (this.#failed !== null && failed !== null) {
      this.#failed = null;
      this.#failedSave = null;
      this.#pending = pendingSave(failed.req, failed.marks);
      if (this.#dirty === failed.req.content) this.#dirty = null;
      this.#dirtyMarks = this.#dirtyMarks.slice(failed.marks.length);
      this.#resends = 0;
      this.#paced = 0;
    }
    return this.flush("manual");
  }

  // Bỏ vòng lưu. Phần chưa gửi lưu không còn được ghi, nên dấu của nó cũng bỏ (17 §5.2 bất biến 2).
  dispose(): void {
    this.#disposed = true;
    this.#clearTimers();
    this.#cancelRetry();
    this.#dirtyMarks = [];
  }

  // Lượt tự lưu theo nhịp. Lượt đứng trước vừa lỗi và đã hẹn thì để hẹn đó gửi.
  #autoFlush(): void {
    this.#clearTimers();
    this.#chain = this.#chain
      .then(() => (this.#retryTimer === null ? this.#drain("auto") : undefined))
      .catch(() => undefined);
  }

  #planRetry(): void {
    if (this.#disposed) return;
    const wait = Math.min(
      thu_lai_khi_loi_dau * 2 ** this.#paced,
      thu_lai_khi_loi_tran,
    );
    this.#paced += 1;
    this.#resends = 0;
    this.#clearTimers();
    this.#retryTimer = setTimeout(() => {
      this.#retryTimer = null;
      this.#autoFlush();
    }, wait);
  }

  #cancelRetry(): void {
    if (this.#retryTimer !== null) clearTimeout(this.#retryTimer);
    this.#retryTimer = null;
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
    if (this.#pending !== null) await this.#send(this.#pending);
    if (this.#dirty === null) return;
    const sent =
      kind === "session_end" && this.#written === null ? "auto" : kind;
    const pending = pendingSave(
      this.#request(sent, this.#dirty),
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
        if (this.#misses === 0) this.#failingSince = Date.now();
        this.#misses += 1;
        if (error.retry) {
          this.#reportRetrying(error);
          if (
            timedOut &&
            !this.#disposed &&
            this.#paced === 0 &&
            this.#resends < gui_lai_toi_da
          ) {
            // Quá hạn: gửi lại ngay nguyên lượt, cùng `op_id`, tính vào `gui_lai_toi_da`. Đã bỏ phiên thì thôi.
            this.#resends += 1;
            continue;
          }
          // Yêu cầu vẫn chờ kết quả của mọi lượt đã gửi.
          this.#planRetry();
        } else if (canResend(error) && this.#resends < gui_lai_toi_da) {
          // Lượt kế (nhịp tự lưu hoặc lượt chốt) gửi lại trước; yêu cầu vẫn chờ kết quả của mọi lượt.
          this.#resends += 1;
          if (!this.#disposed)
            this.#idleTimer ??= setTimeout(
              () => this.#autoFlush(),
              tu_luu_lang,
            );
        } else {
          // Hết lượt gửi lại hoặc lỗi không gửi lại được: dừng vòng lưu, giữ chữ, báo lỗi một lần.
          this.#pending = null;
          pending.settle(null);
          this.#dirty ??= pending.req.content;
          // Nội dung của lượt này quay về phần chưa lưu (hoặc nằm trong bản mới hơn): dấu đi theo, giữ thứ tự.
          this.#dirtyMarks = [...pending.marks, ...this.#dirtyMarks];
          this.#failed = error;
          this.#failedSave = pending;
          this.#reported = null;
          this.#options.onError?.(error);
        }
        // eslint-disable-next-line @typescript-eslint/only-throw-error -- Bên gọi `flush` nhận AppError như bridge.
        throw error;
      }
    }
  }

  // Một lượt lỗi thoáng qua thì không báo; cùng mã thì không báo lại, để câu trên màn đứng yên.
  #reportRetrying(error: AppError): void {
    if (this.#misses < 2 || this.#reported === error.code) return;
    this.#reported = error.code;
    this.#options.onError?.(error);
  }

  // Kết quả thành công đầu tiên của yêu cầu đang chờ. Yêu cầu đã kết thúc (đã nhận, hoặc đã bỏ) thì bỏ qua.
  #complete(pending: PendingSave, res: EdDocSaveRes): void {
    if (this.#pending !== pending) return;
    this.#pending = null;
    pending.settle(res);
    this.#revision = res.revision_id;
    if (res.revision_id !== pending.req.expected_rev)
      this.#written = pending.req.content;
    if (pending.req.save_kind === "session_end") this.#marked = res.revision_id;
    this.#paced = 0;
    this.#misses = 0;
    this.#reported = null;
    // Kết quả tới muộn trong lúc đang nghỉ: bỏ hẹn, phần gõ thêm trở về nhịp tự lưu thường.
    if (this.#retryTimer !== null) {
      this.#cancelRetry();
      if (this.#dirty !== null) this.#scheduleAuto();
    }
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

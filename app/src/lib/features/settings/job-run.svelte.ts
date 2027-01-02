// Chạy một việc nền ở N1: gửi lệnh, giữ `op_id` khi chưa có kết quả, hỏi tiến độ. Tách từ `SettingsPage`
// để Cài đặt và màn Chưa mở kho cùng gọi (phiếu P-E71).
import { SvelteMap } from "svelte/reactivity";
import type {
  BackupJobStatus,
  JobSubmission,
} from "../../bridge/backup-commands";
import { newOpId } from "../../bridge/commands";
import { nextWorkOrder } from "../../shell/work-slot";
import type { AppError } from "../../types/gen/AppError";
import type { OpId } from "../../types/gen/OpId";
import { PARAMS } from "../../types/gen/params";
import { asAppError, unansweredSubmission } from "./backup-text";

export interface RestoreIntent {
  kind: "restore";
  directory: string;
  // Thư mục kho mới; bỏ trống thì lõi mở hộp chọn.
  folder: string | null;
  // Lấy cả Truyện, bản thảo sao lưu sau gói đã chọn (phiếu P-G72).
  includeLater: boolean;
}

export interface Job<Intent> {
  intent: Intent;
  jobId: string | null;
  status: BackupJobStatus;
}

interface Attempt<Intent> {
  intent: Intent;
  opId: OpId;
}

interface JobPace {
  // Thẻ đang thu gọn: hỏi thưa hơn.
  minimized: () => boolean;
  // Tác giả không nhìn thẻ: lỗi hỏi không được mở hộp, cứ hỏi tiếp theo nhịp (P-F42).
  quiet: () => boolean;
}

const SHOWN: JobPace = { minimized: () => false, quiet: () => false };

// Chừng này lượt hỏi liền lỗi thì mới nói là chưa đọc được.
const UNREAD_AFTER = 3;

export class JobRun<Intent> {
  job = $state.raw<Job<Intent> | null>(null);
  // Việc này bắt đầu thứ mấy, để ô ở góc dưới chọn giữa nhiều việc.
  order = $state(0);
  // Đang gửi lệnh, hoặc đang mở hộp chọn cho lượt sau.
  busy = $state(false);
  // Đã nhiều lượt liền không đọc được tiến độ; việc có thể vẫn đang chạy.
  unread = $state(false);
  #control: { ask: () => void; schedule: () => void } | null = null;
  // Mã việc còn chạy.
  readonly polling = $derived(
    this.job?.jobId &&
      (this.job.status.phase === "queued" ||
        this.job.status.phase === "running")
      ? this.job.jobId
      : null,
  );
  // Lượt gửi chưa có kết quả: gửi lại đúng yêu cầu cũ cùng `op_id` (MHT-06).
  readonly #unanswered = new SvelteMap<string, Attempt<Intent>>();

  attempt(key: string, request: Intent): Attempt<Intent> {
    return this.#unanswered.get(key) ?? { intent: request, opId: newOpId() };
  }

  // Trả lỗi của lượt gửi, hoặc trạng thái lõi đã nhận.
  async submit(
    key: string,
    attempt: Attempt<Intent>,
    send: (attempt: Attempt<Intent>) => Promise<JobSubmission>,
  ): Promise<JobSubmission["status"] | AppError> {
    const { intent } = attempt;
    this.busy = true;
    this.order = nextWorkOrder();
    try {
      const result = await send(attempt);
      this.#unanswered.delete(key);
      this.job =
        result.status === "cancelled"
          ? null
          : {
              intent,
              jobId: result.job_id,
              status: {
                phase: "queued",
                item_count: 0,
                receipt: null,
                error: null,
              },
            };
      return result.status;
    } catch (reason) {
      const error = asAppError(reason);
      if (unansweredSubmission(error)) this.#unanswered.set(key, attempt);
      else this.#unanswered.delete(key);
      this.job = {
        intent,
        jobId: null,
        status: { phase: "failed", item_count: 0, receipt: null, error },
      };
      return error;
    } finally {
      this.busy = false;
    }
  }

  // Hỏi tiến độ tới khi việc dừng. Gọi trong `$effect`; trả hàm ngừng hỏi.
  poll(
    jobId: string,
    read: (req: { job_id: string }) => Promise<BackupJobStatus>,
    onfinish: (job: Job<Intent>, status: BackupJobStatus) => void,
    // Lỗi đọc không kết luận việc đã hỏng: việc giữ nguyên, nơi gọi đọc lại việc cũ.
    onerror: (reason: unknown) => void,
    pace: JobPace = SHOWN,
  ): () => void {
    let stopped = false;
    let turn = 0;
    let failures = 0;
    let timeout: ReturnType<typeof globalThis.setTimeout> | undefined;
    const schedule = () => {
      globalThis.clearTimeout(timeout);
      // Cửa sổ thu nhỏ thì thôi hỏi; `onvisible` hỏi ngay một lượt khi trở lại.
      if (stopped || document.hidden) return;
      timeout = globalThis.setTimeout(
        () => void ask(),
        pace.minimized()
          ? PARAMS.goi.chu_ky_hoi_khi_thu_gon
          : PARAMS.goi.chu_ky_hoi_tien_do,
      );
    };
    const ask = async () => {
      globalThis.clearTimeout(timeout);
      const current = this.job;
      if (stopped || current?.jobId !== jobId) return;
      // Lượt hỏi sau thay lượt trước, kể cả khi lượt trước còn chờ trả lời.
      const own = ++turn;
      const stale = () => stopped || own !== turn || this.job?.jobId !== jobId;
      let status: BackupJobStatus;
      try {
        status = await read({ job_id: jobId });
      } catch (reason) {
        if (stale()) return;
        failures += 1;
        if (pace.quiet() || this.unread) {
          this.unread ||= failures >= UNREAD_AFTER;
          schedule();
        } else onerror(reason);
        return;
      }
      if (stale()) return;
      failures = 0;
      this.unread = false;
      this.job = { ...current, status };
      if (status.phase === "queued" || status.phase === "running") schedule();
      else onfinish(current, status);
    };
    const onvisible = () => {
      if (!document.hidden) void ask();
    };
    document.addEventListener("visibilitychange", onvisible);
    this.unread = false;
    this.#control = { ask: () => void ask(), schedule };
    void ask();
    return () => {
      stopped = true;
      this.#control = null;
      globalThis.clearTimeout(timeout);
      document.removeEventListener("visibilitychange", onvisible);
    };
  }

  // Hỏi ngay một lượt cho việc đang theo dõi.
  askNow(): void {
    this.#control?.ask();
  }

  // Thẻ vừa thu gọn: lượt kế theo nhịp mới.
  slowDown(): void {
    this.#control?.schedule();
  }
}

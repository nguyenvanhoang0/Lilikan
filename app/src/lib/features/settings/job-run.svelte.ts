// Chạy một việc nền ở N1: gửi lệnh, giữ `op_id` khi chưa có kết quả, hỏi tiến độ. Tách từ `SettingsPage`
// để Cài đặt và màn Chưa mở kho cùng gọi (phiếu P-E71).
import { SvelteMap } from "svelte/reactivity";
import type {
  BackupJobStatus,
  JobSubmission,
} from "../../bridge/backup-commands";
import { newOpId } from "../../bridge/commands";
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

export class JobRun<Intent> {
  job = $state.raw<Job<Intent> | null>(null);
  // Đang gửi lệnh, hoặc đang mở hộp chọn cho lượt sau.
  busy = $state(false);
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
  ): () => void {
    let stopped = false;
    let timeout: ReturnType<typeof globalThis.setTimeout> | undefined;
    const ask = async () => {
      const current = this.job;
      if (current?.jobId !== jobId) return;
      let status: BackupJobStatus;
      try {
        status = await read({ job_id: jobId });
      } catch (reason) {
        if (!stopped) onerror(reason);
        return;
      }
      if (stopped || this.job?.jobId !== jobId) return;
      this.job = { ...current, status };
      if (status.phase === "queued" || status.phase === "running") {
        timeout = globalThis.setTimeout(
          () => void ask(),
          PARAMS.goi.chu_ky_hoi_tien_do,
        );
      } else {
        onfinish(current, status);
      }
    };
    void ask();
    return () => {
      stopped = true;
      globalThis.clearTimeout(timeout);
    };
  }
}

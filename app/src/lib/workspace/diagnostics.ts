// Mốc đo từ giao diện qua `cfg_diag_mark` (phiếu P-B10, 17 §6.5 quyết định 05/12): HP-01 nhận ba mốc sẵn
// sàng, mỗi mốc một lần mỗi tiến trình; adapter cấp mốc khởi động và tính `ready_ms`. SD-02: luồng Viết tiếp
// ghép mốc trong bộ nhớ rồi gửi một mẫu hoàn chỉnh. Chẩn đoán không chặn luồng viết: lỗi gửi bị bỏ qua.
import { newOpId, type WritingCommands } from "../bridge/commands";
import type { ReadyMark } from "../types/gen/ReadyMark";
import type { ResumeResult } from "../types/gen/ResumeResult";

type DiagCommands = Pick<WritingCommands, "cfgDiagMark">;

const sentMarks = new Set<ReadyMark>();

export function markReady(commands: DiagCommands, mark: ReadyMark): void {
  if (sentMarks.has(mark)) return;
  sentMarks.add(mark);
  commands
    .cfgDiagMark({
      op_id: newOpId(),
      observation: { kind: "ready", mark },
    })
    .catch(() => undefined);
}

// Mẫu SD-02 đã có kết quả mà chưa gửi; đường đóng cửa sổ chốt chúng trước khi hủy cửa sổ (17 §5.2, bất biến 5).
const unsent = new Set<ResumeMeasure>();

// Gửi mọi mẫu đang chờ (chưa có hành động có ích thì `first_useful_ms` trống) và chờ kết quả.
export async function sendPendingMeasures(): Promise<void> {
  await Promise.all([...unsent].map((measure) => measure.send()));
}

// Một lượt Viết tiếp (SD-02). Mốc yêu cầu theo UTC, các mốc sau là thời lượng đơn điệu tính từ yêu cầu (MHT-04).
export class ResumeMeasure {
  readonly #commands: DiagCommands;
  readonly #entry: "automatic" | "manual";
  readonly #requestedUtcMs = Date.now();
  readonly #startedAt = performance.now();
  // Mỗi lượt một `op_id` riêng (CfgDiagMarkReq).
  readonly #opId = newOpId();
  #result: ResumeResult | null = null;
  #editableMs: number | null = null;
  #firstUsefulMs: number | null = null;
  #sent = false;

  constructor(commands: DiagCommands, entry: "automatic" | "manual") {
    this.#commands = commands;
    this.#entry = entry;
  }

  // Kết quả đối chiếu. Doc sửa được thì ghi `editable_ms` và chờ hành động có ích đầu; không thì gửi ngay.
  settle(result: ResumeResult, editable: boolean): void {
    if (this.#result !== null) return;
    this.#result = result;
    if (editable) {
      this.#editableMs = this.#elapsed();
      unsent.add(this);
    } else {
      void this.send();
    }
  }

  // Hành động có ích đầu: lần sửa đầu tiên sau khi Doc sửa được.
  useful(): void {
    if (this.#editableMs === null || this.#firstUsefulMs !== null) return;
    this.#firstUsefulMs = this.#elapsed();
    void this.send();
  }

  // Gửi mẫu đúng một lần; chưa có hành động có ích (rời Doc, đóng app) thì `first_useful_ms` trống.
  async send(): Promise<void> {
    if (this.#sent || this.#result === null) return;
    this.#sent = true;
    unsent.delete(this);
    await this.#commands
      .cfgDiagMark({
        op_id: this.#opId,
        observation: {
          kind: "resume",
          entry: this.#entry,
          requested_utc_ms: this.#requestedUtcMs,
          editable_ms: this.#editableMs,
          first_useful_ms: this.#firstUsefulMs,
          result: this.#result,
        },
      })
      .catch(() => undefined);
  }

  #elapsed(): number {
    return Math.round(performance.now() - this.#startedAt);
  }
}

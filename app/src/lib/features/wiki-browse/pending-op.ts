// Giữ `op_id` của lượt ghi chưa rõ kết quả để lần thử lại gửi đúng lượt đó (MHT-06). Chép từ `ideas/` vì `RG-06`
// cấm hai thư mục tính năng import nhau (phiếu P-E05).
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import type { OpId } from "../../types/gen/OpId";

export const isUncertain = (error: unknown): boolean =>
  !isAppError(error) ||
  error.code === "op.timeout" ||
  error.code === "internal.bug";

export class PendingOp {
  // Chỉ nhớ lượt cuối: việc khác chen vào thì gửi lại lượt cũ không còn đúng ý tác giả.
  #last?: { key: string; opId: OpId };

  reset(): void {
    this.#last = undefined;
  }

  async run<T>(key: string, send: (opId: OpId) => Promise<T>): Promise<T> {
    const op = this.#last?.key === key ? this.#last : { key, opId: newOpId() };
    this.#last = op;
    try {
      const result = await send(op.opId);
      if (this.#last === op) this.#last = undefined;
      return result;
    } catch (error) {
      if (!isUncertain(error) && this.#last === op) this.#last = undefined;
      throw error;
    }
  }
}

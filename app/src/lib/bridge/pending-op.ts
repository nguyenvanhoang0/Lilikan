// Giữ `op_id` của lượt ghi chưa rõ kết quả để lần thử lại gửi đúng lượt đó (MHT-06). Mọi màn dùng chung (phiếu P-E05,
// P-E31, P-C43).
import { newOpId } from "./commands";
import { answered } from "./deadline";
import { isAppError } from "./gen/commands";
import type { OpId } from "../types/gen/OpId";

// Sau lỗi này, yêu cầu có thể đã vào kho không. `before`: lượt trước của chính yêu cầu ấy đã mất phản hồi. Khi đó chỉ
// lỗi lõi trả sau khi đã đọc `op_id` và dữ liệu mới chứng minh nó chưa từng ghi; kho bận hay công cụ tắt thì lõi trả
// lời trước bước đó, nên không nói gì về lượt trước. Lượt đầu thì ngược lại: mọi lỗi có mã đều là chưa ghi, trừ hai
// lỗi lõi không biết mình đã làm tới đâu.
export function mayBeWritten(error: unknown, before: boolean): boolean {
  if (!isAppError(error)) return true;
  if (before) return !/^(input|notfound|conflict)\./.test(error.code);
  return error.code === "op.timeout" || error.code === "internal.bug";
}

export class PendingOp {
  // Chỉ nhớ lượt cuối: việc khác chen vào thì gửi lại lượt cũ không còn đúng ý tác giả.
  #last?: { key: string; opId: OpId };

  // Lượt cuối đã gửi mà chưa biết lõi có ghi hay không.
  get unsure(): boolean {
    return this.#last !== undefined;
  }

  reset(): void {
    this.#last = undefined;
  }

  // Lõi im lặng quá hạn chờ cũng là chưa rõ kết quả (P-F77): bên gọi không bị giữ lại, lần sau gửi lại đúng lượt đó.
  async run<T>(key: string, send: (opId: OpId) => Promise<T>): Promise<T> {
    const unsure = this.#last?.key === key ? this.#last : undefined;
    const op = unsure ?? { key, opId: newOpId() };
    this.#last = op;
    try {
      const result = await answered("pending write", send(op.opId));
      if (this.#last === op) this.#last = undefined;
      return result;
    } catch (error) {
      if (!mayBeWritten(error, unsure !== undefined) && this.#last === op)
        this.#last = undefined;
      throw error;
    }
  }
}

// Giữ `op_id` của lượt ghi chưa rõ kết quả để lần thử lại gửi đúng lượt đó (MHT-06). Dùng chung cho hai thư mục
// Wiki vì `RG-06` cấm chúng import nhau (phiếu P-E05, P-E31).
import { newOpId } from "./commands";
import { isAppError } from "./gen/commands";
import type { OpId } from "../types/gen/OpId";

const isUncertain = (error: unknown): boolean =>
  !isAppError(error) ||
  error.code === "op.timeout" ||
  error.code === "internal.bug";

// Lõi đã đọc dữ liệu rồi mới từ chối, nên câu trả lời này nói đúng cho cả lượt đầu. Kho bận hay công cụ tắt thì
// lõi trả lời trước khi xem `op_id`.
const isRefusal = (error: unknown): boolean =>
  isAppError(error) && /^(input|notfound|conflict)\./.test(error.code);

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

  async run<T>(key: string, send: (opId: OpId) => Promise<T>): Promise<T> {
    const unsure = this.#last?.key === key ? this.#last : undefined;
    const op = unsure ?? { key, opId: newOpId() };
    this.#last = op;
    try {
      const result = await send(op.opId);
      if (this.#last === op) this.#last = undefined;
      return result;
    } catch (error) {
      const known = unsure ? isRefusal(error) : !isUncertain(error);
      if (known && this.#last === op) this.#last = undefined;
      throw error;
    }
  }
}

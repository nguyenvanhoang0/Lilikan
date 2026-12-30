// Giữ `op_id` của lượt ghi chưa rõ kết quả để lần thử lại gửi đúng lượt đó (MHT-06, phiếu P-E06).
import { newOpId } from "../../bridge/commands";
import type { OpId } from "../../types/gen/OpId";
import { mayBeWritten } from "../../workspace/idea-writes";

interface Sent {
  readonly key: string;
  readonly opId: OpId;
  uncertain: boolean;
}

export class PendingOp {
  // Chỉ nhớ lượt cuối: việc khác chen vào thì gửi lại lượt cũ không còn đúng ý tác giả.
  #last?: Sent;

  reset(): void {
    this.#last = undefined;
  }

  async run<T>(key: string, send: (opId: OpId) => Promise<T>): Promise<T> {
    const last = this.#last;
    const op: Sent =
      last?.key === key ? last : { key, opId: newOpId(), uncertain: false };
    this.#last = op;
    try {
      const result = await send(op.opId);
      if (this.#last === op) this.#last = undefined;
      return result;
    } catch (error) {
      op.uncertain = mayBeWritten(error, op.uncertain);
      if (!op.uncertain && this.#last === op) this.#last = undefined;
      throw error;
    }
  }
}

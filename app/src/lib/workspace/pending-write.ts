// Lượt ghi của một hộp cho tới khi lõi trả lời rõ (phiếu P-F27, Phần 2; MHT-06). Chưa rõ kết quả mà nội dung đã đổi thì gửi
// lại đúng lượt cũ trước, rồi mới gửi nội dung mới thành một lượt sửa.
import { newOpId } from "../bridge/commands";
import type { OpId } from "../types/gen/OpId";
import { answered, mayBeWritten } from "./idea-writes";

export interface WriteSteps<C, R> {
  // Lượt đầu. `resent` cho biết lõi có thể đã ghi nó ở lần gửi trước.
  readonly first: (op: OpId, content: C, resent: boolean) => Promise<R>;
  // Sửa từ nội dung lõi đã ghi sang nội dung mới; trả kết quả gộp từ lượt đầu.
  readonly amend: (
    op: OpId,
    content: C,
    written: { readonly content: C; readonly result: R },
    resent: boolean,
  ) => Promise<R>;
}

const same = (a: unknown, b: unknown): boolean =>
  JSON.stringify(a) === JSON.stringify(b);

export class PendingWrite<C, R> {
  // Nội dung lõi đã xác nhận trong lần mở hộp này.
  #written?: { readonly content: C; readonly result: R };
  #unsure?: { readonly content: C; readonly op: OpId };

  async save(content: C, steps: WriteSteps<C, R>): Promise<R> {
    const unsure = this.#unsure;
    if (unsure) {
      try {
        await this.#send(unsure, steps, true);
      } catch (cause) {
        // Còn chưa rõ, hoặc chính nội dung này bị từ chối.
        if (this.#unsure || same(unsure.content, content)) throw cause;
      }
    }
    if (!this.#written || !same(this.#written.content, content))
      await this.#send({ content, op: newOpId() }, steps, false);
    const written = this.#written;
    if (!written) throw new Error("Write finished without a result");
    this.#written = undefined;
    return written.result;
  }

  async #send(
    turn: { readonly content: C; readonly op: OpId },
    { first, amend }: WriteSteps<C, R>,
    resent: boolean,
  ): Promise<void> {
    this.#unsure = turn;
    const { op, content } = turn;
    try {
      const result = await answered(
        "pending write",
        this.#written
          ? amend(op, content, this.#written, resent)
          : first(op, content, resent),
      );
      this.#written = { content, result };
      this.#unsure = undefined;
    } catch (cause) {
      if (!mayBeWritten(cause, resent)) this.#unsure = undefined;
      throw cause;
    }
  }
}

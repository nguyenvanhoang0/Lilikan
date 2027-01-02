// Ghi chú của các phiên đang xem (phiếu P-F49, ca 8). Sống cùng trang Hành trình viết, lâu hơn hàng phiên, để Hoàn tác
// còn chạy khi tác giả đã đổi kỳ.
import { SvelteMap } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import { PendingOp } from "../../bridge/pending-op";
import { t } from "../../i18n/translate";
import type { ToastRequest } from "../../shell/toast";
import type { JourNote } from "../../types/gen/JourNote";
import { writeProblem, type WriteProblem } from "./write-problem";

type Commands = Pick<
  AppCommands,
  "jourNoteList" | "jourNoteAdd" | "jourNoteEdit" | "jourNoteDelete"
>;

interface Host {
  // Câu có Hoàn tác, gỡ khi rời trang.
  readonly showUndo: (toast: ToastRequest) => void;
  // Lõi vừa báo Hành trình viết đang tắt.
  readonly onoff: () => void;
}

export class SessionNotes {
  readonly #commands: Commands;
  readonly #host: Host;
  readonly #notes = new SvelteMap<string, readonly JourNote[]>();
  readonly #unread = new SvelteMap<string, boolean>();

  constructor(commands: Commands, host: Host) {
    this.#commands = commands;
    this.#host = host;
  }

  of(session_id: string): readonly JourNote[] {
    return this.#notes.get(session_id) ?? [];
  }

  // Lượt đọc gần nhất của phiên bị lỗi.
  failed(session_id: string): boolean {
    return this.#unread.get(session_id) ?? false;
  }

  async load(session_id: string): Promise<void> {
    try {
      const { notes } = await this.#commands.jourNoteList({ session_id });
      this.#notes.set(session_id, notes);
      this.#unread.delete(session_id);
    } catch {
      this.#unread.set(session_id, true);
    }
  }

  // Một lần thêm: gửi lại cùng nội dung sau khi mất phản hồi vẫn là lượt đó.
  adder(session_id: string) {
    const pending = new PendingOp();
    return (body: string) =>
      this.#write(session_id, () =>
        pending.run(body, (op_id) =>
          this.#commands.jourNoteAdd({ op_id, session_id, body }),
        ),
      );
  }

  edit(session_id: string, { note_no }: JourNote, body: string) {
    return this.#write(session_id, () =>
      this.#commands.jourNoteEdit({
        op_id: newOpId(),
        session_id,
        note_no,
        body,
      }),
    );
  }

  async remove(
    session_id: string,
    note: JourNote,
  ): Promise<WriteProblem | null> {
    const problem = await this.#write(session_id, () =>
      this.#commands
        .jourNoteDelete({ op_id: newOpId(), session_id, note_no: note.note_no })
        .catch((error: unknown) => {
          // Lượt trước đã xóa xong mà mất phản hồi.
          if (!isAppError(error) || error.code !== "notfound.object")
            throw error;
        }),
    );
    if (problem === null)
      this.#host.showUndo({
        message: t("journey.notes.deleted"),
        onundo: this.#restorer(session_id, note),
      });
    return problem;
  }

  // Thêm lại cùng nội dung và giờ tạo cũ; ghi chú nhận số mới nên có thể đứng cuối.
  #restorer(session_id: string, { body, created_utc_ms }: JourNote) {
    const pending = new PendingOp();
    const restore = async (): Promise<void> => {
      const problem = await this.#write(session_id, () =>
        pending.run(body, (op_id) =>
          this.#commands.jourNoteAdd({
            op_id,
            session_id,
            body,
            created_utc_ms,
          }),
        ),
      );
      if (problem !== null)
        this.#host.showUndo({
          message: t("journey.notes.restore_failed", {
            reason: problem.message,
          }),
          onundo: () => void restore(),
        });
    };
    return () => void restore();
  }

  async #write(
    session_id: string,
    send: () => Promise<unknown>,
  ): Promise<WriteProblem | null> {
    try {
      await send();
    } catch (error) {
      if (isAppError(error) && error.code === "module.off") this.#host.onoff();
      return writeProblem(error);
    }
    await this.load(session_id);
    return null;
  }
}

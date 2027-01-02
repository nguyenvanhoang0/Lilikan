// Ghi bố cục Soạn thảo theo nhịp, mỗi lúc một lượt (phiếu P-E68). Lỗi ghi không báo và không chặn việc nào: lần đổi
// sau, hoặc lúc đóng app, ghi lại.
import { newOpId, type WritingCommands } from "../bridge/commands";
import { PARAMS } from "../types/gen/params";
import { TIMED_OUT, withDeadline } from "../bridge/deadline";

type LayoutCommands = Pick<WritingCommands, "edLayoutSet">;

export class LayoutKeeper {
  readonly #commands: LayoutCommands;
  // Kho nhận lượt ghi; `null` là không ghi: chưa mở kho, kho không có mã, hoặc bố cục đã lưu là của bản app mới hơn.
  #vaultId: string | null = null;
  // Dựng chuỗi lúc ghi, không phải mỗi lần đổi.
  #pending: (() => string) | null = null;
  #saved: string | null = null;
  #timer: ReturnType<typeof setTimeout> | null = null;
  #writing: Promise<void> | null = null;

  constructor(commands: LayoutCommands) {
    this.#commands = commands;
  }

  // Kho vừa mở và bố cục đang có của nó. Phần chờ ghi của kho trước bị bỏ: nơi dùng gọi `flush` trước khi đổi kho.
  follow(vaultId: string | null, saved: string | null): void {
    this.#stopTimer();
    this.#pending = null;
    this.#vaultId = vaultId;
    this.#saved = saved;
  }

  changed(layout: () => string): void {
    if (this.#vaultId === null) return;
    this.#pending = layout;
    this.#stopTimer();
    this.#timer = setTimeout(
      () => void this.#write(),
      PARAMS.luu.bo_cuc_gop_ghi,
    );
  }

  // Ghi nốt, chờ có hạn. Gọi khi đóng app và trước khi đổi kho.
  async flush(): Promise<void> {
    this.#stopTimer();
    await withDeadline(this.#write());
  }

  #stopTimer(): void {
    if (this.#timer !== null) clearTimeout(this.#timer);
    this.#timer = null;
  }

  async #write(): Promise<void> {
    // Lượt đang ghi xong sẽ lấy phần chờ mới nhất.
    this.#writing ??= this.#drain().finally(() => (this.#writing = null));
    await this.#writing;
  }

  async #drain(): Promise<void> {
    while (this.#pending !== null && this.#vaultId !== null) {
      const vaultId = this.#vaultId;
      const pending = this.#pending;
      const layout = pending();
      this.#pending = null;
      if (layout === this.#saved) continue;
      try {
        const sent = await withDeadline(
          this.#commands.edLayoutSet({
            op_id: newOpId(),
            vault_id: vaultId,
            layout,
          }),
        );
        if (sent === TIMED_OUT) throw new Error("Layout write timed out");
        if (this.#vaultId === vaultId) this.#saved = layout;
      } catch {
        // Giữ lại để `flush` hoặc lần đổi sau ghi, trừ khi đã có bản mới hơn hay đã đổi kho.
        if (this.#vaultId === vaultId) this.#pending ??= pending;
        return;
      }
    }
  }
}

// Hộp hỏi chung của mọi màn ngoài Soạn thảo khi còn phần chưa lưu: đóng cửa sổ (P-E60, bất biến 3), đổi màn, đổi kho
// (P-F25). Một hộp cho mọi lượt: lượt sau dùng lại hộp đang mở.
import { tick } from "svelte";
import {
  discardAskedSaves,
  hasPendingSaves,
  sendPendingSaves,
  sendSavesBeforeSwitch,
} from "../lib/workspace/pending-saves";
import {
  cancelWindowClose,
  discardScreensAndClose,
  isWindowClosing,
} from "../lib/workspace/writing-session";

export type LeavePurpose = "close" | "leave" | "switch";

export class UnsavedQuestion {
  // Hộp chỉ dựng từ lần hỏi đầu; sau đó giữ lại để khi đóng còn trả focus về ô đang gõ.
  needed = $state(false);
  open = $state(false);
  // Đếm lượt hỏi, để hộp đang mở biết có yêu cầu mới.
  requests = $state(0);
  purpose = $state<LeavePurpose>("close");

  readonly #destroyWindow: () => Promise<void>;
  // Lượt rời màn hay đổi kho đang chờ tác giả trả lời.
  #answer: Promise<boolean> | null = null;
  #resolve: ((drop: boolean) => void) | null = null;
  // Chỗ đang gõ lúc bắt đầu hỏi, để «Ở lại» trả focus về.
  #typing: Element | null = null;

  constructor(destroyWindow: () => Promise<void>) {
    this.#destroyWindow = destroyWindow;
  }

  // Chờ các màn đã đăng ký, hỏi khi cần. `true` là đi tiếp; nơi gọi gọi `finish` khi màn cũ đã gỡ.
  async settle(purpose: "leave" | "switch"): Promise<boolean> {
    if (!hasPendingSaves()) return true;
    const focused = globalThis.document.activeElement;
    const outcome = await (purpose === "switch"
      ? sendSavesBeforeSwitch()
      : sendPendingSaves());
    if (outcome !== "ask") return outcome === "done";
    // Cửa sổ vừa bắt đầu đóng: lượt đóng tự hỏi.
    if (isWindowClosing()) return false;
    // Đang hỏi cho một lượt khác (Lùi trong lúc Ctrl+N còn chờ): dùng chung câu trả lời.
    if (this.#answer === null) {
      this.purpose = purpose;
      this.#typing = focused;
      this.#answer = new Promise((resolve) => (this.#resolve = resolve));
      this.#show();
    }
    if (await this.#answer) {
      discardAskedSaves();
      return true;
    }
    await tick();
    if (!isWindowClosing()) this.#focusTyping();
    return false;
  }

  // Hộp còn mở tới khi màn cũ đã gỡ: đóng sớm thì focus về ô vừa bỏ, ô tên mất focus lại tự lưu.
  async finish(): Promise<void> {
    if (!this.open || this.purpose === "close") return;
    await tick();
    this.#hide();
  }

  // Lượt đóng cửa sổ cần hỏi. Đang hỏi rời màn thì lượt đó dừng, hộp đổi sang câu của lượt đóng.
  askToClose(): void {
    if (!this.open) this.#typing = globalThis.document.activeElement;
    this.purpose = "close";
    this.#reply(false);
    this.#show();
  }

  stay(): void {
    this.open = false;
    if (this.purpose !== "close") {
      this.#reply(false);
      return;
    }
    cancelWindowClose();
    // Soạn thảo mở lại vùng viết và tự nhận focus ở khung hình kế; đang gõ ở ô khác thì trả về ô đó sau nó.
    if (this.#typing?.matches("input, textarea"))
      globalThis.requestAnimationFrame(() => this.#focusTyping());
  }

  async drop(): Promise<void> {
    if (this.purpose !== "close") {
      this.#reply(true);
      return;
    }
    this.open = false;
    if (await discardScreensAndClose()) await this.#destroyWindow();
  }

  #show(): void {
    this.needed = this.open = true;
    this.requests += 1;
  }

  // Lượt đóng có thể vừa nhận hộp này trong lúc chờ.
  #hide(): void {
    if (this.purpose !== "close") this.open = false;
  }

  #reply(drop: boolean): void {
    const resolve = this.#resolve;
    this.#answer = this.#resolve = null;
    resolve?.(drop);
  }

  #focusTyping(): void {
    const typing = this.#typing;
    this.#typing = null;
    if (typing instanceof HTMLElement && typing.isConnected) typing.focus();
  }
}

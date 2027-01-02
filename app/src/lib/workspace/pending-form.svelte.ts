// Ô nhập tay không tự lưu, nối vào cổng lưu chung (phiếu P-F25). Chỉ đăng ký khi còn chữ khác lúc mở hoặc đang gửi, để
// ô chưa gõ gì không giữ màn lại.
import { tick } from "svelte";
import { withDeadline } from "../bridge/deadline";
import { registerPendingSave, type SaveOutcome } from "./pending-saves";

export interface PendingForm {
  // Đang mở và ghi được: kho chỉ đọc thì chữ gõ ra không có chỗ lưu.
  readonly open: () => boolean;
  readonly dirty: () => boolean;
  // Lượt gửi đang chờ lõi: chờ có kết quả rồi mới biết còn phải hỏi không.
  readonly sending?: () => boolean;
  // Đóng ô mà không ghi.
  readonly discard: () => void;
}

// Khoảng trắng hai đầu không tính là chữ, như lúc gửi.
export const retyped = (value: string, initial = ""): boolean =>
  value.trim() !== initial.trim();

// Gọi lúc dựng thành phần. Màn bị gỡ thì hàm chờ tự gỡ theo.
export function askAboutForm({
  open,
  dirty,
  sending = () => false,
  discard,
}: PendingForm): void {
  const unsaved = $derived(open() && dirty());
  const busy = $derived(open() && sending());
  // Bản chép đọc được cả sau khi thành phần đã gỡ.
  let left = false;
  let waiting: (() => void)[] = [];

  function release(): void {
    for (const go of waiting) go();
    waiting = [];
  }

  async function drain(): Promise<SaveOutcome> {
    if (busy) {
      await withDeadline(new Promise<void>((go) => waiting.push(go)));
      // Nơi gửi hết bận trước rồi mới đóng hộp, cách nhau vài lượt chờ.
      await new Promise((go) => setTimeout(go));
      await tick();
    }
    return left ? "ask" : "done";
  }

  $effect(() => {
    left = unsaved;
    return () => {
      left = false;
    };
  });
  $effect(() => {
    if (!busy) return;
    return release;
  });
  $effect(() => {
    if (unsaved || busy) return registerPendingSave(drain, { discard });
  });
}

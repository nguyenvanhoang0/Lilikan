// Chỗ giữ thông báo ngắn duy nhất của app (phiếu P-B62); `App.svelte` vẽ nó bằng `Toast.svelte`.
import { createSubscriber } from "svelte/reactivity";

export interface ToastRequest {
  readonly message: string;
  readonly onundo?: () => void;
  // Lượt này hoàn tác được cả bằng Ctrl+Z ngoài vùng gõ; `structure-undo.ts` đặt (phiếu P-F74).
  readonly undoKey?: boolean;
  readonly onview?: () => void;
  // Nhãn đã dịch của nút xem; không có thì là «Xem trong Lưu trữ».
  readonly viewLabel?: string;
  // Chạy đúng một lần khi thông báo tự ẩn, bị đóng hoặc bị thông báo khác thay, luôn sau `onundo` và `onview`
  // (phiếu P-B73).
  readonly onclose?: () => void;
}

let current: ToastRequest | null = null;
let notify: () => void = () => undefined;

// Báo cho nơi vẽ đọc lại khi thông báo đổi.
const subscribe = createSubscriber((update) => {
  notify = update;
  return () => {
    notify = () => undefined;
  };
});

// `Toast` đóng trước rồi mới chạy việc của nút, nên `onclose` đợi hết lượt xử lý đó.
function closed(toast: ToastRequest): void {
  if (toast.onclose) queueMicrotask(toast.onclose);
}

// Thông báo mới thay thông báo cũ. Chép ra đối tượng mới để gọi lại cùng một yêu cầu vẫn tính lại thời gian. Trả
// về yêu cầu đã lưu để nơi gọi tự đóng bằng `dismissToast`.
export function showToast(request: ToastRequest): ToastRequest {
  const previous = current;
  const toast = { ...request };
  current = toast;
  notify();
  if (previous) closed(previous);
  return toast;
}

export function currentToast(): ToastRequest | null {
  subscribe();
  return current;
}

// Chỉ đóng đúng thông báo đã báo xong: Hoàn tác có thể đã đặt thông báo mới vào chỗ này.
export function dismissToast(toast: ToastRequest): void {
  if (current !== toast) return;
  current = null;
  notify();
  closed(toast);
}

// Chỗ giữ thông báo ngắn duy nhất của app (phiếu P-B62); `App.svelte` vẽ nó bằng `Toast.svelte`.
import { createSubscriber } from "svelte/reactivity";

export interface ToastRequest {
  readonly message: string;
  readonly onundo?: () => void;
  readonly onview?: () => void;
  // Nhãn đã dịch của nút xem; không có thì là «Xem trong Lưu trữ».
  readonly viewLabel?: string;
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

// Thông báo mới thay thông báo cũ. Chép ra đối tượng mới để gọi lại cùng một yêu cầu vẫn tính lại thời gian.
export function showToast(request: ToastRequest): void {
  current = { ...request };
  notify();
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
}

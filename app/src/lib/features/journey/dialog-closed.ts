import type { Action } from "svelte/action";

// Báo khi hộp bên trong đã đóng hẳn (phiếu P-B72, cùng cách với hộp của P-B73). `Dialog` trả focus về nơi mở trong lượt
// xử lý `close`; chờ hết lượt đó rồi mới báo, để thông báo có Hoàn tác nhớ đúng nơi mở.
export const dialogClosed: Action<HTMLElement, () => void> = (
  node,
  onclosed,
) => {
  let callback = onclosed;
  const onClose = () => globalThis.setTimeout(() => callback());
  node.addEventListener("close", onClose, true);
  return {
    update: (next) => (callback = next),
    destroy: () => node.removeEventListener("close", onClose, true),
  };
};

// Môi trường chạy của giao diện và trao đổi yêu cầu đóng với adapter Tauri (P-B10, P-B16).
import { isTauri } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

let closeRequestId: number | undefined;

export { isTauri };

// Rời trang (tải lại, đóng tab, cửa sổ bị hủy). Trả hàm gỡ đăng ký.
export function onPageHide(handler: () => void): () => void {
  window.addEventListener("pagehide", handler);
  return () => {
    window.removeEventListener("pagehide", handler);
  };
}

// Ngôn ngữ của trang giao diện (`<html lang>`).
export function pageLanguage(): string {
  return document.documentElement.lang;
}

// Báo nhận trước cổng kết phiên để adapter dừng đếm hạn đóng dự phòng. Nếu cổng từ chối,
// trả lượt đóng về adapter để yêu cầu sau có thể vào lại cổng (P-B10, P-B13).
export function onWindowCloseRequested(
  handler: () => Promise<boolean>,
): Promise<() => void> {
  async function closeRequested(id: number): Promise<void> {
    closeRequestId = id;
    const acknowledged = emit("lilikan://close-acknowledged", id).then(
      () => true,
      () => false,
    );
    const close = await handler().catch(() => false);
    if (!(await acknowledged)) return;
    if (close) {
      await emit("lilikan://close-finished", { id, discard: false });
    } else {
      await emit("lilikan://close-cancelled", id);
    }
  }
  return getCurrentWindow().listen<number>(
    "lilikan://close-requested",
    ({ payload }) => {
      void closeRequested(payload).catch(() => undefined);
    },
  );
}

// Adapter báo một lượt sao lưu vừa kết thúc (phiếu P-E94). Không kèm dữ liệu.
export function onBackupChanged(handler: () => void): Promise<() => void> {
  return getCurrentWindow().listen("lilikan://backup-changed", handler);
}

// Tác giả đã xác nhận bỏ phần chưa lưu. Adapter kiểm lượt đang đóng trước khi hủy cửa sổ.
export async function destroyWindow(): Promise<void> {
  if (closeRequestId !== undefined) {
    await emit("lilikan://close-finished", {
      id: closeRequestId,
      discard: true,
    });
  }
}

// Điều khiển cửa sổ cho dải khung riêng (P-B23, A19 mục 1). Đóng gọi `close()` nên adapter nhận CloseRequested
// như Alt+F4: cùng hạn "đã nhận" của P-B16 và cùng cổng kết phiên.
export const nativeWindow = {
  minimize: () => getCurrentWindow().minimize(),
  toggleMaximize: () => getCurrentWindow().toggleMaximize(),
  close: () => getCurrentWindow().close(),
  setTitle: (title: string) => getCurrentWindow().setTitle(title),
  // Báo trạng thái phóng to lúc đầu và sau mỗi lần đổi cỡ (Win+↑, kéo lên mép trên, nhấp đúp). Trả hàm gỡ.
  async watchMaximized(
    onChange: (maximized: boolean) => void,
  ): Promise<() => void> {
    const current = getCurrentWindow();
    const report = () => current.isMaximized().then(onChange, () => undefined);
    const unlisten = await current.onResized(() => void report());
    await report();
    return unlisten;
  },
};

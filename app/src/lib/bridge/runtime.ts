// Môi trường chạy của giao diện (phiếu P-B10): trong cửa sổ Tauri hay trên trình duyệt, và sự kiện đóng
// cửa sổ để chốt phần đang sửa trước khi thoát (quyền `core:window:allow-destroy`, P-B05).
import { isTauri } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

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
    const acknowledged = emit("lilikan://close-acknowledged", id).then(
      () => true,
      () => false,
    );
    const close = await handler().catch(() => false);
    if (!(await acknowledged)) return;
    if (close) {
      await destroyWindow();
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

// Hủy cửa sổ không qua sự kiện yêu cầu đóng (tác giả đã xác nhận đóng, quyền `core:window:allow-destroy`).
export function destroyWindow(): Promise<void> {
  return getCurrentWindow().destroy();
}

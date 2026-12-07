// Môi trường chạy của giao diện (phiếu P-B10): trong cửa sổ Tauri hay trên trình duyệt, và sự kiện đóng
// cửa sổ để chốt phần đang sửa trước khi thoát (quyền `core:window:allow-destroy`, P-B05).
import { isTauri } from "@tauri-apps/api/core";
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

// Yêu cầu đóng cửa sổ. Tauri chờ `handler` rồi hủy cửa sổ, trừ khi `handler` trả `false`: khi đó cửa sổ ở lại
// (lưu lỗi, 17 §5.2 bất biến kết phiên). Lỗi ngoài dự kiến của `handler` cũng giữ cửa sổ, để không mất chữ.
export function onWindowCloseRequested(
  handler: () => Promise<boolean>,
): Promise<() => void> {
  return getCurrentWindow().onCloseRequested(async (event) => {
    const close = await handler().catch(() => false);
    if (!close) event.preventDefault();
  });
}

// Hủy cửa sổ không qua sự kiện yêu cầu đóng (tác giả đã xác nhận đóng, quyền `core:window:allow-destroy`).
export function destroyWindow(): Promise<void> {
  return getCurrentWindow().destroy();
}

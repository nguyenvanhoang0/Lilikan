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

// Tauri chờ `handler` xong rồi mới hủy cửa sổ. Lỗi của `handler` không giữ cửa sổ lại: tác giả luôn đóng được.
export function onWindowCloseRequested(
  handler: () => Promise<void>,
): Promise<() => void> {
  return getCurrentWindow().onCloseRequested(() =>
    handler().catch(() => undefined),
  );
}

// Ba nút và tiêu đề của dải khung riêng (P-B23, A19 mục 1). Trong Tauri gọi cửa sổ thật; trên trình duyệt (dev,
// bộ thử) không có cửa sổ: Phóng to chỉ đổi trạng thái hiện của nút, Đóng đi thẳng vào cổng kết phiên như sự
// kiện CloseRequested, Ẩn không làm gì.
import { isTauri, nativeWindow } from "../lib/bridge/runtime";

export interface WindowFrame {
  minimize(): void;
  toggleMaximize(): void;
  close(): void;
  // Tiêu đề trang và tiêu đề cửa sổ trên thanh tác vụ, Alt+Tab, Narrator là cùng một chữ.
  setTitle(title: string): void;
  // Báo trạng thái phóng to lúc đầu và mỗi lần đổi. Trả hàm gỡ.
  watchMaximized(onChange: (maximized: boolean) => void): () => void;
  // Báo cửa sổ có focus hay không, lúc đầu và mỗi lần đổi. Trả hàm gỡ.
  watchFocus(onChange: (focused: boolean) => void): () => void;
}

// WebView mất focus khi cửa sổ mất focus, nên sự kiện của trang đủ cho cả Tauri lẫn trình duyệt.
function watchPageFocus(onChange: (focused: boolean) => void): () => void {
  const focus = () => onChange(true);
  const blur = () => onChange(false);
  window.addEventListener("focus", focus);
  window.addEventListener("blur", blur);
  onChange(document.hasFocus());
  return () => {
    window.removeEventListener("focus", focus);
    window.removeEventListener("blur", blur);
  };
}

export function windowFrame(requestClose: () => Promise<boolean>): WindowFrame {
  return isTauri() ? desktopFrame() : pageFrame(requestClose);
}

function desktopFrame(): WindowFrame {
  return {
    minimize: () => void nativeWindow.minimize().catch(() => undefined),
    toggleMaximize: () =>
      void nativeWindow.toggleMaximize().catch(() => undefined),
    close: () => void nativeWindow.close().catch(() => undefined),
    setTitle(title) {
      document.title = title;
      void nativeWindow.setTitle(title).catch(() => undefined);
    },
    watchMaximized(onChange) {
      let unlisten: (() => void) | undefined;
      let stopped = false;
      void nativeWindow.watchMaximized(onChange).then(
        (stop) => {
          if (stopped) stop();
          else unlisten = stop;
        },
        () => undefined,
      );
      return () => {
        stopped = true;
        unlisten?.();
      };
    },
    watchFocus: watchPageFocus,
  };
}

function pageFrame(requestClose: () => Promise<boolean>): WindowFrame {
  let maximized = false;
  const listeners = new Set<(maximized: boolean) => void>();
  return {
    minimize: () => undefined,
    toggleMaximize() {
      maximized = !maximized;
      for (const listener of listeners) listener(maximized);
    },
    close: () => void requestClose().catch(() => undefined),
    setTitle(title) {
      document.title = title;
    },
    watchMaximized(onChange) {
      listeners.add(onChange);
      onChange(maximized);
      return () => {
        listeners.delete(onChange);
      };
    },
    watchFocus: watchPageFocus,
  };
}

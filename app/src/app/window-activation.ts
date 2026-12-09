import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

export const WINDOW_ACTIVATION = "lilikan://window-activation";

// Trả lời trước khi chuyển focus. Cổng kết phiên tiếp tục lượt đang chờ.
export function listenForWindowActivation(): Promise<() => void> {
  return getCurrentWindow().listen<number>(WINDOW_ACTIVATION, ({ payload }) => {
    void emit("lilikan://window-activation-acknowledged", payload).catch(
      () => undefined,
    );
    window.dispatchEvent(new Event(WINDOW_ACTIVATION));
  });
}

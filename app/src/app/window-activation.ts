import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

export const WINDOW_ACTIVATION = "lilikan://window-activation";

// Trả lời trước khi chuyển focus. Cổng kết phiên tiếp tục lượt đang chờ.
export async function listenForWindowActivation(): Promise<() => void> {
  const unlisten = await getCurrentWindow().listen<number | null>(
    WINDOW_ACTIVATION,
    ({ payload }) => {
      if (payload !== null) {
        void emit("lilikan://window-activation-acknowledged", payload).catch(
          () => undefined,
        );
      }
      window.dispatchEvent(new Event(WINDOW_ACTIVATION));
    },
  );
  await emit("lilikan://window-activation-ready").catch(() => undefined);
  return unlisten;
}

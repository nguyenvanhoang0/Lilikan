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
  // Adapter gắn định danh khi dựng cửa sổ thay thế. Cửa sổ đầu tiên dùng 0.
  const { __LILIKAN_ACTIVATION_GENERATION__: generation = 0 } =
    globalThis as typeof globalThis & {
      __LILIKAN_ACTIVATION_GENERATION__?: number;
    };
  await emit("lilikan://window-activation-ready", generation).catch(
    () => undefined,
  );
  return unlisten;
}

// Hộp nhập không tự lưu (phiếu P-F25): còn chữ thì đăng ký ở cổng lưu chung, để đóng cửa sổ, đổi màn hay đổi kho đều hỏi.
import { withDeadline } from "./autosave";
import { registerPendingSave } from "./pending-saves";

export interface UnsavedEntry {
  // Hộp đang mở, ghi được, và khác giá trị đang có.
  readonly unsaved: () => boolean;
  // Lượt lưu của chính hộp đang chạy: chờ kết quả rồi mới xét.
  readonly busy?: () => boolean;
  // Đóng hộp và bỏ chữ.
  readonly discard: () => void;
}

// Gọi trong lúc dựng thành phần. Chỉ đăng ký khi có chữ, nên hộp trống không làm đổi màn phải chờ.
export function holdUnsaved({ unsaved, busy, discard }: UnsavedEntry): void {
  const held = $derived(unsaved());
  const saving = $derived(busy?.() ?? false);
  let waiting: (() => void)[] = [];

  function wake(): void {
    const ready = waiting;
    waiting = [];
    for (const go of ready) go();
  }

  $effect(() => {
    if (!saving) wake();
  });

  $effect(() => {
    if (!held) return;
    let released = false;
    const unregister = registerPendingSave(
      async () => {
        if (saving) {
          await withDeadline(new Promise<void>((done) => waiting.push(done)));
          // Nơi dùng thôi báo bận rồi mới đóng hộp, cách nhau vài microtask.
          await new Promise((done) => globalThis.setTimeout(done));
        }
        return released ? "done" : "ask";
      },
      { discard },
    );
    return () => {
      released = true;
      unregister();
      wake();
    };
  });
}

// Thông báo có Hoàn tác sau một lượt đổi cấu trúc (phiếu P-B79, P-E02).
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { MoveDone, UndoResult } from "./structure";

// `undone`: câu sau khi hoàn tác xong. `after`: đưa focus về chỗ vừa trả lại.
export function offerUndo(
  outcome: MoveDone,
  message: string,
  undone: (result: UndoResult) => string,
  after: () => Promise<void>,
): void {
  const undo = async () => {
    let result: UndoResult;
    try {
      result = await outcome.undo();
    } catch {
      showToast({
        message: t("structure.toast.undo_failed"),
        onundo: () => void undo(),
      });
      return;
    }
    if (result === "outdated") {
      showToast({ message: t("structure.toast.undo_outdated") });
      return;
    }
    showToast({ message: undone(result) });
    await after();
  };
  showToast({ message, onundo: () => void undo() });
}

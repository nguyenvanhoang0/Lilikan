// Thông báo có Hoàn tác sau một lượt đổi cấu trúc (phiếu P-B79, P-E02).
import { t } from "../../i18n/translate";
import { offerUndo, type TurnHome } from "../../shell/structure-undo";
import { showToast } from "../../shell/toast";
import type { MoveDone, UndoResult } from "./structure";

// `undone`: câu sau khi hoàn tác xong. `after`: đưa focus về chỗ vừa trả lại.
export function offerMoveUndo(
  home: TurnHome | null,
  outcome: MoveDone,
  message: string,
  undone: (result: UndoResult) => string,
  after: () => Promise<void>,
): void {
  offerUndo(home, { message }, async (again) => {
    let result: UndoResult;
    try {
      result = await outcome.undo();
    } catch {
      again({ message: t("structure.toast.undo_failed") });
      return;
    }
    if (result === "outdated") {
      showToast({ message: t("structure.toast.undo_outdated") });
      return;
    }
    showToast({ message: undone(result) });
    await after();
  });
}

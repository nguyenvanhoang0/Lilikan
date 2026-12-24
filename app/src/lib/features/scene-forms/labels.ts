// Chữ có tham số dùng ở nhiều màn của thư mục (phiếu P-B71).
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { Passage } from "./scenes";

export function passageLabel({ first, last }: Passage): string {
  return first === last
    ? t("scene_forms.passage.single", { first })
    : t("scene_forms.passage.range", { first, last });
}

// Báo việc vừa làm kèm Hoàn tác; hoàn tác xong báo lại bằng câu riêng.
export function toastUndo(
  message: string,
  undoneKey: string,
  undo: () => void,
): void {
  showToast({
    message,
    onundo: () => {
      undo();
      showToast({ message: t(undoneKey) });
    },
  });
}

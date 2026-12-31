// Tên hiện ra của một mục tác giả chưa đặt tên (phiếu P-E19).
import { t } from "../i18n/translate";

export function shownName(title: string): string {
  return title.trim() ? title : t("library.move.untitled");
}

// Chữ thay cho tên khi bản thảo chưa đặt tên (phiếu P-B59); danh sách, đầu Studio và ô ghi ý dùng chung (phiếu P-F45).
import { t } from "../i18n/translate";

// Nơi dùng in mờ.
export function draftStandIn(line: string): string {
  return line.trim() || t("studio.page.draft_untitled");
}

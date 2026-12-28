// Thông báo có Hoàn tác của Lưu trữ, dùng chung cho trang Quyển và trang Lưu trữ (phiếu P-B80). Xóa vĩnh viễn một mục
// thì thông báo của đúng mục đó phải đóng, dù nó do màn khác hiện.
import { dismissToast, showToast, type ToastRequest } from "../../shell/toast";

let shown: { toast: ToastRequest; ids: readonly string[] } | null = null;

export function showUndo(ids: readonly string[], request: ToastRequest): void {
  shown = { toast: showToast(request), ids };
}

export function dropUndo(ids: readonly string[]): void {
  if (!shown?.ids.some((id) => ids.includes(id))) return;
  dismissToast(shown.toast);
  shown = null;
}

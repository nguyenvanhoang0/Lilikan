// Khung của dòng đang có con trỏ, theo tọa độ cửa sổ (phiếu P-B69).
import type { EditorView } from "@tiptap/pm/view";
import type { Box } from "../../ui/overlay/placement";

export function caretLine(view: EditorView): Box {
  const { head } = view.state.selection;
  // Ở chỗ chữ tự xuống dòng, cùng một vị trí có thể vẽ ở cuối dòng trên hoặc đầu dòng dưới: lấy cả hai dòng.
  const before = view.coordsAtPos(head, -1);
  const after = view.coordsAtPos(head, 1);
  // `coordsAtPos` trả khung của chữ; dòng còn khoảng giãn chia đều trên dưới.
  const style = view.dom.ownerDocument.defaultView?.getComputedStyle(view.dom);
  const lineHeight = Number.parseFloat(style?.lineHeight ?? "") || 0;
  // Trình duyệt làm tròn nửa khoảng giãn, nên lấy dư để khe không hụt dưới mức của token.
  const leading = Math.max(
    0,
    Math.ceil((lineHeight - (after.bottom - after.top)) / 2),
  );
  const top = Math.min(before.top, after.top) - leading;
  const bottom = Math.max(before.bottom, after.bottom) + leading;
  return { top, left: after.left, width: 0, height: bottom - top };
}

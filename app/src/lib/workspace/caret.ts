// Vị trí con trỏ của điểm Viết tiếp (phiếu P-B10, Bàn giao P-A09): `{ paragraph_id, offset }`, với `offset`
// đếm theo đơn vị UTF-16 từ đầu đoạn, như N3 dò lại vị trí. Vị trí của ProseMirror trong một khối chữ cũng đếm
// theo độ dài chuỗi JavaScript (UTF-16) và dấu định dạng không chiếm vị trí, nên `parentOffset` là `offset`.
import type { Editor } from "@tiptap/core";
import { TextSelection } from "@tiptap/pm/state";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";

export type Caret = { paragraph_id: string; offset: number };

// Kết quả đặt lại con trỏ: đúng chỗ, đoạn còn nhưng `offset` bị kẹp vào độ dài đoạn, hoặc mất đoạn.
export type CaretPlacement = "exact" | "clamped" | "missing";

// Con trỏ hiện tại; chọn cả khối không phải chữ (dấu phân cảnh) thì không có vị trí để lưu.
export function caretOf(editor: Editor): Caret | null {
  const { $head } = editor.state.selection;
  const block = $head.parent;
  const id: unknown = block.attrs.id;
  if (!block.isTextblock || typeof id !== "string") return null;
  return { paragraph_id: id, offset: $head.parentOffset };
}

// Đọc `caret` của điểm Viết tiếp; giá trị không đúng dạng coi như không có vị trí.
export function asCaret(value: JsonValue | null): Caret | null {
  if (value === null || typeof value !== "object" || Array.isArray(value)) {
    return null;
  }
  const { paragraph_id: id, offset } = value;
  return typeof id === "string" &&
    typeof offset === "number" &&
    Number.isSafeInteger(offset) &&
    offset >= 0
    ? { paragraph_id: id, offset }
    : null;
}

// Đặt con trỏ về đoạn có `paragraph_id`, kẹp `offset` vào độ dài đoạn; không vào lịch sử hoàn tác.
export function placeCaret(editor: Editor, caret: Caret): CaretPlacement {
  let block: { pos: number; size: number } | null = null;
  editor.state.doc.descendants((node, pos) => {
    if (block !== null) return false;
    if (node.isTextblock && node.attrs.id === caret.paragraph_id) {
      block = { pos, size: node.content.size };
      return false;
    }
    return true;
  });
  const found = block as { pos: number; size: number } | null;
  if (found === null) return "missing";
  const offset = Math.min(caret.offset, found.size);
  const { state } = editor;
  editor.view.dispatch(
    state.tr
      .setSelection(TextSelection.create(state.doc, found.pos + 1 + offset))
      .scrollIntoView()
      .setMeta("addToHistory", false),
  );
  return offset === caret.offset ? "exact" : "clamped";
}

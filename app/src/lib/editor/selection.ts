// Vùng chọn của trình soạn cho thanh nổi, menu chuột phải và lệnh bọc ngoặc (phiếu P-F03).
import type { EditorState } from "@tiptap/pm/state";
import type { EditorView } from "@tiptap/pm/view";

export interface TextRange {
  readonly from: number;
  readonly to: number;
}

// Lệnh của mô-đun cắm vào thanh nổi và menu chuột phải (T2 §3: cả thanh tối đa 7 nút). Mô-đun không có ở phạm vi này
// thì không đưa lệnh vào, thay vì để nút mờ.
export interface SelectionCommand {
  readonly id: string;
  readonly label: string;
  // Hộp do lệnh mở đang hiện: thanh nổi đứng yên để hộp đóng còn trả focus về đúng nút.
  readonly holding: boolean;
  // `opener`: nơi nhận lại focus khi hộp của lệnh đóng.
  readonly run: (opener: HTMLElement) => void;
}

// Phần có chữ của vùng chọn, đã bỏ khoảng trắng hai đầu; `null` khi không có chữ nào.
export function selectedText({
  doc,
  selection,
}: EditorState): TextRange | null {
  let from: number | undefined;
  let to = 0;
  doc.nodesBetween(selection.from, selection.to, (node, pos) => {
    if (!node.isText) return true;
    const start = Math.max(selection.from, pos);
    const part = (node.text ?? "").slice(start - pos, selection.to - pos);
    const kept = part.trimEnd();
    if (kept.length === 0) return false;
    from ??= start + part.length - part.trimStart().length;
    to = start + kept.length;
    return false;
  });
  return from === undefined ? null : { from, to };
}

// Trình duyệt báo đổi vùng chọn trễ một nhịp. Lớp vừa mở lấy mất focus thì trình soạn bỏ qua lượt báo đó và giữ vùng
// chọn cũ, nên báo ngay trước khi mở.
export function settleSelection(page: Document): void {
  page.dispatchEvent(new Event("selectionchange"));
}

// Phím có thể đưa con trỏ về đầu bài.
const TO_START_KEYS = new Set(["Home", "PageUp", "ArrowUp", "ArrowLeft"]);

// Trong 200 ms sau khi nhận focus, ProseMirror coi con trỏ về đầu bài là do trình duyệt tự đặt và trả nó về chỗ cũ,
// nên phím Home bấm ngay lúc đó bị nuốt. Tác giả đã bấm phím thì không đoán vậy nữa. `input` không có trong kiểu công
// khai của thư viện.
export function trustCaretKey(view: EditorView, key: string): void {
  const { input } = view as EditorView & { input?: { lastFocus: number } };
  if (input && TO_START_KEYS.has(key)) input.lastFocus = 0;
}

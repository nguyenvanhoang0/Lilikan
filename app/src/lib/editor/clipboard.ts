// Cắt, Chép, Dán của menu chuột phải và thanh nổi (phiếu P-F03). Đi cùng đường với phím: sự kiện chép, cắt của trình
// soạn, và bộ dán của P-B25 (lọc mã nhúng, giữ định dạng).
import type { Editor } from "@tiptap/core";

// Trả `false` khi hệ thống không cho chép.
export function copySelection(editor: Editor, action: "copy" | "cut"): boolean {
  const { view } = editor;
  if (view.editable) view.focus();
  else {
    // Bấm vào menu làm trang mất vùng chọn, mà vùng viết khóa không nhận focus để tự dựng lại.
    const { anchor, head } = view.state.selection;
    const start = view.domAtPos(anchor);
    const end = view.domAtPos(head);
    view.dom.ownerDocument
      .getSelection()
      ?.setBaseAndExtent(start.node, start.offset, end.node, end.offset);
  }
  return view.dom.ownerDocument.execCommand(action);
}

async function readClipboard(): Promise<{ html: string; text: string }> {
  const items = await navigator.clipboard.read();
  const read = async (type: string) => {
    const item = items.find(({ types }) => types.includes(type));
    return item ? (await item.getType(type)).text() : "";
  };
  return { html: await read("text/html"), text: await read("text/plain") };
}

// Trả `false` khi hệ thống không cho đọc clipboard. Bài hay vùng chọn đổi trong lúc chờ thì bỏ lượt dán.
export async function pasteClipboard(editor: Editor): Promise<boolean> {
  const { view } = editor;
  view.focus();
  const { doc, selection } = view.state;
  let content: { html: string; text: string };
  try {
    content = await readClipboard();
  } catch {
    return false;
  }
  if (
    view.isDestroyed ||
    !view.editable ||
    view.composing ||
    view.state.doc !== doc ||
    !view.state.selection.eq(selection)
  )
    return true;
  if (content.html) view.pasteHTML(content.html);
  else if (content.text) view.pasteText(content.text);
  return true;
}

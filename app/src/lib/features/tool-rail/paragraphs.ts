// Theo dõi đoạn và chỗ gắn của trình soạn đang mở, cho bảng Ghi chú và dấu ở lề (phiếu P-G01).
import type { Editor } from "@tiptap/core";
import { TextSelection } from "@tiptap/pm/state";
import type { DocNoteBoundary } from "../../types/gen/DocNoteBoundary";
import { docParagraphs } from "../scene-forms/passage-editor";
import { placeAt } from "./live-notes";
import type { Note } from "./notes";

export interface NotesView {
  readonly paragraphIds: readonly string[];
  // Chữ đang bôi; `null` khi không bôi chữ nào.
  readonly selected: string | null;
  // Đoạn mà ghi chú mới gắn vào, hoặc đoạn đầu của vùng đang bôi.
  readonly paragraphId: string | undefined;
}

export const NO_VIEW: NotesView = {
  paragraphIds: [],
  selected: null,
  paragraphId: undefined,
};

export function readView(editor: Editor): NotesView {
  const { ids } = docParagraphs(editor);
  const place = placeAt(editor);
  const { from, to } = editor.state.selection;
  return {
    paragraphIds: ids,
    selected:
      place?.kind === "range"
        ? editor.state.doc.textBetween(from, to, " ", " ").trim()
        : null,
    paragraphId:
      place?.kind === "range"
        ? place.start.paragraph_id
        : place?.kind === "paragraph"
          ? place.paragraph_id
          : undefined,
  };
}

// Gọi `onview` lúc đầu và mỗi khi chữ hay vùng chọn đổi, gom trong một khung hình.
export function followView(
  editor: Editor,
  onview: (view: NotesView) => void,
): () => void {
  let waiting: number | null = null;
  const read = () => {
    waiting = null;
    if (!editor.isDestroyed) onview(readView(editor));
  };
  const later = () => {
    waiting ??= globalThis.requestAnimationFrame(read);
  };
  read();
  editor.on("transaction", later);
  return () => {
    editor.off("transaction", later);
    if (waiting !== null) globalThis.cancelAnimationFrame(waiting);
  };
}

// Vị trí trong trình soạn của một biên neo; biên vượt đoạn thì về cuối đoạn.
function positionOf(
  editor: Editor,
  { paragraph_id, offset }: DocNoteBoundary,
): number | undefined {
  let found: number | undefined;
  editor.state.doc.descendants((node, pos) => {
    if (found !== undefined) return false;
    if (!node.isTextblock || node.attrs.id !== paragraph_id) return true;
    const text = node.textBetween(0, node.content.size, "", " ");
    const before = Array.from(text).slice(0, offset).join("").length;
    found = pos + 1 + before;
    return false;
  });
  return found;
}

// Đặt con trỏ ở chỗ gắn và đưa đoạn đó vào giữa khung; chữ đã đổi thì về đầu đoạn. Khung chỉ đọc chỉ cuộn.
export function goToNote(editor: Editor, { anchor }: Note): void {
  if (!anchor) return;
  const { paragraph_id } = anchor.start;
  const offset = anchor.state === "attached" ? anchor.start.offset : 0;
  const position = positionOf(editor, { paragraph_id, offset });
  if (position === undefined) return;
  const { view, state } = editor;
  view.dispatch(
    state.tr
      .setSelection(TextSelection.create(state.doc, position))
      .setMeta("addToHistory", false),
  );
  if (editor.isEditable) view.focus();
  const block = view.nodeDOM(state.doc.resolve(position).before());
  if (block instanceof HTMLElement) block.scrollIntoView({ block: "center" });
}

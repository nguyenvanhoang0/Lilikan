// Vị trí theo đoạn của trình soạn, dùng chung cho cảnh và ghi chú (phiếu P-B71, P-G01).
import type { Editor } from "@tiptap/core";
import { scalarOffset } from "../text/unicode-offset";
import type { TlTextBoundary } from "../types/gen/TlTextBoundary";
import type { TextRange } from "./selection";

// Biên của neo: ID đoạn và số Unicode scalar từ đầu đoạn. `from`, `to` phải nằm trong đoạn có chữ.
export function textBoundaries(
  editor: Editor,
  { from, to }: TextRange,
): { start: TlTextBoundary; end: TlTextBoundary } | null {
  const { doc } = editor.state;
  const boundary = (position: number): TlTextBoundary | null => {
    const { parent, parentOffset } = doc.resolve(position);
    const id: unknown = parent.attrs.id;
    if (typeof id !== "string") return null;
    const text = parent.textBetween(0, parent.content.size, "", " ");
    return { paragraph_id: id, offset: scalarOffset(text, parentOffset) };
  };
  const start = boundary(from);
  const end = boundary(to);
  return start && end ? { start, end } : null;
}

// ID các đoạn và tiêu đề theo thứ tự trong bài, đếm cùng cách với lõi.
export function paragraphIds(editor: Editor): string[] {
  const ids: string[] = [];
  editor.state.doc.descendants((node) => {
    if (!node.isTextblock) return true;
    ids.push(String(node.attrs.id));
    return false;
  });
  return ids;
}

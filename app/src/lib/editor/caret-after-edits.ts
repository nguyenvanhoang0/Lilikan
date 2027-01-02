// Giữ con trỏ đúng chữ khi lõi vừa thay chữ trong đoạn (phiếu P-F21, ca 5).
import type { WikiChangedText } from "../types/gen/WikiChangedText";

type Place = { paragraph_id: string; offset: number };

// `offset` đếm theo đơn vị UTF-16 như trình soạn, còn vùng thay đếm theo Unicode scalar như lõi. `text` là chữ của đoạn
// trước khi thay. Con trỏ đứng trong chữ bị thay thì về cuối chữ mới.
export function caretAfterEdits<T extends Place>(
  caret: T,
  text: string,
  edits: readonly WikiChangedText[],
): T {
  const letters = Array.from(text);
  const length = (from: number, to: number) =>
    letters.slice(from, to).join("").length;
  let offset = caret.offset;
  for (const { paragraph_id, start, end, text: next } of edits) {
    if (paragraph_id !== caret.paragraph_id) continue;
    const from = length(0, start);
    const to = from + length(start, end);
    if (to <= caret.offset) offset += next.length - (to - from);
    else if (from < caret.offset) offset += from + next.length - caret.offset;
  }
  return { ...caret, offset };
}

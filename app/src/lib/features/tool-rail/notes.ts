// Mô hình ghi chú theo đoạn (phiếu P-B64). Ghi chú neo vào `paragraph_id` nên thêm, bớt đoạn khác không làm lệch.

export interface ParagraphNote {
  readonly id: string;
  readonly paragraphId: string;
  readonly text: string;
}

// Chữ sẽ lưu, hoặc `undefined` khi bỏ khoảng trắng hai đầu thì không còn gì.
export function noteText(draft: string): string | undefined {
  return draft.trim() || undefined;
}

export interface PlacedNote {
  readonly note: ParagraphNote;
  // Số thứ tự đoạn tính từ 1; `undefined` khi đoạn không còn trong Doc.
  readonly paragraph: number | undefined;
}

// Theo thứ tự đoạn trong Doc; cùng đoạn thì giữ thứ tự thêm; mất đoạn thì xuống cuối, không giấu đi.
export function placeNotes(
  notes: readonly ParagraphNote[],
  paragraphIds: readonly string[],
): PlacedNote[] {
  const numbers = new Map(paragraphIds.map((id, index) => [id, index + 1]));
  return notes
    .map((note) => ({ note, paragraph: numbers.get(note.paragraphId) }))
    .sort((a, b) => (a.paragraph ?? Infinity) - (b.paragraph ?? Infinity) || 0);
}

export function editNote(
  notes: readonly ParagraphNote[],
  id: string,
  text: string,
): ParagraphNote[] {
  return notes.map((note) => (note.id === id ? { ...note, text } : note));
}

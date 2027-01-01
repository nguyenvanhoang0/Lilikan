// Mô hình ghi chú của một Doc (phiếu P-B64, P-G01). Ghi chú neo vào `paragraph_id` nên thêm, bớt đoạn khác không làm lệch.
import type { DocNote } from "../../types/gen/DocNote";
import type { DocNoteBoundary } from "../../types/gen/DocNoteBoundary";
import type { DocNoteState } from "../../types/gen/DocNoteState";

export interface NoteAnchor {
  readonly id: string;
  // `changed`: đoạn còn mà chữ đã đổi; `lost`: cần gắn lại.
  readonly state: DocNoteState;
  readonly start: DocNoteBoundary;
  readonly end: DocNoteBoundary;
  // Chữ trong vùng đã bôi; `null` khi ghi chú gắn cả đoạn.
  readonly excerpt: string | null;
}

export interface Note {
  readonly id: string;
  readonly text: string;
  readonly done: boolean;
  // `null`: ghi chú cho cả bài.
  readonly anchor: NoteAnchor | null;
  readonly createdUtcMs: number;
  readonly updatedUtcMs: number;
}

export const noteOf = (row: DocNote): Note => ({
  id: row.note_id,
  text: row.body,
  done: row.done,
  anchor: row.anchor && {
    id: row.anchor.anchor_id,
    state: row.anchor.state,
    start: row.anchor.start,
    end: row.anchor.end,
    excerpt: row.anchor.excerpt,
  },
  createdUtcMs: row.created_utc_ms,
  updatedUtcMs: row.updated_utc_ms,
});

// Chữ sẽ lưu, hoặc `undefined` khi bỏ khoảng trắng hai đầu thì không còn gì.
export function noteText(draft: string): string | undefined {
  return draft.trim() || undefined;
}

// Đếm như lõi: theo Unicode scalar.
export const isTooLong = (text: string, limit: number): boolean =>
  text.length > limit && Array.from(text).length > limit;

export interface PlacedNote {
  readonly note: Note;
  // Số thứ tự đoạn tính từ 1; `undefined` khi ghi chú cho cả bài, hoặc mất đoạn.
  readonly paragraph: number | undefined;
  readonly state: "doc" | DocNoteState;
}

// Ghi chú cho cả bài đứng đầu, rồi theo thứ tự đoạn và chỗ trong đoạn; cùng chỗ thì giữ thứ tự thêm; mất đoạn thì xuống
// cuối, không giấu đi.
export function placeNotes(
  notes: readonly Note[],
  paragraphIds: readonly string[],
): PlacedNote[] {
  const numbers = new Map(paragraphIds.map((id, index) => [id, index + 1]));
  const placed = notes.map((note): PlacedNote => {
    const { anchor } = note;
    if (!anchor) return { note, paragraph: undefined, state: "doc" };
    const paragraph =
      anchor.state === "lost"
        ? undefined
        : numbers.get(anchor.start.paragraph_id);
    return {
      note,
      paragraph,
      state: paragraph === undefined ? "lost" : anchor.state,
    };
  });
  const rank = ({ paragraph, state }: PlacedNote) =>
    state === "doc" ? 0 : (paragraph ?? Infinity);
  const offset = ({ note }: PlacedNote) => note.anchor?.start.offset ?? 0;
  return placed.sort((a, b) =>
    rank(a) === rank(b) ? offset(a) - offset(b) : rank(a) - rank(b),
  );
}

export type NoteFilter = "all" | "open";

export interface NoteMark {
  readonly paragraphId: string;
  readonly count: number;
  // Ghi chú mở ra khi bấm dấu.
  readonly noteId: string;
}

// Dấu ở lề: mỗi đoạn còn ghi chú chưa xong có một dấu.
export function noteMarks(
  notes: readonly Note[],
  paragraphIds: readonly string[],
): NoteMark[] {
  const marks = new Map<string, NoteMark>();
  for (const { note, paragraph } of placeNotes(notes, paragraphIds)) {
    if (paragraph === undefined || note.done) continue;
    const paragraphId = paragraphIds[paragraph - 1];
    const known = marks.get(paragraphId);
    marks.set(paragraphId, {
      paragraphId,
      count: (known?.count ?? 0) + 1,
      noteId: known?.noteId ?? note.id,
    });
  }
  return [...marks.values()];
}

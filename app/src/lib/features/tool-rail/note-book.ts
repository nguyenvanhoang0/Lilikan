// Ghi chú của một Doc cùng chữ đang gõ dở (phiếu P-B64). Bảng và cửa sổ lớn là hai chỗ xem của cùng một sổ, nên
// chữ gõ dở nằm ở đây: mở cửa sổ lớn hay đóng cột rồi mở lại đều không mất.
import { createSubscriber } from "svelte/reactivity";
import { editNote, noteText, type ParagraphNote } from "./notes";

interface BookState {
  readonly notes: readonly ParagraphNote[];
  readonly draft: string;
  readonly editing: string | undefined;
  readonly editText: string;
}

export class NoteBook {
  #state: BookState;
  #added = 0;
  #notify: () => void = () => undefined;
  // Báo cho nơi vẽ đọc lại khi sổ đổi, cùng cách với `shell/toast.ts`.
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  constructor(notes: readonly ParagraphNote[]) {
    this.#state = { notes, draft: "", editing: undefined, editText: "" };
  }

  #read(): BookState {
    this.#subscribe();
    return this.#state;
  }

  #write(change: Partial<BookState>): void {
    this.#state = { ...this.#state, ...change };
    this.#notify();
  }

  get notes(): readonly ParagraphNote[] {
    return this.#read().notes;
  }

  get editing(): string | undefined {
    return this.#read().editing;
  }

  get draft(): string {
    return this.#read().draft;
  }

  set draft(draft: string) {
    this.#write({ draft });
  }

  get editText(): string {
    return this.#read().editText;
  }

  set editText(editText: string) {
    this.#write({ editText });
  }

  // Trả `false` khi không có chữ để lưu.
  add(paragraphId: string): boolean {
    const text = noteText(this.#state.draft);
    if (text === undefined) return false;
    this.#added += 1;
    const id = `added-${this.#added}`;
    const notes = [...this.#state.notes, { id, paragraphId, text }];
    this.#write({ notes, draft: "" });
    return true;
  }

  // Đang sửa dở ghi chú khác thì lưu lại trước; phần sửa rỗng không lưu được nên giữ chữ cũ.
  startEdit(note: ParagraphNote): void {
    if (this.#state.editing !== note.id) this.saveEdit();
    this.#write({ editing: note.id, editText: note.text });
  }

  saveEdit(): boolean {
    const { notes, editing, editText } = this.#state;
    const text = noteText(editText);
    if (text === undefined || editing === undefined) return false;
    this.#write({
      notes: editNote(notes, editing, text),
      editing: undefined,
    });
    return true;
  }

  cancelEdit(): void {
    this.#write({ editing: undefined });
  }
}

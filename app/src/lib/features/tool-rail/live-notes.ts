// Ghi chú trên kho thật (phiếu P-G01): mỗi Doc một sổ, nhớ theo phiên và theo kho. Sổ sống lâu hơn cột và khung viết, nên
// sang bài khác rồi quay lại thì chữ gõ dở còn nguyên.
import type { Editor } from "@tiptap/core";
import { createSubscriber } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { selectedText } from "../../editor/selection";
import type { DocNotePlace } from "../../types/gen/DocNotePlace";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { OpId } from "../../types/gen/OpId";
import { canResend, toAppError } from "../../workspace/autosave";
import { readSelection, textBoundaries } from "../scene-forms/passage-editor";
import { answered } from "../writing-checks/send";
import { NoteBook, type NoteStore } from "./note-book";
import { noteOf } from "./notes";

type Commands = Pick<
  AppCommands,
  | "edNoteList"
  | "edNoteAdd"
  | "edNoteUpdate"
  | "edNoteRemove"
  | "edNoteRestore"
  | "edNoteRelink"
>;

export const docKeyOf = ({ context_id, doc_id }: DocTarget): string =>
  JSON.stringify([context_id, doc_id]);

const op = (opId: string) => opId as OpId;

const storeOf = (commands: Commands, doc: DocTarget): NoteStore => ({
  newOpId,
  add: async (opId, body, { revisionId, place }) =>
    noteOf(
      (
        await answered(
          commands.edNoteAdd({
            op_id: op(opId),
            ...doc,
            revision_id: revisionId,
            place,
            body,
          }),
        )
      ).note,
    ),
  update: async (opId, note_id, { text, done }) =>
    noteOf(
      (
        await answered(
          commands.edNoteUpdate({
            op_id: op(opId),
            note_id,
            ...(text !== undefined && { body: text }),
            ...(done !== undefined && { done }),
          }),
        )
      ).note,
    ),
  remove: async (opId, note_id) => {
    await answered(commands.edNoteRemove({ op_id: op(opId), note_id }));
  },
  restore: async (opId, note) =>
    noteOf(
      (
        await answered(
          commands.edNoteRestore({
            op_id: op(opId),
            ...doc,
            note_id: note.id,
            anchor_id: note.anchor?.id ?? null,
            body: note.text,
            done: note.done,
            created_utc_ms: note.createdUtcMs,
            updated_utc_ms: note.updatedUtcMs,
          }),
        )
      ).note,
    ),
  relink: async (opId, note_id, { revisionId, place }) =>
    noteOf(
      (
        await answered(
          commands.edNoteRelink({
            op_id: op(opId),
            note_id,
            revision_id: revisionId,
            place,
          }),
        )
      ).note,
    ),
  canResend: (error) => canResend(toAppError(error)),
});

// Chữ đang bôi, bỏ khoảng trắng hai đầu; không bôi thì đoạn có con trỏ. `null`: con trỏ không ở trong chữ.
export function placeAt(editor: Editor): DocNotePlace | null {
  const { state } = editor;
  const info = readSelection(editor);
  const trimmed = selectedText(state);
  const range =
    info && trimmed && textBoundaries(editor, { ...info, ...trimmed });
  if (range) return { kind: "range", ...range };
  const { $head } = state.selection;
  const id: unknown = $head.parent.attrs.id;
  return $head.parent.isTextblock && typeof id === "string"
    ? { kind: "paragraph", paragraph_id: id }
    : null;
}

export class NoteShelf {
  readonly #commands: Commands;
  readonly #books = new Map<
    string,
    { readonly doc: DocTarget; readonly book: NoteBook }
  >();
  // Bài sắp rời khỏi Soạn thảo: «bỏ» chỉ bỏ chữ của các bài đó.
  #leaving: readonly string[] | null = null;
  #offered = false;
  #composing = 0;
  #wanted = false;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });
  // Soạn thảo đặt: đưa bảng Ghi chú ra.
  openPanel: () => void = () => undefined;

  constructor(commands: Commands) {
    this.#commands = commands;
  }

  book(doc: DocTarget): NoteBook {
    const key = docKeyOf(doc);
    let known = this.#books.get(key);
    if (!known) {
      known = { doc, book: new NoteBook(storeOf(this.#commands, doc)) };
      this.#books.set(key, known);
      // Chỉ báo sau lượt vẽ: sổ có thể được tạo ngay trong một `$derived`.
      queueMicrotask(() => this.#notify());
    }
    return known.book;
  }

  load(doc: DocTarget): Promise<void> {
    return this.book(doc).load(async () =>
      (await this.#commands.edNoteList({ ...doc })).notes.map(noteOf),
    );
  }

  // Ray đang có nút Ghi chú và kho ghi được: thanh nổi mới có lệnh.
  get offered(): boolean {
    this.#subscribe();
    return this.#offered;
  }

  set offered(offered: boolean) {
    if (this.#offered === offered) return;
    this.#offered = offered;
    this.#notify();
  }

  // Tăng mỗi lần xin đưa con trỏ vào ô ghi chú mới.
  get composing(): number {
    this.#subscribe();
    return this.#composing;
  }

  // Hai bản của bảng (cột và cửa sổ lớn) cùng thấy lời xin; chỉ một bản nhận.
  takeCompose(): boolean {
    const wanted = this.#wanted;
    this.#wanted = false;
    return wanted;
  }

  compose(): void {
    this.openPanel();
    this.#composing += 1;
    this.#wanted = true;
    this.#notify();
  }

  open(doc: DocTarget, noteId: string): void {
    this.openPanel();
    this.book(doc).show(noteId);
  }

  #entries(): readonly (readonly [string, NoteBook])[] {
    this.#subscribe();
    return [...this.#books].map(([key, { book }]) => [key, book] as const);
  }

  get dirtyDocs(): readonly string[] {
    return this.#entries()
      .filter(([, book]) => book.dirty)
      .map(([key]) => key);
  }

  get sending(): boolean {
    return this.#entries().some(([, book]) => book.sending);
  }

  // Chạy `ask` cho các bài sắp rời đi; tác giả chọn bỏ thì chữ của bài khác vẫn còn.
  async leave(
    docs: readonly string[],
    ask: () => Promise<boolean>,
  ): Promise<boolean> {
    this.#leaving = docs;
    try {
      return await ask();
    } finally {
      this.#leaving = null;
    }
  }

  discard(): void {
    for (const [key, book] of this.#entries())
      if (this.#leaving === null || this.#leaving.includes(key)) book.discard();
  }
}

const sessions = new WeakMap<
  AppCommands,
  { folder: string | null; shelf: NoteShelf }
>();

export function noteShelf(commands: AppCommands): NoteShelf {
  const folder = commands.vaultFolder();
  const known = sessions.get(commands);
  if (known?.folder === folder) return known.shelf;
  const shelf = new NoteShelf(commands);
  sessions.set(commands, { folder, shelf });
  return shelf;
}

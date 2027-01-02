// Ghi chú của một Doc cùng chữ đang gõ dở (phiếu P-B64, P-G01). Bảng và cửa sổ lớn là hai chỗ xem của cùng một sổ, nên
// chữ gõ dở nằm ở đây: mở cửa sổ lớn, đóng cột hay sang bài khác rồi quay lại đều không mất.
import { createSubscriber } from "svelte/reactivity";
import type { DocNotePlace } from "../../types/gen/DocNotePlace";
import { noteText, type Note, type NoteFilter } from "./notes";

// Chỗ gắn, tính trên đúng bản vừa lưu.
export interface NoteTarget {
  readonly revisionId: string;
  readonly place: DocNotePlace;
}

// Nơi ghi: kho thật, hoặc bộ nhớ của màn mẫu. Gửi lại một lượt thì dùng đúng `opId` cũ (MHT-06).
export interface NoteStore {
  readonly newOpId: () => string;
  readonly add: (
    opId: string,
    text: string,
    target: NoteTarget,
  ) => Promise<Note>;
  readonly update: (
    opId: string,
    id: string,
    change: { readonly text?: string; readonly done?: boolean },
  ) => Promise<Note>;
  readonly remove: (opId: string, id: string) => Promise<void>;
  readonly restore: (opId: string, note: Note) => Promise<Note>;
  readonly relink: (
    opId: string,
    id: string,
    target: NoteTarget,
  ) => Promise<Note>;
  // Lượt lỗi này có thể đã ghi xong, gửi lại được.
  readonly canResend: (error: unknown) => boolean;
}

export interface NoteFailure {
  readonly error: unknown;
  // Có thì `retry` gửi lại đúng lượt vừa hỏng. Lượt thêm không có: nút Thêm tự gửi lại.
  readonly resend: (() => Promise<void>) | null;
}

interface BookState {
  // `null`: chưa đọc xong lần nào.
  readonly notes: readonly Note[] | null;
  readonly readError: unknown;
  readonly filter: NoteFilter;
  readonly draft: string;
  readonly wholeDoc: boolean;
  readonly editing: string | undefined;
  readonly editText: string;
  readonly sending: number;
  readonly adding: boolean;
  readonly failure: NoteFailure | null;
  // Ghi chú cần cho thấy trong bảng, do dấu ở lề vừa bấm.
  readonly shown: string | undefined;
}

interface Addition {
  readonly opId: string;
  readonly text: string;
  readonly target: NoteTarget;
}

// Mốc không tính: lưu thêm mà chỗ gắn vẫn thế thì vẫn là lượt cũ.
const isSamePlace = (a: NoteTarget, b: NoteTarget): boolean =>
  JSON.stringify(a.place) === JSON.stringify(b.place);

export class NoteBook {
  readonly #store: NoteStore;
  #state: BookState;
  #queue: Promise<unknown> = Promise.resolve();
  #turn = 0;
  // Số lượt đã ghi xong, để lượt đọc biết danh sách vừa đọc còn mới không.
  #settled = 0;
  // Lượt thêm chưa rõ kết quả: lần bấm sau gửi lại đúng nó trước.
  #unsure: Addition | null = null;
  #notify: () => void = () => undefined;
  // Báo cho nơi vẽ đọc lại khi sổ đổi, cùng cách với `shell/toast.ts`.
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  constructor(store: NoteStore, notes: readonly Note[] | null = null) {
    this.#store = store;
    this.#state = {
      notes,
      readError: undefined,
      filter: "all",
      draft: "",
      wholeDoc: false,
      editing: undefined,
      editText: "",
      sending: 0,
      adding: false,
      failure: null,
      shown: undefined,
    };
  }

  #read(): BookState {
    this.#subscribe();
    return this.#state;
  }

  #write(change: Partial<BookState>): void {
    this.#state = { ...this.#state, ...change };
    this.#notify();
  }

  get notes(): readonly Note[] | null {
    return this.#read().notes;
  }

  get openCount(): number {
    return (this.#read().notes ?? []).filter(({ done }) => !done).length;
  }

  get readError(): unknown {
    return this.#read().readError;
  }

  get failure(): NoteFailure | null {
    return this.#read().failure;
  }

  get sending(): boolean {
    return this.#read().sending > 0;
  }

  get adding(): boolean {
    return this.#read().adding;
  }

  get shown(): string | undefined {
    return this.#read().shown;
  }

  // Mở bảng ở đúng dòng. Dòng đang bị lọc đi thì bỏ lọc.
  show(id: string | undefined): void {
    const hidden =
      id !== undefined &&
      this.#state.notes?.some((note) => note.id === id && note.done);
    this.#write({ shown: id, ...(hidden && { filter: "all" }) });
  }

  get filter(): NoteFilter {
    return this.#read().filter;
  }

  set filter(filter: NoteFilter) {
    this.#write({ filter });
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

  get wholeDoc(): boolean {
    return this.#read().wholeDoc;
  }

  set wholeDoc(wholeDoc: boolean) {
    this.#write({ wholeDoc });
  }

  get editText(): string {
    return this.#read().editText;
  }

  set editText(editText: string) {
    this.#write({ editText });
  }

  // Còn chữ chưa vào kho: ô mới, ô đang sửa, hoặc lượt ghi chữ vừa hỏng.
  get dirty(): boolean {
    const { draft, editing, editText, notes, failure } = this.#read();
    const before = notes?.find(({ id }) => id === editing)?.text;
    return (
      noteText(draft) !== undefined ||
      (editing !== undefined && editText.trim() !== before?.trim()) ||
      (failure !== null && failure.resend !== null)
    );
  }

  // Tác giả chọn bỏ chữ đang gõ.
  discard(): void {
    this.#unsure = null;
    this.#write({
      draft: "",
      wholeDoc: false,
      editing: undefined,
      editText: "",
      failure: null,
    });
  }

  async load(read: () => Promise<readonly Note[]>): Promise<void> {
    const turn = (this.#turn += 1);
    try {
      for (;;) {
        const settled = this.#settled;
        const notes = await read();
        if (turn !== this.#turn) return;
        // Có lượt ghi xong giữa chừng thì danh sách vừa đọc có thể thiếu nó.
        if (settled !== this.#settled) continue;
        this.#write({ notes, readError: undefined });
        return;
      }
    } catch (error) {
      if (turn === this.#turn) this.#write({ readError: error });
    }
  }

  #put(note: Note): void {
    this.#settled += 1;
    const notes = this.#state.notes ?? [];
    this.#write({
      notes: notes.some(({ id }) => id === note.id)
        ? notes.map((known) => (known.id === note.id ? note : known))
        : [...notes, note].sort((a, b) => a.createdUtcMs - b.createdUtcMs),
    });
  }

  #drop(id: string): void {
    this.#settled += 1;
    const { notes, editing } = this.#state;
    this.#write({
      notes: (notes ?? []).filter((note) => note.id !== id),
      ...(editing === id && { editing: undefined }),
    });
  }

  // Trả `false` khi không có chữ để lưu hoặc ghi lỗi; chữ vẫn ở ô. Bấm lại sau một lượt chưa rõ kết quả thì gửi lại đúng
  // lượt đó trước, nên không bao giờ thành hai ghi chú. Chỉ khác chữ thì sửa chữ; đã sang chỗ khác thì bỏ ghi chú của lượt
  // cũ rồi thêm ở chỗ mới, vì không có lệnh nào đổi ghi chú của một đoạn thành của cả bài.
  async add(
    prepare: (wholeDoc: boolean) => Promise<NoteTarget>,
  ): Promise<boolean> {
    const { draft, wholeDoc, adding } = this.#state;
    const text = noteText(draft);
    if (text === undefined || adding) return false;
    const store = this.#store;
    this.#write({ adding: true });
    const added = await this.#send(async () => {
      const target = await prepare(wholeDoc);
      const stuck = this.#unsure;
      if (stuck && !isSamePlace(stuck.target, target)) {
        // Bỏ xong mới quên lượt cũ: hỏng giữa chừng thì lần bấm sau làm lại từ đầu.
        const { id } = await this.#sendAddition(stuck);
        await store.remove(store.newOpId(), id);
        this.#unsure = null;
        this.#drop(id);
      }
      const attempt = (this.#unsure ??= {
        opId: store.newOpId(),
        text,
        target,
      });
      let note = await this.#sendAddition(attempt);
      this.#unsure = null;
      if (attempt.text !== text)
        note = await store.update(store.newOpId(), note.id, { text });
      this.#put(note);
      if (noteText(this.#state.draft) === text)
        this.#write({ draft: "", wholeDoc: false });
    }, false);
    this.#write({ adding: false });
    return added;
  }

  async #sendAddition({ opId, text, target }: Addition): Promise<Note> {
    try {
      return await this.#store.add(opId, text, target);
    } catch (error) {
      if (!this.#store.canResend(error)) this.#unsure = null;
      throw error;
    }
  }

  // Đang sửa dở ghi chú khác thì lưu lại trước, lưu lỗi thì ở lại đó; phần sửa rỗng không lưu được nên giữ chữ cũ.
  async startEdit(note: Note): Promise<boolean> {
    const { editing } = this.#state;
    if (
      editing !== undefined &&
      editing !== note.id &&
      noteText(this.#state.editText) !== undefined &&
      !(await this.saveEdit())
    )
      return false;
    const text =
      this.#state.notes?.find(({ id }) => id === note.id)?.text ?? note.text;
    this.#write({ editing: note.id, editText: text });
    return true;
  }

  async saveEdit(): Promise<boolean> {
    const { notes, editing, editText } = this.#state;
    const text = noteText(editText);
    if (text === undefined || editing === undefined) return false;
    const before = notes?.find(({ id }) => id === editing)?.text;
    if (text !== before && !(await this.#update(editing, { text })))
      return false;
    if (this.#state.editing === editing) this.#write({ editing: undefined });
    return true;
  }

  cancelEdit(): void {
    this.#write({ editing: undefined });
  }

  setDone(id: string, done: boolean): Promise<boolean> {
    return this.#update(id, { done });
  }

  #update(
    id: string,
    change: { readonly text?: string; readonly done?: boolean },
  ): Promise<boolean> {
    const opId = this.#store.newOpId();
    return this.#send(async () =>
      this.#put(await this.#store.update(opId, id, change)),
    );
  }

  remove(id: string): Promise<boolean> {
    const opId = this.#store.newOpId();
    return this.#send(async () => {
      await this.#store.remove(opId, id);
      this.#drop(id);
    });
  }

  restore(note: Note): Promise<boolean> {
    const opId = this.#store.newOpId();
    return this.#send(async () =>
      this.#put(await this.#store.restore(opId, note)),
    );
  }

  relink(id: string, prepare: () => Promise<NoteTarget>): Promise<boolean> {
    const opId = this.#store.newOpId();
    let target: NoteTarget | undefined;
    return this.#send(async () => {
      target ??= await prepare();
      this.#put(await this.#store.relink(opId, id, target));
    });
  }

  // Gửi lại đúng lượt vừa hỏng, cùng `op_id`.
  retry(): Promise<boolean> {
    return this.#busy(async () => {
      const stuck = this.#state.failure?.resend;
      return stuck ? this.#attempt(stuck) : true;
    });
  }

  // Các lượt ghi nối đuôi nhau. Lượt hỏng mà gửi lại được thì đi trước lượt mới, để lượt cũ không đè giá trị mới.
  #send(run: () => Promise<void>, resendable = true): Promise<boolean> {
    return this.#busy(async () => {
      const stuck = this.#state.failure?.resend;
      if (stuck && !(await this.#attempt(stuck))) return false;
      return this.#attempt(run, resendable);
    });
  }

  async #attempt(
    run: () => Promise<void>,
    resendable = true,
  ): Promise<boolean> {
    try {
      await run();
      this.#write({ failure: null });
      return true;
    } catch (error) {
      const resend = resendable && this.#store.canResend(error) ? run : null;
      this.#write({ failure: { error, resend } });
      return false;
    }
  }

  #busy(run: () => Promise<boolean>): Promise<boolean> {
    this.#write({ sending: this.#state.sending + 1 });
    const done = this.#queue.then(run).finally(() => {
      this.#write({ sending: this.#state.sending - 1 });
    });
    this.#queue = done;
    return done;
  }
}

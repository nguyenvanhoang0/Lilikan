// Lựa chọn của tác giả ở mục Kiểm tra (phiếu P-B98, P-E27): điều đã bỏ qua, thứ tự, mục ẩn và loại báo đã tắt. Nằm
// ngoài thành phần, vì cột công cụ có thể đóng rồi mở lại hoặc hiện ở hai nơi cùng lúc.
import { createSubscriber } from "svelte/reactivity";
import {
  parseCheckItems,
  type CheckItems,
  type CheckKind,
  type CheckSectionId,
} from "./check-items";
import type { CheckReport, Dismissal } from "./checks";
import { lengthPlace, readDismissalKey } from "./dismissal-key";

export { CHECK_SECTIONS, type CheckSectionId } from "./check-items";

// Dòng ở «Đã bỏ qua», kèm chữ đã dịch lúc bỏ qua vì sau đó dòng gốc không còn.
export interface DismissedRow extends Dismissal {
  readonly id: string;
  readonly title: string;
  readonly detail: string;
}
export type NewDismissal = Omit<DismissedRow, "id">;

// Nơi giữ lựa chọn. Kho thật ghi qua lệnh; màn mẫu không có nơi giữ nên chỉ ở trong bộ nhớ. `opId` không đổi giữa
// các lần gửi lại của cùng một lượt.
export interface CheckStore {
  newOpId(): string;
  add(row: NewDismissal, opId: string): Promise<DismissedRow>;
  remove(id: string, opId: string): Promise<void>;
}

interface Write {
  readonly opId: string;
  readonly store: CheckStore | null;
  // Bài mà lượt ghi thuộc về.
  readonly doc: string;
  readonly row: DismissedRow;
  readonly kind: "add" | "remove";
  // Lượt «Báo lại» gỡ luôn các lượt bỏ qua trước của cùng câu, cùng đoạn (phiếu P-G95).
  readonly earlier?: readonly {
    readonly opId: string;
    readonly row: DismissedRow;
  }[];
  // Có khi lượt gửi gần nhất hỏng.
  readonly error?: unknown;
}

export interface FailedWrite {
  readonly id: string;
  readonly kind: "add" | "remove";
  readonly title: string;
  // Dòng mà tác giả đã bấm: khóa của dòng báo, không có số tiếng ở đuôi, hoặc ID ở «Đã bỏ qua».
  readonly rowKey: string;
  readonly error: unknown;
}

interface WriteFailure {
  readonly ok: false;
  readonly error: unknown;
  // Cột đang hiện lỗi kèm Thử lại; không thì nơi gọi báo một lần bằng thông báo ngắn.
  readonly shown: boolean;
}

export type WriteResult = { readonly ok: true } | WriteFailure;

interface BookState extends CheckItems {
  readonly doc: string;
  readonly store: CheckStore | null;
  readonly saved: readonly DismissedRow[];
  readonly writes: readonly Write[];
  // Dòng tác giả đã bấm «Báo lại» khi lượt «Bỏ qua» của nó còn đang ghi.
  readonly leaving: readonly string[];
  readonly expanded: readonly CheckSectionId[];
}

const rowsOf = ({ row, earlier = [] }: Write): DismissedRow[] => [
  row,
  ...earlier.map((item) => item.row),
];

let localIds = 0;

export class CheckBook {
  #state: BookState = {
    ...parseCheckItems(null),
    doc: "",
    store: null,
    saved: [],
    writes: [],
    leaving: [],
    expanded: [],
  };
  // Lượt «Bỏ qua» đang ghi, để «Báo lại» chờ được. Trả về dòng mà kho đã nhận.
  readonly #adding = new Map<string, Promise<DismissedRow | WriteFailure>>();
  #watchers = 0;
  // Số lượt đã ghi xong, để lượt đọc biết danh sách vừa đọc còn mới không.
  settled = 0;
  readonly #onitems: ((items: CheckItems) => void) | undefined;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  // `onitems` chạy khi tác giả đổi thứ tự, mục ẩn hay loại báo.
  constructor(onitems?: (items: CheckItems) => void) {
    this.#onitems = onitems;
  }

  #read(): BookState {
    this.#subscribe();
    return this.#state;
  }

  #write(change: Partial<BookState>): void {
    this.#state = { ...this.#state, ...change };
    this.#notify();
  }

  #writesHere(): readonly Write[] {
    const { doc, writes } = this.#read();
    return writes.filter((write) => write.doc === doc);
  }

  // Tính cả lượt đang ghi; lượt hỏng thì trở lại như trước khi bấm.
  get dismissed(): readonly DismissedRow[] {
    const { saved, leaving } = this.#read();
    const going = this.#writesHere().filter(({ error }) => error === undefined);
    const gone = new Set(
      going
        .filter(({ kind }) => kind === "remove")
        .flatMap((write) => rowsOf(write).map(({ id }) => id)),
    );
    return [
      ...saved.filter(({ id }) => !gone.has(id)),
      ...going
        .filter(({ kind, opId }) => kind === "add" && !leaving.includes(opId))
        .map(({ row }) => row),
    ];
  }

  // Danh sách «Đã bỏ qua»: một câu, một đoạn bỏ qua nhiều lần thì chỉ hiện lần sau cùng.
  get listed(): readonly DismissedRow[] {
    const rows = this.dismissed;
    const places = rows.map(({ key }) => lengthPlace(key));
    return rows.filter(
      (_, at) => places[at] === null || places.lastIndexOf(places[at]) === at,
    );
  }

  get failures(): readonly FailedWrite[] {
    return this.#writesHere().flatMap(({ opId, kind, row, error }) =>
      error === undefined
        ? []
        : [
            {
              id: opId,
              kind,
              title: row.title,
              rowKey: kind === "add" ? readDismissalKey(row.key).row : row.id,
              error,
            },
          ],
    );
  }

  get order(): readonly CheckSectionId[] {
    return this.#read().order;
  }

  get hidden(): readonly CheckSectionId[] {
    return this.#read().hidden;
  }

  get off(): readonly CheckKind[] {
    return this.#read().off;
  }

  get expanded(): readonly CheckSectionId[] {
    return this.#read().expanded;
  }

  get items(): CheckItems {
    const { order, hidden, off } = this.#read();
    return { order, hidden, off };
  }

  // Cột đang mở: lượt ghi hỏng hiện tại chỗ. Không cột nào mở thì nơi gọi phải báo cách khác.
  watch(): () => void {
    this.#watchers += 1;
    return () => {
      this.#watchers -= 1;
    };
  }

  get doc(): string {
    return this.#read().doc;
  }

  // Điều đã bỏ qua của một bài, vừa đọc từ `store`. Lượt đang ghi của bài đó vẫn giữ.
  open(doc: string, store: CheckStore, saved: readonly DismissedRow[]): void {
    this.#write({ doc, store, saved });
  }

  setItems(items: CheckItems): void {
    this.#write(items);
  }

  #change(change: Partial<CheckItems>): void {
    this.#write(change);
    this.#onitems?.(this.items);
  }

  dismiss(row: NewDismissal): Promise<WriteResult> {
    const { doc, store } = this.#state;
    const opId = store?.newOpId() ?? `dismissed-${(localIds += 1)}`;
    return this.#send({
      opId,
      store,
      doc,
      kind: "add",
      row: { ...row, id: opId },
    });
  }

  async restore(id: string): Promise<WriteResult> {
    const { doc, store, saved, leaving } = this.#state;
    let row = saved.find((item) => item.id === id);
    const adding = this.#adding.get(id);
    if (adding) {
      // Gửi ngay thì kho chưa có dòng để bỏ, và mục vẫn bị bỏ qua sau khi đã báo thành công.
      this.#write({ leaving: [...leaving, id] });
      const added = await adding;
      this.#write({
        leaving: this.#state.leaving.filter((item) => item !== id),
      });
      if ("ok" in added) return added;
      row = added;
    }
    if (!row) return { ok: true };
    const place = lengthPlace(row.key);
    const newOpId = () => store?.newOpId() ?? `restored-${(localIds += 1)}`;
    const earlier =
      place !== null && this.#state.doc === doc
        ? this.#state.saved
            .filter(
              ({ id, key }) => id !== row.id && lengthPlace(key) === place,
            )
            .map((item) => ({ opId: newOpId(), row: item }))
        : [];
    return this.#send({
      opId: newOpId(),
      store,
      doc,
      kind: "remove",
      row,
      earlier,
    });
  }

  // Gửi lại đúng lượt đã hỏng, cùng `op_id`.
  retry(id: string): Promise<WriteResult> {
    const write = this.#state.writes.find(({ opId }) => opId === id);
    if (!write || write.error === undefined)
      return Promise.resolve({ ok: true });
    return this.#send({ ...write, error: undefined });
  }

  async #send(write: Write): Promise<WriteResult> {
    const { opId, kind } = write;
    const run = this.#run(write);
    if (kind === "add") this.#adding.set(opId, run);
    try {
      const result = await run;
      return "ok" in result ? result : { ok: true };
    } finally {
      if (this.#adding.get(opId) === run) this.#adding.delete(opId);
    }
  }

  // Dòng vừa thêm hoặc vừa bỏ, theo bản mà kho đã nhận.
  async #run(write: Write): Promise<DismissedRow | WriteFailure> {
    const others = () =>
      this.#state.writes.filter(({ opId }) => opId !== write.opId);
    const { store, row, kind, doc } = write;
    const rowKey = (item: DismissedRow) => readDismissalKey(item.key).row;
    // Bỏ qua lại cùng chỗ thì lượt hỏng trước đó hết nghĩa.
    this.#write({
      writes: [
        ...others().filter(
          (other) =>
            other.error === undefined ||
            other.doc !== doc ||
            other.kind !== kind ||
            rowKey(other.row) !== rowKey(row),
        ),
        write,
      ],
    });
    const finish = (done: DismissedRow | null): DismissedRow => {
      this.settled += 1;
      const { saved } = this.#state;
      const left = done ? [done] : rowsOf(write);
      const rest = saved.filter(({ id }) => left.every((own) => own.id !== id));
      this.#write({
        writes: others(),
        ...(this.#state.doc === doc && {
          saved: done ? [...rest, done] : rest,
        }),
      });
      return done ?? row;
    };
    if (!store) return finish(kind === "add" ? row : null);
    try {
      if (kind === "add") return finish(await store.add(row, write.opId));
      // Gửi lại cả loạt cùng `opId` cũ thì dòng đã gỡ vẫn báo thành công.
      await Promise.all(
        [{ opId: write.opId, row }, ...(write.earlier ?? [])].map((item) =>
          store.remove(item.row.id, item.opId),
        ),
      );
      return finish(null);
    } catch (error) {
      const shown = this.#watchers > 0 && this.#state.doc === doc;
      this.#write({
        writes: shown ? [...others(), { ...write, error }] : others(),
      });
      return { ok: false, error, shown };
    }
  }

  // Đổi chỗ với mục liền kề trong `shown`, là các mục đang hiện trên màn.
  move(
    id: CheckSectionId,
    step: -1 | 1,
    shown: readonly CheckSectionId[],
  ): void {
    const other = shown[shown.indexOf(id) + step] as CheckSectionId | undefined;
    if (!other) return;
    this.#change({
      order: this.#state.order.map((item) =>
        item === id ? other : item === other ? id : item,
      ),
    });
  }

  setHidden(id: CheckSectionId, hidden: boolean): void {
    this.#change({ hidden: toggled(this.#state.hidden, id, hidden) });
  }

  setOff(id: CheckKind, off: boolean): void {
    this.#change({ off: toggled(this.#state.off, id, off) });
  }

  setExpanded(id: CheckSectionId, expanded: boolean): void {
    this.#write({ expanded: toggled(this.#state.expanded, id, expanded) });
  }
}

const toggled = <T>(list: readonly T[], id: T, on: boolean): T[] => [
  ...list.filter((item) => item !== id),
  ...(on ? [id] : []),
];

// Số dòng từ lặp, câu và đoạn đang báo, trừ mục đã ẩn; không tính Từ khóa Wiki.
export function openCount(
  report: CheckReport | null,
  hidden: readonly CheckSectionId[],
): number {
  if (!report) return 0;
  return (
    (hidden.includes("repeat") ? 0 : report.repeats.length) +
    (hidden.includes("length") ? 0 : report.lengths.length)
  );
}

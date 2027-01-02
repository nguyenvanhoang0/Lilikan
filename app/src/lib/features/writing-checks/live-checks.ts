// Dữ liệu của cột Kiểm tra trên kho thật (phiếu P-E27): điều đã bỏ qua, tên Wiki và thiết lập máy. Nhớ theo phiên và
// theo kho, vì cột có thể đóng rồi mở lại, và cửa sổ lớn của ray dựng bản thứ hai.
import { createSubscriber } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import type { CheckDismissal } from "../../types/gen/CheckDismissal";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { ScopeTarget } from "../../types/gen/ScopeTarget";
import type { StoryId } from "../../types/gen/StoryId";
import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
import { CheckBook, type CheckStore, type DismissedRow } from "./check-book";
import {
  formatCheckItems,
  parseCheckItems,
  type CheckItems,
} from "./check-items";
import { answered } from "../../bridge/deadline";
import type { WikiNames } from "./wiki";

const ITEMS_KEY = "ed.check_items";
// Trang lớn nhất mà `wiki_profile_list` nhận.
const NAMES_PAGE = 500;

type Commands = Pick<
  AppCommands,
  | "edCheckDismissalList"
  | "edCheckDismissalAdd"
  | "edCheckDismissalRemove"
  | "wikiProfileList"
  | "libShelfList"
  | "cfgLocalGet"
  | "cfgLocalSet"
  | "vaultFolder"
  | "features"
  | "readOnly"
>;

export const docKeyOf = ({ context_id, doc_id }: DocTarget): string =>
  `${context_id}:${doc_id}`;

const rowOf = (item: CheckDismissal): DismissedRow => ({
  id: item.dismissal_id,
  key: item.key,
  scope: item.scope,
  title: item.title,
  detail: item.detail,
  ...(item.scope === "here" &&
    item.paragraph_ids.length > 0 && { paragraphIds: item.paragraph_ids }),
});

export interface StoryNames {
  // Null là bản thảo ngoài Truyện: tên lấy từ hồ sơ Dùng chung (phiếu P-G95).
  readonly story: StoryId | null;
  // Wiki tắt thì ẩn mục Từ khóa Wiki, nhưng tên vẫn không tính là từ lặp.
  readonly shown: boolean;
  readonly names: WikiNames;
}

// Cùng phạm vi mà «@» tìm hồ sơ.
async function scopeOf(
  commands: Commands,
  story: StoryId | null,
): Promise<ScopeTarget | null> {
  if (story !== null) return { kind: "story", id: story };
  const { library_id } = await commands.libShelfList({
    title_filter: null,
    sort: null,
    offset: 0,
    limit: 1,
  });
  return library_id === null ? null : { kind: "library", id: library_id };
}

// Đọc tới hết trang: hồ sơ thứ 600 cũng phải có tên ở đây.
async function readNames(
  commands: Commands,
  story: StoryId | null,
): Promise<StoryNames> {
  const target = await scopeOf(commands, story);
  if (target === null)
    return { story, shown: false, names: { entries: [], candidates: [] } };
  const shown = await commands.features.isEnabled(target, "wiki.prof");
  const items: WikiProfileListItem[] = [];
  const kinds = new Map<string, string>();
  let after: string | undefined;
  do {
    const page = await commands.wikiProfileList({
      scope_id: target.id,
      limit: NAMES_PAGE,
      ...(after !== undefined && { after }),
    });
    items.push(...page.items);
    for (const { code, name } of page.types ?? []) kinds.set(code, name);
    after = page.next;
  } while (after !== undefined);
  return {
    story,
    shown,
    names: {
      entries: items.map(({ id, title, types, other_names }) => ({
        id,
        name: title,
        aliases: other_names.map(({ text }) => text),
        kind: types.map((code) => kinds.get(code) ?? code).join(", "),
      })),
      // Gắn tên vào hồ sơ cần lệnh của P-E45, nên chưa có tên chờ xác nhận.
      candidates: [],
    },
  };
}

// Ba lượt đọc của cột. Lỗi của lượt nào thì Thử lại đọc lại lượt đó.
export type CheckPart = "dismissals" | "names" | "items";

interface LiveState {
  readonly names: StoryNames | null;
  readonly itemsRead: boolean;
  readonly itemsWrite: { readonly error: unknown } | null;
  readonly errors: Readonly<Partial<Record<CheckPart, unknown>>>;
}

export class LiveChecks {
  readonly book = new CheckBook((items) => {
    this.#saveItems(items);
  });
  readonly #commands: Commands;
  #state: LiveState = {
    names: null,
    itemsRead: false,
    itemsWrite: null,
    errors: {},
  };
  // Lượt đọc mới nhất của từng phần; kết quả về muộn thì bỏ.
  readonly #turns = { dismissals: 0, names: 0, items: 0 };
  #itemsQueue: Promise<unknown> = Promise.resolve();
  #failedItems: { opId: string; value: string } | null = null;
  #itemsTurn = 0;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  constructor(commands: Commands) {
    this.#commands = commands;
  }

  #read(): LiveState {
    this.#subscribe();
    return this.#state;
  }

  #write(change: Partial<LiveState>): void {
    this.#state = { ...this.#state, ...change };
    this.#notify();
  }

  // Tên của một Truyện, hoặc của Dùng chung; `null` khi chưa đọc xong lần nào.
  namesOf(story: StoryId | null): StoryNames | null {
    const { names } = this.#read();
    return names?.story === story ? names : null;
  }

  get itemsRead(): boolean {
    return this.#read().itemsRead;
  }

  get itemsError(): unknown {
    return this.#read().itemsWrite?.error;
  }

  errorOf(part: CheckPart): unknown {
    return this.#read().errors[part];
  }

  async #load<T>(
    part: CheckPart,
    read: () => Promise<T>,
    apply: (value: T) => void,
    again = false,
  ): Promise<void> {
    const turn = (this.#turns[part] += 1);
    // Lỗi cũ có thể là của Truyện hay bài khác. Thử lại thì giữ tới khi có kết quả, để nút vừa bấm không mất.
    if (!again && this.#state.errors[part] !== undefined)
      this.#write({ errors: { ...this.#state.errors, [part]: undefined } });
    try {
      const value = await read();
      if (turn !== this.#turns[part]) return;
      apply(value);
      this.#write({ errors: { ...this.#state.errors, [part]: undefined } });
    } catch (error) {
      if (turn === this.#turns[part])
        this.#write({ errors: { ...this.#state.errors, [part]: error } });
    }
  }

  loadDismissals(doc: DocTarget, again = false): Promise<void> {
    const { context_id, doc_id } = doc;
    const commands = this.#commands;
    const store: CheckStore = {
      newOpId,
      add: async ({ scope, key, paragraphIds = [], title, detail }, opId) =>
        rowOf(
          (
            await answered(
              "edCheckDismissalAdd",
              commands.edCheckDismissalAdd({
                op_id: opId as ReturnType<typeof newOpId>,
                context_id,
                doc_id,
                scope,
                key,
                paragraph_ids: [...paragraphIds],
                title,
                detail,
              }),
            )
          ).dismissal,
        ),
      remove: async (id, opId) => {
        await answered(
          "edCheckDismissalRemove",
          commands.edCheckDismissalRemove({
            op_id: opId as ReturnType<typeof newOpId>,
            dismissal_id: id,
          }),
        );
      },
    };
    return this.#load(
      "dismissals",
      async () => {
        for (;;) {
          // Có lượt ghi xong giữa chừng thì danh sách vừa đọc có thể thiếu nó.
          const { settled } = this.book;
          const { dismissals } = await commands.edCheckDismissalList({
            context_id,
            doc_id,
          });
          if (settled === this.book.settled) return dismissals;
        }
      },
      (rows) => this.book.open(docKeyOf(doc), store, rows.map(rowOf)),
      again,
    );
  }

  // Tên cũ vẫn dùng trong lúc đọc lại.
  loadNames(story: StoryId | null, again = false): Promise<void> {
    return this.#load(
      "names",
      () => readNames(this.#commands, story),
      (names) => this.#write({ names }),
      again,
    );
  }

  loadItems(): Promise<void> {
    if (this.#state.itemsRead) return Promise.resolve();
    return this.#load(
      "items",
      () => this.#commands.cfgLocalGet({ key: ITEMS_KEY, target: null }),
      ({ value }) => {
        this.book.setItems(parseCheckItems(value));
        this.#write({ itemsRead: true });
      },
    );
  }

  // Các lượt ghi nối đuôi nhau, nên lựa chọn sau cùng là giá trị còn lại trong kho.
  #saveItems(items: CheckItems): void {
    // Kho chỉ đọc: cột vẫn đổi theo trong phiên, không có gì để ghi (phiếu P-F79).
    if (this.#commands.readOnly()) return;
    this.#sendItems({ opId: newOpId(), value: formatCheckItems(items) });
  }

  #sendItems(write: { opId: string; value: string }): void {
    const turn = (this.#itemsTurn += 1);
    this.#failedItems = null;
    this.#write({ itemsWrite: null });
    this.#itemsQueue = this.#itemsQueue.then(async () => {
      try {
        await answered(
          "cfgLocalSet",
          this.#commands.cfgLocalSet({
            op_id: write.opId as ReturnType<typeof newOpId>,
            key: ITEMS_KEY,
            target: null,
            value: write.value,
          }),
        );
      } catch (error) {
        // Đã có lựa chọn mới hơn thì lượt hỏng này hết nghĩa.
        if (turn !== this.#itemsTurn) return;
        this.#failedItems = write;
        this.#write({ itemsWrite: { error } });
      }
    });
  }

  retryItems(): void {
    if (this.#failedItems) this.#sendItems(this.#failedItems);
  }
}

const sessions = new WeakMap<
  AppCommands,
  { folder: string | null; live: LiveChecks }
>();

export function liveChecks(commands: AppCommands): LiveChecks {
  const folder = commands.vaultFolder();
  const known = sessions.get(commands);
  if (known?.folder === folder) return known.live;
  const live = new LiveChecks(commands);
  sessions.set(commands, { folder, live });
  return live;
}

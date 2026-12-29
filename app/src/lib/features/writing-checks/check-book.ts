// Lựa chọn của tác giả ở mục Kiểm tra (phiếu P-B98): điều đã bỏ qua, thứ tự và mục ẩn. Giữ trong bộ nhớ và nằm ngoài
// thành phần, vì cột công cụ có thể đóng rồi mở lại hoặc hiện ở hai nơi cùng lúc.
import { createSubscriber } from "svelte/reactivity";
import type { CheckReport, Dismissal } from "./checks";

export const CHECK_SECTIONS = ["totals", "repeat", "length", "wiki"] as const;
export type CheckSectionId = (typeof CHECK_SECTIONS)[number];

// Dòng ở «Đã bỏ qua», kèm chữ đã dịch lúc bỏ qua vì sau đó dòng gốc không còn.
export interface DismissedRow extends Dismissal {
  readonly id: string;
  readonly title: string;
  readonly detail: string;
}

interface BookState {
  readonly dismissed: readonly DismissedRow[];
  readonly order: readonly CheckSectionId[];
  readonly hidden: readonly CheckSectionId[];
  readonly expanded: readonly CheckSectionId[];
}

export class CheckBook {
  #state: BookState = {
    dismissed: [],
    order: CHECK_SECTIONS,
    hidden: [],
    expanded: [],
  };
  #added = 0;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  #read(): BookState {
    this.#subscribe();
    return this.#state;
  }

  #write(change: Partial<BookState>): void {
    this.#state = { ...this.#state, ...change };
    this.#notify();
  }

  get dismissed(): readonly DismissedRow[] {
    return this.#read().dismissed;
  }

  get order(): readonly CheckSectionId[] {
    return this.#read().order;
  }

  get hidden(): readonly CheckSectionId[] {
    return this.#read().hidden;
  }

  get expanded(): readonly CheckSectionId[] {
    return this.#read().expanded;
  }

  dismiss(row: Omit<DismissedRow, "id">): void {
    this.#added += 1;
    const id = `dismissed-${this.#added}`;
    this.#write({ dismissed: [...this.#state.dismissed, { ...row, id }] });
  }

  restore(id: string): void {
    this.#write({
      dismissed: this.#state.dismissed.filter((row) => row.id !== id),
    });
  }

  // Đổi chỗ với mục liền kề trong `shown`, là các mục đang hiện trên màn.
  move(
    id: CheckSectionId,
    step: -1 | 1,
    shown: readonly CheckSectionId[],
  ): void {
    const other = shown[shown.indexOf(id) + step] as CheckSectionId | undefined;
    if (!other) return;
    this.#write({
      order: this.#state.order.map((item) =>
        item === id ? other : item === other ? id : item,
      ),
    });
  }

  setHidden(id: CheckSectionId, hidden: boolean): void {
    this.#write({ hidden: toggled(this.#state.hidden, id, hidden) });
  }

  setExpanded(id: CheckSectionId, expanded: boolean): void {
    this.#write({ expanded: toggled(this.#state.expanded, id, expanded) });
  }
}

const toggled = (
  list: readonly CheckSectionId[],
  id: CheckSectionId,
  on: boolean,
): CheckSectionId[] => [
  ...list.filter((item) => item !== id),
  ...(on ? [id] : []),
];

// Số trên ray: dòng từ lặp, câu và đoạn đang báo, trừ mục đã ẩn; không tính Từ khóa Wiki.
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

// Chọn nhiều dòng của một danh sách dài (phiếu P-F82, Phần 2): Shift bấm chọn dải, Ctrl bấm và phím cách thêm bớt.
// Nơi dùng đưa thứ tự các dòng đang hiện; dòng bị lọc mất thì không còn tính là đang chọn.
import { SvelteSet } from "svelte/reactivity";

export class RowSelection {
  readonly #order: () => readonly string[];
  readonly #chosen = new SvelteSet<string>();
  // Đầu của dải kế tiếp.
  #anchor: string | null = null;

  // Các dòng đang chọn, theo thứ tự trên màn.
  readonly ids = $derived.by(() =>
    this.#chosen.size === 0
      ? []
      : this.#order().filter((id) => this.#chosen.has(id)),
  );

  constructor(order: () => readonly string[]) {
    this.#order = order;
  }

  has(id: string): boolean {
    return this.#chosen.has(id);
  }

  clear(): void {
    this.#chosen.clear();
    this.#anchor = null;
  }

  toggle(id: string): void {
    // Dòng đã chọn mà đang bị lọc thì bỏ hẳn, để bỏ lọc rồi nó không tự quay lại.
    const shown = this.ids;
    if (shown.length !== this.#chosen.size) this.#replace(shown);
    if (!this.#chosen.delete(id)) this.#chosen.add(id);
    this.#anchor = id;
  }

  // Dải từ dòng thêm bớt gần nhất tới dòng này, thay cho các dòng đang chọn.
  extend(id: string): void {
    const order = this.#order();
    const from = this.#anchor === null ? -1 : order.indexOf(this.#anchor);
    const to = order.indexOf(id);
    if (from < 0) {
      this.toggle(id);
      return;
    }
    this.#replace(order.slice(Math.min(from, to), Math.max(from, to) + 1));
  }

  #replace(ids: readonly string[]): void {
    this.#chosen.clear();
    for (const id of ids) this.#chosen.add(id);
  }

  // Trả `false` khi cú bấm hay phím này không thuộc việc chọn.
  take(event: MouseEvent | KeyboardEvent, id: string): boolean {
    if (event.altKey) return false;
    const adding = event.ctrlKey || event.metaKey;
    const picks =
      "key" in event ? event.key === " " && !adding : adding || event.shiftKey;
    if (!picks) return false;
    if (event.shiftKey) this.extend(id);
    else this.toggle(id);
    return true;
  }
}

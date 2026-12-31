// Một nhịp hiện cho cả màn (phiếu P-E79, Phần 2). Các phần đọc riêng của một màn báo xong qua `part`; màn hiện một lần
// khi mọi phần đã xong, hoặc khi quá khoảng chờ chung thì phần còn thiếu tự hiện «Đang tải…» tại chỗ. Màn dựng từ bộ
// nhớ phiên thì hiện ngay, và kết quả đọc lại của các phần được thay vào cùng một lúc.
import {
  getContext,
  onDestroy,
  onMount,
  setContext,
  tick,
  untrack,
} from "svelte";
import { afterLoadingDelay } from "../ui/basic/loading-delay";

const KEY = Symbol("first-paint");

// Báo một phần đã có kết quả, kể cả khi lỗi. `apply` đưa kết quả lên màn; tự kiểm còn là lượt mới nhất không.
export type Settle = (apply?: () => void) => void;

// Thanh tự co theo bề rộng chỉ đo được sau khi khung hình có nội dung mới đã xếp chỗ. Cửa sổ đang ẩn thì không có
// khung hình nào, khi đó hạn chờ chung vẫn cho hiện.
const afterLayout = (run: () => void): void => {
  globalThis.requestAnimationFrame(() => globalThis.requestAnimationFrame(run));
};

const now: Settle = (apply) => apply?.();

export class FirstPaint {
  // `false`: nơi dùng giữ nội dung trong suốt nhưng vẫn dựng, để đo chỗ, focus và cuộn chạy như thường.
  shown = $state(false);
  #open = true;
  #waiting = 0;
  #ready: (() => void)[] = [];
  #settled: Settle;

  constructor(parent: FirstPaint | undefined) {
    this.#settled = parent?.part() ?? now;
    // Tính từ lúc màn dựng xong, như `LoadingState`: thời gian dựng một màn nặng không phải là chờ lệnh.
    onMount(() => afterLoadingDelay(() => this.finish()));
    // Rời màn giữa chừng thì không giữ nhịp của màn chứa nó.
    onDestroy(() => this.finish());
  }

  // `remembered`: phần này đã có dữ liệu của lần trước, nên màn hiện ngay.
  part(remembered = false): Settle {
    if (!this.#open) return now;
    this.#waiting += 1;
    if (remembered) untrack(() => (this.shown = true));
    let pending = true;
    return (apply) => {
      if (!pending || !this.#open) {
        apply?.();
        return;
      }
      pending = false;
      if (apply && untrack(() => this.shown)) this.#ready.push(apply);
      else apply?.();
      // Phần vừa hiện có thể dựng thêm phần con, nên đợi dựng xong rồi mới đếm.
      void tick().then(() => {
        this.#waiting -= 1;
        if (this.#waiting > 0) return;
        if (untrack(() => this.shown)) this.finish();
        else afterLayout(() => this.#waiting === 0 && this.finish());
      });
    };
  }

  // Không còn gì để đợi, ví dụ màn chỉ còn báo lỗi.
  finish(): void {
    if (!this.#open) return;
    this.#open = false;
    for (const apply of this.#ready.splice(0)) apply();
    this.shown = true;
    this.#settled();
  }
}

// Gọi lúc dựng màn. Màn nằm trong màn khác thì màn ngoài đợi nó.
export function firstPaint(): FirstPaint {
  const paint = new FirstPaint(getContext<FirstPaint | undefined>(KEY));
  setContext(KEY, paint);
  return paint;
}

// Gọi lúc dựng một phần. Nơi chứa không dùng nhịp chung thì kết quả hiện ngay.
export const paintPart = (remembered = false): Settle =>
  getContext<FirstPaint | undefined>(KEY)?.part(remembered) ?? now;

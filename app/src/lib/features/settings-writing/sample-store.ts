// Chỗ giữ chung trong bộ nhớ của hai màn mẫu (phiếu P-B78); tải lại trang thì về như đầu. Phiếu nối lệnh thay tệp
// này bằng nguồn thật. Dùng `createSubscriber` như `wiki-edit/sample-store.ts`: cấu hình ESLint của app chưa đọc
// được tệp `.svelte.ts`.
import { createSubscriber } from "svelte/reactivity";
import type { ViewState } from "../../shell/view-state";
import { INITIAL_CHOICES, type WritingChoices } from "./choices";
import type { ListsData } from "./lists";
import { SAMPLE_FIRST, SAMPLE_LISTS, SAMPLE_MANY } from "./sample";

export class SampleStore {
  #lists: ListsData;
  // Tách khỏi `#lists`: Hoàn tác một thay đổi danh sách không được trả lại phông hay cỡ chữ.
  #choices: WritingChoices = INITIAL_CHOICES;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
    return () => {
      this.#notify = () => undefined;
    };
  });

  constructor(lists: ListsData) {
    this.#lists = lists;
  }

  get lists(): ListsData {
    this.#subscribe();
    return this.#lists;
  }

  get choices(): WritingChoices {
    this.#subscribe();
    return this.#choices;
  }

  setLists(lists: ListsData): void {
    this.#lists = lists;
    this.#notify();
  }

  setChoices(choices: WritingChoices): void {
    this.#choices = choices;
    this.#notify();
  }
}

const normal = new SampleStore(SAMPLE_LISTS);
const first = new SampleStore(SAMPLE_FIRST);
const many = new SampleStore(SAMPLE_MANY);

// Hai màn ở cùng tình huống đọc và ghi cùng một chỗ.
export function sampleStore(state: ViewState): SampleStore {
  if (state === "first") return first;
  return state === "many" ? many : normal;
}

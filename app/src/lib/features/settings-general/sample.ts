// Dữ liệu mẫu của trang Cài đặt (phiếu P-B77). `SAMPLE_WORKSPACE` không có thiết lập nên dựng ở đây.
import { createSubscriber } from "svelte/reactivity";
import type { ViewState } from "../../shell/view-state";
import { DEFAULT_APPEARANCE } from "./settings";
import type { AppearanceValues, SoftwareLicense } from "./settings";
import { DEFAULT_BINDINGS, type Bindings } from "./shortcuts";

// Giữ theo phiên: rời trang rồi quay lại còn nguyên, tải lại trang thì về như đầu. Màn đọc thẳng ở đây, không giữ
// bản riêng: Hoàn tác của thông báo gọi từ màn đã rời vẫn phải đổi màn đang mở.
class SampleSession {
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  #appearance: AppearanceValues = DEFAULT_APPEARANCE;
  #bindings: Bindings = DEFAULT_BINDINGS;

  get appearance(): AppearanceValues {
    this.#subscribe();
    return this.#appearance;
  }

  set appearance(next: AppearanceValues) {
    this.#appearance = next;
    this.#notify();
  }

  get bindings(): Bindings {
    this.#subscribe();
    return this.#bindings;
  }

  set bindings(next: Bindings) {
    this.#bindings = next;
    this.#notify();
  }
}

export const sampleSession = new SampleSession();

// Danh sách ngắn để xem hình; danh sách thật ở `public/licenses.json`, sinh bằng `tools/gen_licenses.py`.
export const SAMPLE_LICENSES: readonly SoftwareLicense[] = [
  { name: "SQLite", license: "Public Domain" },
  { name: "Svelte", license: "MIT" },
  { name: "Tauri", license: "MIT / Apache-2.0" },
  { name: "Tiptap", license: "MIT" },
].map((item) => ({ ...item, version: "", texts: [item.license] }));

export const sampleQuery = (state: ViewState): string =>
  state === "no_match" ? "gió mùa" : "";

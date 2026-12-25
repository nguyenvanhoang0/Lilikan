// Dữ liệu mẫu của trang Cài đặt (phiếu P-B77). `SAMPLE_WORKSPACE` không có thiết lập nên dựng ở đây.
import { createSubscriber } from "svelte/reactivity";
import type { ViewState } from "../../shell/view-state";
import { DEFAULT_SCROLLBAR, DEFAULT_THEME } from "../../ui/token/appearance";
import type { AppearanceValues, SoftwareLicense } from "./settings";
import { DEFAULT_BINDINGS, type Bindings } from "./shortcuts";

// Giữ theo phiên: rời trang rồi quay lại còn nguyên, tải lại trang thì về như đầu. Màn đọc thẳng ở đây, không giữ
// bản riêng: Hoàn tác của thông báo gọi từ màn đã rời vẫn phải đổi màn đang mở.
class SampleSession {
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  #appearance: AppearanceValues = {
    theme: DEFAULT_THEME,
    scrollbar: DEFAULT_SCROLLBAR,
    navPosition: "left",
    libraryView: "auto",
    pageSize: "24",
    pageTarget: "page",
    frameGap: "gap",
    statusItems: {
      words: true,
      chars: false,
      paragraph: true,
      version: true,
      language: true,
      review_queue: true,
      chapter_goal: false,
      ideas: false,
      session_time: false,
      edit_right: true,
      main_version: true,
      last_backup: false,
    },
  };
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

// Danh sách ngắn để xem hình; danh sách thật do phiếu riêng sinh từ các thư viện đi kèm.
export const SAMPLE_LICENSES: readonly SoftwareLicense[] = [
  { name: "Svelte", license: "MIT" },
  { name: "Tauri", license: "MIT / Apache-2.0" },
  { name: "Tiptap", license: "MIT" },
  { name: "SQLite", license: "Public Domain" },
];

export const sampleQuery = (state: ViewState): string =>
  state === "no_match" ? "gió mùa" : "";

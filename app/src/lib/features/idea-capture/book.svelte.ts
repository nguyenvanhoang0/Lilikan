// Phần của Ghi ý nhanh và cột Ý tưởng dùng chung trong phiên (phiếu P-E29): cột, cửa sổ lớn và ô ở con trỏ là ba
// thành phần khác nhau, và chữ phải còn khi cả ba đã gỡ.
import { untrack } from "svelte";
import type { AppCommands } from "../../bridge/app-commands";
import type { DocId } from "../../types/gen/DocId";
import type { LibraryId } from "../../types/gen/LibraryId";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { IdeaScene } from "../../workspace/scene-ideas.svelte";
import type { DocHome, StudioContext } from "../../workspace/studio-context";
import { IdeaCapture, libraryOf } from "../../workspace/idea-capture.svelte";
import type { ScopeFilter } from "./ideas";
import { placeOf, type WritingCapturePlace } from "./place";

export type PanelFilter = ScopeFilter | "scene";

interface SceneFilter extends Pick<IdeaScene, "scene_id" | "title"> {
  // Doc của khung lúc bấm.
  readonly doc_id: DocId;
}

export class IdeaBook {
  filter = $state<PanelFilter>("draft");
  // Cảnh vừa bấm «2 ý để dành» (phiếu P-K39). Khung sang Doc khác thì bộ lọc này không còn.
  scene = $state.raw<SceneFilter>();
  // Cột vừa được mở để xem cảnh đó: nhận focus thay cho dòng vừa bấm.
  arriving = false;
  // Tăng sau mỗi lượt ghi để cột đọc lại.
  version = $state(0);
  // Ô ở con trỏ và ô ở đầu cột giữ chữ riêng.
  readonly caret: IdeaCapture;
  readonly panel: IdeaCapture;

  constructor(api: AppCommands) {
    const changed = () => (this.version += 1);
    this.caret = new IdeaCapture(api, changed);
    this.panel = new IdeaCapture(api, changed);
  }

  showScene({ scene_id, title }: IdeaScene, doc_id: DocId): void {
    this.scene = { scene_id, title, doc_id };
    this.filter = "scene";
    this.arriving = true;
  }
}

const books = new WeakMap<AppCommands, IdeaBook>();

export function ideaBook(api: AppCommands): IdeaBook {
  let book = books.get(api);
  if (!book) {
    book = new IdeaBook(api);
    books.set(api, book);
  }
  return book;
}

// Nơi của một Doc, và `idea.quick` ở đó. Gọi lúc dựng thành phần.
export class PlaceWatch {
  library = $state<string>();
  // `undefined` khi chưa biết.
  enabled = $state<boolean>();
  error = $state.raw<unknown>();
  readonly home: DocHome | undefined = $derived.by(() => {
    const doc = this.#doc();
    return doc ? this.#studio.homeOf(doc) : undefined;
  });
  readonly place: WritingCapturePlace | undefined = $derived.by(() => {
    const doc = this.#doc();
    return doc && this.home && placeOf(doc, this.home, this.library);
  });
  #api: AppCommands;
  #studio: StudioContext;
  #doc: () => DocTarget | undefined;
  #reads = 0;

  constructor(
    api: AppCommands,
    studio: StudioContext,
    doc: () => DocTarget | undefined,
    // Đổi sau mỗi lượt ghi, kể cả lượt bị từ chối vì tính năng tắt.
    version: () => number,
  ) {
    this.#api = api;
    this.#studio = studio;
    this.#doc = doc;
    const scope = $derived(
      this.home?.place ? (this.home.place.story_id ?? "") : undefined,
    );
    $effect(() => {
      void version();
      if (scope === undefined) return;
      untrack(() => void this.read());
    });
  }

  async read(): Promise<void> {
    const read = ++this.#reads;
    const story = this.home?.place?.story_id;
    if (story === undefined) return;
    this.error = undefined;
    try {
      const library = await libraryOf(this.#api);
      const enabled = await this.#api.features.isEnabled(
        story === null
          ? { kind: "library", id: library as LibraryId }
          : { kind: "story", id: story },
        "idea.quick",
      );
      if (read !== this.#reads) return;
      this.library = library;
      this.enabled = enabled;
    } catch (cause) {
      if (read === this.#reads) this.error = cause;
    }
  }
}

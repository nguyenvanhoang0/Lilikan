// Cảnh của các Chương đang xem trong Soạn thảo (phiếu P-B48). Cột Timeline, bản của nó trong cửa sổ lớn và thanh nổi
// của từng khung cùng đọc một sổ, nên kết quả nhớ theo Chương: đổi khung không bao giờ hiện cảnh của Chương khác.
import { getContext, setContext } from "svelte";
import { SvelteMap } from "svelte/reactivity";
import type { WritingCommands } from "../../bridge/commands";
import type { AppError } from "../../types/gen/AppError";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { ContextId } from "../../types/gen/ContextId";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { TlChapterScenesGetRes } from "../../types/gen/TlChapterScenesGetRes";
import type { VolumeId } from "../../types/gen/VolumeId";
import { toAppError } from "../../workspace/autosave";
import { contentParagraphs } from "./scenes";

type Commands = Pick<
  WritingCommands,
  "tlChapterScenesGet" | "tlTimelineAllList" | "tlViewGet" | "edDocOpen"
>;

// `chapter_id` null là Truyện chưa có Chương: chỉ có cảnh dự kiến của Quyển.
export interface SceneScope {
  readonly context_id: ContextId;
  readonly chapter_id: ChapterId | null;
  readonly volume_id: VolumeId | null;
}

export interface SceneRead {
  // Lần đọc được sau cùng; lượt đọc lại lỗi thì vẫn giữ.
  readonly res: TlChapterScenesGetRes | null;
  readonly error: AppError | null;
}

const keyOf = ({ context_id, chapter_id, volume_id }: SceneScope) =>
  JSON.stringify([context_id, chapter_id ?? volume_id]);

export class SceneBook {
  readonly #commands: Commands;
  readonly #reads = new SvelteMap<string, SceneRead>();
  // Mỗi Chương một lượt đọc đang chạy; tới thêm yêu cầu thì đọc lại đúng một lần sau đó.
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Sổ lượt đọc, không vẽ theo.
  readonly #running = new Map<
    string,
    { again: boolean; done: Promise<void> }
  >();
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Sổ lượt đọc, không vẽ theo.
  readonly #watched = new Map<string, number>();
  // ID đoạn của bài đang mở trên khung, và của bài chỉ đọc để tính số đoạn.
  readonly #open = new SvelteMap<string, readonly string[]>();
  readonly #closed = new SvelteMap<string, readonly string[]>();
  #scroll = false;
  #columns = 0;
  // Chương xem bằng ‹ ›, chỉ có giá trị khi khung được theo vẫn là `from`.
  stepped = $state.raw<{ from: string; chapterId: ChapterId } | null>(null);
  picked = $state.raw<{ chapterId: ChapterId; sceneId: string } | null>(null);

  constructor(commands: Commands) {
    this.#commands = commands;
  }

  read(scope: SceneScope): SceneRead | undefined {
    return this.#reads.get(keyOf(scope));
  }

  load(scope: SceneScope): Promise<void> {
    const key = keyOf(scope);
    const running = this.#running.get(key);
    if (running) {
      running.again = true;
      return running.done;
    }
    const run = { again: false, done: Promise.resolve() };
    this.#running.set(key, run);
    run.done = this.#read(key, scope, run);
    return run.done;
  }

  async #read(key: string, scope: SceneScope, run: { again: boolean }) {
    do {
      run.again = false;
      try {
        const res = await this.#fetch(scope);
        this.#reads.set(key, { res, error: null });
      } catch (reason) {
        this.#reads.set(key, {
          res: this.#reads.get(key)?.res ?? null,
          error: toAppError(reason),
        });
      }
    } while (run.again);
    this.#running.delete(key);
  }

  async #fetch(scope: SceneScope): Promise<TlChapterScenesGetRes> {
    const { context_id, chapter_id, volume_id } = scope;
    if (chapter_id !== null)
      return this.#commands.tlChapterScenesGet({ context_id, chapter_id });
    const { enabled, timelines } = await this.#commands.tlTimelineAllList({});
    const timeline = timelines.find((row) => row.context_id === context_id);
    const empty = { enabled, timeline: null, scene_types: [], scenes: [] };
    if (!timeline) return { ...empty, planned: [] };
    const view = await this.#commands.tlViewGet({
      context_id,
      timeline_id: timeline.timeline_id,
    });
    return {
      ...empty,
      timeline: view.timeline,
      scene_types: view.scene_types,
      planned:
        volume_id === null
          ? view.unallocated
          : (view.volumes.find((volume) => volume.volume_id === volume_id)
              ?.planned_scenes ?? []),
    };
  }

  // Đóng cột cuối cùng thì bỏ tô, vì nút «Bỏ tô» đi cùng cột.
  mountColumn(): () => void {
    this.#columns += 1;
    return () => {
      this.#columns -= 1;
      if (this.#columns === 0) this.picked = null;
    };
  }

  // Cột đang hiện Chương này: đọc ngay, và đọc lại khi `refresh`.
  watch(scope: SceneScope): () => void {
    const key = keyOf(scope);
    this.#watched.set(key, (this.#watched.get(key) ?? 0) + 1);
    void this.load(scope);
    return () => {
      this.#watched.set(key, (this.#watched.get(key) ?? 1) - 1);
    };
  }

  // Bài vừa lưu có thêm, bớt đoạn. Không cột nào đang xem thì thôi, mở cột sẽ đọc.
  refresh(scope: SceneScope): void {
    if ((this.#watched.get(keyOf(scope)) ?? 0) > 0) void this.load(scope);
  }

  paragraphs(docId: string): readonly string[] | undefined {
    return this.#open.get(docId) ?? this.#closed.get(docId);
  }

  isOpen(docId: string): boolean {
    return this.#open.has(docId);
  }

  keepParagraphs(docId: string, ids: readonly string[]): void {
    if (this.#open.get(docId)?.join() === ids.join()) return;
    this.#open.set(docId, ids);
    this.#closed.delete(docId);
  }

  dropParagraphs(docId: string): void {
    this.#open.delete(docId);
  }

  // Chương chưa mở: đọc bài mà không nhận quyền sửa và không đổi điểm Viết tiếp.
  async readParagraphs(target: DocTarget): Promise<void> {
    const res = await this.#commands.edDocOpen({
      pane_id: "scene-panel",
      is_main_pane: false,
      workspace_key: null,
      continue_writing: false,
      ...target,
    });
    this.#closed.set(target.doc_id, contentParagraphs(res.content));
  }

  pick(chapterId: ChapterId, sceneId: string | null): void {
    this.picked = sceneId === null ? null : { chapterId, sceneId };
    this.#scroll = sceneId !== null;
  }

  // Lượt bấm cảnh chỉ cuộn một lần, ở khung đầu tiên tô được cảnh đó.
  takeScroll(): boolean {
    const pending = this.#scroll;
    this.#scroll = false;
    return pending;
  }
}

const SCENE_BOOK = Symbol("scene-book");

export const provideSceneBook = (book: SceneBook) =>
  setContext(SCENE_BOOK, book);

export function sceneBook(): SceneBook {
  const book = getContext<SceneBook | undefined>(SCENE_BOOK);
  if (book === undefined)
    throw new Error("sceneBook() needs provideSceneBook() in a parent.");
  return book;
}

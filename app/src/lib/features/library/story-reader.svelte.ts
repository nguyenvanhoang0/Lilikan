// Dữ liệu của trang Truyện và trang Quyển: một lượt đọc Truyện kèm mọi Chương, đọc lại tại chỗ sau mỗi lần ghi, và
// tạo Chương mới (phiếu P-E02).
import { onMount, untrack } from "svelte";
import { appCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import type { Settle } from "../../shell/first-paint.svelte";
import { remembered } from "../../shell/session-memory";
import { blockUndo, whileWriting } from "../../shell/structure-undo";
import { showToast } from "../../shell/toast";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { OpId } from "../../types/gen/OpId";
import type { StoryId } from "../../types/gen/StoryId";
import type { VolumeId } from "../../types/gen/VolumeId";
import { toAppError } from "../../workspace/autosave";
import type { LibraryAdapter, StoryRead } from "./library-adapter";
import { insertedText, noUndoText, placedText } from "./new-chapter";
import { keepChapterPlaces, placeMemory } from "./place-memory";
import { rememberRename, type RenameTarget } from "./rename-undo";

interface ReaderOptions {
  library: () => LibraryAdapter;
  storyId: () => StoryId;
  // Tăng khi Truyện vừa đổi từ một trang khác, ví dụ Hoàn tác bấm sau khi đã rời trang.
  version: () => number;
  // Trang này đã gỡ mà Truyện vừa đổi: nhờ vỏ báo trang đang hiện.
  onchanged: () => void;
  openDoc: (target: DocTarget) => void;
  // Phần của lượt đọc đầu trong nhịp hiện của trang (phiếu P-E79).
  part: (remembered: boolean) => Settle;
}

// Nút đã bấm để tạo Chương, để báo đang tạo và báo lỗi ở đúng nút đó.
export type CreateSpot = "page" | "outside" | VolumeId;

const isGone = (error: unknown): boolean =>
  toAppError(error).code === "notfound.object";

export class StoryReader {
  loaded = $state<StoryRead | null>(null);
  error = $state.raw<unknown>(null);
  // Đọc lại ngầm lỗi trong khi bản của lần trước vẫn đang hiện (phiếu P-E79).
  staleError = $state.raw<unknown>(null);
  // `false`: đang hiện bản của lần trước, chưa đọc lại xong.
  fresh = $state(false);
  // Nút của lượt tạo Chương đang chạy; một lượt một lúc.
  creating = $state<CreateSpot | null>(null);
  createError = $state.raw<{
    spot: CreateSpot;
    error: unknown;
  } | null>(null);

  #attempt = $state(0);
  #options: ReaderOptions;
  #commands = appCommands();
  #mounted = true;
  // Lượt đọc sau cùng; kết quả của lượt cũ thì bỏ.
  #reading = 0;
  // Lượt sau cùng đã có kết quả trên trang; khác `#reading` là còn lượt đọc chưa về.
  #settled = 0;
  // `op_id` của lượt tạo Chương chưa có kết quả, kèm Quyển đích (`null` là cuối Truyện, ngoài Quyển).
  // Bấm lại cùng đích gửi lại cùng `op_id` (MHT-06); xong thì bỏ.
  #chapterOp: { volumeId: VolumeId | null; opId: OpId } | null = null;

  constructor(options: ReaderOptions) {
    this.#options = options;
    onMount(() => () => (this.#mounted = false));
    this.loaded = this.#memory(untrack(options.storyId)).data;
    const settle = options.part(untrack(() => this.loaded !== null));
    const places = placeMemory(this.#commands);
    $effect(() => {
      if (this.loaded) keepChapterPlaces(places, this.loaded);
    });
    let version = untrack(options.version);
    $effect(() => {
      const next = options.version();
      if (next === version) return;
      version = next;
      void this.readerOf(untrack(options.storyId)).refresh();
    });
    $effect(() => {
      const id = options.storyId();
      void this.#attempt;
      this.loaded = this.#memory(id).data;
      this.error = null;
      this.staleError = null;
      this.fresh = false;
      this.#readBehind(id, untrack(options.library), settle);
    });
  }

  // Đọc lại ngầm: lỗi thì bản đang hiện ở lại, trừ khi Truyện không còn.
  #readBehind(id: StoryId, library: LibraryAdapter, settle: Settle): void {
    const reading = ++this.#reading;
    library.readStory(id).then(
      (read) =>
        settle(() => {
          if (reading === this.#reading) this.#show(id, read);
        }),
      (received: unknown) =>
        settle(() => {
          if (reading !== this.#reading) return;
          this.#settled = reading;
          if (this.#memory(id).data !== null && !isGone(received)) {
            this.staleError = received;
            return;
          }
          this.loaded = null;
          this.error = received;
        }),
    );
  }

  #memory(id: StoryId) {
    return remembered<StoryRead>(this.#commands, `library.story:${id}`);
  }

  // Bộ nhớ giữ đúng đối tượng đang hiện, nên đổi tên tại chỗ cũng vào bộ nhớ.
  #show(id: StoryId, read: StoryRead): void {
    this.#settled = this.#reading;
    this.loaded = read;
    this.fresh = true;
    this.staleError = null;
    this.#memory(id).data = this.loaded;
  }

  retry(): void {
    this.#attempt += 1;
  }

  // Các hàm đọc gắn với một Truyện, để Hoàn tác bấm muộn không ghi nhầm vào Truyện đang xem.
  readerOf(id: StoryId) {
    const { library, storyId, onchanged } = this.#options;
    const adapter = untrack(library);
    const current = () => this.#mounted && untrack(storyId) === id;
    const read = () => adapter.readStory(id);
    const show = (next: StoryRead) => {
      if (!current()) return;
      this.#reading += 1;
      this.#show(id, next);
    };
    // Giữ trang đang hiện trong lúc đọc, để Quyển đang thu và chỗ cuộn không đổi.
    const refresh = async () => {
      if (!this.#mounted) {
        onchanged();
        return;
      }
      if (!current()) return;
      const reading = ++this.#reading;
      try {
        const next = await read();
        if (reading === this.#reading) this.#show(id, next);
      } catch (received) {
        if (reading !== this.#reading) return;
        this.#settled = reading;
        this.error = received;
      }
    };
    return { read, show, refresh };
  }

  // Ghi một điều của Truyện rồi đưa kết quả lên trang mà không đọc lại. Trang sửa được trong lúc còn đọc ngầm (phiếu
  // P-E79), nên `apply` nhận bản đang hiện lúc ghi xong, và lượt đọc còn chờ lúc đó có thể là bản trước khi ghi: bỏ
  // nó, đọc lại.
  async write<T>(
    id: StoryId,
    run: (library: LibraryAdapter) => Promise<T>,
    apply: (read: StoryRead, result: T) => void,
  ): Promise<void> {
    const { library, storyId, onchanged } = this.#options;
    const adapter = untrack(library);
    const memory = this.#memory(id);
    const result = await run(adapter);
    if (memory.data) apply(memory.data, result);
    if (!this.#mounted) onchanged();
    else if (untrack(storyId) === id && this.#reading !== this.#settled)
      this.#readBehind(id, adapter, (show) => show?.());
  }

  // Đổi tên rồi nhớ tên cũ cho Ctrl+Z.
  #rename(
    id: StoryId,
    target: RenameTarget,
    opId: OpId,
    title: string,
  ): Promise<void> {
    const adapter = untrack(this.#options.library);
    const data = this.#memory(id).data;
    const from = (data && target.find(data)?.title) ?? "";
    const rename = async () => {
      let to = title;
      await this.write(
        id,
        async (library) => {
          const renamed = await target.send(library, opId, title);
          to = renamed.title;
          return renamed;
        },
        (read, renamed) => {
          const item = target.find(read);
          if (item) item.title = renamed.title;
        },
      );
      const { refresh } = this.readerOf(id);
      rememberRename(adapter, id, target, { from, to }, refresh);
    };
    return whileWriting(rename());
  }

  renameStory(id: StoryId, opId: OpId, title: string): Promise<void> {
    const target: RenameTarget = {
      untitled: t("library.story.untitled"),
      find: (read) => read.story.story,
      send: (library, op, next) => library.renameStory(op, id, next),
    };
    return this.#rename(id, target, opId, title);
  }

  renameVolume(
    id: StoryId,
    volumeId: VolumeId,
    opId: OpId,
    title: string,
  ): Promise<void> {
    const target: RenameTarget = {
      untitled: t("library.story.volume_untitled"),
      find: ({ story }) =>
        story.volumes.find(({ volume_id }) => volume_id === volumeId),
      send: (library, op, next) => library.renameVolume(op, id, volumeId, next),
    };
    return this.#rename(id, target, opId, title);
  }

  renameChapter(
    id: StoryId,
    chapterId: ChapterId,
    opId: OpId,
    title: string,
  ): Promise<void> {
    const target: RenameTarget = {
      untitled: t("library.chapter.untitled"),
      find: ({ chapters }) =>
        chapters.find(({ chapter_id }) => chapter_id === chapterId),
      send: (library, op, next) =>
        library.renameChapter(op, id, chapterId, next),
    };
    return this.#rename(id, target, opId, title);
  }

  // Chương mới ở cuối mạch ngoài Quyển (`null`) hoặc cuối một Quyển, rồi mở Doc chính của nó trong Studio. `spot` là
  // nút đã bấm; hai nút không đứng trong một Quyển thì thông báo nói Chương đã vào đâu.
  async createChapter(
    volumeId: VolumeId | null,
    spot: CreateSpot,
  ): Promise<void> {
    const { library, openDoc } = this.#options;
    if (this.creating !== null || !this.loaded) return;
    const { story, context_id, volumes } = this.loaded.story;
    const { story_id } = story;
    this.creating = spot;
    this.createError = null;
    if (this.#chapterOp?.volumeId !== volumeId)
      this.#chapterOp = { volumeId, opId: newOpId() };
    try {
      const created = await library().createChapter({
        op_id: this.#chapterOp.opId,
        story_id,
        context_id,
        volume_id: volumeId,
      });
      this.#chapterOp = null;
      if (!created.reused)
        blockUndo(
          { story: story_id, inLibrary: false },
          noUndoText(created.chapter_no),
        );
      openDoc({ context_id, doc_id: created.doc_id });
      const named = volumes.length > 0 && spot !== volumeId;
      const volume =
        volumes.findIndex(({ volume_id }) => volume_id === volumeId) + 1;
      const message = named
        ? placedText(created, volume)
        : insertedText(created);
      if (message !== null) showToast({ message });
    } catch (error) {
      this.createError = { spot, error };
    } finally {
      this.creating = null;
    }
  }
}

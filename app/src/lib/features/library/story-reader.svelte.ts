// Dữ liệu của trang Truyện và trang Quyển: một lượt đọc Truyện kèm mọi Chương, đọc lại tại chỗ sau mỗi lần ghi, và
// tạo Chương mới (phiếu P-E02).
import { onMount, untrack } from "svelte";
import { newOpId } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { OpId } from "../../types/gen/OpId";
import type { StoryId } from "../../types/gen/StoryId";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { LibraryAdapter, StoryRead } from "./library-adapter";

interface ReaderOptions {
  library: () => LibraryAdapter;
  storyId: () => StoryId;
  // Tăng khi Truyện vừa đổi từ một trang khác, ví dụ Hoàn tác bấm sau khi đã rời trang.
  version: () => number;
  // Trang này đã gỡ mà Truyện vừa đổi: nhờ vỏ báo trang đang hiện.
  onchanged: () => void;
  openDoc: (target: DocTarget) => void;
}

export class StoryReader {
  loaded = $state<StoryRead | null>(null);
  error = $state.raw<unknown>(null);
  // Đích của lượt tạo Chương đang chạy; một lượt một lúc. `undefined` là không có lượt nào.
  creating = $state<VolumeId | null | undefined>(undefined);
  createError = $state.raw<{
    volumeId: VolumeId | null;
    error: unknown;
  } | null>(null);

  #attempt = $state(0);
  #options: ReaderOptions;
  #mounted = true;
  // Lượt đọc sau cùng; kết quả của lượt cũ thì bỏ.
  #reading = 0;
  // `op_id` của lượt tạo Chương chưa có kết quả, kèm Quyển đích (`null` là cuối Truyện, ngoài Quyển).
  // Bấm lại cùng đích gửi lại cùng `op_id` (MHT-06); xong thì bỏ.
  #chapterOp: { volumeId: VolumeId | null; opId: OpId } | null = null;

  constructor(options: ReaderOptions) {
    this.#options = options;
    onMount(() => () => (this.#mounted = false));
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
      this.loaded = null;
      this.error = null;
      const reading = ++this.#reading;
      untrack(options.library)
        .readStory(id)
        .then(
          (read) => {
            if (reading === this.#reading) this.loaded = read;
          },
          (received: unknown) => {
            if (reading === this.#reading) this.error = received;
          },
        );
    });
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
      this.loaded = next;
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
        if (reading === this.#reading) this.loaded = next;
      } catch (received) {
        if (reading === this.#reading) this.error = received;
      }
    };
    return { read, show, refresh };
  }

  // Chương mới ở cuối Truyện (ngoài Quyển) hoặc cuối một Quyển, rồi mở Doc chính của nó trong Studio.
  async createChapter(volumeId: VolumeId | null): Promise<void> {
    const { library, openDoc } = this.#options;
    if (this.creating !== undefined || !this.loaded) return;
    const { story, context_id } = this.loaded.story;
    this.creating = volumeId;
    this.createError = null;
    if (this.#chapterOp?.volumeId !== volumeId)
      this.#chapterOp = { volumeId, opId: newOpId() };
    try {
      const { doc_id, chapter_no, renumbered_count } =
        await library().createChapter({
          op_id: this.#chapterOp.opId,
          story_id: story.story_id,
          context_id,
          volume_id: volumeId,
        });
      this.#chapterOp = null;
      openDoc({ context_id, doc_id });
      if (chapter_no !== null && renumbered_count > 0)
        showToast({
          message: t("library.story.chapter_inserted", {
            number: chapter_no,
            count: renumbered_count,
          }),
        });
    } catch (error) {
      this.createError = { volumeId, error };
    } finally {
      this.creating = undefined;
    }
  }
}

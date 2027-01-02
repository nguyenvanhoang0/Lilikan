// Giao diện đọc hẹp của trang Thư viện (phiếu P-B10, quyết định B05-Q6): chỉ gồm trường lõi trả qua các lệnh
// `lib_*`, không bịa trường lõi chưa có (bìa đã giải, số chữ trên Kệ). Bản thảo thêm ở P-B59. Adapter thật và mẫu
// dựng từ cùng `WritingCommands`, nên cùng kiểu và cùng cách đổi trang Kệ sang `offset`/`limit`.
import type { WritingCommands } from "../../bridge/commands";
import { answered } from "../../bridge/deadline";
import { isAppError } from "../../bridge/gen/commands";
import {
  FIRST_CHAPTER_KEY,
  QUOTE_STYLE_KEY,
  readStorySettings,
  writeStorySetting,
  type StorySettings,
} from "../../bridge/story-settings";
import type { QuoteStyle } from "../../editor/auto-pair";
import type { AppError } from "../../types/gen/AppError";
import type { Chapter } from "../../types/gen/Chapter";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { ContextId } from "../../types/gen/ContextId";
import type { CoverChange } from "../../types/gen/CoverChange";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { LibChapterCreateRes } from "../../types/gen/LibChapterCreateRes";
import type { LibChapterListRes } from "../../types/gen/LibChapterListRes";
import type { LibChapterStagesGetRes } from "../../types/gen/LibChapterStagesGetRes";
import type { LibChaptersMoveReq } from "../../types/gen/LibChaptersMoveReq";
import type { LibChaptersMoveRes } from "../../types/gen/LibChaptersMoveRes";
import type { LibProgressConfirmReq } from "../../types/gen/LibProgressConfirmReq";
import type { LibDocPlaceGetRes } from "../../types/gen/LibDocPlaceGetRes";
import type { LibDraftListRes } from "../../types/gen/LibDraftListRes";
import type { LibImageImportRes } from "../../types/gen/LibImageImportRes";
import type { LibImageListRes } from "../../types/gen/LibImageListRes";
import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
import type { LibVolumeCreateRes } from "../../types/gen/LibVolumeCreateRes";
import type { LibraryId } from "../../types/gen/LibraryId";
import type { OpId } from "../../types/gen/OpId";
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import { PARAMS } from "../../types/gen/params";
import type { ShelfSort } from "../../types/gen/ShelfSort";
import type { ShelfStory } from "../../types/gen/ShelfStory";
import type { Story } from "../../types/gen/Story";
import type { StoryId } from "../../types/gen/StoryId";
import type { Volume } from "../../types/gen/Volume";
import type { VolumeId } from "../../types/gen/VolumeId";
import { DEFAULT_SHELF_PAGE_SIZE } from "../../workspace/shelf-pages";

// Kệ cần biết cỡ trang để tính số trang nên adapter luôn gửi `limit`.
export { DEFAULT_SHELF_PAGE_SIZE };

export interface ShelfQuery {
  // Trang bắt đầu từ 1. Cỡ trang trống dùng `lib.page_size`.
  readonly page: number;
  readonly page_size: number | null;
  // Vắng là mọi Truyện, theo thứ tự Kệ.
  readonly title_filter?: string;
  readonly sort?: ShelfSort | null;
}

export interface ShelfPage {
  readonly stories: ShelfStory[];
  readonly total_stories: number;
  readonly page: number;
  readonly page_size: number;
  readonly library_id: LibraryId | null;
  // Trống ở kho chỉ đọc chưa có phạm vi Thư viện: không có nơi chứa bản thảo độc lập.
  readonly library_context_id: ContextId | null;
}

// Chỗ chứa Bản thảo: Thư viện, Truyện (ngữ cảnh chính) hoặc một Quyển của Truyện.
export interface DraftHome {
  readonly context_id: ContextId;
  readonly volume_id: VolumeId | null;
}

export type StoryDetails = LibStoryGetRes;

export type ChapterScope =
  | { readonly kind: "story" }
  | { readonly kind: "volume"; readonly volume_id: VolumeId }
  | { readonly kind: "outside_volume" };

export interface NewChapter {
  readonly op_id: OpId;
  readonly story_id: StoryId;
  readonly context_id: ContextId;
  readonly volume_id: VolumeId | null;
}

export interface DraftDestination {
  readonly story_id: StoryId;
  readonly volume_id: VolumeId | null;
}

export interface ChapterPlace {
  readonly volume_id: VolumeId | null;
  // `null` là cuối Quyển, hoặc sau Chương ngoài Quyển cuối cùng.
  readonly after_chapter_id: ChapterId | null;
}

// Truyện kèm mọi Chương theo thứ tự kể, đọc một lượt cho trang Truyện và trang Quyển.
export interface StoryRead {
  readonly story: StoryDetails;
  readonly chapters: Chapter[];
  // Dấu thứ tự kể đọc cùng lượt với `chapters`, gửi lại khi gom Chương (phiếu P-E11).
  readonly stamp: string | null;
  // Số của Chương đầu tiên trong dãy chính (phiếu P-G69).
  readonly first_chapter_no: number;
  // Cách đánh số của các loại và nhãn của mọi Chương. Đọc lỗi thì trống, kèm lỗi; danh sách vẫn dùng được.
  readonly stages: LibChapterStagesGetRes | null;
  readonly stages_error: unknown;
}

export interface StoryHome {
  readonly story_id: StoryId;
  readonly context_id: ContextId;
}

// Lượt đổi số của Chương đầu tiên vừa ghi xong (phiếu P-G69). `own` là giá trị riêng trước đó, để Hoàn tác đặt lại;
// `null` là Truyện chưa đặt riêng.
export interface FirstChapterChange {
  readonly number: number;
  readonly own: number | null;
}

export interface LibraryAdapter {
  listShelf(query: ShelfQuery): Promise<ShelfPage>;
  getStory(storyId: StoryId): Promise<StoryDetails>;
  listChapters(
    storyId: StoryId,
    scope: ChapterScope,
  ): Promise<LibChapterListRes>;
  readStory(storyId: StoryId): Promise<StoryRead>;
  // Mọi mutation có hạn chờ, trừ `importImage`. Gửi lại cùng `op_id` khi lượt trước chưa có kết quả (MHT-06) trả lại cùng Truyện, Chương.
  createStory(opId: OpId): Promise<StoryId>;
  createChapter(chapter: NewChapter): Promise<LibChapterCreateRes>;
  // `null` là Thư viện. Trả `null` khi kho chưa có phạm vi Thư viện để chứa. Đã có bản thảo trống ở chỗ đó thì
  // lõi trả lại bản đó, nên luôn mở bằng đích trả về chứ không bằng `op_id`.
  createDraft(opId: OpId, home: DraftHome | null): Promise<DocTarget | null>;
  // Một lượt `[thu_vien] ban_thao_moi_lan` dòng từ `offset`, bản sửa gần nhất trước.
  listDrafts(home: DraftHome, offset: number): Promise<LibDraftListRes>;
  // Mọi Truyện trên Kệ, cho hộp chọn nơi nhận.
  listStories(): Promise<Story[]>;
  // `null` khi Doc không còn ở ngữ cảnh đó.
  findDoc(target: DocTarget): Promise<LibDocPlaceGetRes | null>;
  // Dời Bản thảo độc lập vào Truyện; trả đích mới của cùng Doc.
  moveDraft(
    opId: OpId,
    draft: DocTarget,
    to: DraftDestination,
  ): Promise<DocTarget>;
  draftToChapter(
    opId: OpId,
    draft: DocTarget,
    place: ChapterPlace,
  ): Promise<ChapterId>;
  // `reused`: Truyện đang có Quyển trống nên lõi mở lại Quyển đó.
  createVolume(opId: OpId, storyId: StoryId): Promise<LibVolumeCreateRes>;
  // Xóa Quyển khi đọc lại thấy không có Chương, không có bản thảo. `false`: đã có nội dung, không xóa.
  deleteEmptyVolume(
    opId: OpId,
    home: StoryHome,
    volumeId: VolumeId,
  ): Promise<boolean>;
  // `before_chapter_id` trống là cuối Truyện.
  moveChapter(
    opId: OpId,
    home: StoryHome,
    chapterId: ChapterId,
    to: {
      readonly volume_id: VolumeId | null;
      readonly before_chapter_id: ChapterId | null;
    },
  ): Promise<unknown>;
  // Dời nhiều Chương trong một lượt ghi, kể cả tạo Quyển mới (phiếu P-E11).
  moveChapters(req: LibChaptersMoveReq): Promise<LibChaptersMoveRes>;
  undoMoveChapters(opId: OpId, moveOpId: OpId): Promise<unknown>;
  // `op_id` cũng là ID của mốc.
  confirmStage(req: LibProgressConfirmReq): Promise<unknown>;
  undoStage(progressId: string): Promise<unknown>;
  // Đổi tên trả bản ghi sau khi ghi: tên lõi giữ có thể khác chữ đã gõ (bỏ khoảng trắng hai đầu).
  renameStory(opId: OpId, storyId: StoryId, title: string): Promise<Story>;
  renameVolume(
    opId: OpId,
    storyId: StoryId,
    volumeId: VolumeId,
    title: string,
  ): Promise<Volume>;
  renameChapter(
    opId: OpId,
    storyId: StoryId,
    chapterId: ChapterId,
    title: string,
  ): Promise<Chapter>;
  // Đổi hoặc bỏ bìa (P-B58). Bỏ bìa không xóa ảnh khỏi thư viện ảnh.
  changeStoryCover(
    opId: OpId,
    storyId: StoryId,
    cover: CoverChange,
  ): Promise<Story>;
  changeVolumeCover(
    opId: OpId,
    storyId: StoryId,
    volumeId: VolumeId,
    cover: CoverChange,
  ): Promise<Volume>;
  // Một lượt `[thu_vien] anh_moi_luot` ảnh từ `offset`: ảnh riêng của Truyện và ảnh Thư viện, mới nhất trước.
  listImages(
    storyId: StoryId,
    offset: number,
    nameFilter: string,
  ): Promise<LibImageListRes>;
  // Mở hộp chọn tệp. Gửi lại cùng `op_id` dùng lại tệp đã chọn, không mở hộp lần nữa.
  importImage(opId: OpId): Promise<LibImageImportRes>;
  // Hai thiết lập riêng của Truyện (phiếu P-G69).
  readStorySettings(storyId: StoryId): Promise<StorySettings>;
  // `null` bỏ giá trị riêng, Truyện theo lại bộ đã nhận hoặc theo máy.
  setQuoteStyle(
    opId: OpId,
    storyId: StoryId,
    value: QuoteStyle | null,
  ): Promise<void>;
  setFirstChapter(
    opId: OpId,
    storyId: StoryId,
    value: number | null,
  ): Promise<void>;
  // Chỉ có ID thì `mime` trống: trình duyệt tự nhận loại ảnh từ byte.
  readImage(assetId: string, mime?: string): Promise<Blob>;
}

// Lỗi như lõi trả khi không còn đối tượng.
export function objectMissing(): AppError {
  const code = ERROR_CODE["notfound.object"];
  return { code, retry: ERROR_RETRY[code], detail: null, fields: null };
}

export function libraryAdapter(
  commands: Pick<
    WritingCommands,
    | "libShelfList"
    | "libStoryGet"
    | "libChapterList"
    | "libStoryCreate"
    | "libChapterCreate"
    | "libChapterMove"
    | "libChapterStagesGet"
    | "libChaptersMove"
    | "libChaptersMoveUndo"
    | "libProgressConfirm"
    | "libProgressUndo"
    | "libVolumeCreate"
    | "libVolumeDelete"
    | "libStoryUpdate"
    | "libVolumeUpdate"
    | "libChapterUpdate"
    | "libDraftList"
    | "libDraftMove"
    | "libDraftToChapter"
    | "libDocPlaceGet"
    | "libImageImport"
    | "libImageList"
    | "libImageRead"
    | "edDocCreate"
    | "cfgScopeGet"
    | "cfgScopeSet"
  >,
): LibraryAdapter {
  async function readPlaces(story_id: StoryId) {
    const [story, { chapters, stamp, first_chapter_no }] = await Promise.all([
      commands.libStoryGet({ story_id }),
      commands.libChapterList({
        story_id,
        context_id: null,
        scope: "story",
        volume_id: null,
      }),
    ]);
    return { story, chapters, stamp, first_chapter_no };
  }

  async function readStory(story_id: StoryId): Promise<StoryRead> {
    const [places, stages] = await Promise.all([
      readPlaces(story_id),
      commands.libChapterStagesGet({ story_id, context_id: null }).then(
        (read) => ({ stages: read, stages_error: null }),
        (stages_error: unknown) => ({ stages: null, stages_error }),
      ),
    ]);
    return { ...places, ...stages };
  }

  return {
    readStory,
    async listShelf({ page, page_size, title_filter, sort }) {
      const size = page_size ?? DEFAULT_SHELF_PAGE_SIZE;
      const res = await commands.libShelfList({
        offset: (page - 1) * size,
        limit: size,
        title_filter: title_filter || null,
        sort: sort ?? null,
      });
      return { ...res, page, page_size: size };
    },
    getStory: (storyId) => commands.libStoryGet({ story_id: storyId }),
    listChapters: (storyId, scope) =>
      commands.libChapterList({
        story_id: storyId,
        context_id: null,
        scope: scope.kind,
        volume_id: scope.kind === "volume" ? scope.volume_id : null,
      }),
    async createStory(opId) {
      return (
        await answered(
          "libStoryCreate",
          commands.libStoryCreate({ op_id: opId }),
        )
      ).story_id;
    },
    createChapter: (chapter) =>
      answered("libChapterCreate", commands.libChapterCreate(chapter)),
    async createDraft(op_id, home) {
      let context_id = home?.context_id ?? null;
      if (home === null) {
        const shelf = await answered(
          "libShelfList",
          commands.libShelfList({
            offset: 0,
            limit: 1,
            title_filter: null,
            sort: null,
          }),
        );
        context_id = shelf.library_context_id;
      }
      if (context_id === null) return null;
      const { doc_id } = await answered(
        "edDocCreate",
        commands.edDocCreate({
          op_id,
          context_id,
          ...(home?.volume_id ? { volume_id: home.volume_id } : {}),
          title: "",
          doc_kind: "prose",
          // Trống: lõi lấy ngôn ngữ của chỗ chứa (P-A59).
          language_tag: "",
        }),
      );
      return { context_id, doc_id };
    },
    listDrafts: ({ context_id, volume_id }, offset) =>
      commands.libDraftList({
        context_id,
        volume_id,
        offset,
        limit: PARAMS.thu_vien.ban_thao_moi_lan,
      }),
    async listStories() {
      const read = (offset: number, limit: number) =>
        commands.libShelfList({
          offset,
          limit,
          title_filter: null,
          sort: null,
        });
      const first = await read(0, DEFAULT_SHELF_PAGE_SIZE);
      const shown = first.stories.length;
      const rest = first.total_stories - shown;
      if (rest <= 0) return first.stories;
      const known = new Set(first.stories.map((story) => story.story_id));
      const { stories } = await read(shown, rest);
      return [
        ...first.stories,
        ...stories.filter((story) => !known.has(story.story_id)),
      ];
    },
    async findDoc({ context_id, doc_id }) {
      try {
        return await commands.libDocPlaceGet({ context_id, doc_id });
      } catch (received) {
        if (isAppError(received) && received.code.startsWith("notfound."))
          return null;
        throw received;
      }
    },
    async moveDraft(op_id, { context_id, doc_id }, to) {
      const moved = await answered(
        "libDraftMove",
        commands.libDraftMove({
          op_id,
          doc_id,
          from_context_id: context_id,
          ...to,
        }),
      );
      return { context_id: moved.context_id, doc_id };
    },
    async draftToChapter(op_id, { context_id, doc_id }, place) {
      const created = await answered(
        "libDraftToChapter",
        commands.libDraftToChapter({
          op_id,
          context_id,
          doc_id,
          ...place,
        }),
      );
      return created.chapter_id;
    },
    createVolume: (op_id, story_id) =>
      answered(
        "libVolumeCreate",
        commands.libVolumeCreate({ op_id, story_id }),
      ),
    async deleteEmptyVolume(op_id, { story_id, context_id }, volume_id) {
      const { story, chapters } = await answered(
        "libStoryGet",
        readPlaces(story_id),
      );
      // Lượt trước hết hạn chờ nhưng lõi đã xóa.
      if (!story.volumes.some((item) => item.volume_id === volume_id))
        return true;
      if (chapters.some((item) => item.volume_id === volume_id)) return false;
      const { total } = await answered(
        "libDraftList",
        commands.libDraftList({
          context_id,
          volume_id,
          offset: 0,
          limit: 1,
        }),
      );
      if (total > 0) return false;
      await answered(
        "libVolumeDelete",
        commands.libVolumeDelete({
          op_id,
          story_id,
          volume_id,
          context_id,
          mode: null,
        }),
      );
      return true;
    },
    moveChapter: (op_id, home, chapter_id, to) =>
      answered(
        "libChapterMove",
        commands.libChapterMove({ op_id, ...home, chapter_id, ...to }),
      ),
    moveChapters: (req) =>
      answered("libChaptersMove", commands.libChaptersMove(req)),
    undoMoveChapters: (op_id, move_op_id) =>
      answered(
        "libChaptersMoveUndo",
        commands.libChaptersMoveUndo({ op_id, move_op_id }),
      ),
    confirmStage: (req) =>
      answered("libProgressConfirm", commands.libProgressConfirm(req)),
    undoStage: (progress_id) =>
      answered("libProgressUndo", commands.libProgressUndo({ progress_id })),
    renameStory: (op_id, story_id, title) =>
      answered(
        "libStoryUpdate",
        commands.libStoryUpdate({ op_id, story_id, title }),
      ),
    renameVolume: (op_id, story_id, volume_id, title) =>
      answered(
        "libVolumeUpdate",
        commands.libVolumeUpdate({ op_id, story_id, volume_id, title }),
      ),
    renameChapter: (op_id, story_id, chapter_id, title) =>
      answered(
        "libChapterUpdate",
        commands.libChapterUpdate({ op_id, story_id, chapter_id, title }),
      ),
    changeStoryCover: (op_id, story_id, cover) =>
      answered(
        "libStoryUpdate",
        commands.libStoryUpdate({ op_id, story_id, cover }),
      ),
    changeVolumeCover: (op_id, story_id, volume_id, cover) =>
      answered(
        "libVolumeUpdate",
        commands.libVolumeUpdate({ op_id, story_id, volume_id, cover }),
      ),
    // `limit` trống: lõi tự dùng `anh_moi_luot`.
    listImages: (story_id, offset, name_filter) =>
      commands.libImageList({ story_id, offset, limit: null, name_filter }),
    // Không có hạn chờ: lượt này còn chờ tác giả chọn tệp.
    importImage: (op_id) => commands.libImageImport({ op_id }),
    readStorySettings: (storyId) => readStorySettings(commands, storyId),
    setQuoteStyle: (opId, storyId, value) =>
      writeStorySetting(commands, opId, storyId, QUOTE_STYLE_KEY, value),
    setFirstChapter: (opId, storyId, value) =>
      writeStorySetting(commands, opId, storyId, FIRST_CHAPTER_KEY, value),
    async readImage(asset_id, mime) {
      const bytes = await commands.libImageRead({ asset_id });
      if (!(bytes instanceof ArrayBuffer))
        throw new TypeError("Image response is not binary");
      return new Blob([bytes], { type: mime ?? "" });
    },
  };
}

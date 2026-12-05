import type { AppError } from "../types/gen/AppError";
import type { DocId } from "../types/gen/DocId";
import type { LibraryId } from "../types/gen/LibraryId";
import type { StoryId } from "../types/gen/StoryId";
import type { VolumeId } from "../types/gen/VolumeId";
import { ERROR_CODE, ERROR_RETRY } from "../types/gen/codes";
import coverUrl from "./wind-wharf.png";
import { SAMPLE_WORKSPACE } from "./workspace";
import type {
  Asset,
  Chapter,
  Doc,
  ReviewItem,
  SharedRef,
  Story,
  Volume,
} from "./workspace";

type Draft = Pick<Doc, "doc_id" | "title" | "language_tag">;
type StoryCard = Story & { cover: (Asset & { src: string }) | null };

export interface LibraryShelf {
  library_id: LibraryId;
  stories: StoryCard[];
  drafts: Draft[];
}

export interface StoryDetails extends StoryCard {
  volumes: Volume[];
  chapter_count: number;
  shared_refs: (SharedRef & { doc: Draft | null })[];
  review_queue: ReviewItem[];
}

// Kiểu đọc của vỏ trong P-D01. P-B03 có thể dùng cùng kiểu khi lắp adapter thật.
export interface LibraryAdapter {
  listShelf(): Promise<LibraryShelf>;
  getStory(storyId: StoryId): Promise<StoryDetails>;
  listChapters(
    storyId: StoryId,
    volumeId?: VolumeId | null,
  ): Promise<Chapter[]>;
}

export interface StudioAdapter {
  openDoc(docId: DocId): Promise<Doc & { read_only: boolean }>;
}

function appError(code: keyof typeof ERROR_CODE): AppError {
  return {
    code: ERROR_CODE[code],
    retry: ERROR_RETRY[code],
    detail: null,
    fields: null,
  };
}

function missingObject(): Promise<never> {
  // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Bridge IPC trả lỗi theo AppError.
  return Promise.reject(appError("notfound.object"));
}

function toDraft({ doc_id, title, language_tag }: Doc): Draft {
  return { doc_id, title, language_tag };
}

function createLibrary(workspace: typeof SAMPLE_WORKSPACE): LibraryAdapter {
  function toStoryCard(story: Story): StoryCard {
    const asset = workspace.asset_items.find(
      (item) => item.asset_id === story.cover_asset_id,
    );
    return { ...story, cover: asset ? { ...asset, src: coverUrl } : null };
  }

  return {
    listShelf() {
      return Promise.resolve({
        library_id: workspace.library_id,
        stories: workspace.stories.map(toStoryCard),
        drafts: workspace.docs
          .filter((doc) => doc.context_id === workspace.library_context_id)
          .map(toDraft),
      });
    },
    getStory(storyId) {
      const story = workspace.stories.find((item) => item.story_id === storyId);
      if (!story) return missingObject();

      const sharedRefs = workspace.scope_shared_refs
        .filter((ref) => ref.using_scope_id === storyId)
        .map((ref) => {
          const doc = workspace.docs.find(
            (item) => item.doc_id === ref.object_id,
          );
          return { ...ref, doc: doc ? toDraft(doc) : null };
        });
      return Promise.resolve(
        structuredClone({
          ...toStoryCard(story),
          volumes: workspace.volumes.filter(
            (volume) => volume.story_id === storyId,
          ),
          chapter_count: workspace.chapters.filter(
            (chapter) => chapter.story_id === storyId,
          ).length,
          shared_refs: sharedRefs,
          review_queue: workspace.review_queue.filter(
            (item) => item.scope_id === storyId,
          ),
        }),
      );
    },
    listChapters(storyId, volumeId) {
      if (!workspace.stories.some((story) => story.story_id === storyId)) {
        return missingObject();
      }
      if (
        volumeId != null &&
        !workspace.volumes.some(
          (volume) =>
            volume.story_id === storyId && volume.volume_id === volumeId,
        )
      ) {
        return missingObject();
      }
      return Promise.resolve(
        structuredClone(
          workspace.chapters.filter(
            (chapter) =>
              chapter.story_id === storyId &&
              (volumeId === undefined || chapter.volume_id === volumeId),
          ),
        ),
      );
    },
  };
}

function createStudio(readOnly: boolean): StudioAdapter {
  return {
    openDoc(docId) {
      const doc = SAMPLE_WORKSPACE.docs.find((item) => item.doc_id === docId);
      if (!doc) return missingObject();
      return Promise.resolve({ ...structuredClone(doc), read_only: readOnly });
    },
  };
}

export const SAMPLE_LIBRARY = createLibrary(SAMPLE_WORKSPACE);
export const EMPTY_SAMPLE_LIBRARY = createLibrary({
  ...SAMPLE_WORKSPACE,
  stories: [],
  docs: [],
});
export const SAMPLE_STUDIO = createStudio(false);
export const READ_ONLY_SAMPLE_STUDIO = createStudio(true);
export const SAMPLE_SAVE_ERROR = appError("db.disk_full");
export const SAMPLE_EDIT_RIGHTS_ERROR = appError("conflict.edit_rights");

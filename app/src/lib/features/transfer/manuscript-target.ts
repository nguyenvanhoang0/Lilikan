// Nơi nhận của lượt nhập bản thảo (phiếu P-F66): lựa chọn trên màn, dữ liệu của Truyện đang chọn, và chỗ các Chương
// mới đứng trong dãy số.
import type { AppCommands } from "../../bridge/app-commands";
import { MAIN_CHAPTER_KIND } from "../../bridge/chapter-kind";
import { readStorySettings } from "../../bridge/story-settings";
import { t } from "../../i18n/translate";
import type { Chapter } from "../../types/gen/Chapter";
import type { FileImportDestination } from "../../types/gen/FileImportDestination";
import type { FileImportQuoteStyle } from "../../types/gen/FileImportQuoteStyle";
import type { StoryId } from "../../types/gen/StoryId";
import type { VolumeId } from "../../types/gen/VolumeId";
import { placeIndex, volumeOrderPlace } from "../../workspace/chapter-place";

export const NEW_VOLUME = "new_volume";
export const STORY_END = "story_end";

// Trường `null` là tác giả chưa chỉnh: màn hiện giá trị điền sẵn.
export interface TargetForm {
  // `null` là Truyện mới.
  readonly storyId: StoryId | null;
  // `NEW_VOLUME`, `STORY_END` hoặc mã của một Quyển.
  readonly place: string | null;
  readonly title: string | null;
  readonly language: string | null;
  readonly first: string | null;
  readonly quote: FileImportQuoteStyle | null;
}

export const emptyTarget = (storyId: StoryId | null): TargetForm => ({
  storyId,
  place: null,
  title: null,
  language: null,
  first: null,
  quote: null,
});

export interface TargetStory {
  readonly storyId: StoryId;
  readonly volumes: readonly {
    readonly volume_id: VolumeId;
    readonly title: string;
  }[];
  // Chương đang dùng, theo thứ tự kể.
  readonly chapters: readonly Chapter[];
  // Loại Chương thuộc dãy số chính.
  readonly mainKinds: ReadonlySet<string>;
  readonly firstNumber: number;
  readonly quoteStyle: FileImportQuoteStyle;
}

export async function readTarget(
  app: AppCommands,
  story_id: StoryId,
): Promise<TargetStory> {
  const [story, list, stages, settings] = await Promise.all([
    app.libStoryGet({ story_id }),
    app.libChapterList({
      story_id,
      context_id: null,
      scope: "story",
      volume_id: null,
    }),
    app.libChapterStagesGet({ story_id, context_id: null }),
    readStorySettings(app, story_id),
  ]);
  return {
    storyId: story_id,
    volumes: story.volumes,
    chapters: list.chapters,
    mainKinds: new Set([
      MAIN_CHAPTER_KIND,
      ...stages.kinds
        .filter(({ numbering }) => numbering === "main_seq")
        .map(({ kind_id }) => kind_id),
    ]),
    firstNumber: settings.firstChapter.value,
    quoteStyle: settings.quoteStyle.value,
  };
}

// Chỗ đặt đang hiện. Tác giả chưa chọn thì nối vào cuối khi cả Truyện lẫn tệp đều không chia Quyển; một bên có Quyển thì
// là Quyển mới, để không mất cấp Quyển của tệp (ca 4, 4d).
export function placeOf(
  { place }: TargetForm,
  story: TargetStory | null,
  fileVolumes: number,
): string {
  const flat = story?.volumes.length === 0 && fileVolumes === 0;
  return place ?? (flat ? STORY_END : NEW_VOLUME);
}

// Chỉ Truyện mới và Quyển mới chứa được Quyển của tệp, như `takes_volumes` của lõi.
export const takesVolumes = ({ storyId }: TargetForm, place: string): boolean =>
  storyId === null || place === NEW_VOLUME;

export interface Placement {
  // Số của Chương có số đầu tiên trong lượt nhập.
  readonly first: number;
  // Khoảng số đang có của các Chương sẽ đứng sau lượt nhập; `null` khi nhập vào cuối.
  readonly later: readonly [number, number] | null;
}

export function placementOf(target: TargetStory, place: string): Placement {
  const { volumes, chapters, mainKinds, firstNumber } = target;
  const at = volumes.some(({ volume_id }) => volume_id === place)
    ? placeIndex(chapters, volumeOrderPlace(volumes, chapters, [], place))
    : chapters.length;
  const count = (list: readonly Chapter[]) =>
    list.filter(({ kind_id }) => mainKinds.has(kind_id)).length;
  const first = firstNumber + count(chapters.slice(0, at));
  const later = count(chapters.slice(at));
  return { first, later: later > 0 ? [first, first + later - 1] : null };
}

export function destinationOf(
  { storyId: story_id }: TargetForm,
  place: string,
  newStory: {
    readonly title: string;
    readonly language: string | null;
    readonly first: number | null;
    readonly quote: FileImportQuoteStyle | null;
  },
): FileImportDestination {
  if (story_id === null)
    return {
      kind: "new_story",
      title: newStory.title.trim() || null,
      language_tag: newStory.language,
      first_chapter_no: newStory.first,
      quote_style: newStory.quote,
    };
  if (place === NEW_VOLUME)
    return { kind: "new_volume", story_id, title: null };
  if (place === STORY_END) return { kind: "story_end", story_id };
  return { kind: "volume", story_id, volume_id: place as VolumeId };
}

export function volumeName(index: number, title: string): string {
  const number = index + 1;
  return title
    ? t("library.story.volume_full", { number, title })
    : t("library.story.volume_label", { number });
}

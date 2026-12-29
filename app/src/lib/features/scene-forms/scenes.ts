// Phép tính của cảnh ở nơi đang viết và Timeline độc lập (phiếu P-B71). Không đọc bộ mẫu, để phiếu nối lệnh dùng lại.
import type { ViewState } from "../../shell/view-state";
import type { TlChapterScenesGetRes } from "../../types/gen/TlChapterScenesGetRes";
import type { TlPartPlace } from "../../types/gen/TlPartPlace";

// Đoạn đếm từ 1, gồm cả hai đầu.
export interface Passage {
  readonly first: number;
  readonly last: number;
}

// Cảnh có phần bản văn nhưng neo của phần đó không còn chỗ trong bài.
export const LOST = "lost";
export type PartPassage = Passage | typeof LOST;

export interface ChapterItem {
  readonly chapter_id: string;
  // Null là Chương không đánh số.
  readonly chapter_no: number | null;
  readonly title: string;
}

export interface SceneItem {
  readonly scene_id: string;
  readonly title: string;
  // Null là cảnh không đặt loại.
  readonly type_code: string | null;
  // Tên loại do kho trả; thiếu thì dùng tên có sẵn theo mã.
  readonly type_name?: string;
  // Null khi Truyện chưa có Chương.
  readonly chapter_id: string | null;
  // Null là cảnh dự kiến, chưa gắn đoạn nào. Cảnh nhiều phần: chỗ của phần đầu tiên còn trong bài.
  readonly passage: PartPassage | null;
  // Chỗ của từng phần khi cảnh có nhiều phần trong Chương.
  readonly parts?: readonly PartPassage[];
  readonly fresh?: boolean;
}

export interface StoryChoice {
  readonly story_id: string;
  readonly title: string;
}

export interface TimelineItem {
  readonly story_title?: string | null;
  readonly timeline_id: string;
  readonly name: string;
  // Null là Timeline độc lập.
  readonly story_id: string | null;
  readonly count: number;
  readonly fresh?: boolean;
}

// Nơi đang viết: Chương của Truyện, bản thảo độc lập, hoặc Truyện chưa có Chương.
export type WritingPlace =
  | { readonly kind: "chapter"; readonly chapter: ChapterItem }
  | { readonly kind: "draft" }
  | { readonly kind: "no_chapter" };

// Phần chữ được chọn trong từng khối chữ của bài, theo thứ tự.
export interface SelectedBlock {
  readonly no: number;
  readonly text: string;
}

// Kho không ghi được thì mọi lệnh ghi mờ đi, vẫn xem được.
export function canWrite(state: ViewState): boolean {
  return state !== "read_only" && state !== "locked" && state !== "busy";
}

// `trim` bỏ cả U+00A0, U+202F, U+2007 (MHT-12).
export function hasText(text: string): boolean {
  return text.trim() !== "";
}

// Khối chỉ dính mép vùng chọn (không có chữ nào được chọn) không tính vào nơi gắn.
export function passageOf(blocks: readonly SelectedBlock[]): Passage | null {
  const filled = blocks.filter(({ text }) => hasText(text));
  const first = filled[0];
  const last = filled[filled.length - 1];
  return first && last ? { first: first.no, last: last.no } : null;
}

// Tên lấy sẵn: từ chữ đầu tiên tới hết mệnh đề đầu; hết đoạn cũng là hết mệnh đề. Không có chữ nào thì trả "".
export function sceneName(text: string): string {
  const start = text.search(/[\p{L}\p{N}]/u);
  if (start < 0) return "";
  const clause = text.slice(start).split(/[.,;:?!…\n]/u, 1)[0] ?? "";
  // Dấu ngoặc đóng và gạch còn lại ở cuối thuộc câu, không thuộc tên.
  return clause.replace(/[^\p{L}\p{N}\p{M}]+$/u, "");
}

interface ContentBlock {
  readonly type?: string;
  readonly attrs?: Record<string, unknown>;
  readonly content?: readonly ContentBlock[];
}

// ID các đoạn của một nội dung đã lưu, đếm như `paragraphIds` trên trình soạn.
export function contentParagraphs(content: unknown): string[] {
  const read = (block: ContentBlock): string[] =>
    block.type === "paragraph" || block.type === "heading"
      ? [String(block.attrs?.id)]
      : (block.content ?? []).flatMap(read);
  return read(content as ContentBlock);
}

// Đoạn đầu và đoạn cuối theo thứ tự hiện tại của bài; ID không còn thì mất chỗ.
export function passageAt(
  paragraphs: readonly string[],
  place: TlPartPlace | null,
): PartPassage {
  if (!place) return LOST;
  const first = paragraphs.indexOf(place.first_paragraph) + 1;
  const last = paragraphs.indexOf(place.last_paragraph) + 1;
  return first > 0 && last >= first ? { first, last } : LOST;
}

export const placedParts = (scene: SceneItem): Passage[] =>
  (scene.parts ?? [scene.passage]).filter(
    (part): part is Passage => part !== null && part !== LOST,
  );

// Cảnh của Chương và cảnh dự kiến cùng Quyển do kho trả, với số đoạn tính trên bài.
export function sceneItems(
  res: TlChapterScenesGetRes,
  chapterId: string | null,
  paragraphs: readonly string[],
): SceneItem[] {
  const typed = (code: string | null) => {
    const name = res.scene_types.find((type) => type.type_code === code)?.name;
    return {
      type_code: code,
      ...(name === undefined ? {} : { type_name: name }),
    };
  };
  return [
    ...res.scenes.map(({ scene_id, title, type_code, parts }) => {
      const places = parts.map(({ place }) => passageAt(paragraphs, place));
      const first: PartPassage = places.find((place) => place !== LOST) ?? LOST;
      return {
        scene_id,
        title,
        ...typed(type_code),
        chapter_id: chapterId,
        passage: first,
        parts: places,
      };
    }),
    ...res.planned.map(({ scene_id, title, type_code }) => ({
      scene_id,
      title,
      ...typed(type_code),
      chapter_id: chapterId,
      passage: null,
    })),
  ];
}

const sceneRank = ({ passage }: SceneItem) =>
  passage === null ? 2 : passage === LOST ? 1 : 0;

// Cảnh gắn đoạn xếp theo đoạn, rồi cảnh mất chỗ; cảnh dự kiến ở cuối theo thứ tự thêm.
export function scenesOfChapter(
  scenes: readonly SceneItem[],
  chapterId: string | null,
): SceneItem[] {
  return scenes
    .filter((scene) => scene.chapter_id === chapterId)
    .sort((a, b) => {
      const [at, to] = [a.passage, b.passage];
      if (at === null || to === null || at === LOST || to === LOST)
        return sceneRank(a) - sceneRank(b);
      return at.first - to.first || at.last - to.last;
    });
}

// Loại cảnh lấy theo cảnh ngay trước trong Chương; chưa có cảnh nào trước thì theo cảnh đầu tiên của Chương.
export function typeBefore(
  scenes: readonly SceneItem[],
  chapterId: string | null,
  passage: Passage | null,
  fallback: string,
): string {
  const inChapter = scenesOfChapter(scenes, chapterId);
  const before = passage
    ? inChapter.filter(
        ({ passage: at }) =>
          at !== null && at !== LOST && at.first <= passage.first,
      )
    : inChapter;
  return (before[before.length - 1] ?? inChapter[0])?.type_code ?? fallback;
}

export function timelineOfStory(
  timelines: readonly TimelineItem[],
  storyId: string,
): TimelineItem | undefined {
  return timelines.find((timeline) => timeline.story_id === storyId);
}

export function neighbourChapter(
  chapters: readonly ChapterItem[],
  chapterId: string,
  step: -1 | 1,
): ChapterItem | undefined {
  const index = chapters.findIndex((item) => item.chapter_id === chapterId);
  return index < 0 ? undefined : chapters[index + step];
}

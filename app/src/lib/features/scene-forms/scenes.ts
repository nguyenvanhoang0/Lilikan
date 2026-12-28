// Phép tính của cảnh ở nơi đang viết và Timeline độc lập (phiếu P-B71). Không đọc bộ mẫu, để phiếu nối lệnh dùng lại.
import type { ViewState } from "../../shell/view-state";

// Đoạn đếm từ 1, gồm cả hai đầu.
export interface Passage {
  readonly first: number;
  readonly last: number;
}

export interface ChapterItem {
  readonly chapter_id: string;
  readonly chapter_no: number;
  readonly title: string;
}

export interface SceneItem {
  readonly scene_id: string;
  readonly title: string;
  readonly type_code: string;
  // Null khi Truyện chưa có Chương.
  readonly chapter_id: string | null;
  // Null là cảnh dự kiến, chưa gắn đoạn nào.
  readonly passage: Passage | null;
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

// Cảnh gắn đoạn xếp theo đoạn; cảnh dự kiến ở cuối theo thứ tự thêm.
export function scenesOfChapter(
  scenes: readonly SceneItem[],
  chapterId: string | null,
): SceneItem[] {
  return scenes
    .filter((scene) => scene.chapter_id === chapterId)
    .sort((a, b) => {
      if (!a.passage || !b.passage)
        return Number(!a.passage) - Number(!b.passage);
      return (
        a.passage.first - b.passage.first || a.passage.last - b.passage.last
      );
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
        (scene) => scene.passage && scene.passage.first <= passage.first,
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

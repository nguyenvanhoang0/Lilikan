// Phép tính của cảnh ở nơi đang viết và Timeline độc lập (phiếu P-B71). Không đọc bộ mẫu, để phiếu nối lệnh dùng lại.
import type { ViewState } from "../../shell/view-state";
import type { TlChapterScene } from "../../types/gen/TlChapterScene";
import type { TlChapterScenesGetRes } from "../../types/gen/TlChapterScenesGetRes";
import type { TlPartPlace } from "../../types/gen/TlPartPlace";
import type { TlSceneOrigin } from "../../types/gen/TlSceneOrigin";
import type { TlTimeline } from "../../types/gen/TlTimeline";
import type { PendingWrite } from "../../workspace/pending-write";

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
  readonly summary?: string | null;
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
  // Cảnh bắt đầu ở Chương khác, chỉ còn phần ở Chương này (phiếu P-K46): không tính là cảnh của Chương.
  readonly origin?: TlSceneOrigin;
}

// Dải đoạn có chữ chưa thuộc cảnh nào (phiếu P-F14).
export interface SceneGap {
  // Khóa theo ID đoạn đầu, để dải đang tô còn nhận ra được khi bài đổi số đoạn.
  readonly gap_id: string;
  readonly passage: Passage;
}

export type ColumnRow =
  | { readonly kind: "scene"; readonly scene: SceneItem }
  | { readonly kind: "gap"; readonly gap: SceneGap };

// ID các đoạn của một bài theo thứ tự, và những đoạn không có chữ.
export interface DocParagraphs {
  readonly ids: readonly string[];
  readonly blank: readonly string[];
}

export interface StoryChoice {
  readonly story_id: string;
  readonly title: string;
}

// Lượt tạo Timeline đang chờ của một lần mở hộp. `own` sai khi lõi trả Timeline Truyện đã có từ trước.
export type TimelineWrite = PendingWrite<
  string,
  { readonly timeline: TlTimeline; readonly own: boolean }
>;

export interface TimelineItem {
  readonly story_title?: string | null;
  readonly timeline_id: string;
  readonly name: string;
  // Null là Timeline độc lập.
  readonly story_id: string | null;
  readonly count: number;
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
  readonly text?: string;
  readonly type?: string;
  readonly attrs?: Record<string, unknown>;
  readonly content?: readonly ContentBlock[];
}

const blockText = (block: ContentBlock): string =>
  block.text ?? (block.content ?? []).map(blockText).join("");

// Các đoạn của một nội dung đã lưu, đếm như `docParagraphs` trên trình soạn.
export function contentDoc(content: unknown): DocParagraphs {
  const read = (block: ContentBlock): ContentBlock[] =>
    block.type === "paragraph" || block.type === "heading"
      ? [block]
      : (block.content ?? []).flatMap(read);
  const idOf = (block: ContentBlock) => String(block.attrs?.id);
  const blocks = read(content as ContentBlock);
  return {
    ids: blocks.map(idOf),
    blank: blocks.filter((block) => !hasText(blockText(block))).map(idOf),
  };
}

export const contentParagraphs = (content: unknown): readonly string[] =>
  contentDoc(content).ids;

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
  const written = ({
    scene_id,
    title,
    summary,
    type_code,
    parts,
  }: TlChapterScene): SceneItem => {
    const places = parts.map(({ place }) => passageAt(paragraphs, place));
    return {
      scene_id,
      title,
      summary,
      ...typed(type_code),
      chapter_id: chapterId,
      passage: places.find((place) => place !== LOST) ?? LOST,
      parts: places,
    };
  };
  return [
    ...res.continued.map((scene) => ({
      ...written(scene),
      origin: { first_chapter: scene.first_chapter, follows: scene.follows },
    })),
    ...res.scenes.map(written),
    ...res.planned.map(({ scene_id, title, summary, type_code }) => ({
      scene_id,
      title,
      summary,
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

// Các dải đoạn liền nhau chưa thuộc cảnh nào; đoạn trống ở hai đầu bỏ đi, nên dải chỉ gồm đoạn trống thì không có.
export function sceneGaps(
  scenes: readonly SceneItem[],
  { ids, blank }: DocParagraphs,
): SceneGap[] {
  const empty = new Set(blank);
  const taken = new Set<number>();
  for (const { first, last } of scenes.flatMap(placedParts))
    for (let no = first; no <= last; no += 1) taken.add(no);
  const gaps: { first: number; last: number }[] = [];
  let open: { first: number; last: number } | undefined;
  ids.forEach((id, index) => {
    const no = index + 1;
    if (taken.has(no)) open = undefined;
    else if (!empty.has(id)) {
      if (open) open.last = no;
      else gaps.push((open = { first: no, last: no }));
    }
  });
  return gaps.map((passage) => ({
    gap_id: `gap:${ids[passage.first - 1] ?? ""}`,
    passage,
  }));
}

// Hàng của cột: dải chưa gắn cảnh đứng trước cảnh đầu tiên bắt đầu sau nó; cảnh mất chỗ và cảnh dự kiến ở cuối.
export function columnRows(
  scenes: readonly SceneItem[],
  gaps: readonly SceneGap[],
): ColumnRow[] {
  const rows: ColumnRow[] = [];
  let next = 0;
  for (const scene of scenes) {
    const at = scene.passage;
    for (; next < gaps.length; next += 1) {
      const gap = gaps[next];
      if (at !== null && at !== LOST && at.first < gap.passage.first) break;
      rows.push({ kind: "gap", gap });
    }
    rows.push({ kind: "scene", scene });
  }
  for (const gap of gaps.slice(next)) rows.push({ kind: "gap", gap });
  return rows;
}

// Các đoạn phải tô của hàng đang chọn, dù là cảnh hay dải chưa gắn.
export function rowPassages(
  key: string | null,
  scenes: readonly SceneItem[],
  gaps: readonly SceneGap[],
): Passage[] {
  const scene = scenes.find(({ scene_id }) => scene_id === key);
  if (scene) return placedParts(scene);
  return gaps.flatMap(({ gap_id, passage }) =>
    gap_id === key ? [passage] : [],
  );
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

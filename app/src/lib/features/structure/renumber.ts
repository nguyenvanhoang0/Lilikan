// Đánh số Chương và đổi chỗ kể, tính y như `read_chapters` và `lib_chapter_move` của lõi (phiếu P-B79).
// Hàm thuần: không đọc bộ mẫu, không ghi gì.
import type { ChapterId } from "../../types/gen/ChapterId";
import { placeIndex, type Place } from "../../workspace/chapter-place";
import type {
  ChapterKind,
  MoveRequest,
  Structure,
  StructureChapter,
  TargetVolume,
} from "./structure";

type Placed = Pick<StructureChapter, "chapter_id" | "volume_id" | "kind_id">;
export type ChapterNumbers = ReadonlyMap<ChapterId, number | null>;

// Dãy chính liền từ số đầu của Truyện theo cả Truyện, kể cả Chương ngoài Quyển; loại có dãy riêng đếm riêng từ 1;
// loại không đánh số thì trống.
export function numberChapters(
  chapters: readonly Placed[],
  kinds: readonly ChapterKind[],
  first: number,
): ChapterNumbers {
  const numbering = new Map(
    kinds.map((kind) => [kind.kind_id, kind.numbering]),
  );
  const counts = new Map<string, number>();
  return new Map(
    chapters.map(({ chapter_id, kind_id }) => {
      const rule = numbering.get(kind_id) ?? "none";
      if (rule === "none") return [chapter_id, null];
      // Mọi loại thuộc dãy chính đếm chung một dãy.
      const sequence = rule === "main_seq" ? "main" : `own/${kind_id}`;
      const number = (counts.get(sequence) ?? 0) + 1;
      counts.set(sequence, number);
      return [chapter_id, sequence === "main" ? first - 1 + number : number];
    }),
  );
}

// Dời các Chương tới `place`, giữ thứ tự giữa chúng.
export function moveChapters<T extends Placed>(
  chapters: readonly T[],
  ids: readonly ChapterId[],
  volume_id: T["volume_id"],
  place: Place,
): T[] {
  const moving = new Set(ids);
  const placed = (chapter: T): T => ({ ...chapter, volume_id });
  if (place === "keep")
    return chapters.map((item) =>
      moving.has(item.chapter_id) ? placed(item) : item,
    );
  const moved = chapters
    .filter((item) => moving.has(item.chapter_id))
    .map(placed);
  const rest = chapters.filter((item) => !moving.has(item.chapter_id));
  const at = placeIndex(rest, place);
  return [...rest.slice(0, at), ...moved, ...rest.slice(at)];
}

// Chỗ nhóm được gom sẽ đứng, trùng đuôi khóa `structure.dest.*`. `same_order`: cả Truyện giữ nguyên thứ tự kể.
export type GatherSpot =
  "keep" | "same_order" | "first" | "last" | "story_order";

// Gom Chương vào Quyển (phiếu P-K51): Chương kể trước Quyển vào đầu, kể sau vào cuối, xen giữa thì đứng yên.
// Quyển trống hoặc Quyển mới giữ chỗ kể.
function gatherChapters<T extends Placed>(
  chapters: readonly T[],
  ids: readonly ChapterId[],
  volume_id: T["volume_id"],
): { after: T[]; spot: GatherSpot } {
  const moving = new Set(ids);
  const isMoving = (item: T) => moving.has(item.chapter_id);
  const stays = (item: T) => item.volume_id === volume_id && !isMoving(item);
  const placed = (item: T): T =>
    isMoving(item) ? { ...item, volume_id } : item;
  const first = chapters.findIndex(stays);
  if (first < 0) return { after: chapters.map(placed), spot: "keep" };
  const end = chapters.findLastIndex(stays) + 1;
  const before = chapters.slice(0, first);
  const between = chapters.slice(first, end);
  const behind = chapters.slice(end);
  const head = before.filter(isMoving);
  const tail = behind.filter(isMoving);
  const after = [
    ...before.filter((item) => !isMoving(item)),
    ...[...head, ...between, ...tail].map(placed),
    ...behind.filter((item) => !isMoving(item)),
  ];
  const sameOrder = after.every(
    (item, index) => item.chapter_id === chapters[index]?.chapter_id,
  );
  const spot = sameOrder
    ? "same_order"
    : head.length === ids.length
      ? "first"
      : tail.length === ids.length
        ? "last"
        : "story_order";
  return { after, spot };
}

export interface NumberChange {
  readonly chapter: StructureChapter;
  readonly from: number | null;
  readonly to: number | null;
}

export interface MovePlan {
  // Đúng chỗ cũ: không có gì để ghi.
  readonly unchanged: boolean;
  readonly moved: readonly NumberChange[];
  // Chương khác đổi số làm việc, gồm cả Chương đã đăng, theo thứ tự kể đang có.
  readonly shifted: readonly NumberChange[];
  readonly request: MoveRequest;
}

// Id tạm của Quyển mới trong bản tính trước; lõi cấp id thật khi ghi.
const NEW_VOLUME = "new" as NonNullable<StructureChapter["volume_id"]>;

const targetId = (volume: TargetVolume) =>
  volume === "new" ? NEW_VOLUME : volume;

export function planMove(
  structure: Structure,
  ids: readonly ChapterId[],
  volume: TargetVolume,
  place: Place,
): MovePlan {
  const after = moveChapters(structure.chapters, ids, targetId(volume), place);
  return planOrder(structure, ids, volume, after);
}

export function planGather(
  structure: Structure,
  ids: readonly ChapterId[],
  volume: TargetVolume,
): MovePlan & { readonly spot: GatherSpot } {
  const { after, spot } = gatherChapters(
    structure.chapters,
    ids,
    targetId(volume),
  );
  return { ...planOrder(structure, ids, volume, after), spot };
}

// Quyển chọn sẵn ở hộp Gom: Quyển làm ít Chương đổi số nhất, bằng nhau thì Quyển đứng sau. Quyển trống luôn giữ
// mọi số nên không đem so; chỉ có Quyển trống thì chọn Quyển đầu, chưa có Quyển thì Quyển mới.
export function gatherVolume(
  { volumes, chapters, kinds, first_chapter_no }: Structure,
  ids: readonly ChapterId[],
): TargetVolume {
  const from = numberChapters(chapters, kinds, first_chapter_no);
  let chosen: TargetVolume = volumes[0]?.volume_id ?? "new";
  let fewest = Infinity;
  for (const { volume_id } of volumes) {
    const { after, spot } = gatherChapters(chapters, ids, volume_id);
    if (spot === "keep") continue;
    let changed = 0;
    if (spot !== "same_order")
      for (const [id, number] of numberChapters(after, kinds, first_chapter_no))
        if (number !== from.get(id)) changed += 1;
    if (changed <= fewest) {
      fewest = changed;
      chosen = volume_id;
    }
  }
  return chosen;
}

function planOrder(
  { rev, chapters, kinds, first_chapter_no }: Structure,
  ids: readonly ChapterId[],
  volume: TargetVolume,
  after: readonly StructureChapter[],
): MovePlan {
  const from = numberChapters(chapters, kinds, first_chapter_no);
  const to = numberChapters(after, kinds, first_chapter_no);
  const changes = chapters.map((chapter) => ({
    chapter,
    from: from.get(chapter.chapter_id) ?? null,
    to: to.get(chapter.chapter_id) ?? null,
  }));
  const moving = new Set(ids);
  return {
    unchanged: after.every(
      (item, index) =>
        item.chapter_id === chapters[index]?.chapter_id &&
        item.volume_id === chapters[index]?.volume_id,
    ),
    moved: changes.filter(({ chapter }) => moving.has(chapter.chapter_id)),
    shifted: changes.filter(
      (item) => !moving.has(item.chapter.chapter_id) && item.from !== item.to,
    ),
    request: {
      expected_rev: rev,
      volume,
      // Từ cuối lên: Chương đứng sau luôn đã ở chỗ mới khi được dùng làm mốc.
      moves: after
        .map(({ chapter_id }, index) => ({
          chapter_id,
          before_chapter_id: after[index + 1]?.chapter_id ?? null,
        }))
        .filter(({ chapter_id }) => moving.has(chapter_id))
        .reverse(),
    },
  };
}

// Số của Quyển mới nhận nhóm được gom: ngay trước Quyển đầu tiên có Chương đầu kể sau nhóm, không có thì cuối, như
// `place_gathered_volume` của lõi (phiếu P-A96).
export function gatheredVolumeNumber(
  { chapters, volumes }: Pick<Structure, "chapters" | "volumes">,
  ids: readonly ChapterId[],
  place: Place,
): number {
  const after = moveChapters(chapters, ids, NEW_VOLUME, place);
  const own = after.findIndex((item) => item.volume_id === NEW_VOLUME);
  const next = volumes.findIndex(
    ({ volume_id }) =>
      after.findIndex((item) => item.volume_id === volume_id) > own,
  );
  return (next < 0 ? volumes.length : next) + 1;
}

// Các đoạn số liền nhau, ví dụ [4, 5, 6, 9] thành [[4, 6], [9, 9]].
export function numberRanges(numbers: readonly number[]): [number, number][] {
  const ranges: [number, number][] = [];
  for (const number of [...numbers].sort((a, b) => a - b)) {
    const last = ranges.at(-1);
    if (last && number === last[1] + 1) last[1] = number;
    else ranges.push([number, number]);
  }
  return ranges;
}

// Đánh số Chương và đổi chỗ kể, tính y như `read_chapters` và `lib_chapter_move` của lõi (phiếu P-B79).
// Hàm thuần: không đọc bộ mẫu, không ghi gì.
import type { ChapterId } from "../../types/gen/ChapterId";
import type {
  ChapterKind,
  MoveRequest,
  Structure,
  StructureChapter,
  TargetVolume,
} from "./structure";

type Placed = Pick<StructureChapter, "chapter_id" | "volume_id" | "kind_id">;
export type ChapterNumbers = ReadonlyMap<ChapterId, number | null>;

// Chỗ đặt trong thứ tự kể. `keep` chỉ đổi Quyển, `end` là cuối Truyện.
export type Place =
  | "keep"
  | "end"
  | { readonly before: ChapterId }
  | { readonly after: ChapterId };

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

// Vị trí chen vào `rest`, danh sách không còn Chương đang dời.
export function placeIndex(
  rest: readonly Pick<Placed, "chapter_id">[],
  place: Place,
): number {
  if (typeof place === "string") return rest.length;
  const anchor = "before" in place ? place.before : place.after;
  const index = rest.findIndex((item) => item.chapter_id === anchor);
  // Mốc không còn thì xuống cuối, như lõi khi không có mốc.
  if (index < 0) return rest.length;
  return "before" in place ? index : index + 1;
}

// Chỗ mặc định khi đưa vào một Quyển: sau Chương cuối; Quyển trống hoặc Quyển mới giữ chỗ kể; ra ngoài Quyển
// thì cuối Truyện.
export function lastPlace(
  chapters: readonly Placed[],
  ids: readonly ChapterId[],
  volume: TargetVolume,
): Place {
  if (volume === null) return "end";
  const last = chapters.findLast(
    (item) => item.volume_id === volume && !ids.includes(item.chapter_id),
  );
  return last ? { after: last.chapter_id } : "keep";
}

// Chỗ của Chương trong một Quyển theo thứ tự Quyển, y như `volume_end` của lõi (phiếu P-G74): sau Chương cuối của
// chính Quyển đó; Quyển trống thì sau Chương cuối của Quyển gần nhất phía trước đã có Chương, không có thì ngay
// trước Chương đầu của Quyển gần nhất phía sau, mọi Quyển đều trống thì cuối Truyện. «Cuối», «đầu» tính theo thứ
// tự kể; `chapters` là các Chương không ở Lưu trữ, `ids` là các Chương đang dời.
export function volumeOrderPlace(
  volumes: readonly { readonly volume_id: string }[],
  chapters: readonly Pick<Placed, "chapter_id" | "volume_id">[],
  ids: readonly ChapterId[],
  volume: string,
): Place {
  const rest = chapters.filter((item) => !ids.includes(item.chapter_id));
  const at = volumes.findIndex((item) => item.volume_id === volume);
  for (const { volume_id } of volumes.slice(0, at + 1).reverse()) {
    const last = rest.findLast((item) => item.volume_id === volume_id);
    if (last) return { after: last.chapter_id };
  }
  for (const { volume_id } of volumes.slice(at + 1)) {
    const first = rest.find((item) => item.volume_id === volume_id);
    if (first) return { before: first.chapter_id };
  }
  return "end";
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

export function planMove(
  { rev, chapters, kinds, first_chapter_no }: Structure,
  ids: readonly ChapterId[],
  volume: TargetVolume,
  place: Place,
): MovePlan {
  const target = volume === "new" ? NEW_VOLUME : volume;
  const after = moveChapters(chapters, ids, target, place);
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

// Gom Chương và nhãn Chương của bộ lệnh mẫu (phiếu P-E11), theo cùng luật với `move_chapters`, `undo_move_chapters`,
// `confirm_progress` và `undo_progress` của lõi. Hàm ném mã lỗi qua `fail`.
import type { Chapter } from "../types/gen/Chapter";
import type { ChapterId } from "../types/gen/ChapterId";
import type { ChapterKindRow } from "../types/gen/ChapterKindRow";
import type { LibProgressConfirmReq } from "../types/gen/LibProgressConfirmReq";
import type { ProgressRow } from "../types/gen/ProgressRow";
import type { Volume } from "../types/gen/Volume";
import type { VolumeId } from "../types/gen/VolumeId";

export const SAMPLE_KINDS: readonly ChapterKindRow[] = [
  {
    kind_id: "main",
    name: "Chương",
    counts_in_order: true,
    numbering: "main_seq",
  },
  {
    kind_id: "side",
    name: "Ngoại truyện",
    counts_in_order: false,
    numbering: "own_seq",
  },
  {
    kind_id: "note",
    name: "Ghi chú",
    counts_in_order: false,
    numbering: "none",
  },
];

export interface SampleMark extends ProgressRow {
  chapter_id: ChapterId;
  revoked_utc_ms: number | null;
  // Mã lượt đặt nhãn nhiều Chương, trống ở nhãn đặt lẻ.
  batch_id?: string;
}

export interface SampleGather {
  // Thứ tự kể của cả Truyện trước lượt gom.
  order: ChapterId[];
  from: { chapter_id: ChapterId; volume_id: VolumeId | null }[];
  created: VolumeId | null;
  // Quyển đổi chỗ trong lượt (Quyển trống mở lại, hoặc Quyển được dời cùng Chương): Quyển đứng ngay sau nó trước và sau lượt gom (`null` là cuối danh sách).
  placed: {
    volume_id: VolumeId;
    from: VolumeId | null;
    to: VolumeId | null;
  } | null;
  // Chương đi theo Quyển lúc đang ở Lưu trữ: Hoàn tác không đòi chúng còn ở Lưu trữ hay đã lấy lại.
  hidden?: ChapterId[];
  // Lượt chỉ đổi chỗ Quyển không có Chương nào mang dấu đã hoàn tác.
  undone?: boolean;
}

type Placed = Pick<Volume, "volume_id">;

export function nextVolume(
  volumes: readonly Placed[],
  id: VolumeId,
): VolumeId | null {
  const index = volumes.findIndex((item) => item.volume_id === id);
  return volumes[index + 1]?.volume_id ?? null;
}

// Đưa Quyển tới ngay trước `before`, `null` hoặc mốc không còn thì xuống cuối.
export function placedBefore<T extends Placed>(
  volumes: readonly T[],
  id: VolumeId,
  before: VolumeId | null,
): T[] {
  const rest = volumes.filter((item) => item.volume_id !== id);
  const at = rest.findIndex((item) => item.volume_id === before);
  rest.splice(
    at < 0 ? rest.length : at,
    0,
    ...volumes.filter((item) => item.volume_id === id),
  );
  return rest;
}

// Quyển đứng ngay sau Quyển vừa nhận nhóm: Quyển đầu tiên có Chương đầu kể sau nhóm, như `place_gathered_volume`.
export function volumeAfterGroup(
  volumes: readonly Placed[],
  id: VolumeId,
  chapters: readonly Chapter[],
): VolumeId | null {
  const first = (volume: VolumeId) =>
    chapters.findIndex((item) => item.volume_id === volume);
  const own = first(id);
  return volumes.find((item) => first(item.volume_id) > own)?.volume_id ?? null;
}

// Mọi Chương sau khi dời Quyển `id` tới trước `before`, như `group_seat` của lõi: Chương ở Lưu trữ của Quyển đi theo
// nhóm, Chương ở Lưu trữ của Quyển khác cũng làm mốc.
export function toldAfterVolumeMove<T extends Chapter>(
  volumes: readonly Placed[],
  chapters: readonly T[],
  id: VolumeId,
  before: VolumeId | null,
): T[] {
  const place = (volume: VolumeId | null) =>
    volumes.findIndex((item) => item.volume_id === volume);
  const target = before === null ? volumes.length : place(before);
  const group = chapters.filter((item) => item.volume_id === id);
  const rest = chapters.filter((item) => item.volume_id !== id);
  const edges = (list: readonly Placed[]) =>
    list
      .map(({ volume_id }) => ({
        first: rest.findIndex((item) => item.volume_id === volume_id),
        end: rest.findLastIndex((item) => item.volume_id === volume_id) + 1,
      }))
      .filter(({ end }) => end > 0);
  const first = edges(volumes.slice(target))[0]?.first;
  const last = edges(volumes.slice(0, target)).at(-1)?.end;
  const index = target < place(id) ? (first ?? last) : (last ?? first);
  if (index === undefined) return [...chapters];
  return [...rest.slice(0, index), ...group, ...rest.slice(index)];
}

export interface MovedChapter extends Chapter {
  // Lượt dời gần nhất, để biết Chương đã bị dời tiếp sau lượt gom.
  moved_by?: string;
}

export function sampleStamp(chapters: readonly Chapter[]): string {
  return JSON.stringify(
    chapters.map((item) => [item.chapter_id, item.volume_id, item.sort_key]),
  );
}

// Số Chương theo loại: dãy chính đếm chung từ số đầu của Truyện, loại có dãy riêng đếm riêng từ 1, loại không đánh số
// thì trống.
export function sampleNumbers(
  chapters: readonly Chapter[],
  first: number,
): (number | null)[] {
  const counts = new Map<string, number>();
  return chapters.map(({ kind_id }) => {
    const rule = SAMPLE_KINDS.find((kind) => kind.kind_id === kind_id);
    if (!rule || rule.numbering === "none") return null;
    const sequence = rule.numbering === "main_seq" ? "main" : `own/${kind_id}`;
    const number = (counts.get(sequence) ?? 0) + 1;
    counts.set(sequence, number);
    return sequence === "main" ? first - 1 + number : number;
  });
}

// Dãy và số mà lần đăng giữ, như `ChapterNumbers` của M9; Chương ở Lưu trữ hay không đánh số thì vắng (phiếu P-G88).
export function sampleRecordedNumber(
  chapter: (Chapter & { archived?: boolean }) | undefined,
): {
  recorded_series?: string;
  recorded_chapter_no?: number;
  recorded_series_name?: string;
} {
  const rule = SAMPLE_KINDS.find((kind) => kind.kind_id === chapter?.kind_id);
  if (!chapter || chapter.archived || chapter.chapter_no === null || !rule)
    return {};
  const recorded_chapter_no = chapter.chapter_no;
  return rule.numbering === "main_seq"
    ? { recorded_series: "main", recorded_chapter_no }
    : {
        recorded_series: rule.kind_id,
        recorded_chapter_no,
        recorded_series_name: rule.name,
      };
}

// Đặt lại các Chương của lượt gom vào chỗ cũ; Chương khác giữ thứ tự đang có.
export function ungathered<T extends Chapter>(
  chapters: readonly T[],
  { order, from }: SampleGather,
): T[] {
  const moved = new Set(from.map((item) => item.chapter_id));
  const result = chapters.filter((item) => !moved.has(item.chapter_id));
  for (const id of order.filter((item) => moved.has(item)).reverse()) {
    const chapter = chapters.find((item) => item.chapter_id === id);
    if (!chapter) continue;
    const later = order.slice(order.indexOf(id) + 1);
    const next = result.findIndex((item) => later.includes(item.chapter_id));
    result.splice(next < 0 ? result.length : next, 0, chapter);
  }
  return result;
}

// Như lõi: nhãn đặt gần nhất trong bốn mức viết; cùng giờ thì mức thấp hơn.
const WORKING = ["planned", "writing", "draft_done", "edited"];
export function workingStage(rows: readonly ProgressRow[]): string | null {
  return (
    rows
      .filter((row) => WORKING.includes(row.stage_code))
      .sort(
        (a, b) =>
          b.confirmed_utc_ms - a.confirmed_utc_ms ||
          WORKING.indexOf(a.stage_code) - WORKING.indexOf(b.stage_code),
      )[0]?.stage_code ?? null
  );
}

export function marksOf(
  marks: readonly SampleMark[],
  chapterId: ChapterId,
): ProgressRow[] {
  return marks
    .filter(
      (mark) => mark.chapter_id === chapterId && mark.revoked_utc_ms === null,
    )
    .sort((a, b) => a.stage_code.localeCompare(b.stage_code))
    .map(
      ({
        progress_id,
        stage_code,
        doc_id,
        revision_id,
        confirmed_utc_ms,
        language_tag,
        revision_saved_utc_ms,
      }) => ({
        progress_id,
        stage_code,
        doc_id,
        revision_id,
        confirmed_utc_ms,
        language_tag,
        revision_saved_utc_ms,
      }),
    );
}

export function confirmMark(
  marks: SampleMark[],
  req: LibProgressConfirmReq,
  saved: number | null,
  batch?: string,
): void {
  // Mỗi lượt một mili-giây khác nhau, để nhãn đang hiện là lượt sau cùng.
  const now = Math.max(
    Date.now(),
    ...marks.map((mark) => mark.confirmed_utc_ms + 1),
  );
  for (const mark of marks)
    if (
      mark.chapter_id === req.chapter_id &&
      mark.stage_code === req.stage_code &&
      mark.revoked_utc_ms === null
    )
      mark.revoked_utc_ms = now;
  marks.push({
    progress_id: req.op_id,
    chapter_id: req.chapter_id,
    stage_code: req.stage_code,
    doc_id: req.doc_id ?? null,
    revision_id: req.revision_id ?? null,
    confirmed_utc_ms: now,
    revoked_utc_ms: null,
    language_tag: req.language_tag,
    revision_saved_utc_ms: saved,
    ...(batch === undefined ? {} : { batch_id: batch }),
  });
}

// `null` là không có mốc này, `false` là mốc không còn hiệu lực.
export function undoMark(
  marks: SampleMark[],
  progressId: string,
): boolean | null {
  const mark = marks.find((item) => item.progress_id === progressId);
  if (!mark) return null;
  if (mark.revoked_utc_ms !== null) return false;
  const replaced = marks.findLast(
    (item) =>
      item !== mark &&
      item.chapter_id === mark.chapter_id &&
      item.stage_code === mark.stage_code &&
      item.revoked_utc_ms === mark.confirmed_utc_ms,
  );
  mark.revoked_utc_ms = Date.now();
  if (replaced) replaced.revoked_utc_ms = null;
  return true;
}

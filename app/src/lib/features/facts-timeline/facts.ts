// Kiểu của màn Wiki × Timeline (phiếu P-E24), theo hình của hợp đồng đọc `moc.v1`. Chưa có kiểu sinh từ lõi nên khai
// tại chỗ; phiếu nối lệnh P-E44 thay bằng `types/gen`. Đơn vị kể ở bản mẫu là Chương.
import type { ViewState } from "../../shell/view-state";

export type StateStatus = "value" | "undetermined" | "conflict" | "empty";
export type UndeterminedReason =
  "boundary_missing" | "uncertain_boundary" | "author_undecided";

export interface Bound {
  readonly mode: "chapter" | "unknown" | "ongoing";
  readonly chapter_id: string | null;
}

export interface FactItem {
  readonly fact_id: string;
  readonly profile_id: string;
  readonly attribute_code: string;
  // `null` là tác giả chưa quyết.
  readonly value: string | null;
  readonly start: Bound;
  // Không thuộc khoảng: giá trị sau bắt đầu ở đây.
  readonly end: Bound;
}

export interface StateAt {
  readonly status: StateStatus;
  readonly value: string | null;
  readonly reason: UndeterminedReason | null;
  readonly fact_ids: readonly string[];
}

// Các Chương liền nhau cùng kết quả, khoảng nửa mở [from, to).
export interface Span {
  readonly from: number;
  readonly to: number;
  readonly status: StateStatus;
  readonly reason: UndeterminedReason | null;
  readonly values: readonly string[];
  // Còn tiếp diễn sau Chương cuối.
  readonly ongoing: boolean;
}

export interface FactRow {
  readonly profile_id: string;
  readonly attribute_code: string;
  // Một kết quả cho mỗi Chương, theo thứ tự kể.
  readonly states: readonly StateAt[];
  readonly spans: readonly Span[];
}

export interface ChapterColumn {
  readonly chapter_id: string;
  readonly title: string;
  readonly chapter_no: number | null;
}

// Các Chương liền nhau thuộc một Quyển; `volume_id` và `title` trống là Chương ngoài Quyển.
export interface ColumnGroup {
  readonly volume_id: string | null;
  readonly title: string | null;
  readonly from: number;
  readonly to: number;
}

export interface ProfileItem {
  readonly profile_id: string;
  readonly title: string;
  readonly type_code: string;
}

export interface Attribute {
  readonly code: string;
  readonly name: string;
}

export interface FactBoard {
  readonly story_id: string;
  readonly chapters: readonly ChapterColumn[];
  readonly groups: readonly ColumnGroup[];
  readonly attributes: readonly Attribute[];
  readonly profiles: readonly ProfileItem[];
  readonly facts: ReadonlyMap<string, FactItem>;
  readonly rows: readonly FactRow[];
}

export interface RecordFields {
  readonly profile_id: string;
  readonly attribute_code: string;
  readonly chapter_id: string;
  readonly value: string | null;
}

export type EditFields = Pick<FactItem, "value" | "start" | "end">;

// Một hàng của lưới: hàng đầu của hồ sơ, hoặc một trường có bản ghi.
export interface GridLine {
  readonly key: string;
  readonly profile: ProfileItem;
  readonly row: FactRow | null;
}

export interface Change {
  readonly chapter: number;
  readonly row: FactRow;
  readonly before: Span;
  readonly after: Span;
}

export function lineKey(profileId: string, code: string | null): string {
  return code === null ? profileId : `${profileId}/${code}`;
}

export function gridLines(
  board: FactBoard,
  profiles: readonly ProfileItem[],
): GridLine[] {
  return profiles.flatMap((profile) => [
    { key: lineKey(profile.profile_id, null), profile, row: null },
    ...board.rows
      .filter(({ profile_id }) => profile_id === profile.profile_id)
      .map((row) => ({
        key: lineKey(profile.profile_id, row.attribute_code),
        profile,
        row,
      })),
  ]);
}

// Chỗ kết quả đổi giữa hai Chương liền nhau.
export function changesOf(rows: readonly FactRow[]): Change[] {
  return rows
    .flatMap((row) =>
      row.spans.flatMap((after, index) => {
        const before = row.spans[index - 1];
        return before ? [{ chapter: after.from, row, before, after }] : [];
      }),
    )
    .sort((a, b) => a.chapter - b.chapter);
}

// Chương làm biên không còn trong Truyện.
export function isLost(board: FactBoard, bound: Bound): boolean {
  return bound.mode === "chapter" && chapterIndex(board, bound) === null;
}

export function chapterIndex(board: FactBoard, bound: Bound): number | null {
  const index = board.chapters.findIndex(
    ({ chapter_id }) => chapter_id === bound.chapter_id,
  );
  return index < 0 ? null : index;
}

// Phạm vi xem là một trong hai mã này hoặc `volume_id` của một Quyển.
export const WHOLE_STORY = "all";
export const OUTSIDE_VOLUMES = "outside";

export function groupScope(group: ColumnGroup): string {
  return group.volume_id ?? OUTSIDE_VOLUMES;
}

export function scopeOf(
  groups: readonly ColumnGroup[],
  chapter: number,
): string {
  const group = groups.find(({ from, to }) => from <= chapter && chapter < to);
  return group ? groupScope(group) : WHOLE_STORY;
}

// Các Chương được hiện, theo thứ tự kể. Chương ngoài Quyển có thể nằm rải giữa các Quyển.
export function scopeChapters(
  groups: readonly ColumnGroup[],
  scope: string,
): number[] {
  return groups
    .filter((group) => scope === WHOLE_STORY || groupScope(group) === scope)
    .flatMap(({ from, to }) =>
      Array.from({ length: to - from }, (_, index) => from + index),
    );
}

// Số cột đứng trước mỗi Chương, thêm một phần tử cho biên cuối. Khoảng Chương [from, to) thành khoảng cột bằng
// hai lần tra, nên băng và nhóm cột không phải dò lại theo từng Chương.
export function columnStarts(
  shown: readonly number[],
  count: number,
): number[] {
  const starts = Array.from({ length: count + 1 }, () => 0);
  for (const chapter of shown) starts[chapter + 1] = 1;
  for (let at = 1; at <= count; at += 1)
    starts[at] = (starts[at] ?? 0) + (starts[at - 1] ?? 0);
  return starts;
}

export function canWrite(state: ViewState): boolean {
  return !["read_only", "busy", "locked", "loading", "off"].includes(state);
}

// Phần cần vẽ của một chiều: chỗ đang thấy và tối đa nửa màn đệm mỗi phía.
export function visibleRange(
  offset: number,
  size: number,
  item: number,
  count: number,
): { from: number; to: number } {
  const first = Math.floor(offset / item);
  const shown = Math.ceil(size / item) + 1;
  const spare = Math.floor(shown / 2) - 1;
  return {
    from: Math.max(0, first - Math.max(0, spare)),
    to: Math.min(count, first + shown + Math.max(0, spare)),
  };
}

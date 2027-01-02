// Phần chung của hai hộp «Đưa vào Truyện» và «Tạo Chương từ bản thảo» (phiếu P-B60).
import { newOpId } from "../../bridge/commands";
import { type ideaGet, isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import type { Chapter } from "../../types/gen/Chapter";
import type { ChapterId } from "../../types/gen/ChapterId";
import { MAIN_CHAPTER_KIND } from "../../bridge/chapter-kind";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { OpId } from "../../types/gen/OpId";
import type { StoryId } from "../../types/gen/StoryId";
import type { Volume } from "../../types/gen/Volume";
import type { VolumeId } from "../../types/gen/VolumeId";
import {
  placeIndex,
  volumeOrderPlace,
  type Place,
} from "../../workspace/chapter-place";
import type { ChapterPlace } from "./library-adapter";

export interface DraftRef {
  readonly target: DocTarget;
  // Trống khi bản thảo chưa đặt tên.
  readonly title: string;
}

// Vỏ khép phần đang viết trước khi ghi và mở lại khi không ghi được.
export interface DraftGate {
  // `false` là chữ hoặc tên đang sửa chưa lưu được, không được ghi tiếp.
  enter(): Promise<boolean>;
  leave(): void;
}

export interface DraftMoved {
  readonly target: DocTarget;
  readonly title: string;
  readonly story_id: StoryId;
  readonly volume_id: VolumeId | null;
  // Tên nơi nhận, đã qua t().
  readonly where: string;
}

export interface DraftPromoted {
  readonly chapter_id: ChapterId;
  readonly title: string;
  readonly number: number;
}

// `stale`: dữ liệu đã khác lúc xem trước. `unsaved`: phần đang viết chưa lưu được.
export type WriteOutcome = "done" | "stale" | "unsaved";

export interface WriteTurn {
  readonly choice: string;
  readonly opId: OpId;
  // Đã gửi lệnh ít nhất một lần, nên có thể đã ghi xong mà mất kết quả.
  sent: boolean;
}

// Cùng lựa chọn thì gửi lại cùng `op_id`, đổi lựa chọn là yêu cầu mới (MHT-06).
export function turnFor(
  previous: WriteTurn | null,
  choice: unknown,
): WriteTurn {
  const key = JSON.stringify(choice);
  return previous?.choice === key
    ? previous
    : { choice: key, opId: newOpId(), sent: false };
}

export function draftName(title: string): string {
  return title || t("library.move.untitled");
}

export function volumeShort(volumes: readonly Volume[], id: VolumeId): string {
  const index = volumes.findIndex((item) => item.volume_id === id);
  return t("library.story.volume_label", { number: index + 1 });
}

export function volumeFull(volumes: readonly Volume[], id: VolumeId): string {
  const index = volumes.findIndex((item) => item.volume_id === id);
  const title = volumes[index]?.title;
  return title
    ? t("library.story.volume_full", { number: index + 1, title })
    : t("library.story.volume_full_untitled", { number: index + 1 });
}

export interface NumberPreview {
  readonly number: number;
  // Các Chương phía sau tăng một số; `null` là không Chương nào đổi.
  readonly shifted: { count: number; first: number; last: number } | null;
}

// Vị trí Chương mới sẽ chen vào, theo `placement_key` của lõi: sau mốc; không có mốc thì cuối Quyển theo thứ tự Quyển
// (Quyển trống gồm cả trong luật đó), ngoài Quyển thì sau Chương ngoài Quyển cuối cùng, không có thì cuối Truyện.
function insertionIndex(
  volumes: readonly Pick<Volume, "volume_id">[],
  chapters: readonly Chapter[],
  { volume_id, after_chapter_id }: ChapterPlace,
): number {
  let place: Place = "end";
  if (after_chapter_id !== null) place = { after: after_chapter_id };
  else if (volume_id !== null)
    place = volumeOrderPlace(volumes, chapters, [], volume_id);
  else {
    const last = chapters.findLast((item) => item.volume_id === null);
    if (last) place = { after: last.chapter_id };
  }
  return placeIndex(chapters, place);
}

// Số của Chương mới. `chapters` là mọi Chương của Truyện theo thứ tự kể. Loại khác đếm riêng nên bỏ qua.
export function previewNumber(
  volumes: readonly Pick<Volume, "volume_id">[],
  chapters: readonly Chapter[],
  target: ChapterPlace,
  // Số của Chương đầu tiên trong Truyện (phiếu P-G69), khi phía trước chưa có Chương nào của dãy chính.
  first_chapter_no: number,
): NumberPreview {
  const index = insertionIndex(volumes, chapters, target);
  const numbers = (items: readonly Chapter[]) =>
    items.flatMap(({ kind_id, chapter_no }) =>
      kind_id === MAIN_CHAPTER_KIND && chapter_no !== null ? [chapter_no] : [],
    );
  const before = numbers(chapters.slice(0, index));
  const after = numbers(chapters.slice(index));
  const [first] = after;
  return {
    number: (before.at(-1) ?? first_chapter_no - 1) + 1,
    shifted:
      first === undefined
        ? null
        : { count: after.length, first, last: after.at(-1) ?? first },
  };
}

// Lõi trả mã mô-đun còn giữ dữ liệu của bản thảo; đổi thành tên phần cho tác giả. Lỗi khác dùng câu theo mã.
export function writeErrorText(error: unknown): string | undefined {
  if (!isAppError(error)) return undefined;
  const modules = (error.fields ?? [])
    .filter((entry) => entry.reason_key === "in_use")
    .map((entry) => t(`module.${entry.field}`));
  return modules.length === 0
    ? undefined
    : t("library.move.in_use", { modules: modules.join(", ") });
}

// Câu khi hoàn tác lượt dời bị ý của Truyện giữ lại (P-G75). Lõi chỉ trả ID ý, nên đọc tên ở đây; lỗi
// loại khác thì trả undefined. Màn hoàn tác nhiều bản gọi hàm này.
export async function undoErrorText(
  error: unknown,
  read: typeof ideaGet,
): Promise<string | undefined> {
  if (!isAppError(error)) return undefined;
  const ids = (error.fields ?? [])
    .filter((entry) => entry.reason_key === "story_idea")
    .map((entry) => entry.field);
  const [first] = ids;
  if (first === undefined) return undefined;
  const { title, body } = (await read({ idea_id: first })).idea;
  const idea = title || (body.split("\n")[0] ?? "");
  return ids.length === 1
    ? t("library.move.story_idea", { idea })
    : t("library.move.story_ideas", { idea, count: ids.length - 1 });
}

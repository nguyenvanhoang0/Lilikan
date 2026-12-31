// Vài mục cuối của một Timeline, cho trang đọc của danh sách Timeline (phiếu P-F73; quyết định TL 30/12 ở PR #1534).
import type { TlNarrativeListRes } from "../../types/gen/TlNarrativeListRes";
import type { TlViewGetRes } from "../../types/gen/TlViewGetRes";

export interface LastScene {
  readonly scene_id: string;
  readonly title: string;
  // Số «12.3» của cảnh đã có bản văn; null là cảnh dự kiến hoặc sự kiện của Timeline độc lập.
  readonly number: string | null;
}

const LAST = 3;

const lastOf = (
  scenes: readonly { scene_id: string; title: string; number?: string }[],
): readonly LastScene[] =>
  scenes
    .slice(-LAST)
    .map(({ scene_id, title, number = null }) => ({ scene_id, title, number }));

// Cảnh đã có bản văn theo thứ tự kể. Truyện chưa viết cảnh nào thì lấy cảnh dự kiến.
export function lastStoryScenes({
  chapters,
  planned,
}: Pick<TlNarrativeListRes, "chapters" | "planned">): readonly LastScene[] {
  const written = chapters.flatMap(({ scenes }) => scenes);
  return lastOf(written.length > 0 ? written : planned);
}

// `tl_view_get` trả đủ mục của Timeline độc lập.
export function lastEvents({
  volumes,
  unallocated,
}: Pick<TlViewGetRes, "volumes" | "unallocated">): readonly LastScene[] {
  return lastOf([
    ...volumes.flatMap(({ planned_scenes }) => planned_scenes),
    ...unallocated,
  ]);
}

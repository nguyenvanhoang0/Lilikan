// Vài mục cuối của một Timeline, cho trang đọc của danh sách Timeline (phiếu P-F73; quyết định TL 30/12 ở PR #1534).
import type { TlLastScene } from "../../types/gen/TlLastScene";
import type { TlViewGetRes } from "../../types/gen/TlViewGetRes";

// Số «12.3» của cảnh đã có bản văn; null là cảnh dự kiến hoặc sự kiện của Timeline độc lập.
export type LastScene = Readonly<TlLastScene>;

export const LAST_SCENES = 3;

// `tl_view_get` trả đủ mục của Timeline độc lập.
export function lastEvents({
  volumes,
  unallocated,
}: Pick<TlViewGetRes, "volumes" | "unallocated">): readonly LastScene[] {
  return [
    ...volumes.flatMap(({ planned_scenes }) => planned_scenes),
    ...unallocated,
  ]
    .slice(-LAST_SCENES)
    .map(({ scene_id, title }) => ({ scene_id, title, number: null }));
}

// Vài cảnh cuối theo thứ tự kể, cho trang đọc của danh sách Timeline (phiếu P-F73).
import type { TlNarrativeListRes } from "../../types/gen/TlNarrativeListRes";
import type { TlViewGetRes } from "../../types/gen/TlViewGetRes";

export interface LastScene {
  readonly scene_id: string;
  readonly title: string;
  // Số «12.3» của cảnh đã có bản văn; null là cảnh dự kiến.
  readonly number: string | null;
}

const LAST = 3;

// `tl_view_get` chỉ trả cảnh chưa có bản văn, nên cảnh đã viết lấy ở `tl_narrative_list`. Cảnh dự kiến của một Quyển
// đứng sau Chương cuối của Quyển đó. Cảnh chưa phân bổ không có chỗ trong mạch kể, chỉ hiện khi không còn cảnh nào khác.
export function lastScenes(
  view: Pick<TlViewGetRes, "volumes" | "unallocated">,
  narrative: Pick<TlNarrativeListRes, "chapters">,
): readonly LastScene[] {
  const { chapters } = narrative;
  const planned = (scenes: readonly { scene_id: string; title: string }[]) =>
    scenes.map(({ scene_id, title }) => ({ scene_id, title, number: null }));
  // Quyển chưa có Chương đứng ngay sau Quyển trước nó.
  let after = -1;
  const volumes = view.volumes.map(({ volume_id, planned_scenes }) => {
    const last = chapters.findLastIndex(
      (chapter) => chapter.volume_id === volume_id,
    );
    after = Math.max(after, last);
    return { after, scenes: planned(planned_scenes) };
  });
  const plannedAfter = (index: number) =>
    volumes
      .filter((volume) => volume.after === index)
      .flatMap(({ scenes }) => scenes);
  const told: LastScene[] = [
    ...plannedAfter(-1),
    ...chapters.flatMap(({ scenes }, index) => [
      ...scenes.map(({ scene_id, title, number }) => ({
        scene_id,
        title,
        number,
      })),
      ...plannedAfter(index),
    ]),
  ];
  return (told.length > 0 ? told : planned(view.unallocated)).slice(-LAST);
}

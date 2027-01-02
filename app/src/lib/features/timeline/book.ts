// Sổ Timeline trong bộ nhớ của bản mẫu (phiếu P-B70). Làm như lõi: Arc là danh sách thành viên, xóa là đưa vào Lưu
// trữ và giữ thành viên, sửa cảnh ghi đè cả ba trường. Phiếu nối lệnh bỏ tệp này.
import type { TlArcTarget } from "../../types/gen/TlArcTarget";
import type { TlPlannedScene } from "../../types/gen/TlPlannedScene";
import type { TlTimeline } from "../../types/gen/TlTimeline";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { ArcChange, Board, BoardChapter, SceneFields } from "./timeline";

export interface BookScene extends SceneFields {
  readonly scene_id: string;
  readonly timeline_id: string;
  readonly volume_id: VolumeId | null;
  readonly archived?: boolean;
}

export interface BookArc {
  readonly arc_id: string;
  readonly context_id: string;
  readonly title: string;
  readonly color: string | null;
  readonly archived?: boolean;
}

export interface BookState {
  readonly timelines: readonly TlTimeline[];
  // Quyển và Chương của Truyện, theo ngữ cảnh.
  readonly volumes: readonly {
    readonly context_id: string;
    readonly volume_id: VolumeId;
    readonly title: string;
  }[];
  readonly chapters: readonly (Omit<
    BoardChapter,
    "arc_ids" | "kind_id" | "doc_id" | "scenes" | "continued"
  > & {
    readonly context_id: string;
  })[];
  readonly scenes: readonly BookScene[];
  readonly arcs: readonly BookArc[];
  // `target_id` là ID Chương hoặc ID cảnh.
  readonly members: readonly {
    readonly arc_id: string;
    readonly target_id: string;
  }[];
}

const targetId = (target: TlArcTarget): string =>
  "scene" in target ? target.scene : target.chapter;

export function readBoard(state: BookState, timelineId: string): Board | null {
  const timeline = state.timelines.find(
    ({ timeline_id }) => timeline_id === timelineId,
  );
  if (!timeline) return null;
  const here = ({ context_id }: { readonly context_id: string }) =>
    context_id === timeline.context_id;
  const arcs = state.arcs.filter((arc) => here(arc) && !arc.archived);
  const arcIds = (id: string) =>
    state.members
      .filter(
        ({ arc_id, target_id }) =>
          target_id === id && arcs.some((arc) => arc.arc_id === arc_id),
      )
      .map(({ arc_id }) => arc_id);
  const planned = (volumeId: VolumeId | null): TlPlannedScene[] =>
    state.scenes
      .filter(
        (scene) =>
          scene.timeline_id === timelineId &&
          scene.volume_id === volumeId &&
          !scene.archived,
      )
      .map(({ scene_id, title, summary, type_code }) => ({
        scene_id,
        title,
        summary,
        type_code,
        arc_ids: arcIds(scene_id),
      }));
  return {
    timeline,
    volumes: state.volumes.filter(here).map(({ volume_id, title }) => ({
      volume_id,
      title,
      planned_scenes: planned(volume_id),
    })),
    chapters: state.chapters
      .filter(here)
      .map(({ chapter_id, volume_id, title, chapter_no }) => ({
        chapter_id,
        volume_id,
        title,
        chapter_no,
        kind_id: "main",
        doc_id: null,
        scenes: [],
        continued: [],
        arc_ids: arcIds(chapter_id),
      })),
    unallocated: planned(null),
    arcs: arcs.map(({ arc_id, title, color }) => ({ arc_id, title, color })),
    scene_types: [],
  };
}

export function addScene(
  state: BookState,
  timelineId: string,
  sceneId: string,
  fields: SceneFields,
): BookState {
  const scene: BookScene = {
    ...fields,
    scene_id: sceneId,
    timeline_id: timelineId,
    volume_id: null,
  };
  return { ...state, scenes: [...state.scenes, scene] };
}

export function updateScene(
  state: BookState,
  sceneId: string,
  fields: SceneFields,
): BookState {
  return {
    ...state,
    scenes: state.scenes.map((scene) =>
      scene.scene_id === sceneId ? { ...scene, ...fields } : scene,
    ),
  };
}

export function archiveScene(state: BookState, sceneId: string): BookState {
  return {
    ...state,
    scenes: state.scenes.map((scene) =>
      scene.scene_id === sceneId ? { ...scene, archived: true } : scene,
    ),
  };
}

export function archiveArc(state: BookState, arcId: string): BookState {
  return {
    ...state,
    arcs: state.arcs.map((arc) =>
      arc.arc_id === arcId ? { ...arc, archived: true } : arc,
    ),
  };
}

export function saveArc(
  state: BookState,
  contextId: string,
  arcId: string,
  { title, color, add, remove }: ArcChange,
): BookState {
  const known = state.arcs.some(({ arc_id }) => arc_id === arcId);
  const removed = new Set(remove.map(targetId));
  return {
    ...state,
    arcs: known
      ? state.arcs.map((arc) =>
          arc.arc_id === arcId ? { ...arc, title, color } : arc,
        )
      : [...state.arcs, { arc_id: arcId, context_id: contextId, title, color }],
    members: [
      ...state.members.filter(
        ({ arc_id, target_id }) => arc_id !== arcId || !removed.has(target_id),
      ),
      ...add.map((target) => ({ arc_id: arcId, target_id: targetId(target) })),
    ],
  };
}

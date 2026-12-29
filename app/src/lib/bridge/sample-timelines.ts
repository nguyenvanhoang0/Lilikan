// Cầu mẫu của Timeline (phiếu P-E19): cảnh, Arc và thành viên giữ cạnh sổ chung nên còn sau khi tải lại trang.
// Chỉ giữ phần hành vi của lõi mà màn dựa vào; bất biến đầy đủ có bộ thử ở lõi.
import { SAMPLE_WORKSPACE } from "../samples/workspace";
import type { ContextId } from "../types/gen/ContextId";
import type { TlArcTarget } from "../types/gen/TlArcTarget";
import type { TlChapter } from "../types/gen/TlChapter";
import type { TlPlannedScene } from "../types/gen/TlPlannedScene";
import type { TlTimeline } from "../types/gen/TlTimeline";
import type { VolumeId } from "../types/gen/VolumeId";
import type { WritingCommands } from "./commands";

interface SampleScene {
  readonly scene_id: string;
  readonly context_id: ContextId;
  readonly timeline_id: string;
  readonly volume_id: VolumeId | null;
  title: string;
  summary: string | null;
  type_code: string | null;
  archived: boolean;
}

interface SampleArc {
  readonly arc_id: string;
  readonly context_id: ContextId;
  title: string;
  color: string | null;
  archived: boolean;
}

export interface TimelineBook {
  scenes: SampleScene[];
  arcs: SampleArc[];
  // `op_id` là lượt đã thêm, để lượt gửi lại nhận ra hàng của mình như ID dẫn xuất ở lõi.
  members: { arc_id: string; target_id: string; op_id: string }[];
}

interface TimelineSource {
  readonly book: () => TimelineBook;
  readonly persist: () => void;
  readonly once: <T>(opId: string, run: () => T) => Promise<T>;
  readonly read: <T>(run: () => T) => Promise<T>;
  readonly timelines: () => TlTimeline[];
  // Quyển và Chương theo thứ tự kể; rỗng ở ngữ cảnh của Thư viện, null khi không có ngữ cảnh.
  readonly outline: (contextId: ContextId) => {
    readonly volumes: readonly { volume_id: VolumeId; title: string }[];
    readonly chapters: readonly Omit<TlChapter, "arc_ids">[];
  } | null;
  readonly ensureStoryTimeline: (
    contextId: ContextId,
    name: string,
  ) => TlTimeline;
  readonly readOnly: boolean;
  readonly fail: typeof import("./sample-commands").fail;
}

type Commands = Pick<
  WritingCommands,
  | "tlViewGet"
  | "tlSceneCreate"
  | "tlSceneUpdate"
  | "tlSceneArchive"
  | "tlSceneRestore"
  | "tlArcSave"
  | "tlArcArchive"
  | "tlArcRestore"
>;

export function seedTimelineBook(): TimelineBook {
  return {
    scenes: SAMPLE_WORKSPACE.tl_scenes.map((scene) => ({
      scene_id: scene.scene_id,
      context_id: scene.context_id as ContextId,
      timeline_id: scene.timeline_id,
      volume_id: scene.volume_id as VolumeId | null,
      title: scene.title,
      summary: scene.summary,
      type_code: scene.type_code,
      archived: false,
    })),
    arcs: SAMPLE_WORKSPACE.tl_arcs.map(
      ({ arc_id, context_id, title, color }) => ({
        arc_id,
        context_id: context_id as ContextId,
        title,
        color,
        archived: false,
      }),
    ),
    members: SAMPLE_WORKSPACE.tl_arc_members.map(
      ({ member_id, arc_id, scene_id, chapter_id }) => ({
        arc_id,
        target_id: scene_id ?? chapter_id ?? "",
        op_id: member_id,
      }),
    ),
  };
}

const targetId = (target: TlArcTarget): string =>
  "scene" in target ? target.scene : target.chapter;

export function sampleTimelines(source: TimelineSource): Commands {
  const { book, once, fail } = source;

  function writable(): void {
    if (source.readOnly) fail("vault.read_only");
  }

  function sceneOf(id: string): SampleScene {
    return (
      book().scenes.find(({ scene_id }) => scene_id === id) ??
      fail("notfound.object")
    );
  }

  function arcOf(id: string): SampleArc {
    return (
      book().arcs.find(({ arc_id }) => arc_id === id) ?? fail("notfound.object")
    );
  }

  // Lõi từ chối khi mục đã ở đúng trạng thái đích, ví dụ nơi khác đã khôi phục trước.
  function setArchived(
    item: { archived: boolean },
    archived: boolean,
  ): Record<symbol, never> {
    writable();
    if (item.archived === archived)
      fail(archived ? "notfound.archived" : "conflict.state");
    item.archived = archived;
    return {};
  }

  function view(contextId: ContextId, timelineId: string) {
    const timeline =
      source
        .timelines()
        .find(
          (item) =>
            item.timeline_id === timelineId && item.context_id === contextId,
        ) ?? fail("notfound.object");
    const outline = source.outline(contextId) ?? fail("notfound.object");
    const { scenes, arcs, members } = book();
    const active = arcs.filter(
      (arc) => arc.context_id === contextId && !arc.archived,
    );
    const activeIds = new Set(active.map(({ arc_id }) => arc_id));
    const arcsOf = new Map<string, string[]>();
    for (const { arc_id, target_id } of members) {
      if (!activeIds.has(arc_id)) continue;
      arcsOf.set(target_id, [...(arcsOf.get(target_id) ?? []), arc_id]);
    }
    const planned = (volumeId: VolumeId | null): TlPlannedScene[] =>
      scenes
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
          arc_ids: arcsOf.get(scene_id) ?? [],
        }));
    return {
      timeline,
      volumes: outline.volumes.map(({ volume_id, title }) => ({
        volume_id,
        title,
        planned_scenes: planned(volume_id),
      })),
      chapters: outline.chapters.map((chapter) => ({
        ...chapter,
        arc_ids: arcsOf.get(chapter.chapter_id) ?? [],
      })),
      unallocated: planned(null),
      arcs: active.map(({ arc_id, title, color }) => ({
        arc_id,
        title,
        color,
      })),
      scene_types: [],
    };
  }

  return {
    tlViewGet: ({ context_id, timeline_id }) =>
      source.read(() => view(context_id, timeline_id)),
    tlSceneCreate: async (req) =>
      once(req.op_id, () => {
        writable();
        const timelineId =
          req.timeline_id ??
          source.ensureStoryTimeline(req.context_id, req.timeline_name ?? "")
            .timeline_id;
        book().scenes.push({
          scene_id: req.op_id,
          context_id: req.context_id,
          timeline_id: timelineId,
          volume_id: req.position.volume_id,
          title: req.fields.title,
          summary: req.fields.summary ?? null,
          type_code: req.fields.type_code ?? null,
          archived: false,
        });
        return { scene_id: req.op_id };
      }),
    tlSceneUpdate: async ({ op_id, scene_id, title, summary, type_code }) =>
      once(op_id, () => {
        writable();
        Object.assign(sceneOf(scene_id), { title, summary, type_code });
        return {};
      }),
    tlSceneArchive: async ({ op_id, scene_id }) =>
      once(op_id, () => setArchived(sceneOf(scene_id), true)),
    tlSceneRestore: async ({ op_id, scene_id }) =>
      once(op_id, () => setArchived(sceneOf(scene_id), false)),
    // Không qua `once`: lượt gửi lại phải so nội dung và dựng lại `added` từ hàng đã ghi, như lõi.
    // eslint-disable-next-line @typescript-eslint/require-await
    tlArcSave: async (req) => {
      writable();
      const state = book();
      const outline = source.outline(req.context_id) ?? fail("notfound.object");
      const known = new Set<string>([
        ...outline.chapters.map(({ chapter_id }) => chapter_id),
        ...state.scenes.map(({ scene_id }) => scene_id),
      ]);
      const arcId = req.arc_id ?? req.op_id;
      const rows = state.members.filter(({ arc_id }) => arc_id === arcId);
      const existing = new Map(rows.map((row) => [row.target_id, row.op_id]));
      if (
        req.add.some((target) => {
          const id = targetId(target);
          return !existing.has(id) && !known.has(id);
        })
      )
        fail("input.invalid");
      const found = state.arcs.find(({ arc_id }) => arc_id === arcId);
      if (req.arc_id === null && !req.title.trim()) fail("input.invalid");
      if (found?.archived) fail("notfound.archived");
      if (req.arc_id !== null) {
        const arc = arcOf(req.arc_id);
        if (!req.title.trim() && arc.title.trim()) fail("input.invalid");
        Object.assign(arc, { title: req.title, color: req.color });
      } else if (!found) {
        state.arcs.push({
          arc_id: arcId,
          context_id: req.context_id,
          title: req.title,
          color: req.color,
          archived: false,
        });
      } else if (found.title !== req.title || found.color !== req.color) {
        fail("conflict.state");
      }
      const added = req.add.filter((target) => {
        const id = targetId(target);
        if (existing.has(id)) return existing.get(id) === req.op_id;
        existing.set(id, req.op_id);
        state.members.push({
          arc_id: arcId,
          target_id: id,
          op_id: req.op_id,
        });
        return true;
      });
      const removed = req.remove.filter((target) =>
        existing.has(targetId(target)),
      );
      const dropped = new Set(removed.map(targetId));
      state.members = state.members.filter(
        ({ arc_id, target_id }) => arc_id !== arcId || !dropped.has(target_id),
      );
      source.persist();
      return { arc_id: arcId, added, removed };
    },
    tlArcArchive: async ({ op_id, arc_id }) =>
      once(op_id, () => setArchived(arcOf(arc_id), true)),
    tlArcRestore: async ({ op_id, arc_id }) =>
      once(op_id, () => setArchived(arcOf(arc_id), false)),
  };
}

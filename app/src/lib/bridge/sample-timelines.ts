// Cầu mẫu của Timeline (phiếu P-E19): cảnh, Arc và thành viên giữ cạnh sổ chung nên còn sau khi tải lại trang.
// Chỉ giữ phần hành vi của lõi mà màn dựa vào; bất biến đầy đủ có bộ thử ở lõi.
import { SAMPLE_WORKSPACE } from "../samples/workspace";
import type { ContextId } from "../types/gen/ContextId";
import type { ChapterId } from "../types/gen/ChapterId";
import type { DocId } from "../types/gen/DocId";
import type { StoryId } from "../types/gen/StoryId";
import type { TlArcTarget } from "../types/gen/TlArcTarget";
import type { TlChapter } from "../types/gen/TlChapter";
import type { TlNarrativeListRes } from "../types/gen/TlNarrativeListRes";
import type { TlPlannedScene } from "../types/gen/TlPlannedScene";
import type { TlSceneType } from "../types/gen/TlSceneType";
import type { TlTimeline } from "../types/gen/TlTimeline";
import type { VolumeId } from "../types/gen/VolumeId";
import type { WritingCommands } from "./commands";
import {
  continuedIn,
  partsBefore,
  samePartSplit,
  type SampleChapterPlace,
  type SamplePart,
  type SamplePartSplit,
} from "./sample-scene-parts";

// Đoạn của Doc theo thứ tự, kèm chữ.
export interface SampleParagraph {
  readonly id: string;
  readonly text: string;
}

export interface SampleChapterDoc {
  readonly doc_id: DocId;
  readonly revision_id: string;
  readonly volume_id: VolumeId | null;
  readonly paragraphs: readonly SampleParagraph[];
}

// Chương trong dãy kể, kèm Doc để xếp cảnh theo đoạn.
export interface SampleNarrativeChapter {
  readonly chapter_id: ChapterId;
  readonly kind_id: string;
  readonly number: number | null;
  readonly title: string;
  readonly volume_id: VolumeId | null;
  readonly doc: SampleChapterDoc | null;
}

interface SampleScene {
  readonly scene_id: string;
  readonly context_id: ContextId;
  readonly timeline_id: string;
  volume_id: VolumeId | null;
  title: string;
  summary: string | null;
  type_code: string | null;
  archived: boolean;
  // Thiếu là cảnh dự kiến.
  parts?: SamplePart[];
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
  // Các lượt tách phần của cảnh (phiếu P-K46), theo `op_id`.
  part_splits?: Record<string, SamplePartSplit>;
  // Loại tác giả tự đặt, thêm vào các loại có sẵn.
  types?: TlSceneType[];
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
  // Null khi Chương thiếu hoặc đang Lưu trữ.
  readonly chapterDoc: (
    contextId: ContextId,
    chapter: { chapter_id: ChapterId } | { doc_id: DocId },
  ) => SampleChapterDoc | null;
  // Mọi Chương của Truyện chứa ngữ cảnh, kể cả Chương ở Lưu trữ.
  readonly places: (contextId: ContextId) => readonly SampleChapterPlace[];
  // Null khi không có Truyện. Quyển và Chương theo thứ tự kể.
  readonly narrative: (storyId: StoryId) => {
    readonly context_id: ContextId;
    readonly volumes: readonly { volume_id: VolumeId }[];
    readonly chapters: readonly SampleNarrativeChapter[];
  } | null;
  readonly enabled: boolean;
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
  | "tlChapterScenesGet"
  | "tlNarrativeList"
  | "tlSceneCreate"
  | "tlSceneCreateFromText"
  | "tlScenePartSplit"
  | "tlScenePartSplitUndo"
  | "tlSceneUpdate"
  | "tlSceneMove"
  | "tlSceneArchive"
  | "tlSceneRestore"
  | "tlArcSave"
  | "tlArcMemberAdd"
  | "tlArcMemberRemove"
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

// Loại có sẵn theo `[tl_scene_type]` của `danh_muc_ma.toml`.
const BUILTIN_TYPES: readonly TlSceneType[] = [
  ["action", "Hành động", "#C2410C"],
  ["dialogue", "Đối thoại", "#2563EB"],
  ["rest", "Lắng, nghỉ", "#16A34A"],
  ["info", "Thông tin", "#7C3AED"],
  ["flashback", "Hồi tưởng", "#A16207"],
  ["transition", "Chuyển cảnh", "#64748B"],
].map(([type_code, name, color]) => ({
  type_code,
  name,
  color,
  builtin: true,
}));

const targetId = (target: TlArcTarget): string =>
  "scene" in target ? target.scene : target.chapter;

export function sampleTimelines(source: TimelineSource): Commands & {
  readonly writtenIn: (
    contextId: ContextId,
    chapterId: ChapterId,
  ) => { id: string; title: string }[];
  readonly narrative: (storyId: StoryId) => TlNarrativeListRes;
} {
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

  // Arc đang dùng của ngữ cảnh, và các Arc chứa từng cảnh, từng Chương.
  function activeArcs(contextId: ContextId) {
    const { arcs, members } = book();
    const active = arcs.filter(
      (arc) => arc.context_id === contextId && !arc.archived,
    );
    const activeIds = new Set(active.map(({ arc_id }) => arc_id));
    const arcsOf = new Map<string, string[]>();
    for (const { arc_id, target_id } of members) {
      if (!activeIds.has(arc_id)) continue;
      arcsOf.set(target_id, [...(arcsOf.get(target_id) ?? []), arc_id]);
    }
    return { active, arcsOf };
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
    const { scenes } = book();
    const { active, arcsOf } = activeArcs(contextId);
    const planned = (volumeId: VolumeId | null): TlPlannedScene[] =>
      scenes
        .filter(
          (scene) =>
            scene.timeline_id === timelineId &&
            scene.volume_id === volumeId &&
            !scene.parts &&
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
      scene_types: [...BUILTIN_TYPES, ...(book().types ?? [])],
    };
  }

  // Như lõi: phần đầu tiên của cảnh quyết định Chương, đoạn đầu quyết định thứ tự, mất chỗ thì đứng cuối.
  function placedIn(
    scenes: readonly SampleScene[],
    doc: SampleChapterDoc | null,
  ) {
    return scenes
      .flatMap((scene) => {
        const start = scene.parts?.[0];
        if (!start || start.doc_id !== doc?.doc_id) return [];
        const paragraph = doc.paragraphs.findIndex(
          ({ id }) => id === start.start.paragraph_id,
        );
        return [{ scene, paragraph, offset: start.start.offset }];
      })
      .sort(
        (a, b) =>
          Number(a.paragraph < 0) - Number(b.paragraph < 0) ||
          a.paragraph - b.paragraph ||
          a.offset - b.offset,
      );
  }

  function chapterScenes(contextId: ContextId, chapterId: ChapterId) {
    const chapter =
      source.chapterDoc(contextId, { chapter_id: chapterId }) ??
      fail("notfound.object");
    const timeline =
      source.timelines().find(({ context_id }) => context_id === contextId) ??
      null;
    const at = (id: string) =>
      chapter.paragraphs.findIndex((paragraph) => paragraph.id === id);
    const active = book().scenes.filter(
      (scene) =>
        timeline !== null &&
        scene.timeline_id === timeline.timeline_id &&
        !scene.archived,
    );
    const written = ({
      scene_id,
      title,
      summary,
      type_code,
      parts = [],
    }: SampleScene) => ({
      scene_id,
      title,
      summary,
      type_code,
      parts: parts
        .filter(({ doc_id }) => doc_id === chapter.doc_id)
        .map(({ part_id, doc_id, start, end }) => ({
          part_id,
          doc_id,
          place:
            at(start.paragraph_id) >= 0 && at(end.paragraph_id) >= 0
              ? {
                  first_paragraph: start.paragraph_id,
                  last_paragraph: end.paragraph_id,
                }
              : null,
        })),
    });
    return {
      enabled: source.enabled,
      timeline,
      scene_types: [...BUILTIN_TYPES, ...(book().types ?? [])],
      scenes: placedIn(active, chapter).map(({ scene }) => written(scene)),
      continued: continuedIn(active, chapter, source.places(contextId)).map(
        ({ scene, origin }) => ({ ...written(scene), ...origin }),
      ),
      planned: active
        .filter(
          (scene) => !scene.parts && scene.volume_id === chapter.volume_id,
        )
        .map(({ scene_id, title, summary, type_code }) => ({
          scene_id,
          title,
          summary,
          type_code,
          arc_ids: [],
        })),
    };
  }

  function narrative(storyId: StoryId): TlNarrativeListRes {
    const story = source.narrative(storyId) ?? fail("notfound.object");
    const { arcsOf } = activeArcs(story.context_id);
    const active = book().scenes.filter(
      (scene) => scene.context_id === story.context_id && !scene.archived,
    );
    const facts = ({ scene_id, title, summary, type_code }: SampleScene) => ({
      scene_id,
      title,
      summary,
      type_code,
      arc_ids: arcsOf.get(scene_id) ?? [],
    });
    const places = source.places(story.context_id);
    const chapters = story.chapters.map(({ doc, ...chapter }) => {
      return {
        ...chapter,
        scenes: placedIn(active, doc).map(({ scene, paragraph }, index) => ({
          ...facts(scene),
          number:
            chapter.number === null
              ? String(index + 1)
              : `${String(chapter.number)}.${String(index + 1)}`,
          needs_reattach: paragraph < 0,
        })),
        continued: continuedIn(active, doc, places).map(
          ({
            scene: { scene_id, title, summary, type_code },
            paragraph,
            origin,
          }) => ({
            scene_id,
            title,
            summary,
            type_code,
            ...origin,
            needs_reattach: paragraph < 0,
          }),
        ),
      };
    });
    const planned = active.filter(({ parts }) => !parts?.length);
    const volumes = [...story.volumes.map(({ volume_id }) => volume_id), null];
    return {
      enabled: source.enabled,
      chapters,
      planned: volumes.flatMap((volume_id) =>
        planned
          .filter((scene) => scene.volume_id === volume_id)
          .map((scene) => ({ ...facts(scene), volume_id })),
      ),
    };
  }

  return {
    // Cảnh có phần văn đầu tiên ở Chương, theo thứ tự kể (P-G75).
    narrative,
    writtenIn: (contextId, chapterId) =>
      placedIn(
        book().scenes.filter(({ context_id }) => context_id === contextId),
        source.chapterDoc(contextId, { chapter_id: chapterId }),
      ).map(({ scene }) => ({ id: scene.scene_id, title: scene.title })),
    tlChapterScenesGet: ({ context_id, chapter_id }) =>
      source.read(() => chapterScenes(context_id, chapter_id)),
    tlNarrativeList: ({ story_id }) => source.read(() => narrative(story_id)),
    // Như lõi: nhận ra lượt gửi lại trước khi so bản, rồi mới kiểm bản và hai biên.
    tlSceneCreateFromText: async (req) =>
      source
        .read(() => {
          const known = book().scenes.some(
            ({ scene_id }) => scene_id === req.op_id,
          );
          if (known) return;
          writable();
          if (!source.enabled) fail("module.off");
          const chapter =
            source.chapterDoc(req.context_id, { doc_id: req.doc_id }) ??
            fail("notfound.object");
          if (chapter.revision_id !== req.revision_id) fail("conflict.stale");
          const [from, to] = [req.start, req.end].map((boundary) => {
            const index = chapter.paragraphs.findIndex(
              ({ id }) => id === boundary.paragraph_id,
            );
            const length = [...(chapter.paragraphs[index]?.text ?? "")].length;
            if (index < 0 || boundary.offset > length) fail("input.invalid");
            return { index, offset: boundary.offset };
          });
          if (
            !from ||
            !to ||
            from.index > to.index ||
            (from.index === to.index && from.offset >= to.offset)
          )
            fail("input.invalid");
        })
        .then(() =>
          once(req.op_id, () => {
            const chapter = source.chapterDoc(req.context_id, {
              doc_id: req.doc_id,
            });
            book().scenes.push({
              scene_id: req.op_id,
              context_id: req.context_id,
              timeline_id: source.ensureStoryTimeline(
                req.context_id,
                req.timeline_name,
              ).timeline_id,
              volume_id: chapter?.volume_id ?? null,
              title: req.fields.title,
              summary: req.fields.summary ?? null,
              type_code: req.fields.type_code ?? null,
              archived: false,
              parts: [
                {
                  part_id: req.op_id,
                  doc_id: req.doc_id,
                  start: req.start,
                  end: req.end,
                },
              ],
            });
            return { scene_id: req.op_id };
          }),
        ),
    // Không qua `once`: lượt đã hoàn tác mà gửi lại thì bị từ chối, như lõi.
    tlScenePartSplit: ({ op_id, ...request }) =>
      source.read(() => {
        writable();
        const state = book();
        const done = state.part_splits?.[op_id];
        if (done)
          return !done.undone && samePartSplit(done.request, request)
            ? { scene_id: op_id }
            : fail("conflict.state");
        const scene = sceneOf(request.scene_id);
        if (scene.archived) fail("notfound.archived");
        if (!source.enabled) fail("module.off");
        const { chapter_id, context_id } = request;
        const chapter =
          source.chapterDoc(context_id, { chapter_id }) ??
          fail("notfound.object");
        const parts = scene.parts ?? [];
        const kept = partsBefore(
          parts,
          chapter_id,
          source.places(context_id),
          fail,
        );
        scene.parts = parts.slice(0, kept);
        state.scenes.push({
          scene_id: op_id,
          context_id,
          timeline_id: scene.timeline_id,
          volume_id: chapter.volume_id,
          title: "",
          summary: null,
          type_code: null,
          archived: false,
          parts: parts.slice(kept),
        });
        (state.part_splits ??= {})[op_id] = {
          request,
          kept,
          parts: parts.slice(kept).map(({ part_id }) => part_id),
        };
        source.persist();
        return { scene_id: op_id };
      }),
    tlScenePartSplitUndo: async ({ op_id, target_op_id }) =>
      once(op_id, () => {
        writable();
        const { scenes, part_splits } = book();
        const done = part_splits?.[target_op_id];
        if (!done || done.undone) return fail("conflict.state");
        const [old, made] = [done.request.scene_id, target_op_id].map((id) =>
          scenes.find(({ scene_id }) => scene_id === id),
        );
        const moved = made?.parts ?? [];
        if (
          !old ||
          !made ||
          old.archived ||
          made.archived ||
          old.parts?.length !== done.kept ||
          moved.map(({ part_id }) => part_id).join() !== done.parts.join()
        )
          return fail("conflict.state");
        old.parts = [...old.parts, ...moved];
        made.parts = undefined;
        made.archived = true;
        done.undone = true;
        return { scene_id: old.scene_id };
      }),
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
    // Không qua `once`: lõi không dùng `op_id` để nhận lượt dời gửi lại.
    // eslint-disable-next-line @typescript-eslint/require-await
    tlSceneMove: async ({ scene_id, position }) => {
      writable();
      const { scenes } = book();
      const scene = sceneOf(scene_id);
      if (scene.archived) fail("notfound.archived");
      const group = scenes.filter(
        (item) =>
          item !== scene &&
          item.timeline_id === scene.timeline_id &&
          item.volume_id === position.volume_id &&
          !item.parts &&
          !item.archived,
      );
      const before =
        position.before_scene_id === null
          ? null
          : (group.find((item) => item.scene_id === position.before_scene_id) ??
            fail("input.invalid"));
      scene.volume_id = position.volume_id;
      scenes.splice(scenes.indexOf(scene), 1);
      scenes.splice(before ? scenes.indexOf(before) : scenes.length, 0, scene);
      source.persist();
      return {};
    },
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
    tlArcMemberAdd: async ({ op_id, arc_id, target }) =>
      once(op_id, () => {
        writable();
        if (arcOf(arc_id).archived) fail("notfound.archived");
        const { members } = book();
        const id = targetId(target);
        if (
          !members.some((row) => row.arc_id === arc_id && row.target_id === id)
        )
          members.push({ arc_id, target_id: id, op_id });
        return {};
      }),
    tlArcMemberRemove: async ({ op_id, arc_id, target }) =>
      once(op_id, () => {
        writable();
        if (arcOf(arc_id).archived) fail("notfound.archived");
        const state = book();
        state.members = state.members.filter(
          (row) => row.arc_id !== arc_id || row.target_id !== targetId(target),
        );
        return {};
      }),
    tlArcArchive: async ({ op_id, arc_id }) =>
      once(op_id, () => setArchived(arcOf(arc_id), true)),
    tlArcRestore: async ({ op_id, arc_id }) =>
      once(op_id, () => setArchived(arcOf(arc_id), false)),
  };
}

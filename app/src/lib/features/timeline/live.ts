// Đọc Timeline trên kho thật (phiếu P-E19): tìm Timeline theo Truyện hoặc theo ID, ghép số Chương và nhãn tên trống.
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { ContextId } from "../../types/gen/ContextId";
import type { DocId } from "../../types/gen/DocId";
import type { StoryId } from "../../types/gen/StoryId";
import type { TlNarrativeListRes } from "../../types/gen/TlNarrativeListRes";
import type { TlPlannedScene } from "../../types/gen/TlPlannedScene";
import type { TlViewGetRes } from "../../types/gen/TlViewGetRes";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { Board, BoardChapter, TabPlace } from "./timeline";

export type TimelineSource = Pick<
  AppCommands,
  | "features"
  | "libChapterList"
  | "libStoryGet"
  | "tlNarrativeList"
  | "tlTimelineAllList"
  | "tlViewGet"
>;

export interface OpenTimeline {
  readonly context_id: ContextId;
  readonly story_id: StoryId | null;
  // null khi Truyện chưa có Timeline: lượt ghi đầu tạo nó, mang tên `timeline_name`.
  readonly timeline_id: string | null;
  readonly timeline_name: string;
  // Có nơi nào ghi được: Truyện hay một Quyển đang bật `tl.lin`, hoặc Thư viện với Timeline độc lập.
  readonly enabled: boolean;
  // Arc thuộc cả Truyện: Quyển bật riêng thì vẫn chưa dùng được.
  readonly arcsEnabled: boolean;
  // Các nơi chỉ xem; `null` là cảnh chưa thuộc Quyển nào, theo công tắc của Truyện.
  readonly lockedPlaces: ReadonlySet<VolumeId | null>;
  readonly board: Board;
}

// Trả null khi không có Truyện hay Timeline mang ID đó.
export async function readTimeline(
  app: TimelineSource,
  target: { readonly story: string | null; readonly timeline: string | null },
): Promise<OpenTimeline | null> {
  const list = await app.tlTimelineAllList({});
  const row = list.timelines.find(({ story_id, timeline_id }) =>
    target.timeline === null
      ? story_id !== null && story_id === target.story
      : timeline_id === target.timeline,
  );
  const story = list.stories.find(
    ({ story_id }) =>
      story_id === (target.timeline === null ? target.story : row?.story_id),
  );
  const contextId = row?.context_id ?? story?.context_id;
  if (contextId === undefined) return null;
  const storyId = story?.story_id ?? row?.story_id ?? null;
  const name = story?.title || t("library.story.untitled");
  // Cảnh của Truyện đọc theo mạch kể: `tl_view_get` chỉ trả cảnh chưa có bản văn (phiếu P-F26).
  const [view, chapters, narrative, atRoot] = await Promise.all([
    row
      ? app.tlViewGet({ context_id: contextId, timeline_id: row.timeline_id })
      : emptyView(app, contextId, storyId, name),
    storyId === null
      ? []
      : app
          .libChapterList({
            story_id: storyId,
            context_id: null,
            scope: "story",
            volume_id: null,
          })
          .then((result) => result.chapters),
    storyId === null ? null : app.tlNarrativeList({ story_id: storyId }),
    storyId === null
      ? list.enabled
      : app.features.isEnabled({ kind: "story", id: storyId }, "tl.lin"),
  ]);
  const docs = new Map(
    chapters.map(({ chapter_id, doc_id }) => [chapter_id, doc_id]),
  );
  const planned = plannedByVolume(view, narrative);
  const volumesOn =
    storyId === null
      ? []
      : await Promise.all(
          view.volumes.map(({ volume_id: id }) =>
            app.features.isEnabled({ kind: "volume", id }, "tl.lin"),
          ),
        );
  const lockedPlaces = new Set<VolumeId | null>([
    ...(atRoot ? [] : [null]),
    ...view.volumes.flatMap(({ volume_id }, index) =>
      volumesOn[index] === false ? [volume_id] : [],
    ),
  ]);
  return {
    context_id: contextId,
    story_id: storyId,
    timeline_id: row?.timeline_id ?? null,
    timeline_name: name,
    enabled: atRoot || volumesOn.includes(true),
    arcsEnabled: atRoot,
    lockedPlaces,
    board: {
      ...view,
      timeline: {
        ...view.timeline,
        // Timeline của Truyện mang tên hiện tại của Truyện, kể cả khi Truyện đổi tên sau lúc tạo Timeline.
        name: storyId === null ? view.timeline.name : name,
      },
      volumes: view.volumes.map((volume, index) => ({
        ...volume,
        title: volume.title
          ? t("library.story.volume_full", {
              number: index + 1,
              title: volume.title,
            })
          : t("library.story.volume_full_untitled", { number: index + 1 }),
        planned_scenes: planned.get(volume.volume_id) ?? [],
      })),
      unallocated: planned.get(null) ?? [],
      chapters: narrative ? chaptersOf(view, narrative, docs) : [],
    },
  };
}

// Cảnh dự kiến theo Quyển. Quyển không còn trong danh sách thì cảnh về Chưa phân bổ, để không cảnh nào mất.
function plannedByVolume(
  view: TlViewGetRes,
  narrative: TlNarrativeListRes | null,
): ReadonlyMap<VolumeId | null, TlPlannedScene[]> {
  if (!narrative)
    return new Map([
      ...view.volumes.map(
        ({ volume_id, planned_scenes }) => [volume_id, planned_scenes] as const,
      ),
      [null, view.unallocated] as const,
    ]);
  const known = new Set(view.volumes.map(({ volume_id }) => volume_id));
  return Map.groupBy(narrative.planned, ({ volume_id }) =>
    volume_id !== null && known.has(volume_id) ? volume_id : null,
  );
}

function chaptersOf(
  view: TlViewGetRes,
  narrative: TlNarrativeListRes,
  docs: ReadonlyMap<ChapterId, DocId | null>,
): BoardChapter[] {
  const arcs = new Map(
    view.chapters.map(({ chapter_id, arc_ids }) => [chapter_id, arc_ids]),
  );
  return narrative.chapters.map(
    ({ chapter_id, kind_id, volume_id, title, number, scenes }) => ({
      chapter_id,
      volume_id,
      title: title || t("library.chapter.untitled"),
      chapter_no: number,
      kind_id,
      doc_id: docs.get(chapter_id) ?? null,
      arc_ids: arcs.get(chapter_id) ?? [],
      scenes,
    }),
  );
}

// Chỗ đang xem đi trong địa chỉ của màn, nên Lùi và nút quay lại của Soạn thảo cùng về đúng chỗ.
export function withPlace(
  params: URLSearchParams,
  { arcOpen, arc, volume, mapOpen, mapHeight, row, top }: TabPlace,
): URLSearchParams {
  const next = new URLSearchParams(params);
  const values = {
    arcs: arcOpen ? "1" : null,
    arc,
    volume,
    map: mapOpen ? "1" : null,
    map_height: mapOpen && mapHeight ? String(Math.round(mapHeight)) : null,
    row,
    top: String(Math.round(top)),
  };
  for (const [name, value] of Object.entries(values)) {
    if (value === null) next.delete(name);
    else next.set(name, value);
  }
  return next;
}

export function readPlace(params: URLSearchParams): TabPlace | null {
  const row = params.get("row");
  const top = Number(params.get("top"));
  if (row === null || !Number.isFinite(top)) return null;
  const mapHeight = Number(params.get("map_height"));
  return {
    arcOpen: params.has("arcs"),
    arc: params.get("arc"),
    volume: params.get("volume"),
    mapOpen: params.has("map"),
    ...(mapHeight > 0 ? { mapHeight } : {}),
    row,
    top,
  };
}

// Truyện chưa có Timeline: các Quyển đọc từ Thư viện, Chương do nơi gọi ghép.
async function emptyView(
  app: TimelineSource,
  contextId: ContextId,
  storyId: StoryId | null,
  name: string,
): Promise<TlViewGetRes> {
  const volumes =
    storyId === null
      ? []
      : (await app.libStoryGet({ story_id: storyId })).volumes;
  return {
    timeline: {
      context_id: contextId,
      timeline_id: "",
      kind: "story",
      name,
    },
    volumes: volumes.map(({ volume_id, title }) => ({
      volume_id,
      title,
      planned_scenes: [],
    })),
    chapters: [],
    unallocated: [],
    arcs: [],
    scene_types: [],
  };
}

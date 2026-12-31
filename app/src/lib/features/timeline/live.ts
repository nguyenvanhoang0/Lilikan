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
import type { ToastRequest } from "../../shell/toast";
import type { OpId } from "../../types/gen/OpId";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { WriteSteps } from "./pending-write";
import type { Board, BoardChapter, SceneFields, TabPlace } from "./timeline";

export type TimelineSource = Pick<
  AppCommands,
  | "features"
  | "libChapterList"
  | "libStoryGet"
  | "tlNarrativeList"
  | "tlTimelineAllList"
  | "tlViewGet"
>;

// Phần gửi lượt ghi cảnh, dùng chung cho tab Timeline và cột Timeline của Soạn thảo (phiếu P-F14).
export interface SceneWriterHost {
  readonly app: Pick<
    AppCommands,
    "tlSceneUpdate" | "tlSceneArchive" | "tlSceneRestore"
  >;
  // Lượt ghi hoặc Hoàn tác vừa lỗi.
  readonly onfailed?: (cause: unknown) => void;
  readonly notify: (request: ToastRequest) => void;
  readonly reload: () => Promise<void>;
  // Hoàn tác xong thì nút vừa bấm đã mất: đưa focus về cảnh.
  readonly reveal?: (sceneId: string) => void;
}

export interface UndoOptions {
  // Chạy khi đã hoàn tác và đọc lại xong.
  readonly after?: () => void;
  // Câu báo khi hoàn tác lỗi; thiếu thì theo mã lỗi.
  readonly say?: (cause: unknown) => string;
}

export interface SceneKey {
  readonly context_id: ContextId;
  readonly scene_id: string;
}

export interface SceneWriter {
  // Lượt trước chưa rõ kết quả thì được gửi lại nguyên vẹn trước khi nội dung mới thành một lượt sửa. `target` là hộp
  // đang ghi: hộp khác thì không nối vào lượt cũ.
  readonly write: <C, R>(
    target: string,
    content: C,
    steps: WriteSteps<C, R>,
  ) => Promise<R>;
  // Lượt mà sửa tiếp cũng là chính lệnh ghi đè đó.
  readonly overwrite: <C>(
    target: string,
    content: C,
    run: (op: OpId, content: C) => Promise<unknown>,
  ) => Promise<unknown>;
  readonly undoable: (
    message: string,
    undo: (op: OpId) => Promise<unknown>,
    options?: UndoOptions,
  ) => void;
  // Bỏ lượt chưa có kết quả.
  readonly forget: () => void;
  readonly saveScene: (
    scene: SceneKey,
    fields: SceneFields,
    before: SceneFields,
  ) => Promise<void>;
  readonly archiveScene: (scene: SceneKey, name: string) => Promise<void>;
}

export interface OpenTimeline {
  readonly context_id: ContextId;
  readonly story_id: StoryId | null;
  // null khi Truyện chưa có Timeline: lượt ghi đầu tạo nó, mang tên `timeline_name`.
  readonly timeline_id: string | null;
  readonly timeline_name: string;
  // `tl.lin` ở Truyện, hoặc ở Thư viện với Timeline độc lập.
  readonly enabled: boolean;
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
  const [view, chapters, narrative, enabled] = await Promise.all([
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
  return {
    context_id: contextId,
    story_id: storyId,
    timeline_id: row?.timeline_id ?? null,
    timeline_name: name,
    enabled,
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

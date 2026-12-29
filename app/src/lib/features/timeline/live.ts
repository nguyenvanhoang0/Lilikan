// Đọc Timeline trên kho thật (phiếu P-E19): tìm Timeline theo Truyện hoặc theo ID, ghép số Chương và nhãn tên trống.
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { ContextId } from "../../types/gen/ContextId";
import type { StoryId } from "../../types/gen/StoryId";
import type { TlViewGetRes } from "../../types/gen/TlViewGetRes";
import type { Board } from "./timeline";

export type TimelineSource = Pick<
  AppCommands,
  | "features"
  | "libChapterList"
  | "libStoryGet"
  | "tlTimelineAllList"
  | "tlViewGet"
>;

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
  const [view, chapters, enabled] = await Promise.all([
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
    storyId === null
      ? list.enabled
      : app.features.isEnabled({ kind: "story", id: storyId }, "tl.lin"),
  ]);
  const numbers = new Map(
    chapters.map(({ chapter_id, chapter_no }) => [chapter_id, chapter_no]),
  );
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
        title:
          volume.title ||
          t("library.story.volume_full_untitled", { number: index + 1 }),
      })),
      chapters: (row
        ? view.chapters
        : chapters.map(({ chapter_id, volume_id, title }) => ({
            chapter_id,
            volume_id,
            title,
            arc_ids: [],
          }))
      ).map((chapter) => ({
        ...chapter,
        title: chapter.title || t("library.chapter.untitled"),
        chapter_no: numbers.get(chapter.chapter_id) ?? null,
      })),
    },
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

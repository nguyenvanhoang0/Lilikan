// Nơi dùng và đích gắn đọc từ kho thật (phiếu P-E06). Mã loại đích của kho chỉ đổi sang mã của màn ở đây.
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { Draft } from "../../types/gen/Draft";
import type { IdeaUseItem } from "../../types/gen/IdeaUseItem";
import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
import type { StoryId } from "../../types/gen/StoryId";
import { writtenSceneLabel } from "../../text/scene-label";
import type { AttachTarget, IdeaUse, TargetKind, UseCode } from "./ideas";
import { storyName } from "./labels";

const KINDS: Readonly<Record<string, TargetKind>> = {
  chapter: "chapter",
  doc: "draft",
  tl_scene: "scene",
};

function targetLabel(
  kind: TargetKind,
  title: string | null,
  number: number | null = null,
): string {
  if (number === null) return title || t(`ideas.target.untitled.${kind}`);
  return title
    ? t("ideas.target.chapter", { number, title })
    : t("ideas.target.chapter_untitled", { number });
}

// Ý của Thư viện gắn được vào nhiều Truyện nên dòng ghi thêm tên Truyện.
// `hasTimeline` cho biết Truyện nào đang bật Timeline.
export function toUse(
  item: IdeaUseItem,
  ideaScope: string,
  hasTimeline: (storyId: StoryId) => boolean = () => false,
): IdeaUse {
  const kind = KINDS[item.target_kind] ?? "draft";
  const story = item.story_id;
  return {
    use_id: item.use_id,
    target_id: item.target_id,
    target_label: targetLabel(kind, item.target_title, item.chapter_no),
    target_presence:
      item.target_state === "available" ? "active" : item.target_state,
    use_code: item.use_code as UseCode,
    openable: item.target_state === "available" && item.open_doc_id !== null,
    ...(kind === "scene" &&
    item.target_state === "available" &&
    story !== null &&
    hasTimeline(story)
      ? { timeline_story: story }
      : {}),
    place:
      item.story_id !== null && item.story_id !== ideaScope
        ? storyName(item.story_title ?? "")
        : undefined,
  };
}

// `lib_draft_list` trả theo trang, nên đọc tới khi đủ `total`.
async function allDrafts(
  api: AppCommands,
  context_id: LibStoryGetRes["context_id"],
  volume_id: LibStoryGetRes["volumes"][number]["volume_id"] | null,
): Promise<Draft[]> {
  const drafts: Draft[] = [];
  for (;;) {
    const page = await api.libDraftList({
      context_id,
      volume_id,
      offset: drafts.length,
      limit: null,
    });
    drafts.push(...page.drafts);
    if (!page.drafts.length || drafts.length >= page.total) return drafts;
  }
}

function draftTarget({ doc_id, title, first_line }: Draft): AttachTarget {
  return {
    id: doc_id,
    kind: "draft",
    label: targetLabel("draft", title || first_line),
    preview: title && first_line ? first_line : undefined,
  };
}

// Bản thảo rời ở Thư viện: chỉ ý Thư viện gắn được (phiếu P-F12).
export async function readLooseDrafts(
  api: AppCommands,
): Promise<AttachTarget[]> {
  const { library_context_id } = await api.libShelfList({
    offset: 0,
    limit: null,
    sort: "title_asc",
    title_filter: null,
  });
  if (!library_context_id) return [];
  return (await allDrafts(api, library_context_id, null)).map(draftTarget);
}

// Cảnh đã có bản văn theo thứ tự kể, rồi cảnh dự kiến (phiếu P-F26). `tl_narrative_list` vẫn trả đủ khi Timeline tắt.
async function storyScenes(
  api: AppCommands,
  story_id: StoryId,
): Promise<AttachTarget[]> {
  const target = { kind: "story", id: story_id } as const;
  if (!(await api.features.isEnabled(target, "tl.lin"))) return [];
  const { enabled, chapters, planned } = await api.tlNarrativeList({
    story_id,
  });
  // Timeline vừa bị tắt ở nơi khác: vẫn chọn được Chương và bản thảo.
  if (!enabled) {
    api.features.invalidate(target);
    return [];
  }
  // Nhãn dùng chung với màn Timeline, để một cảnh mang cùng số ở cả hai nơi.
  return [
    ...chapters.flatMap((chapter) =>
      chapter.scenes.map((scene): AttachTarget => ({
        id: scene.scene_id,
        kind: "scene",
        label: writtenSceneLabel(chapter, scene),
      })),
    ),
    ...planned.map(({ scene_id, title }): AttachTarget => ({
      id: scene_id,
      kind: "scene",
      label: targetLabel("scene", title),
    })),
  ];
}

// Chương theo thứ tự kể, rồi bản thảo ngoài Quyển và trong từng Quyển, rồi cảnh.
export async function readTargets(
  api: AppCommands,
  id: string,
): Promise<AttachTarget[]> {
  const story_id = id as StoryId;
  const { context_id, volumes } = await api.libStoryGet({ story_id });
  const [{ chapters }, drafts, scenes] = await Promise.all([
    api.libChapterList({
      story_id,
      context_id: null,
      scope: "story",
      volume_id: null,
    }),
    Promise.all(
      [null, ...volumes.map((volume) => volume.volume_id)].map((volume_id) =>
        allDrafts(api, context_id, volume_id),
      ),
    ),
    storyScenes(api, story_id),
  ]);
  return [
    ...chapters.map(({ chapter_id, title, chapter_no }): AttachTarget => ({
      id: chapter_id,
      kind: "chapter",
      label: targetLabel("chapter", title, chapter_no),
    })),
    ...drafts.flat().map(draftTarget),
    ...scenes,
  ];
}

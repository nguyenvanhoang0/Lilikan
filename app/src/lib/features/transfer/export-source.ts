// Truyện, Quyển và Chương của kho cho màn xuất Markdown (phiếu P-B97).
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { Chapter } from "../../types/gen/Chapter";
import type { ContextId } from "../../types/gen/ContextId";
import type { Story } from "../../types/gen/Story";
import type { StoryId } from "../../types/gen/StoryId";
import type { ExportEntry } from "./transfer";

export interface StoryEntries {
  readonly storyId: string;
  readonly contextId: ContextId;
  readonly volumes: readonly ExportEntry[];
  readonly chapters: readonly ExportEntry[];
}

export function storyName(story: Story): string {
  return story.title || t("library.story.untitled");
}

// Đọc hết các trang của Kệ. `limit` trống để lõi dùng cỡ trang mặc định.
export async function readStories(app: AppCommands): Promise<Story[]> {
  const found = new Map<StoryId, Story>();
  let offset = 0;
  for (;;) {
    const page = await app.libShelfList({
      offset,
      limit: null,
      title_filter: null,
      sort: null,
    });
    // Kệ đổi thứ tự giữa hai trang thì một Truyện có thể về hai lần.
    for (const story of page.stories) found.set(story.story_id, story);
    offset += page.stories.length;
    if (page.stories.length === 0 || offset >= page.total_stories)
      return [...found.values()];
  }
}

function chapterEntry(chapter: Chapter): ExportEntry {
  const { chapter_id: id, chapter_no, title } = chapter;
  if (chapter_no === null)
    return { id, label: title || t("library.chapter.untitled") };
  const name = t("library.chapter.number", { number: chapter_no });
  return {
    id,
    label: title ? t("transfer.export.entry", { name, title }) : name,
  };
}

export async function readEntries(
  app: AppCommands,
  storyId: StoryId,
): Promise<StoryEntries> {
  const [story, list] = await Promise.all([
    app.libStoryGet({ story_id: storyId }),
    app.libChapterList({
      story_id: storyId,
      context_id: null,
      scope: "story",
      volume_id: null,
    }),
  ]);
  const counts = new Map<string, number>();
  for (const { volume_id } of list.chapters)
    if (volume_id !== null)
      counts.set(volume_id, (counts.get(volume_id) ?? 0) + 1);
  return {
    storyId,
    contextId: story.context_id,
    volumes: story.volumes.map(({ volume_id: id, title }, index) => {
      const name = t("library.story.volume_label", { number: index + 1 });
      const count = counts.get(id) ?? 0;
      return {
        id,
        name,
        label: title
          ? t("transfer.export.volume_entry", { name, title, count })
          : t("transfer.export.entry_count", { name, count }),
      };
    }),
    chapters: list.chapters.map(chapterEntry),
  };
}

// Nguồn thật của Mở nhanh (phiếu P-B96). Đọc lại mỗi lần mở khung. Mỗi nguồn lỗi riêng: phần đọc được vẫn trả về,
// kèm lỗi đầu tiên.
import type { WritingCommands } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import type { AppError } from "../../types/gen/AppError";
import type { Chapter } from "../../types/gen/Chapter";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { Draft } from "../../types/gen/Draft";
import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
import type { VolumeId } from "../../types/gen/VolumeId";
import { WORKSPACE_KEY } from "../../workspace/writing-session";
import { draftStandIn } from "../library/draft-text";
import { asAppError } from "../settings/backup-text";
import {
  GROUP_LIMIT,
  type ChapterItem,
  type DocItem,
  type LabeledCommand,
  type PaletteRow,
  type ResumeItem,
} from "./palette";

export type SourceCommands = Pick<
  WritingCommands,
  | "edResumeGet"
  | "libChapterList"
  | "libDocPlaceGet"
  | "libDraftList"
  | "libStoryGet"
>;

export interface RecentItem<T extends PaletteRow = ChapterItem | DocItem> {
  readonly row: T;
  readonly at: number;
}

export interface QuickSource {
  readonly chapters: readonly ChapterItem[];
  readonly docs: readonly DocItem[];
  readonly resume: ResumeItem | null;
  // Mới nhất trước.
  readonly recent: readonly RecentItem[];
  readonly error: AppError | null;
}

export const NO_SOURCE: QuickSource = {
  chapters: [],
  docs: [],
  resume: null,
  recent: [],
  error: null,
};

const targetKey = ({ context_id, doc_id }: DocTarget) =>
  JSON.stringify([context_id, doc_id]);

export const targetOf = (item: ChapterItem | DocItem): DocTarget => ({
  context_id: item.context_id,
  doc_id: item.kind === "chapter" ? item.doc_id : item.id,
});

// `main` là Doc của khung Chính; `null` khi không gian không còn bản chính, lúc đó chỉ có Viết tiếp và Gần đây.
export async function loadQuickSource(
  commands: SourceCommands,
  main: DocTarget | null,
): Promise<QuickSource> {
  let error: AppError | null = null;
  const attempt = async <T>(read: Promise<T>): Promise<T | null> => {
    try {
      return await read;
    } catch (reason) {
      error ??= asAppError(reason);
      return null;
    }
  };

  // Lệnh trả từng trang; tổng có thể đổi giữa hai trang nên dừng cả khi trang trống.
  async function draftsIn(volume_id: VolumeId | null, context: DocTarget) {
    const found = new Map<string, Draft>();
    for (let offset = 0, total = 1; offset < total;) {
      const page = await attempt(
        commands.libDraftList({
          context_id: context.context_id,
          volume_id,
          offset,
          limit: null,
        }),
      );
      if (!page || page.drafts.length === 0) break;
      for (const draft of page.drafts) found.set(draft.doc_id, draft);
      offset += page.drafts.length;
      total = page.total;
    }
    return [...found.values()];
  }

  async function readLibrary(): Promise<{
    chapters: ChapterItem[];
    docs: DocItem[];
  }> {
    const home = main && (await attempt(commands.libDocPlaceGet(main)));
    if (!main || !home) return { chapters: [], docs: [] };
    const { context_id } = main;
    const { story_id } = home;
    const [listed, story, outside] = await Promise.all([
      story_id === null
        ? null
        : attempt(
            commands.libChapterList({
              story_id,
              context_id,
              scope: "story",
              volume_id: null,
            }),
          ),
      story_id === null ? null : attempt(commands.libStoryGet({ story_id })),
      draftsIn(null, main),
    ]);
    const volumes = story?.volumes ?? [];
    const inVolumes = await Promise.all(
      volumes.map(({ volume_id }) => draftsIn(volume_id, main)),
    );
    return {
      chapters: (listed?.chapters ?? []).flatMap((chapter) =>
        chapterItem(chapter, context_id, volumes),
      ),
      docs: [outside, ...inVolumes].flat().map((draft) => ({
        kind: "doc",
        context_id,
        id: draft.doc_id,
        title: draft.title || draftStandIn(draft.first_line),
      })),
    };
  }

  const [library, places] = await Promise.all([
    readLibrary(),
    attempt(
      commands.edResumeGet({
        workspace_key: WORKSPACE_KEY,
        scope: { kind: "space" },
      }),
    ),
  ]);
  const known = new Map<string, ChapterItem | DocItem>(
    [...library.chapters, ...library.docs].map((item) => [
      targetKey(targetOf(item)),
      item,
    ]),
  );

  // Doc ngoài Truyện đang mở: chỉ biết tên và nơi chứa. Doc vừa bị xóa hay lưu trữ thì bỏ, không phải lỗi đọc.
  async function describe(
    target: DocTarget,
  ): Promise<ChapterItem | DocItem | null> {
    const key = targetKey(target);
    const listed = known.get(key);
    if (listed) return listed;
    try {
      const place = await commands.libDocPlaceGet(target);
      const item: ChapterItem | DocItem =
        place.kind === "chapter"
          ? {
              kind: "chapter",
              ...target,
              id: place.chapter_id,
              chapter_no: null,
              title: place.title || t("library.chapter.untitled"),
              volume_title: place.story_title || t("library.story.untitled"),
            }
          : {
              kind: "doc",
              context_id: target.context_id,
              id: target.doc_id,
              title: place.title || draftStandIn(""),
            };
      known.set(key, item);
      return item;
    } catch (reason) {
      const failure = asAppError(reason);
      if (!failure.code.startsWith("notfound.")) error ??= failure;
      return null;
    }
  }

  const point = places?.point ? await describe(places.point.target) : null;
  const recent: RecentItem[] = [];
  for (const { target, last_opened_utc_ms } of places?.recent ?? []) {
    if (recent.length === GROUP_LIMIT) break;
    const row = await describe(target);
    if (row) recent.push({ row, at: last_opened_utc_ms });
  }
  return {
    ...library,
    resume: point && { kind: "resume", target: point },
    recent,
    error,
  };
}

function chapterItem(
  chapter: Chapter,
  context_id: DocTarget["context_id"],
  volumes: LibStoryGetRes["volumes"],
): ChapterItem[] {
  if (chapter.doc_id === null) return [];
  const volume = volumes.find(
    ({ volume_id }) => volume_id === chapter.volume_id,
  );
  return [
    {
      kind: "chapter",
      id: chapter.chapter_id,
      context_id,
      doc_id: chapter.doc_id,
      chapter_no: chapter.chapter_no,
      title: chapter.title || t("library.chapter.untitled"),
      volume_title:
        chapter.volume_id === null
          ? t("command_palette.row.outside_volume")
          : volume?.title || t("library.story.volume_untitled"),
    },
  ];
}

// Lệnh đã chạy chỉ nhớ trong lần mở app này, mỗi mã giữ lần cuối.
const ranAt = new Map<string, number>();

export function rememberCommand(code: string, at = Date.now()): void {
  ranAt.set(code, at);
}

export function recentCommands(
  commands: readonly LabeledCommand[],
): RecentItem<LabeledCommand>[] {
  return commands.flatMap((row) => {
    const at = ranAt.get(row.command.code);
    return at === undefined ? [] : [{ row, at }];
  });
}

export function latestFirst(
  items: readonly RecentItem<PaletteRow>[],
): PaletteRow[] {
  return items
    .toSorted((a, b) => b.at - a.at)
    .slice(0, GROUP_LIMIT)
    .map(({ row }) => row);
}

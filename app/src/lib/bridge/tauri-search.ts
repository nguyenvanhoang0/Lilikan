// Nối màn B5 với các lệnh sinh và dữ liệu Chương/Quyển của N2 (P-B29).
import { foldVi } from "../text/fold-vi";
import type { Chapter } from "../types/gen/Chapter";
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { LibStoryGetRes } from "../types/gen/LibStoryGetRes";
import type { SearchResultHit } from "../types/gen/SearchResultHit";
import {
  libChapterList,
  libShelfList,
  libStoryGet,
  edDocOpen,
} from "./gen/commands";
import {
  SEARCH_TAURI_COMMANDS,
  type DocResult,
  type ScopeOption,
  type SearchCommands,
} from "./search";
import { ERROR_RETRY } from "../types/gen/codes";
import type { AppError } from "../types/gen/AppError";

function toDocResult(
  hit: SearchResultHit,
  rank: number,
  chapters: ReadonlyMap<string, Chapter>,
  match: DocResult["match"],
): DocResult[] {
  if (hit.source_part !== "n3" || hit.source_kind !== "doc" || !hit.revision_id)
    return [];
  const chapter = chapters.get(hit.source_id);
  return [
    {
      hit: {
        ...hit,
        source_id: hit.source_id as DocId,
        revision_id: hit.revision_id,
        title: hit.chapter_title ?? hit.title ?? "",
      },
      kind: chapter ? "chapter" : "draft",
      position: chapter?.position_no ?? Number.MAX_SAFE_INTEGER,
      volumeId: chapter?.volume_id ?? null,
      rank,
      match,
    },
  ];
}

export function tauriSearchCommands(
  workspaceKey: string,
  paneId: string,
): SearchCommands {
  const stories = new Map<ContextId, LibStoryGetRes>();

  return {
    async searchScopes(hint) {
      async function readStory() {
        if (hint.storyId) return libStoryGet({ story_id: hint.storyId });
        const shelf = await libShelfList({
          offset: null,
          limit: null,
          title_filter: null,
          sort: null,
        });
        if (hint.target) {
          const options = await Promise.all(
            shelf.stories.map(({ story_id }) => libStoryGet({ story_id })),
          );
          return options.find(
            ({ context_id }) => context_id === hint.target?.context_id,
          );
        }
        const first = shelf.stories[0];
        return first ? libStoryGet({ story_id: first.story_id }) : undefined;
      }

      const story = await readStory();
      if (!story) return [];
      const { context_id, volumes } = story;
      const chapters = hint.target
        ? await libChapterList({
            story_id: story.story.story_id,
            context_id,
            scope: "story",
            volume_id: null,
          })
        : undefined;
      const chapter = chapters?.chapters.find(
        ({ doc_id }) => doc_id === hint.target?.doc_id,
      );
      const volume = volumes.find(
        ({ volume_id }) => volume_id === (hint.volumeId ?? chapter?.volume_id),
      );
      stories.set(context_id, story);

      const options: ScopeOption[] = [
        {
          kind: "story",
          title: story.story.title,
          scope: { kind: "context", context_id },
        },
      ];
      if (volume)
        options.push({
          kind: "volume",
          title: volume.title,
          scope: { kind: "volume", context_id, volume_id: volume.volume_id },
        });
      if (chapter?.doc_id)
        options.push({
          kind: "doc",
          title: chapter.title,
          scope: { kind: "doc", context_id, doc_id: chapter.doc_id },
        });
      return options;
    },

    async searchQuery({ query, scope, limit, doc_kinds, matchMode, pageSize }) {
      const story = stories.get(scope.context_id);
      const [response, chapterList] = await Promise.all([
        SEARCH_TAURI_COMMANDS.searchQuery({
          query: matchMode === "folded" ? foldVi(query) : query,
          scope,
          limit: pageSize ?? limit,
          doc_kinds: doc_kinds.length ? [...doc_kinds] : null,
        }),
        story
          ? libChapterList({
              story_id: story.story.story_id,
              context_id: scope.context_id,
              scope: scope.kind === "volume" ? "volume" : "story",
              volume_id: scope.kind === "volume" ? scope.volume_id : null,
            })
          : null,
      ]);

      const chapters = new Map<string, Chapter>();
      for (const chapter of chapterList?.chapters ?? []) {
        if (chapter.doc_id !== null) chapters.set(chapter.doc_id, chapter);
      }
      const volumeCounts = new Map<Chapter["volume_id"], number>();
      for (const chapter of chapterList?.chapters ?? []) {
        if (scope.kind === "doc" && chapter.doc_id !== scope.doc_id) continue;
        const id = chapter.volume_id;
        volumeCounts.set(id, (volumeCounts.get(id) ?? 0) + 1);
      }
      return {
        rows: response.hits.flatMap((hit, rank) =>
          toDocResult(hit, rank, chapters, matchMode),
        ),
        counts: response.counts,
        volumes: Array.from(volumeCounts, ([id, chapters]) => ({
          id,
          chapters,
          title:
            story?.volumes.find(({ volume_id }) => volume_id === id)?.title ??
            null,
        })),
      };
    },

    async searchStatus(req) {
      const index = await SEARCH_TAURI_COMMANDS.searchStatus(req);
      return { index, rebuilding: false };
    },

    async searchTargetResolve({ hit, version }) {
      const { match_utf16 } = hit;
      const resolved = await SEARCH_TAURI_COMMANDS.searchTargetResolve({
        hit: { ...hit, match_utf16: match_utf16 ? [...match_utf16] : null },
        version,
      });
      const { doc_id, revision_id, position, status } = resolved;
      if (status === "bi_xoa" || status === "ban_cu_da_don") {
        return {
          target: { doc_id, revision_id: null, position: null, status },
          mainRevision: null,
        };
      }
      if (!revision_id || !position)
        throw new Error("Search target lacks a revision or position");
      const target = { context_id: hit.context_id, doc_id };
      if (version === "hit_revision") {
        // Đường Studio hiện có chỉ mở bản chính. Đọc trước không lấy quyền sửa
        // hay ghi lịch sử, để mốc cũ không vô tình mở thành bản đang viết.
        const current = await edDocOpen({
          ...target,
          pane_id: paneId,
          is_main_pane: false,
          workspace_key: workspaceKey,
        });
        if (current.revision_id !== revision_id) {
          throw Object.assign(
            new Error("Search hit is not in the working revision"),
            {
              code: "notfound.object",
              retry: ERROR_RETRY["notfound.object"],
              detail: "Search hit is not in the working revision",
              fields: null,
            } satisfies AppError,
          );
        }
      }
      return {
        target: { doc_id, revision_id, position, status },
        mainRevision: revision_id,
        open: { target, revision: revision_id, position },
      };
    },
  };
}

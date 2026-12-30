// Nối màn B5 với các lệnh sinh và dữ liệu Chương/Quyển của N2 (P-B29).
import { foldVi } from "../text/fold-vi";
import type { Chapter } from "../types/gen/Chapter";
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { LibStoryGetRes } from "../types/gen/LibStoryGetRes";
import type { SearchResultHit } from "../types/gen/SearchResultHit";
import { libChapterList, libShelfList, libStoryGet } from "./gen/commands";
import {
  SEARCH_TAURI_COMMANDS,
  type DocResult,
  type ScopeOption,
  type SearchCommands,
} from "./search";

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
      },
      kind: chapter || hit.chapter_title !== null ? "chapter" : "draft",
      position: chapter?.position_no ?? Number.MAX_SAFE_INTEGER,
      volumeId: chapter?.volume_id ?? null,
      rank,
      match,
    },
  ];
}

export function tauriSearchCommands(): SearchCommands {
  const stories = new Map<ContextId, LibStoryGetRes>();

  return {
    async searchScopes(hint) {
      const readShelf = (offset: number | null) =>
        libShelfList({ offset, limit: null, title_filter: null, sort: null });
      const shelf = await readShelf(null);
      const libraryContext = shelf.library_context_id;
      const library: ScopeOption[] = libraryContext
        ? [
            {
              kind: "library",
              title: "",
              scope: { kind: "context", context_id: libraryContext },
            },
          ]
        : [];

      const target = hint.target;
      if (target && target.context_id === libraryContext)
        return [
          ...library,
          {
            kind: "draft",
            title: "",
            scope: {
              kind: "doc",
              context_id: target.context_id,
              doc_id: target.doc_id,
            },
          },
        ];

      async function readStory() {
        if (hint.storyId) return libStoryGet({ story_id: hint.storyId });
        const targetContext = hint.target?.context_id;
        if (!targetContext) {
          const first = shelf.stories[0];
          return first ? libStoryGet({ story_id: first.story_id }) : undefined;
        }

        let page = shelf;
        let offset = 0;
        while (page.stories.length) {
          const candidates = await Promise.all(
            page.stories.map(({ story_id }) => libStoryGet({ story_id })),
          );
          const story = candidates.find(
            ({ context_id }) => context_id === targetContext,
          );
          if (story) return story;
          offset += page.stories.length;
          if (offset >= page.total_stories) break;
          page = await readShelf(offset);
        }
      }

      const story = await readStory();
      if (!story) return library;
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
      return [...options, ...library];
    },

    async searchQuery({ query, scope, limit, doc_kinds, matchMode }) {
      const story = stories.get(scope.context_id);
      const [response, chapterList] = await Promise.all([
        SEARCH_TAURI_COMMANDS.searchQuery({
          query: matchMode === "folded" ? foldVi(query) : query,
          scope,
          limit,
          doc_kinds: [...doc_kinds],
          // Màn chỉ hiện bản văn. Lọc ở lõi để ý và hồ sơ không chiếm chỗ trong limit.
          source_parts: ["n3"],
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
      const inScope = (chapterList?.chapters ?? []).filter(
        ({ doc_id }) => scope.kind !== "doc" || doc_id === scope.doc_id,
      );
      const volumeTitle = (id: Chapter["volume_id"]) =>
        story?.volumes.find(({ volume_id }) => volume_id === id)?.title ?? null;
      const volumeCounts = new Map<Chapter["volume_id"], number>();
      for (const chapter of inScope) {
        const id = chapter.volume_id;
        volumeCounts.set(id, (volumeCounts.get(id) ?? 0) + 1);
      }
      return {
        rows: response.hits.flatMap((hit, rank) =>
          toDocResult(hit, rank, chapters, matchMode),
        ),
        counts: response.counts,
        counts_capped: response.counts_capped,
        volumes: Array.from(volumeCounts, ([id, chapters]) => ({
          id,
          chapters,
          title: volumeTitle(id),
        })),
        chapters: inScope.map((chapter) => ({
          docId: chapter.doc_id,
          title: chapter.title,
          position: chapter.position_no ?? Number.MAX_SAFE_INTEGER,
          volumeId: chapter.volume_id,
          volumeTitle: volumeTitle(chapter.volume_id),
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
      const { doc_id, revision_id, position, snapshot, status } = resolved;
      if (status === "bi_xoa" || status === "ban_cu_da_don") {
        return {
          target: { doc_id, revision_id: null, position: null, status },
          mainRevision: null,
        };
      }
      if (!revision_id || !position)
        throw new Error("Search target lacks a revision or position");
      const target = { context_id: hit.context_id, doc_id };
      if (
        snapshot &&
        (snapshot.can_edit || snapshot.revision_id !== revision_id)
      ) {
        throw new Error("Invalid read-only search snapshot");
      }
      return {
        target: { doc_id, revision_id, position, status },
        mainRevision: revision_id,
        open: {
          target,
          hit,
          status,
          revision: revision_id,
          position,
          snapshot,
        },
      };
    },
  };
}

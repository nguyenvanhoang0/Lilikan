// Nối màn B5 với các lệnh sinh và dữ liệu Chương/Quyển của N2 (P-B29).
import { foldVi } from "../text/fold-vi";
import type { Chapter } from "../types/gen/Chapter";
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { LibShelfListRes } from "../types/gen/LibShelfListRes";
import type { LibStoryGetRes } from "../types/gen/LibStoryGetRes";
import type { SearchResultHit } from "../types/gen/SearchResultHit";
import type { ShelfStory } from "../types/gen/ShelfStory";
import type { StoryId } from "../types/gen/StoryId";
import {
  cfgScopeGet,
  libChapterList,
  libShelfList,
  libStoryGet,
  wikiProfileList,
  wikiProfileSearch,
} from "./gen/commands";
import {
  SEARCH_TAURI_COMMANDS,
  contextOption,
  docOption,
  volumeOption,
  wikiResults,
  withStoryScopes,
  type DocResult,
  type ScopeOption,
  type SearchCommands,
  type SearchHint,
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

// Đọc hết các trang của Kệ: mỗi trang chỉ có `lib.page_size` Truyện.
async function readShelf() {
  const seen = new Map<StoryId, ShelfStory>();
  let page: LibShelfListRes;
  let offset = 0;
  do {
    page = await libShelfList({
      offset,
      limit: null,
      title_filter: null,
      sort: "edited_utc_ms",
    });
    for (const story of page.stories) seen.set(story.story_id, story);
    offset += page.stories.length;
  } while (page.stories.length && offset < page.total_stories);
  const { library_context_id, library_id } = page;
  return { stories: [...seen.values()], library_context_id, library_id };
}

export function tauriSearchCommands(): SearchCommands {
  let storyIds = new Map<ContextId, StoryId>();
  const stories = new Map<StoryId, Promise<LibStoryGetRes>>();

  // Đổi Truyện thì đọc Quyển của Truyện đó một lần; lượt lỗi không được nhớ.
  function loadStory(story_id: StoryId) {
    const known = stories.get(story_id);
    if (known) return known;
    const loading = libStoryGet({ story_id });
    stories.set(story_id, loading);
    loading.catch(() => {
      if (stories.get(story_id) === loading) stories.delete(story_id);
    });
    return loading;
  }

  async function storyScopes({
    story_id,
    hint: { target, volumeId },
  }: {
    story_id: StoryId;
    hint: SearchHint;
  }): Promise<ScopeOption[]> {
    const { context_id, volumes } = await loadStory(story_id);
    const list =
      target?.context_id === context_id
        ? await libChapterList({
            story_id,
            context_id,
            scope: "story",
            volume_id: null,
          })
        : undefined;
    const chapter = list?.chapters.find(
      ({ doc_id }) => doc_id === target?.doc_id,
    );
    const openVolume = volumeId ?? chapter?.volume_id;
    const owner = { kind: "story", id: story_id } as const;
    const parts = volumes.map(({ volume_id, title }) =>
      volumeOption(context_id, volume_id, {
        title,
        owner,
        current: volume_id === openVolume,
      }),
    );
    if (chapter?.doc_id)
      parts.push(
        docOption(
          "doc",
          { context_id, doc_id: chapter.doc_id },
          { title: chapter.title, owner, current: true },
        ),
      );
    return parts;
  }

  return {
    async searchScopes({ chosen, ...hint }) {
      const shelf = await readShelf();
      storyIds = new Map(
        shelf.stories.map(({ context_id, story_id }) => [context_id, story_id]),
      );
      stories.clear();
      const { target } = hint;
      const libraryContext = shelf.library_context_id;
      const library = shelf.library_id
        ? ({ kind: "library", id: shelf.library_id } as const)
        : null;
      const openStory =
        hint.storyId ?? (target && storyIds.get(target.context_id));
      const options = shelf.stories.map(({ story_id, context_id, title }) =>
        contextOption("story", context_id, {
          title,
          owner: { kind: "story", id: story_id },
          current: story_id === openStory,
          storyId: story_id,
        }),
      );
      if (libraryContext) {
        if (target?.context_id === libraryContext)
          options.unshift(
            docOption("draft", target, {
              title: "",
              owner: library,
              current: true,
            }),
          );
        options.push(
          contextOption("library", libraryContext, {
            title: "",
            owner: library,
          }),
        );
      }
      const known = new Set(storyIds.values());
      // Đang viết bản thảo của Thư viện thì chưa chọn Truyện nào, nên chưa đọc Quyển.
      const first =
        target && target.context_id === libraryContext
          ? undefined
          : shelf.stories[0]?.story_id;
      const story =
        [chosen, openStory].find((id) => id && known.has(id)) ?? first;
      return story
        ? withStoryScopes(
            options,
            story,
            await storyScopes({ story_id: story, hint }),
          )
        : options;
    },

    searchStoryScopes: storyScopes,
    verRevisionGet: SEARCH_TAURI_COMMANDS.verRevisionGet,

    async searchQuery({ query, scope, limit, doc_kinds, matchMode }) {
      const story_id = storyIds.get(scope.context_id);
      const [response, story, chapterList] = await Promise.all([
        SEARCH_TAURI_COMMANDS.searchQuery({
          query: matchMode === "folded" ? foldVi(query) : query,
          scope,
          limit,
          doc_kinds: [...doc_kinds],
          // Màn chỉ hiện bản văn. Lọc ở lõi để ý và hồ sơ không chiếm chỗ trong limit.
          source_parts: ["n3"],
        }),
        story_id ? loadStory(story_id) : null,
        story_id
          ? libChapterList({
              story_id,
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

    async searchProfiles({ scope_id, text, matchMode, limit, types }) {
      const target = { kind: "story", id: scope_id } as const;
      const { features } = await cfgScopeGet({ target });
      // Wiki tắt thì không mời xem hồ sơ, như nguồn của mô-đun tắt ở lõi.
      if (!features["wiki.prof"]?.value) return null;
      return wikiResults(
        await wikiProfileSearch({
          text: matchMode === "folded" ? foldVi(text) : text,
          scope_id,
          types: [...types],
          limit,
          with_profiles: true,
        }),
      );
    },

    async wikiTypes(scope_id) {
      const { types = [] } = await wikiProfileList({ scope_id, limit: 1 });
      return types.map(({ code, name, hidden }) => ({
        code,
        title: name,
        hidden,
      }));
    },

    opensProfiles: true,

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

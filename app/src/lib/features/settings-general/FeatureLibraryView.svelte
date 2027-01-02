<!-- Trang «Thư viện chức năng» trên kho đang mở (phiếu P-F70): `#/p/feature-library`, thêm `?story=<ID>` để xét công cụ
     của một Truyện. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import type { FeatureViewProps, WritingAid } from "../../shell/registry";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { LibraryId } from "../../types/gen/LibraryId";
  import type { ScopeTarget } from "../../types/gen/ScopeTarget";
  import type { StoryId } from "../../types/gen/StoryId";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import { WORKSPACE_KEY } from "../../workspace/writing-session";
  import { readStories, storyName } from "../transfer/export-source";
  import { NEW_STORY_SCOPE } from "../toolset/toolset";
  import FeatureLibrary from "./FeatureLibrary.svelte";
  import { FEATURE_ENTRIES, type FeatureEntry } from "./feature-library";

  let { params, onback, onopendoc }: FeatureViewProps = $props();

  const app = appCommands();
  let libraryId = $state.raw<LibraryId | null>(null);
  let stories = $state.raw<readonly { id: StoryId; title: string }[]>([]);
  let story = $state<StoryId | null>(null);
  let off = $state.raw<readonly string[]>([]);
  let hasWriting = $state(true);
  let error = $state.raw<unknown>(null);

  const targetOf = ({ scope }: FeatureEntry): ScopeTarget | null => {
    if (scope !== "library" && story !== null)
      return { kind: "story", id: story };
    return libraryId === null ? null : { kind: "library", id: libraryId };
  };

  async function load(): Promise<void> {
    error = null;
    try {
      const [shelf, found] = await Promise.all([
        app.libShelfList({
          title_filter: null,
          sort: null,
          offset: 0,
          limit: 1,
        }),
        readStories(app),
      ]);
      libraryId = shelf.library_id;
      stories = found.map((item) => ({
        id: item.story_id,
        title: storyName(item),
      }));
      const asked = params.get("story");
      story =
        stories.find(({ id }) => id === asked)?.id ?? stories[0]?.id ?? null;
    } catch (reason) {
      error = reason;
    }
  }
  onMount(() => {
    void load();
    // Đọc lỗi thì nút vẫn bấm được, và lúc bấm mới nói lỗi.
    void readWriting().catch(() => undefined);
  });

  async function readWriting(): Promise<DocTarget | null> {
    const { point } = await app.edResumeGet({
      workspace_key: WORKSPACE_KEY,
      scope: { kind: "space" },
    });
    hasWriting = point !== null;
    return point?.target ?? null;
  }

  // Đọc lỗi thì vẫn có danh mục; công cụ tắt sẽ tự nói khi mở màn.
  $effect(() => {
    let active = true;
    const switched = FEATURE_ENTRIES.flatMap((entry) => {
      const target = targetOf(entry);
      return entry.feature && target ? [{ key: entry.feature, target }] : [];
    });
    void Promise.all(
      switched.map(async ({ key, target }) =>
        (await app.features.isEnabled(target, key)) ? [] : [key],
      ),
    ).then(
      (keys) => {
        if (active) off = keys.flat();
      },
      (reason: unknown) => {
        if (active) error = reason;
      },
    );
    return () => {
      active = false;
    };
  });

  const openView = (id: string, query: Record<string, string> = {}) =>
    app.navigate({ page: "feature", id, params: new URLSearchParams(query) });

  async function openWriting(aid?: WritingAid): Promise<void> {
    error = null;
    try {
      const target = await readWriting();
      if (target !== null) onopendoc?.(target, null, params, aid);
      // Chưa viết gì thì nút của một cột hay bảng đã mờ kèm lý do.
      else if (!aid) app.navigate({ page: "library" });
    } catch (reason) {
      error = reason;
    }
  }

  function open({ opening }: FeatureEntry): void {
    switch (opening.kind) {
      case "library":
      case "search":
        app.navigate({ page: opening.kind });
        break;
      case "settings":
        app.navigate({ page: "settings", group: opening.group });
        break;
      case "writing":
        void openWriting(opening.aid);
        break;
      case "tab":
        if (story !== null)
          app.navigate({ page: "story", storyId: story, tab: opening.id });
        break;
      case "view":
        openView(opening.id, opening.story && story !== null ? { story } : {});
    }
  }

  function enable(entry: FeatureEntry): void {
    // Công tắc của cả Thư viện ở Cài đặt › Công cụ (phiếu P-F62, hàng 12d).
    if (entry.scope === "library") {
      app.navigate({ page: "settings", group: "tools", setting: "journey" });
      return;
    }
    const target = targetOf(entry);
    openView("toolset", {
      ...(target?.kind === "story"
        ? { story: target.id }
        : { scope: NEW_STORY_SCOPE }),
      focus: entry.group,
    });
  }
</script>

{#if error !== null}
  <ErrorState {error} onretry={() => void load()} />
{/if}
<FeatureLibrary
  {stories}
  {story}
  onstory={(id: string) => {
    story = id as StoryId;
  }}
  {hasWriting}
  {off}
  onopen={open}
  onenable={enable}
  {onback}
/>

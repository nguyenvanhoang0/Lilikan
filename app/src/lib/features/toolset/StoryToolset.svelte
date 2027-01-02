<!-- Bộ công cụ của kho đang mở (phiếu P-E04): `#/p/toolset?story=<ID>`, thêm `&scope=<ID Quyển>`,
     `&focus=<mô-đun>`; `#/p/toolset?scope=new-story` chỉ có «Mặc định cho Truyện mới». -->
<script lang="ts">
  import { tick } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
  import type { StoryId } from "../../types/gen/StoryId";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { NEW_STORY_SCOPE, STORY_SCOPE } from "./toolset";
  import ToolsetHeader from "./ToolsetHeader.svelte";
  import ToolsetScreen from "./ToolsetScreen.svelte";

  let { params, backTo: opener, onback }: FeatureViewProps = $props();

  const app = appCommands();
  const storyId = $derived(params.get("story") as StoryId | null);
  const requested = $derived(params.get("scope"));
  const focus = $derived(params.get("focus"));

  let story = $state.raw<LibStoryGetRes | null>(null);
  let error = $state.raw<unknown>(null);
  let attempt = $state(0);
  let header = $state<{ focus: () => void }>();
  let root = $state<HTMLElement>();

  $effect(() => {
    const id = storyId;
    void attempt;
    story = null;
    error = null;
    if (id === null) return;
    let current = true;
    app.libStoryGet({ story_id: id }).then(
      (read) => {
        if (!current) return;
        story = read;
        void keepFocus();
      },
      (reason: unknown) => {
        if (current) error = reason;
      },
    );
    return () => {
      current = false;
    };
  });

  // Giữ focus ở tiêu đề: đọc được Truyện thì cả khung đổi sang trang thật.
  let held = false;
  function retry(): void {
    held = true;
    header?.focus();
    attempt += 1;
  }
  async function keepFocus(): Promise<void> {
    if (!held) return;
    held = false;
    const page = root?.ownerDocument;
    if (page?.activeElement?.tagName !== "H1") return;
    await tick();
    if (page.activeElement === page.body) root?.querySelector("h1")?.focus();
  }

  const title = $derived(
    story ? story.story.title || t("library.story.untitled") : "",
  );
  const volumes = $derived(
    story?.volumes.map(({ volume_id, title }, index) => ({
      id: volume_id,
      title: title
        ? t("library.story.volume_full", { number: index + 1, title })
        : t("library.story.volume_full_untitled", { number: index + 1 }),
    })) ?? [],
  );
  const scope = $derived.by(() => {
    if (storyId === null || requested === NEW_STORY_SCOPE)
      return NEW_STORY_SCOPE;
    return volumes.find(({ id }) => id === requested)?.id ?? STORY_SCOPE;
  });
  // Chưa đọc được tên Truyện, kể cả khi Truyện đã mất, thì nút về vẫn có nhãn.
  const backTo = $derived(
    opener ??
      (storyId === null
        ? t("toolset.page.back_library")
        : title || t("toolset.page.back")),
  );
  const allFeaturesHref = $derived(
    `#/p/feature-library${storyId === null ? "" : `?${new URLSearchParams({ story: storyId }).toString()}`}`,
  );
</script>

<div bind:this={root}>
  {#if storyId !== null && story === null}
    <div class="frame">
      <ToolsetHeader
        bind:this={header}
        {backTo}
        title={t("toolset.page.title")}
        summary=""
        {onback}
      />
      {#if error !== null}
        <ErrorState {error} onretry={retry} />
      {:else}
        <div aria-busy="true"><LoadingState /></div>
      {/if}
    </div>
  {:else}
    {#key `${storyId ?? ""} ${scope}`}
      <ToolsetScreen
        commands={app}
        story={storyId === null ? null : { id: storyId, title }}
        {volumes}
        initialScope={scope}
        situation={app.readOnly() ? "read_only" : "normal"}
        focusModule={focus}
        {backTo}
        {allFeaturesHref}
        onchanged={() => app.features.invalidate()}
        onjourney={() =>
          app.navigate({
            page: "settings",
            group: "tools",
            setting: "journey",
          })}
        {onback}
      />
    {/key}
  {/if}
</div>

<style>
  /* Cùng khung với `ToolsetPage`. */
  .frame {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
</style>

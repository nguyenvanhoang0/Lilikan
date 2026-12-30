<!-- Bộ công cụ của kho đang mở (phiếu P-E04): `#/p/toolset?story=<ID>`, thêm `&scope=<ID Quyển>`,
     `&focus=<mô-đun>`; `#/p/toolset?scope=new-story` chỉ có «Mặc định cho Truyện mới». -->
<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
  import type { StoryId } from "../../types/gen/StoryId";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { NEW_STORY_SCOPE, STORY_SCOPE } from "./toolset";
  import ToolsetScreen from "./ToolsetScreen.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const app = appCommands();
  const storyId = $derived(params.get("story") as StoryId | null);
  const requested = $derived(params.get("scope"));
  const focus = $derived(params.get("focus"));
  const fromScene = $derived(focus === "m04_tl");

  let story = $state.raw<LibStoryGetRes | null>(null);
  let error = $state.raw<unknown>(null);
  let attempt = $state(0);

  $effect(() => {
    const id = storyId;
    void attempt;
    story = null;
    error = null;
    if (id === null) return;
    let current = true;
    app.libStoryGet({ story_id: id }).then(
      (read) => {
        if (current) story = read;
      },
      (reason: unknown) => {
        if (current) error = reason;
      },
    );
    return () => {
      current = false;
    };
  });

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
  const backTo = $derived.by(() => {
    if (storyId === null) return t("toolset.page.back_library");
    return fromScene ? t("toolset.page.back_timeline") : title;
  });
</script>

{#if error !== null}
  <ErrorState {error} onretry={() => (attempt += 1)} />
{:else if storyId !== null && story === null}
  <LoadingState />
{:else}
  {#key `${storyId ?? ""} ${scope}`}
    <ToolsetScreen
      commands={app}
      story={storyId === null ? null : { id: storyId, title }}
      {volumes}
      initialScope={scope}
      situation={app.readOnly() ? "read_only" : "normal"}
      focusModule={focus}
      {fromScene}
      {backTo}
      onchanged={() => app.features.invalidate()}
      {onback}
    />
  {/key}
{/if}

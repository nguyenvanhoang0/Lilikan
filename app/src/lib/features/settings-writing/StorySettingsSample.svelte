<!-- Nối Cài đặt của Truyện với kho mẫu (phiếu P-B78). `?story=<ID>` chọn Truyện. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import { changeMessage } from "./labels";
  import {
    applyChange,
    applyLibrary,
    previewApply,
    storyView,
    type ApplyMode,
    type ListChange,
    type ListCode,
    type ListsData,
  } from "./lists";
  import { DEFAULT_STORY_ID } from "./sample";
  import { sampleStore } from "./sample-store";
  import StorySettings from "./StorySettings.svelte";

  let { params }: FeatureViewProps = $props();

  const newId = () => globalThis.crypto.randomUUID();

  const state = $derived(viewState(params));
  const store = $derived(sampleStore(state));
  const story = $derived(
    store.lists.stories.find(
      (entry) => entry.story_id === params.get("story"),
    ) ??
      store.lists.stories.find((entry) => entry.story_id === DEFAULT_STORY_ID),
  );

  function replace(next: ListsData, message: string): void {
    const target = store;
    const before = target.lists;
    target.setLists(next);
    showToast({ message, onundo: () => target.setLists(before) });
  }

  function change(list: ListCode, request: ListChange): void {
    if (!story) return;
    const message = changeMessage(
      storyView(store.lists, story)[list],
      list,
      request,
    );
    replace(
      applyChange(store.lists, story.story_id, list, request, newId),
      message,
    );
  }

  function apply(mode: ApplyMode, message: string): void {
    if (story)
      replace(applyLibrary(store.lists, story.story_id, mode, newId), message);
  }
</script>

<div class="notice"><ViewStateNotice {state} /></div>
{#if story}
  {#key params}
    <StorySettings
      title={story.title}
      mode={story.mode}
      lists={storyView(store.lists, story)}
      preview={story.mode === "own" ? previewApply(store.lists, story) : null}
      disabled={state === "read_only" || state === "locked"}
      onchange={change}
      onapply={(mode: ApplyMode) =>
        apply(mode, t(`settings_writing.apply.done_${mode}`))}
      onconvert={() => apply("copy", t("settings_writing.own.done"))}
    />
  {/key}
{/if}

<style>
  .notice:not(:empty) {
    margin-block-end: var(--space-3);
  }
</style>

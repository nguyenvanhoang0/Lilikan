<!-- Hộp «Timeline mới» (phiếu P-B71; A25 mục 3). Mỗi Truyện chỉ có một Timeline: Truyện đã có thì chỉ mở được. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import {
    hasText,
    timelineOfStory,
    type StoryChoice,
    type TimelineItem,
  } from "./scenes";

  interface Props {
    open: boolean;
    timelines: readonly TimelineItem[];
    stories: readonly StoryChoice[];
    onopentimeline: (timelineId: string) => void;
    oncreate: (name: string, storyId: string | null) => void;
  }

  let {
    open = $bindable(),
    timelines,
    stories,
    onopentimeline,
    oncreate,
  }: Props = $props();

  type Scope = "story" | "independent";

  const firstFree = () =>
    (
      stories.find(({ story_id }) => !timelineOfStory(timelines, story_id)) ??
      stories[0]
    )?.story_id ?? "";

  let scope = $state<Scope>("story");
  let storyId = $state("");
  let name = $state("");

  // Mỗi lần mở là một lượt điền mới; chỉ theo `open`, không theo danh sách đang đổi.
  let wasOpen = false;
  $effect.pre(() => {
    if (open && !wasOpen) {
      scope = "story";
      storyId = firstFree();
      name = "";
    }
    wasOpen = open;
  });

  const scopeOptions = $derived([
    {
      value: "story" as const,
      label: t("scene_forms.timelines.new.scope_story"),
    },
    {
      value: "independent" as const,
      label: t("scene_forms.timelines.independent"),
    },
  ]);
  const storyOptions = $derived(
    stories.map(({ story_id, title }) => ({
      value: story_id,
      label: title,
      ...(timelineOfStory(timelines, story_id)
        ? { description: t("scene_forms.timelines.new.has_timeline") }
        : {}),
    })),
  );
  const taken = $derived(
    scope === "story" ? timelineOfStory(timelines, storyId) : undefined,
  );
  const storyTitle = $derived(
    stories.find(({ story_id }) => story_id === storyId)?.title ?? "",
  );
  const ready = $derived(
    hasText(name) && !taken && (scope === "independent" || storyId !== ""),
  );

  function submit(event?: Event): void {
    event?.preventDefault();
    if (ready) oncreate(name.trim(), scope === "story" ? storyId : null);
  }

  // Enter khi đang ghép chữ thuộc bộ gõ, không gửi hộp.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && isComposing(event)) event.preventDefault();
  }
</script>

<Dialog bind:open title={t("scene_forms.timelines.new.title")} size="medium">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form onsubmit={submit} {onkeydown}>
    <p class="note">{t("scene_forms.timelines.new.crumb")}</p>
    <div class="row">
      <span aria-hidden="true">{t("scene_forms.timelines.new.scope")}</span>
      <SegmentedControl
        label={t("scene_forms.timelines.new.scope")}
        options={scopeOptions}
        value={scope}
        onchange={(value: Scope) => (scope = value)}
      />
    </div>
    {#if scope === "story"}
      <div class="row" data-timeline-story>
        <Dropdown
          label={t("scene_forms.timelines.new.story")}
          options={storyOptions}
          bind:value={storyId}
        />
      </div>
      {#if taken}
        <div class="taken" role="status">
          <span>
            {t("scene_forms.timelines.new.taken", { story: storyTitle })}
          </span>
          <Button
            label={t("scene_forms.timelines.new.open")}
            onclick={() => onopentimeline(taken.timeline_id)}
          />
        </div>
      {/if}
    {/if}
    <TextField
      label={t("scene_forms.timelines.new.name")}
      hint={t("scene_forms.timelines.new.name_hint")}
      bind:value={name}
      required
    />
    <p class="note">
      {t(
        scope === "story"
          ? "scene_forms.timelines.new.note_story"
          : "scene_forms.timelines.new.note_independent",
      )}
    </p>
  </form>
  {#snippet footer()}
    <Button
      label={t("scene_forms.timelines.new.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t("scene_forms.timelines.new.confirm")}
      variant="primary"
      disabled={!ready}
      onclick={() => submit()}
    />
  {/snippet}
</Dialog>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .row,
  .taken {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .taken {
    justify-content: space-between;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
  }

  .taken span {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>

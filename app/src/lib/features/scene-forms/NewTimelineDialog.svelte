<!-- Hộp «Timeline mới» (phiếu P-B71; A25 mục 3). Mỗi Truyện chỉ có một Timeline: Truyện đã có thì chỉ mở được. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import {
    hasText,
    timelineOfStory,
    type StoryChoice,
    type TimelineItem,
    type TimelineWrite,
  } from "./scenes";

  interface Props {
    independentEnabled?: boolean;
    open: boolean;
    timelines: readonly TimelineItem[];
    stories: readonly StoryChoice[];
    onopentimeline: (timelineId: string) => void;
    // `pending` giữ lượt chưa rõ kết quả của lần mở hộp này (phiếu P-F27, Phần 2).
    oncreate: (
      name: string,
      storyId: string | null,
      pending: TimelineWrite,
    ) => void | Promise<string | void>;
  }

  import { PendingWrite } from "../../workspace/pending-write";
  import { isAppError } from "../../bridge/gen/commands";
  let busy = $state(false);
  let error = $state("");
  let pending: { story: string | null; write: TimelineWrite } | undefined;
  let {
    independentEnabled = true,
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
      pending = undefined;
      error = "";
      scope = stories.length > 0 ? "story" : "independent";
      storyId = firstFree();
      name = "";
    }
    wasOpen = open;
  });

  askAboutForm({
    open: () => open,
    dirty: () => retyped(name),
    sending: () => busy,
    discard: () => (open = false),
  });

  // Kho chưa có Truyện thì chỉ còn tên để điền: con trỏ vào ô Tên, sau khi hộp tự đặt focus (phiếu P-F88, ca 22).
  let nameSlot = $state<HTMLElement>();
  $effect(() => {
    if (open && stories.length === 0)
      void tick().then(() => nameSlot?.querySelector("input")?.focus());
  });

  const scopeOptions = $derived([
    {
      value: "story" as const,
      label: t("scene_forms.timelines.new.scope_story"),
    },
    {
      value: "independent" as const,
      disabled: !independentEnabled,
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
    !busy &&
      hasText(name) &&
      !taken &&
      (scope === "independent" ? independentEnabled : storyId !== ""),
  );

  async function submit(event?: Event) {
    event?.preventDefault();
    if (!ready) return;
    const title = name.trim();
    const story = scope === "story" ? storyId : null;
    // Đổi tên thì nối vào lượt đang chờ; đổi Truyện là một Timeline khác.
    if (pending?.story !== story)
      pending = { story, write: new PendingWrite() };
    busy = true;
    error = "";
    try {
      await oncreate(title, story, pending.write);
    } catch (e) {
      error = t(isAppError(e) ? "loi." + e.code : "loi.internal.bug");
    } finally {
      busy = false;
    }
  }

  // Enter khi đang ghép chữ thuộc bộ gõ, không gửi hộp.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && isComposing(event)) event.preventDefault();
  }
</script>

<Dialog
  {busy}
  bind:open
  title={t("scene_forms.timelines.new.title")}
  size="medium"
>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form inert={busy} onsubmit={submit} {onkeydown}>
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
    {#if !independentEnabled}<p class="note">{t("loi.module.off")}</p>{/if}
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
    <div bind:this={nameSlot}>
      <TextField
        label={t("scene_forms.timelines.new.name")}
        hint={t("scene_forms.timelines.new.name_hint")}
        bind:value={name}
        required
      />
    </div>
    <p class="note">
      {t(
        scope === "story"
          ? "scene_forms.timelines.new.note_story"
          : "scene_forms.timelines.new.note_independent",
      )}
    </p>
    {#if error}<p role="alert">{error}</p>{/if}
  </form>
  {#snippet footer()}
    <Button
      label={t("scene_forms.timelines.new.cancel")}
      disabled={busy}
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

<!-- Hộp Gắn thời gian (phiếu P-E23; A25 mục 1–2, A16 mục 3): đầu, cuối, câu nói trước giờ cuối sẽ lấy từ đâu. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { endSentence, timeText } from "./labels";
  import MarkField from "./MarkField.svelte";
  import {
    WORLD,
    draftFrom,
    markFrom,
    readDraft,
    type CalendarView,
    type EndResult,
    type MarkDraft,
    type SceneMark,
    type TimeChange,
    type WorldScene,
  } from "./world-time";

  interface Props {
    open: boolean;
    scene: WorldScene;
    // Mốc được bấm để mở hộp: focus vào ô đầu của mốc đó.
    edge: "start" | "end";
    calendars: readonly CalendarView[];
    // Vì sao không ghi được, đã dịch; trống là ghi được.
    lockNote: string;
    preview: (start: number) => EndResult | null;
    onsave: (change: TimeChange) => void;
    onclear: () => void;
  }

  let {
    open = $bindable(),
    scene,
    edge,
    calendars,
    lockNote,
    preview,
    onsave,
    onclear,
  }: Props = $props();

  function draftOf(mark: SceneMark | null): MarkDraft {
    const known = calendars.some(
      (calendar) => calendar.calendar_id === mark?.calendar_id,
    );
    const method = (known && mark?.calendar_id) || WORLD;
    return draftFrom(mark?.minute ?? null, method, calendars);
  }

  let start = $state.raw(untrack(() => draftOf(scene.start)));
  let end = $state.raw(untrack(() => draftOf(scene.end)));
  let form = $state<HTMLFormElement>();

  const startReading = $derived(readDraft(start, calendars));
  const endReading = $derived(readDraft(end, calendars));
  const locked = $derived(lockNote !== "");
  const ready = $derived(
    !locked && startReading.kind === "ok" && endReading.kind !== "error",
  );
  const endBefore = $derived(
    startReading.kind === "ok" &&
      endReading.kind === "ok" &&
      endReading.minute < startReading.minute,
  );
  const ending = $derived.by(() => {
    if (endReading.kind !== "empty") return "";
    const result =
      startReading.kind === "ok" ? preview(startReading.minute) : null;
    return result
      ? endSentence(
          result,
          (minute) => timeText(minute, start.method, calendars).full,
        )
      : t("world_time.dialog.end_blank");
  });

  $effect(() => {
    if (!open || !form) return;
    const block = form.children[edge === "start" ? 0 : 1];
    // Đợi hộp mở và tự đặt focus xong rồi mới dời tới ô cần nhập.
    void tick().then(() =>
      block
        ?.querySelector<HTMLInputElement>('input[type="text"]:enabled')
        ?.focus(),
    );
  });

  function submit(event?: Event): void {
    event?.preventDefault();
    if (!ready || startReading.kind !== "ok") return;
    onsave({
      start: markFrom(
        startReading.minute,
        start.method,
        scene.start,
        calendars,
      ),
      end:
        endReading.kind === "ok"
          ? markFrom(endReading.minute, end.method, scene.end, calendars)
          : null,
    });
  }

  // Ô chữ không nằm cạnh nút gửi, nên Enter tự gửi hộp; Enter khi đang ghép chữ thuộc bộ gõ.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || !(event.target instanceof HTMLInputElement))
      return;
    event.preventDefault();
    if (!isComposing(event)) submit();
  }
</script>

<Dialog
  bind:open
  title={t("world_time.dialog.title", { title: scene.title })}
  size="preview"
>
  <p class="place">{scene.place}</p>
  {#if locked}
    <p class="lock">{lockNote}</p>
  {/if}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form bind:this={form} onsubmit={submit} {onkeydown}>
    <MarkField
      legend={t("world_time.dialog.start")}
      bind:draft={start}
      reading={startReading}
      {calendars}
      disabled={locked}
    >
      {#if startReading.kind === "empty" && endReading.kind !== "empty"}
        <p class="warn" role="status">{t("world_time.dialog.need_start")}</p>
      {/if}
    </MarkField>
    <MarkField
      legend={t("world_time.dialog.end")}
      bind:draft={end}
      reading={endReading}
      {calendars}
      disabled={locked}
    >
      <p role="status" class:warn={endBefore} data-ending>
        {endBefore ? t("world_time.dialog.before_start") : ending}
      </p>
    </MarkField>
  </form>
  {#snippet footer()}
    {#if scene.start}
      <div class="clear">
        <Button
          label={t("world_time.clear")}
          disabled={locked}
          onclick={onclear}
        />
      </div>
    {/if}
    <Button
      label={t(locked ? "world_time.close" : "world_time.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t("world_time.save")}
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

  p {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .place {
    margin-block-end: var(--space-2);
    color: var(--color-text-muted);
  }

  .lock {
    margin-block-end: var(--space-3);
  }

  .warn {
    color: var(--color-warm);
    font-weight: var(--font-weight-strong);
  }

  .clear {
    margin-inline-end: auto;
  }
</style>

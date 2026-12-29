<!-- Một mốc của cảnh (phiếu P-E23; A25 mục 1, A16 mục 3): cách ghi, các ô nhập và chữ đọc lại. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import TextField from "../../ui/basic/TextField.svelte";
  import { timeText } from "./labels";
  import MethodChoice from "./MethodChoice.svelte";
  import {
    WORLD,
    draftFrom,
    type CalendarView,
    type MarkDraft,
    type MarkReading,
  } from "./world-time";

  interface Props {
    legend: string;
    draft: MarkDraft;
    reading: MarkReading;
    calendars: readonly CalendarView[];
    disabled: boolean;
    children?: Snippet;
  }

  let {
    legend,
    draft = $bindable(),
    reading,
    calendars,
    disabled,
    children,
  }: Props = $props();

  const world = $derived(draft.method === WORLD);
  const calendar = $derived(
    calendars.find((item) => item.calendar_id === draft.method),
  );
  const fields = $derived(
    calendar
      ? calendar.levels.map(({ level_id, name }) => ({ id: level_id, name }))
      : [
          {
            id: "day",
            name: t(
              draft.before ? "world_time.field.days" : "world_time.field.day",
            ),
          },
          { id: "hour", name: t("world_time.field.hour") },
          { id: "minute", name: t("world_time.field.minute") },
        ],
  );
  const problem = $derived(reading.kind === "error" ? reading.error : null);
  const missing = $derived(
    problem?.key === "required"
      ? fields.find((field) => field.id === problem.field)?.name
      : undefined,
  );
  // Chữ của cách ghi kia, để tác giả đối chiếu phút vừa nhập.
  const echo = $derived.by(() => {
    if (reading.kind !== "ok") return "";
    const other = world ? (calendars[0]?.calendar_id ?? WORLD) : WORLD;
    return timeText(reading.minute, other, calendars).full;
  });

  function type(id: string, value: string): void {
    draft = { ...draft, held: null, values: { ...draft.values, [id]: value } };
  }

  // Đổi cách ghi giữ nguyên phút, kể cả phút mà lịch đang chọn không viết ra được.
  function choose(method: string): void {
    const minute = reading.kind === "ok" ? reading.minute : draft.held;
    draft = draftFrom(minute, method, calendars);
  }
</script>

<fieldset>
  <legend>{legend}</legend>
  <div class="methods">
    <MethodChoice
      label={t("world_time.method.label")}
      {calendars}
      value={draft.method}
      {disabled}
      onchange={choose}
    />
    {#if world}
      <button
        type="button"
        class="before"
        aria-pressed={draft.before}
        {disabled}
        onclick={() => (draft = { ...draft, before: !draft.before })}
      >
        {t("world_time.world.before_button")}
      </button>
    {/if}
  </div>
  <div class="fields" style:--columns={fields.length}>
    {#each fields as field (`${draft.method}-${field.id}`)}
      <TextField
        label={field.name}
        value={draft.values[field.id] ?? ""}
        error={problem?.field === field.id && problem.key !== "required"
          ? t(`world_time.error.${problem.key}`, problem.params)
          : undefined}
        {disabled}
        oninput={(value: string) => type(field.id, value)}
      />
    {/each}
  </div>
  {#if missing}
    <p>{t("world_time.error.required", { name: missing })}</p>
  {:else if echo}
    <p data-echo>{t("world_time.preview", { time: echo })}</p>
  {/if}
  {@render children?.()}
</fieldset>

<style>
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
    margin: 0;
    padding: var(--space-3) var(--space-4);
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-bg);
  }

  legend {
    float: inline-start;
    padding: 0;
    font-weight: var(--font-weight-strong);
  }

  .methods {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .before {
    block-size: var(--control-height);
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  .before[aria-pressed="true"] {
    border-color: var(--color-accent);
    background: var(--color-selected);
    font-weight: var(--font-weight-strong);
  }

  .before:disabled {
    color: var(--color-text-muted);
    cursor: default;
  }

  .before:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    align-items: start;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>

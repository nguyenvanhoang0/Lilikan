<!-- Con trỏ: cùng một thời điểm theo thời gian thế giới và theo từng lịch (A16 mục 1). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { CalendarItem, CursorPoint, Position } from "./calendar";
  import { readingText, worldTime } from "./labels";

  interface Props {
    calendars: readonly CalendarItem[];
    point: CursorPoint;
    read: (calendar: CalendarItem, point: CursorPoint) => Position | null;
    hasPrevious: boolean;
    hasNext: boolean;
    onstep: (by: -1 | 1) => void;
  }

  let { calendars, point, read, hasPrevious, hasNext, onstep }: Props =
    $props();
</script>

<!-- Nút ở hai đầu giữ focus, nên mờ bằng aria-disabled thay vì `disabled`. -->
{#snippet arrow(by: -1 | 1, label: string, enabled: boolean)}
  <button
    type="button"
    aria-label={label}
    title={label}
    aria-disabled={!enabled}
    onclick={() => {
      if (enabled) onstep(by);
    }}
  >
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d={by === -1 ? "m14 6-6 6 6 6" : "m10 6 6 6-6 6"} />
    </svg>
  </button>
{/snippet}

<section class="box" aria-label={t("calendar.cursor.label")}>
  <div class="head">
    <h2>{t("calendar.cursor.title")}</h2>
    {@render arrow(-1, t("calendar.cursor.previous"), hasPrevious)}
    {@render arrow(1, t("calendar.cursor.next"), hasNext)}
  </div>
  <div aria-live="polite" class="reading">
    <strong data-cursor-scene>{point.title}</strong>
    <dl>
      <dt>{t("calendar.cursor.world")}</dt>
      <dd data-world-time>{worldTime(point.world_min)}</dd>
      {#each calendars as calendar (calendar.calendar_id)}
        {@const position = read(calendar, point)}
        <dt><i aria-hidden="true"></i>{calendar.name}</dt>
        <dd data-reading class:unknown={!position}>
          {position
            ? readingText(calendar, position)
            : t("calendar.reading.unknown")}
        </dd>
      {/each}
    </dl>
  </div>
</section>

<style>
  .box {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  h2 {
    flex: 1;
    margin: 0;
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  button {
    display: grid;
    place-items: center;
    inline-size: var(--control-height);
    block-size: var(--control-height);
    padding: 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  button:hover:not([aria-disabled="true"]) {
    background: var(--color-selected);
  }

  button[aria-disabled="true"] {
    color: var(--color-text-muted);
    cursor: default;
    opacity: 0.55;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .reading strong {
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  dl {
    display: grid;
    grid-template-columns: minmax(0, calc(var(--space-6) * 6)) minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
    margin: var(--space-2) 0 0;
  }

  dt {
    overflow-wrap: anywhere;
    color: var(--color-text-muted);
  }

  dt i {
    display: inline-block;
    inline-size: var(--space-3);
    block-size: var(--space-3);
    margin-inline-end: var(--space-2);
    border-radius: var(--space-1);
    background: var(--color-accent);
    vertical-align: -1px;
  }

  dd {
    margin: 0;
    font-weight: var(--font-weight-strong);
  }

  dd.unknown {
    color: var(--color-text-muted);
    font-weight: var(--font-weight-regular);
  }
</style>

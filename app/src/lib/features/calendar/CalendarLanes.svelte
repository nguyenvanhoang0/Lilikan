<!-- Làn lịch trên trục thời gian thế giới (A16 mục 1). Mỗi lịch một làn, hàng cuối là các cảnh con trỏ đi qua. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { CalendarItem, CursorPoint, Position } from "./calendar";
  import { shortReading, worldTime } from "./labels";

  interface Props {
    calendars: readonly CalendarItem[];
    points: readonly CursorPoint[];
    cursor: number;
    read: (calendar: CalendarItem, point: CursorPoint) => Position | null;
    onmove: (index: number) => void;
    // Bấm tên lịch: sang bảng sửa.
    onopen: () => void;
  }

  let { calendars, points, cursor, read, onmove, onopen }: Props = $props();

  let row = $state<HTMLElement>();

  function onkeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    const last = points.length - 1;
    const targets: Record<string, number> = {
      ArrowLeft: Math.max(0, cursor - 1),
      ArrowUp: Math.max(0, cursor - 1),
      ArrowRight: Math.min(last, cursor + 1),
      ArrowDown: Math.min(last, cursor + 1),
      Home: 0,
      End: last,
    };
    if (!Object.hasOwn(targets, event.key)) return;
    event.preventDefault();
    const next = targets[event.key];
    onmove(next);
    row?.querySelectorAll<HTMLElement>("[role=radio]")[next]?.focus();
  }
</script>

<section class="box" aria-label={t("calendar.lanes.label")}>
  <div class="scroll" style:--points={points.length} style:--cursor={cursor}>
    <div class="grid">
      {#each calendars as calendar (calendar.calendar_id)}
        {@const positions = points.map((point) => read(calendar, point))}
        <button
          type="button"
          class="name"
          title={calendar.name}
          onclick={onopen}
        >
          <i aria-hidden="true"></i>
          <b>{calendar.name}</b>
          <small>{t("calendar.lanes.edit")}</small>
        </button>
        <div class="lane" data-lane>
          {#if positions.every((position) => position === null)}
            <p>{t("calendar.reading.unknown")}</p>
          {:else}
            {#each positions as position, index (points[index].scene_id)}
              <span class="mark" class:current={index === cursor}>
                {position ? shortReading(calendar, position) : ""}
              </span>
            {/each}
          {/if}
        </div>
      {/each}
      <div class="name plain">
        <b>{t("calendar.lanes.scenes")}</b>
        <small>{t("calendar.lanes.spacing")}</small>
      </div>
      <div
        class="scenes"
        role="radiogroup"
        aria-label={t("calendar.lanes.cursor")}
        tabindex="-1"
        bind:this={row}
        {onkeydown}
      >
        {#each points as point, index (point.scene_id)}
          <button
            type="button"
            role="radio"
            aria-checked={index === cursor}
            tabindex={index === cursor ? 0 : -1}
            title={worldTime(point.world_min)}
            onclick={() => onmove(index)}
          >
            {point.title}
          </button>
        {/each}
      </div>
      <div class="line" aria-hidden="true"></div>
    </div>
  </div>
</section>

<style>
  .box {
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  /* Hẹp quá thì cuộn trong khung làn, không cuộn cả trang. */
  .scroll {
    overflow-x: auto;
    padding: var(--space-3);
  }

  .grid {
    --name-width: calc(var(--space-6) * 5);
    --point-width: calc(var(--space-8) + var(--space-2));
    position: relative;
    display: grid;
    grid-template-columns:
      var(--name-width)
      minmax(calc(var(--points) * var(--point-width)), 1fr);
    row-gap: var(--space-2);
  }

  .name {
    display: grid;
    grid-template-columns: var(--space-3) minmax(0, 1fr);
    align-content: center;
    column-gap: var(--space-2);
    padding: var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
  }

  button.name {
    cursor: pointer;
  }

  button.name:hover {
    background: var(--color-selected);
  }

  .name i {
    align-self: center;
    block-size: var(--space-3);
    border-radius: var(--space-1);
    background: var(--color-accent);
  }

  .name b {
    grid-column: 2;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name small {
    grid-column: 2;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .lane,
  .scenes {
    display: grid;
    grid-template-columns: repeat(var(--points), minmax(0, 1fr));
    align-items: center;
  }

  .lane {
    position: relative;
    min-block-size: calc(var(--space-6) + var(--space-5));
  }

  .lane::before {
    position: absolute;
    inset-inline: 0;
    inset-block-start: 50%;
    border-block-start: var(--focus-ring-width) solid var(--color-accent);
    content: "";
  }

  .lane p {
    position: relative;
    grid-column: 1 / -1;
    justify-self: center;
    margin: 0;
    padding-inline: var(--space-3);
    background: var(--color-paper);
    color: var(--color-text-muted);
  }

  .mark {
    position: relative;
    z-index: 1;
    justify-self: center;
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    white-space: nowrap;
  }

  .mark.current {
    border-color: var(--color-accent);
    background: var(--color-selected);
    font-weight: var(--font-weight-strong);
  }

  .scenes {
    position: relative;
    z-index: 1;
    align-items: stretch;
  }

  .scenes button {
    min-block-size: calc(var(--control-height) + var(--space-3));
    margin-inline: var(--space-1);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: inherit;
    font: inherit;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    cursor: pointer;
  }

  .scenes button:hover {
    background: var(--color-selected);
  }

  .scenes button[aria-checked="true"] {
    border-color: var(--color-accent);
    background: var(--color-selected);
    font-weight: var(--font-weight-strong);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--border-width));
  }

  .line {
    position: absolute;
    inset-block: 0;
    inset-inline-start: calc(
      var(--name-width) + (100% - var(--name-width)) * (var(--cursor) + 0.5) /
        var(--points)
    );
    border-inline-start: var(--focus-ring-width) solid var(--color-warm);
    pointer-events: none;
  }
</style>

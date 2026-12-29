<!-- Danh sách cảnh theo thứ tự kể (phiếu P-E23; A16 mục 3): cùng dữ liệu với trục, cho trình đọc màn hình và để tìm
     cảnh thiếu giờ. Chỉ vẽ hàng đang thấy, cộng hàng đang giữ focus để focus không rơi khi cuộn. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { durationText, timeText } from "./labels";
  import type { CalendarView, WorldScene } from "./world-time";

  interface Props {
    scenes: readonly WorldScene[];
    calendars: readonly CalendarView[];
    method: string;
    onopen: (sceneId: string, edge: "start" | "end") => void;
  }

  let { scenes, calendars, method, onopen }: Props = $props();

  const ROW = 60;
  const ROWS_SHOWN = 9;
  const OVERSCAN = 4;

  let scrolled = $state(0);
  let focused = $state(-1);

  const first = $derived(Math.max(0, Math.floor(scrolled / ROW) - OVERSCAN));
  const rows = $derived(
    scenes
      .map((scene, index) => ({ scene, index }))
      .filter(
        ({ index }) =>
          index === focused ||
          (index >= first && index <= first + ROWS_SHOWN + 2 * OVERSCAN),
      ),
  );

  const show = (minute: number) => timeText(minute, method, calendars).full;

  function endCell({ result }: WorldScene) {
    if (!result) return null;
    if (result.minute !== null)
      return {
        kind: t(
          result.reason === "set"
            ? "world_time.list.kind_set"
            : "world_time.list.kind_inferred",
        ),
        text:
          result.reason === "set"
            ? show(result.minute)
            : t("world_time.list.inferred", { time: show(result.minute) }),
        missing: false,
      };
    // Cảnh cuối mạch, cảnh dự kiến và Timeline tắt không bị đòi giờ cuối (P-M89 Bất biến 5).
    const missing = result.reason.startsWith("next_");
    return {
      kind: t(
        missing ? "world_time.list.kind_missing" : "world_time.list.kind_blank",
      ),
      text: t(`world_time.list.reason.${result.reason}`),
      missing,
    };
  }

  function lasting(scene: WorldScene): string {
    const end = scene.result?.minute;
    if (!scene.start || typeof end !== "number") return "";
    return end < scene.start.minute
      ? t("world_time.list.end_before")
      : durationText(end - scene.start.minute);
  }
</script>

<div role="table" aria-rowcount={scenes.length + 1} data-scene-table>
  <div role="row" class="row head" aria-rowindex="1">
    <span role="columnheader">{t("world_time.list.scene")}</span>
    <span role="columnheader">{t("world_time.list.start")}</span>
    <span role="columnheader">{t("world_time.list.end")}</span>
    <span role="columnheader">{t("world_time.list.duration")}</span>
  </div>
  <div
    class="rows"
    role="rowgroup"
    style:max-block-size={`${ROWS_SHOWN * ROW}px`}
    onscroll={(event) => (scrolled = event.currentTarget.scrollTop)}
  >
    <div role="presentation" style:block-size={`${scenes.length * ROW}px`}>
      {#each rows as { scene, index } (scene.scene_id)}
        {@const end = endCell(scene)}
        {@const start = scene.start
          ? show(scene.start.minute)
          : t("world_time.list.unset")}
        <div
          role="row"
          tabindex="-1"
          class="row"
          aria-rowindex={index + 2}
          data-scene={scene.scene_id}
          style:block-size={`${ROW}px`}
          style:inset-block-start={`${index * ROW}px`}
          onfocusin={() => (focused = index)}
          onfocusout={() => (focused = -1)}
        >
          <span role="cell" class="scene">
            <b>{scene.narrative_no ?? t("world_time.axis.planned_mark")}</b>
            <span class="text">
              <span class="name">{scene.title}</span>
              <small>
                {scene.planned ? t("world_time.axis.planned") : scene.place}
              </small>
            </span>
          </span>
          <span role="cell">
            <button
              type="button"
              class:unset={!scene.start}
              title={start}
              aria-label={t("world_time.list.start_button", {
                title: scene.title,
                value: start,
              })}
              onclick={() => onopen(scene.scene_id, "start")}
            >
              {start}
            </button>
          </span>
          <span role="cell">
            {#if end}
              <button
                type="button"
                class:missing={end.missing}
                data-missing={end.missing || undefined}
                title={end.text}
                aria-label={t("world_time.list.end_button", {
                  title: scene.title,
                  value: `${end.kind}, ${end.text}`,
                })}
                onclick={() => onopen(scene.scene_id, "end")}
              >
                <small>{end.kind}</small>
                <span>{end.text}</span>
              </button>
            {/if}
          </span>
          <span role="cell" class="lasting">{lasting(scene)}</span>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .rows {
    position: relative;
    overflow-y: auto;
  }

  .row {
    box-sizing: border-box;
    display: grid;
    grid-template-columns:
      minmax(0, 1.1fr) minmax(0, 1fr) minmax(0, 1fr)
      calc(var(--space-6) * 4);
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-4);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .rows .row {
    position: absolute;
    inset-inline: 0;
  }

  .head,
  small,
  .lasting {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .scene {
    display: grid;
    grid-template-columns: calc(var(--space-5) * 2) minmax(0, 1fr);
    align-items: center;
    font-size: var(--font-size-secondary);
    font-variant-numeric: tabular-nums;
  }

  .text {
    display: flex;
    flex-direction: column;
  }

  .name {
    font-weight: var(--font-weight-strong);
  }

  .name,
  small,
  button,
  button span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  button {
    display: flex;
    flex-direction: column;
    justify-content: center;
    inline-size: 100%;
    min-block-size: calc(var(--space-6) + var(--space-3));
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: var(--color-bg);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    text-align: start;
    cursor: pointer;
  }

  button > * {
    max-inline-size: 100%;
  }

  button:hover {
    border-color: var(--color-line);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .unset {
    border: var(--border-width) dashed var(--color-text-muted);
    background: transparent;
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }

  .missing {
    background: color-mix(in srgb, var(--color-warm) 12%, transparent);
  }
</style>

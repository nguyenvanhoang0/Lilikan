<!-- Bản đồ Chương (phiếu P-B70; A25 `.mapbar`, `.map`): thu sẵn; mở ra thì cuộn và kéo được hai chiều. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { chapterLabel } from "./labels";
  import type { BoardChapter } from "./timeline";

  interface Props {
    chapters: readonly BoardChapter[];
    currentChapterId?: string;
    open: boolean;
    disabled: boolean;
    onpick: (chapterId: string) => void;
  }

  let {
    chapters,
    currentChapterId,
    open = $bindable(),
    disabled,
    onpick,
  }: Props = $props();

  // Số ô một hàng: Truyện dài thì bản đồ rộng hơn khung và kéo ngang được.
  const COLUMNS = 40;
  // Rê quá khoảng này mới là kéo, để tay run khi bấm không thành kéo.
  const DRAG_START = 4;

  const id = $props.id();
  let drag: { x: number; y: number; left: number; top: number } | null = null;
  let dragged = false;

  const current = $derived(
    chapters.find(({ chapter_id }) => chapter_id === currentChapterId),
  );
  const count = $derived(
    current
      ? t("timeline.map.count_current", {
          count: chapters.length,
          chapter: current.chapter_no ?? current.title,
        })
      : t("timeline.map.count", { count: chapters.length }),
  );

  function startDrag(event: PointerEvent & { currentTarget: HTMLElement }) {
    dragged = false;
    if (event.button !== 0) return;
    const { scrollLeft: left, scrollTop: top } = event.currentTarget;
    drag = { x: event.clientX, y: event.clientY, left, top };
  }

  function moveDrag(event: PointerEvent & { currentTarget: HTMLElement }) {
    // Nhả chuột ngoài bản đồ thì không có `pointerup` ở đây.
    if (event.buttons === 0) drag = null;
    if (!drag) return;
    const dx = event.clientX - drag.x;
    const dy = event.clientY - drag.y;
    if (!dragged && Math.hypot(dx, dy) < DRAG_START) return;
    if (!dragged) {
      dragged = true;
      event.currentTarget.setPointerCapture(event.pointerId);
    }
    event.currentTarget.scrollLeft = drag.left - dx;
    event.currentTarget.scrollTop = drag.top - dy;
  }

  // Chỉ bỏ cú bấm chuột kết thúc lượt kéo; bấm bằng phím có `detail` bằng 0.
  function pick(event: MouseEvent, chapterId: string): void {
    if (dragged && event.detail > 0) return;
    onpick(chapterId);
  }
</script>

<button
  type="button"
  class="bar"
  aria-expanded={open}
  aria-controls={`${id}-map`}
  {disabled}
  onclick={() => (open = !open)}
>
  <b>{t("timeline.map.title")}</b>
  <span>{count}</span>
  <svg viewBox="0 0 12 12" aria-hidden="true">
    <path d="M3 4.5 6 7.5 9 4.5" />
  </svg>
</button>
{#if open && !disabled}
  <div
    id={`${id}-map`}
    class="map"
    role="group"
    aria-label={t("timeline.map.title")}
    data-chapter-map
    style:--columns={Math.min(chapters.length, COLUMNS)}
    onpointerdown={startDrag}
    onpointermove={moveDrag}
    onpointerup={() => (drag = null)}
    onpointercancel={() => (drag = null)}
  >
    {#each chapters as chapter (chapter.chapter_id)}
      <button
        type="button"
        class="cell"
        aria-label={chapterLabel(chapter)}
        title={chapterLabel(chapter)}
        aria-current={chapter === current ? "true" : undefined}
        onclick={(event) => pick(event, chapter.chapter_id)}
      >
        {chapter.chapter_no ?? "–"}
      </button>
    {/each}
  </div>
{/if}

<style>
  button {
    border: var(--border-width) solid var(--color-control-line);
    background: var(--color-paper);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  button:hover:not(:disabled) {
    background: var(--color-selected);
  }

  button:disabled {
    cursor: default;
    opacity: 0.6;
  }

  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--control-height) + var(--space-1));
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-control);
    font-size: var(--font-size-secondary);
    text-align: start;
  }

  .bar b {
    font-weight: var(--font-weight-strong);
  }

  .bar span {
    flex: 1;
    min-inline-size: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  svg {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  [aria-expanded="true"] svg {
    rotate: 180deg;
  }

  .map {
    display: grid;
    grid-template-columns: repeat(var(--columns), var(--space-6));
    gap: var(--space-1);
    /* Chừa chỗ cho viền focus của ô sát mép. */
    padding: var(--space-1);
    max-block-size: calc(var(--space-8) * 3);
    overflow: auto;
    cursor: grab;
    user-select: none;
  }

  /* `.mc` 32 × 28 px. */
  .cell {
    block-size: calc(var(--space-5) + var(--space-1));
    padding: 0;
    border-radius: var(--radius-control);
    font-size: var(--font-size-label);
  }

  .cell[aria-current] {
    border-color: var(--color-accent);
    background: var(--color-selected);
    font-weight: var(--font-weight-strong);
  }
</style>

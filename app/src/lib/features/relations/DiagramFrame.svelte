<!-- Khung sơ đồ của tab Quan hệ (phiếu P-E37, tách ra ở P-E64; A18 `.rq-cv`): kéo hai chiều bằng chuột, phóng bằng nút hoặc
     Ctrl + lăn. Bàn phím: một điểm dừng Tab cho cả sơ đồ, phím mũi tên chuyển giữa các nút. -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import {
    clampZoom,
    MAX_ZOOM,
    MIN_ZOOM,
    openingZoom,
    ZOOM_STEP,
    type Point,
  } from "./map";

  interface Props {
    label: string;
    head: string;
    width: number;
    height: number;
    // Chỗ của hồ sơ đang mở, về giữa khung khi sơ đồ không vừa khung.
    focus: Point;
    // Số nút đi được bằng phím mũi tên; nút đang đứng mang `tabindex="0"`.
    count: number;
    active: number;
    children: Snippet;
  }

  let {
    label,
    head,
    width,
    height,
    focus,
    count,
    active = $bindable(),
    children,
  }: Props = $props();

  // Di chuột quá chừng này mới là kéo, chưa tới thì vẫn là bấm.
  const DRAG_START = 4;

  let canvas = $state<HTMLElement>();
  let zoom = $state(1);
  let drag = $state<{
    id: number;
    x: number;
    y: number;
    left: number;
    top: number;
    moved: boolean;
  } | null>(null);

  // Mở sơ đồ, hoặc cỡ sơ đồ đổi, thì về cỡ vừa khung.
  $effect(() => {
    const view = canvas;
    const size = { x: width, y: height };
    if (view)
      void show(
        view,
        openingZoom(size, { x: view.clientWidth, y: view.clientHeight }),
      );
  });

  async function show(view: HTMLElement, next: number): Promise<void> {
    zoom = next;
    await tick();
    place(view, focus, { x: view.clientWidth / 2, y: view.clientHeight / 2 });
  }

  // Khoảng trống quanh sơ đồ nhỏ hơn khung; bỏ qua thì lần phóng đầu lệch tâm.
  function margin(view: HTMLElement): Point {
    return {
      x: Math.max(0, (view.clientWidth - width * zoom) / 2),
      y: Math.max(0, (view.clientHeight - height * zoom) / 2),
    };
  }

  // Cuộn để điểm `point` của sơ đồ nằm ở `at` trong khung.
  function place(view: HTMLElement, point: Point, at: Point): void {
    const space = margin(view);
    view.scrollLeft = point.x * zoom + space.x - at.x;
    view.scrollTop = point.y * zoom + space.y - at.y;
  }

  // Giữ nguyên điểm đang ở giữa khung khi phóng.
  async function setZoom(next: number): Promise<void> {
    const view = canvas;
    if (!view) return;
    const space = margin(view);
    const middle = { x: view.clientWidth / 2, y: view.clientHeight / 2 };
    const point = {
      x: (view.scrollLeft + middle.x - space.x) / zoom,
      y: (view.scrollTop + middle.y - space.y) / zoom,
    };
    zoom = clampZoom(next);
    await tick();
    place(view, point, {
      x: view.clientWidth / 2,
      y: view.clientHeight / 2,
    });
  }

  function fit(): void {
    if (!canvas) return;
    void show(
      canvas,
      clampZoom(
        Math.min(1, canvas.clientWidth / width, canvas.clientHeight / height),
      ),
    );
  }

  function onwheel(event: WheelEvent): void {
    if (!event.ctrlKey) return;
    event.preventDefault();
    void setZoom(event.deltaY < 0 ? zoom * ZOOM_STEP : zoom / ZOOM_STEP);
  }

  function onpointerdown(event: PointerEvent): void {
    if (event.button !== 0 || !canvas) return;
    drag = {
      id: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      left: canvas.scrollLeft,
      top: canvas.scrollTop,
      moved: false,
    };
  }

  function onpointermove(event: PointerEvent): void {
    if (!drag || !canvas || event.pointerId !== drag.id) return;
    const x = event.clientX - drag.x;
    const y = event.clientY - drag.y;
    if (!drag.moved) {
      if (Math.hypot(x, y) < DRAG_START) return;
      drag.moved = true;
      // Từ đây sự kiện `click` thuộc về khung, nên thả chuột trên một nút không chọn nó.
      canvas.setPointerCapture(drag.id);
    }
    canvas.scrollLeft = drag.left - x;
    canvas.scrollTop = drag.top - y;
  }

  function endDrag(): void {
    drag = null;
  }

  async function onkeydown(event: KeyboardEvent): Promise<void> {
    const next = {
      ArrowRight: active + 1,
      ArrowDown: active + 1,
      ArrowLeft: active - 1,
      ArrowUp: active - 1,
      Home: 0,
      End: count - 1,
    }[event.key];
    if (next === undefined || count === 0) return;
    event.preventDefault();
    active = (next + count) % count;
    await tick();
    canvas?.querySelector<HTMLElement>("button[tabindex='0']")?.focus();
  }
</script>

<div class="frame">
  <div
    class="zoom"
    role="group"
    aria-label={t("relations.map.zoom", { percent: Math.round(zoom * 100) })}
  >
    <Button
      label={t("relations.map.zoom_out")}
      disabled={zoom <= MIN_ZOOM}
      onclick={() => void setZoom(zoom / ZOOM_STEP)}
    />
    <Button
      label={t("relations.map.zoom_in")}
      disabled={zoom >= MAX_ZOOM}
      onclick={() => void setZoom(zoom * ZOOM_STEP)}
    />
    <Button label={t("relations.map.fit")} onclick={fit} />
    <span class="count">{head}</span>
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    bind:this={canvas}
    class="canvas"
    class:dragging={drag?.moved}
    role="group"
    aria-label={label}
    data-relation-map
    data-zoom={zoom}
    {onwheel}
    {onpointerdown}
    {onpointermove}
    onpointerup={endDrag}
    onpointercancel={endDrag}
    onkeydown={(event: KeyboardEvent) => void onkeydown(event)}
  >
    <div
      class="extent"
      style:inline-size="{width * zoom}px"
      style:block-size="{height * zoom}px"
    >
      <div
        class="layer"
        style:inline-size="{width}px"
        style:block-size="{height}px"
        style:transform="scale({zoom})"
      >
        {@render children()}
      </div>
    </div>
  </div>
</div>

<style>
  .frame {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .zoom {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .count {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .canvas {
    display: flex;
    block-size: calc(var(--space-8) * 8);
    overflow: auto;
    overscroll-behavior: contain;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-bg);
    cursor: grab;
  }

  .canvas.dragging {
    cursor: grabbing;
    user-select: none;
  }

  /* Lề tự động đặt sơ đồ nhỏ vào giữa cả hai chiều mà không cắt mép khi sơ đồ lớn hơn khung. */
  .extent {
    position: relative;
    flex: none;
    overflow: hidden;
    margin: auto;
  }

  .layer {
    position: relative;
    transform-origin: 0 0;
  }
</style>

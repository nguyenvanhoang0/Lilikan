<!-- Mạng quan hệ quanh một hồ sơ (phiếu P-E37; A18 `.rq-cv`): kéo hai chiều bằng chuột, phóng bằng nút hoặc Ctrl + lăn.
     Bàn phím: một điểm dừng Tab cho cả sơ đồ, phím mũi tên chuyển giữa các hồ sơ. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { typeName } from "./labels";
  import {
    CENTER_RADIUS,
    clampZoom,
    MAX_ZOOM,
    MIN_ZOOM,
    NODE_RADIUS,
    relationMap,
    ZOOM_STEP,
    type MapEdge,
    type MapLabel,
  } from "./map";
  import type { ProfileItem, RelationRow } from "./relations";

  interface Props {
    profile: ProfileItem;
    rows: readonly RelationRow[];
    // Hồ sơ ở đầu kia đang chọn.
    selected: string | null;
    onselect: (id: string | null) => void;
  }

  let { profile, rows, selected, onselect }: Props = $props();

  // Di chuột quá chừng này mới là kéo, chưa tới thì vẫn là bấm.
  const DRAG_START = 4;

  let canvas = $state<HTMLElement>();
  let zoom = $state(1);
  let active = $state(0);
  let drag = $state<{
    id: number;
    x: number;
    y: number;
    left: number;
    top: number;
    moved: boolean;
  } | null>(null);

  const map = $derived(relationMap(rows));
  const center = $derived(map.size / 2);
  const current = $derived(Math.min(active, map.nodes.length));

  // Đưa hồ sơ đang mở về giữa khi mở sơ đồ và khi cỡ sơ đồ đổi.
  $effect(() => {
    if (map.size > 0 && canvas) centerView(canvas);
  });

  function centerView(view: HTMLElement): void {
    view.scrollLeft = (view.scrollWidth - view.clientWidth) / 2;
    view.scrollTop = (view.scrollHeight - view.clientHeight) / 2;
  }

  // Giữ nguyên điểm đang ở giữa khung khi phóng.
  async function setZoom(next: number): Promise<void> {
    const view = canvas;
    if (!view) return;
    const before = zoom;
    const x = (view.scrollLeft + view.clientWidth / 2) / before;
    const y = (view.scrollTop + view.clientHeight / 2) / before;
    zoom = clampZoom(next);
    await tick();
    view.scrollLeft = x * zoom - view.clientWidth / 2;
    view.scrollTop = y * zoom - view.clientHeight / 2;
  }

  async function fit(): Promise<void> {
    if (!canvas) return;
    zoom = clampZoom(
      Math.min(
        1,
        canvas.clientWidth / map.size,
        canvas.clientHeight / map.size,
      ),
    );
    await tick();
    centerView(canvas);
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
      // Từ đây sự kiện `click` thuộc về khung, nên thả chuột trên một hồ sơ không chọn nó.
      canvas.setPointerCapture(drag.id);
    }
    canvas.scrollLeft = drag.left - x;
    canvas.scrollTop = drag.top - y;
  }

  function endDrag(): void {
    drag = null;
  }

  async function onkeydown(event: KeyboardEvent): Promise<void> {
    const last = map.nodes.length;
    const next = {
      ArrowRight: current + 1,
      ArrowDown: current + 1,
      ArrowLeft: current - 1,
      ArrowUp: current - 1,
      Home: 0,
      End: last,
    }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    active = (next + last + 1) % (last + 1);
    await tick();
    canvas?.querySelector<HTMLElement>("button[tabindex='0']")?.focus();
  }
</script>

{#snippet half(edge: MapEdge, side: "mine" | "theirs")}
  {@const from = side === "mine" ? edge.from : edge.middle}
  {@const to = side === "mine" ? edge.middle : edge.to}
  <line
    class="half"
    class:far={edge.far}
    data-half={edge[side] ? side : "none"}
    x1={from.x}
    y1={from.y}
    x2={to.x}
    y2={to.y}
  />
{/snippet}

{#snippet text(label: MapLabel | null, kind: "facts" | "mine" | "theirs")}
  {#if label}
    <span
      class="edge"
      data-edge={kind}
      title={label.text}
      style:left="{label.x}px"
      style:top="{label.y}px"
    >
      {label.text}
    </span>
  {/if}
{/snippet}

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
    <Button label={t("relations.map.fit")} onclick={() => void fit()} />
    <span class="count">
      {t("relations.map.head", {
        profile: profile.title,
        count: map.nodes.length,
      })}
    </span>
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    bind:this={canvas}
    class="canvas"
    class:dragging={drag?.moved}
    role="group"
    aria-label={t("relations.map.label", { profile: profile.title })}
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
      style:inline-size="{map.size * zoom}px"
      style:block-size="{map.size * zoom}px"
    >
      <div
        class="layer"
        style:inline-size="{map.size}px"
        style:block-size="{map.size}px"
        style:transform="scale({zoom})"
      >
        <svg width={map.size} height={map.size} aria-hidden="true">
          {#each map.nodes as { profile: other, edge, rows: group } (other.profile_id)}
            {#if edge.mine || edge.theirs}
              {@render half(edge, "mine")}
              {@render half(edge, "theirs")}
            {:else}
              <line
                class:far={edge.far}
                class:uncertain={group.every(
                  ({ presence }) => presence === "uncertain",
                )}
                x1={edge.from.x}
                y1={edge.from.y}
                x2={edge.to.x}
                y2={edge.to.y}
              />
            {/if}
          {/each}
        </svg>
        {#each map.nodes as { profile: other, edge } (other.profile_id)}
          {@render text(edge.facts, "facts")}
          {@render text(edge.mine, "mine")}
          {@render text(edge.theirs, "theirs")}
        {/each}
        <button
          type="button"
          class="node center"
          tabindex={current === 0 ? 0 : -1}
          aria-pressed={selected === null}
          style:left="{center}px"
          style:top="{center}px"
          style:inline-size="{CENTER_RADIUS * 2}px"
          style:block-size="{CENTER_RADIUS * 2}px"
          onfocus={() => (active = 0)}
          onclick={() => onselect(null)}
        >
          <b>{profile.title}</b>
        </button>
        {#each map.nodes as node, index (node.profile.profile_id)}
          <button
            type="button"
            class="node"
            class:above={node.y < center}
            data-node={node.profile.profile_id}
            tabindex={current === index + 1 ? 0 : -1}
            aria-pressed={selected === node.profile.profile_id}
            aria-label={t("relations.map.node", {
              profile: node.profile.title,
              relations: node.rows
                .map((row) =>
                  row.incoming
                    ? t("relations.sentence", {
                        source: node.profile.title,
                        type: row.label,
                        target: profile.title,
                      })
                    : row.label,
                )
                .join(", "),
            })}
            style:left="{node.x}px"
            style:top="{node.y}px"
            style:inline-size="{NODE_RADIUS * 2}px"
            style:block-size="{NODE_RADIUS * 2}px"
            onfocus={() => (active = index + 1)}
            onclick={() => onselect(node.profile.profile_id)}
          >
            <b>{node.profile.title}</b>
            <small>{typeName(node.profile.type_code)}</small>
          </button>
        {/each}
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

  .extent {
    position: relative;
    overflow: hidden;
    margin-inline: auto;
  }

  .layer {
    position: relative;
    transform-origin: 0 0;
  }

  svg {
    position: absolute;
    inset: 0;
  }

  line {
    stroke: var(--color-control-line);
    stroke-width: 2;
  }

  line.uncertain,
  .half[data-half="none"] {
    stroke-dasharray: 5 5;
  }

  .half[data-half="mine"] {
    stroke: var(--color-accent);
    stroke-width: 5;
  }

  .half[data-half="theirs"] {
    stroke: var(--color-warm);
    stroke-width: 5;
  }

  /* Cạnh tới vòng ngoài mảnh hơn để hàng trăm cạnh không lấp vòng trong. */
  line.far,
  .half.far[data-half] {
    stroke-width: 1;
    opacity: 0.5;
  }

  .edge {
    position: absolute;
    transform: translate(-50%, -50%);
    max-inline-size: calc(var(--space-8) * 2);
    overflow: hidden;
    padding-inline: var(--space-2);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text-soft);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .edge[data-edge="mine"] {
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }

  .edge[data-edge="theirs"] {
    color: var(--color-warm);
    font-weight: var(--font-weight-strong);
  }

  .node {
    position: absolute;
    transform: translate(-50%, -50%);
    padding: 0;
    border: calc(var(--border-width) * 2) solid var(--color-accent);
    border-radius: 50%;
    background: var(--color-selected);
    color: var(--color-text);
    font-family: var(--font-ui);
    cursor: pointer;
  }

  .center {
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .center b {
    font-size: var(--font-size-body);
  }

  .node[aria-pressed="true"] {
    box-shadow: 0 0 0 var(--space-1) var(--color-line);
  }

  .node:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--space-1);
  }

  .node:not(.center) b,
  .node small {
    position: absolute;
    inset-inline-start: 50%;
    transform: translateX(-50%);
    padding-inline: var(--space-1);
    background: var(--color-bg);
    white-space: nowrap;
  }

  .node:not(.center) b {
    inset-block-start: calc(100% + var(--space-1));
    max-inline-size: calc(var(--space-8) * 2);
    overflow: hidden;
    font-size: var(--font-size-label);
    text-overflow: ellipsis;
  }

  /* Tên nằm phía ngoài vòng để không che nhãn của cạnh. */
  .node.above:not(.center) b {
    inset-block: auto calc(100% + var(--space-1));
  }

  .node small {
    inset-block-start: calc(100% + var(--space-5));
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  .node.above small {
    inset-block: auto calc(100% + var(--space-5));
  }
</style>

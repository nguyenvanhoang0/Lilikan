<!-- Sơ đồ nhiều tầng của tab Quan hệ (phiếu P-E64; A18 `.rq-fn`, `.rq-kn`), dùng cho cây gia đình và cây kỹ năng. Mỗi nút và
     mỗi cạnh mang chữ, dấu chỉ đi kèm chữ. -->
<script lang="ts">
  import DiagramFrame from "./DiagramFrame.svelte";
  import { NODE_HEIGHT, NODE_WIDTH, type Layout } from "./layers";

  interface TreeNode {
    id: string;
    title: string;
    note: string;
    // Dấu của nút: `self`, `muted`, hoặc trạng thái kỹ năng.
    mark: string;
  }

  interface Props {
    label: string;
    head: string;
    layout: Layout;
    nodes: readonly TreeNode[];
    // Chữ và dấu của từng cạnh theo ID.
    edges: ReadonlyMap<string, { text: string; mark: string }>;
    // Nút về giữa khung khi cây không vừa khung.
    focusId: string;
    selected: string | null;
    onselect: (id: string | null) => void;
  }

  let {
    label,
    head,
    layout,
    nodes,
    edges,
    focusId,
    selected,
    onselect,
  }: Props = $props();

  let active = $state(0);

  const current = $derived(Math.min(active, nodes.length - 1));
  const focus = $derived(
    layout.places.get(focusId) ?? {
      x: layout.width / 2,
      y: layout.height / 2,
    },
  );
</script>

<DiagramFrame
  {label}
  {head}
  width={layout.width}
  height={layout.height}
  {focus}
  count={nodes.length}
  bind:active={() => current, (next) => (active = next)}
>
  <svg width={layout.width} height={layout.height} aria-hidden="true">
    {#each layout.links as { id, points } (id)}
      <polyline {points} data-mark={edges.get(id)?.mark} />
    {/each}
  </svg>
  {#each layout.links as { id, label: spot } (id)}
    {@const text = edges.get(id)?.text ?? ""}
    <span
      class="edge"
      data-tree-edge={id}
      title={text}
      style:left="{spot.x}px"
      style:top="{spot.y}px"
      style:max-inline-size="{NODE_WIDTH}px"
    >
      {text}
    </span>
  {/each}
  {#each nodes as { id, title, note, mark }, index (id)}
    {@const spot = layout.places.get(id)}
    {#if spot}
      <button
        type="button"
        class="node"
        data-tree-node={id}
        data-mark={mark}
        tabindex={current === index ? 0 : -1}
        aria-pressed={selected === id}
        title={note}
        style:left="{spot.x}px"
        style:top="{spot.y}px"
        style:inline-size="{NODE_WIDTH}px"
        style:block-size="{NODE_HEIGHT}px"
        onfocus={() => (active = index)}
        onclick={() => onselect(selected === id ? null : id)}
      >
        <b>{title}</b>
        <small>{note}</small>
      </button>
    {/if}
  {/each}
</DiagramFrame>

<style>
  svg {
    position: absolute;
    inset: 0;
  }

  polyline {
    fill: none;
    stroke: var(--color-control-line);
    stroke-width: 2;
  }

  polyline[data-mark="adopted"] {
    stroke-dasharray: 8 5;
  }

  polyline[data-mark="former"] {
    stroke-dasharray: 2 6;
    opacity: 0.7;
  }

  /* Chấm tròn, cùng dấu với «chưa rõ ở mốc này» của mạng quan hệ. */
  polyline[data-mark="uncertain"] {
    stroke-dasharray: 0.1 9;
    stroke-linecap: round;
  }

  .edge {
    position: absolute;
    box-sizing: border-box;
    transform: translate(-50%, -50%);
    overflow: hidden;
    padding-inline: var(--space-1);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text-soft);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .node {
    position: absolute;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    transform: translate(-50%, -50%);
    padding: var(--space-1) var(--space-2);
    border: calc(var(--border-width) * 2) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-family: var(--font-ui);
    cursor: pointer;
  }

  .node b,
  .node small {
    max-inline-size: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .node b {
    font-size: var(--font-size-secondary);
    white-space: nowrap;
  }

  .node small {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .node[data-mark="self"],
  .node[data-mark="learned"],
  .node[data-mark="early"] {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  .node[data-mark="early"] {
    border-style: dashed;
  }

  .node[data-mark="ready"] {
    border-color: var(--color-warm);
  }

  .node[data-mark="short"] {
    border-style: dotted;
  }

  .node[data-mark="lost"] {
    border-style: double;
  }

  .node[data-mark="lost"] b {
    text-decoration: line-through;
  }

  .node[aria-pressed="true"] {
    box-shadow: 0 0 0 var(--space-1) var(--color-line);
  }

  .node:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--space-1);
  }
</style>

<!-- Mạng quan hệ quanh một hồ sơ (phiếu P-E37; A18 `.rq-cv`), kèm chú giải các dấu trên cạnh (phiếu P-E64). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import DiagramFrame from "./DiagramFrame.svelte";
  import { typeName } from "./labels";
  import {
    CENTER_RADIUS,
    NODE_RADIUS,
    relationMap,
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

  const LEGEND = ["mine", "theirs", "none", "uncertain", "arrow"] as const;

  let active = $state(0);

  const map = $derived(relationMap(rows));
  const center = $derived(map.size / 2);
  const current = $derived(Math.min(active, map.nodes.length));

  function labelText(label: MapLabel): string {
    return label.rows
      .map((row) =>
        row.presence === "uncertain"
          ? t("relations.map.uncertain", { relation: row.label })
          : row.label,
      )
      .join(" · ");
  }
</script>

{#snippet half(edge: MapEdge, side: "mine" | "theirs")}
  {@const from = side === "mine" ? edge.from : edge.middle}
  {@const to = side === "mine" ? edge.middle : edge.to}
  <line
    class="half"
    class:far={edge.far}
    data-half={edge[side] ? side : "none"}
    data-uncertain={edge[side]?.uncertain}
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
      title={labelText(label)}
      style:left="{label.x}px"
      style:top="{label.y}px"
    >
      {labelText(label)}
    </span>
  {/if}
{/snippet}

<DiagramFrame
  label={t("relations.map.label", { profile: profile.title })}
  head={t("relations.map.head", {
    profile: profile.title,
    count: map.nodes.length,
  })}
  width={map.size}
  height={map.size}
  focus={{ x: center, y: center }}
  count={map.nodes.length + 1}
  bind:active={() => current, (next) => (active = next)}
>
  <svg width={map.size} height={map.size} aria-hidden="true">
    {#each map.nodes as { profile: other, edge } (other.profile_id)}
      {#if edge.mine || edge.theirs}
        {@render half(edge, "mine")}
        {@render half(edge, "theirs")}
      {:else}
        <line
          class:far={edge.far}
          data-uncertain={edge.facts?.uncertain}
          x1={edge.from.x}
          y1={edge.from.y}
          x2={edge.to.x}
          y2={edge.to.y}
        />
      {/if}
      {#each edge.arrows as { towards, points } (towards)}
        <polygon {points} data-arrow={towards} />
      {/each}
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
    data-center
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
</DiagramFrame>
<ul class="legend" aria-label={t("relations.legend.label")} data-legend>
  {#each LEGEND as mark (mark)}
    <li>
      <svg class="sign" viewBox="0 0 32 12" aria-hidden="true">
        {#if mark === "arrow"}
          <line x1="0" y1="6" x2="22" y2="6" />
          <polygon points="32,6 20,0 20,12" />
        {:else}
          <line
            class="half"
            data-half={mark === "uncertain" ? "mine" : mark}
            data-uncertain={mark === "uncertain"}
            x1="2"
            y1="6"
            x2="30"
            y2="6"
          />
        {/if}
      </svg>
      {t(`relations.legend.${mark}`, { profile: profile.title })}
    </li>
  {/each}
</ul>

<style>
  svg:not(.sign) {
    position: absolute;
    inset: 0;
  }

  line {
    stroke: var(--color-control-line);
    stroke-width: 2;
  }

  polygon {
    fill: var(--color-text-soft);
  }

  .half[data-half="none"] {
    stroke-dasharray: 5 5;
  }

  /* Chấm tròn: chưa rõ ở mốc này, khác nét đứt là không có thái độ. */
  line[data-uncertain="true"] {
    stroke-dasharray: 0.1 9;
    stroke-linecap: round;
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

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    margin: var(--space-2) 0 0;
    padding: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    list-style: none;
  }

  .legend li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .sign {
    inline-size: var(--space-6);
    block-size: var(--space-3);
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

<!-- Danh sách nhóm chỗ dùng, mỗi nhóm gập sẵn, chép từ `wiki-usage/PlaceGroups.svelte` vì `RG-06` (phiếu P-E30; A20
     `.gxs`). Lõi trả số của từng nhóm chứ chưa trả từng chỗ, nên mỗi nhóm mở ra là các câu. Nhóm trống không mở được. -->
<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import type { UseGroup } from "./merge";

  interface Props {
    groups: readonly UseGroup[];
  }

  let { groups }: Props = $props();

  const id = $props.id();
  const ICONS: Readonly<Record<UseGroup["key"], string>> = {
    link: "M7 3h7l5 5v13H7V3ZM14 3v5h5M10 13h6M10 17h6",
    proposition: "M5 4h14v12l-4 4H5V4ZM15 20v-4h4M9 9h6M9 13h4",
    relation: "M12 12a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7ZM5 20a7 7 0 0 1 14 0",
    record: "M4 6h10M4 12h16M4 18h7M17 4v4M11 10v4M14 16v4",
    field: "M4 5h16v6H4V5ZM4 15h10M4 19h7",
  };
  const opened = new SvelteSet<string>();

  function toggle(key: string): void {
    if (!opened.delete(key)) opened.add(key);
  }
</script>

<ul class="groups">
  {#each groups as { key, label, count, lines }, index (key)}
    {@const open = opened.has(key) && lines.length > 0}
    <li class="group">
      <button
        type="button"
        class="head"
        aria-expanded={open}
        aria-controls={open ? `${id}-${index}` : undefined}
        disabled={lines.length === 0}
        onclick={() => toggle(key)}
      >
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
          <path d={ICONS[key]} />
        </svg>
        <span>{label}</span>
        <b>{count}</b>
        <svg class="chevron" class:open viewBox="0 0 12 12" aria-hidden="true">
          <path d="M3 4.5 6 7.5 9 4.5" />
        </svg>
      </button>
      {#if open}
        <ul class="places" id={`${id}-${index}`}>
          {#each lines as line (line)}
            <li>{line}</li>
          {/each}
        </ul>
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .groups {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-3) / 2);
  }

  .group {
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: 0;
    border-radius: inherit;
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    text-align: start;
    cursor: pointer;
  }

  .head:disabled {
    color: var(--color-text-muted);
    cursor: default;
  }

  .head:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .head span {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  b {
    font-weight: var(--font-weight-strong);
    font-variant-numeric: tabular-nums;
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .icon {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    color: var(--color-text-muted);
    stroke-width: 1.8;
  }

  .chevron {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    stroke-width: 1.5;
  }

  .chevron.open {
    transform: rotate(180deg);
  }

  .places {
    padding: 0 var(--space-3) var(--space-2)
      calc(var(--space-3) + var(--space-5));
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-body);
  }
</style>

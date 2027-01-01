<!-- Danh sách có chọn một mục (phiếu P-B06, He-thiet-ke "Hàng danh sách"): cả hàng là một điểm bấm,
     không thêm nút chữ vào từng hàng. Mũi tên lên/xuống, Home, End đổi mục chọn; Enter hoặc Space mở. -->
<script lang="ts">
  import type { ListItem } from "./types";
  import { tick } from "svelte";
  import { nextIndex } from "./roving";

  interface Props {
    // Tên truy cập của danh sách, đã dịch.
    label: string;
    items: readonly ListItem[];
    selected?: string | null;
    onselect?: (id: string) => void;
    // Mở mục: bấm chuột, Enter hoặc Space.
    onactivate?: (id: string) => void;
  }

  let {
    label,
    items,
    selected = $bindable(null),
    onselect,
    onactivate,
  }: Props = $props();

  let options: HTMLElement[] = $state([]);
  // Không mục nào có cột đầu thì bỏ hẳn cột đó, không để khoảng trống ở đầu hàng.
  const hasLead = $derived(items.some(({ lead }) => lead !== undefined));

  // Mục nhận Tab là mục đang chọn, không có thì mục đầu (một điểm dừng Tab cho cả danh sách).
  const focusIndex = $derived(
    Math.max(
      0,
      items.findIndex((item) => item.id === selected),
    ),
  );

  function select(index: number) {
    const item = items[index];
    if (item === undefined) return;
    if (selected !== item.id) {
      selected = item.id;
      onselect?.(item.id);
    }
  }

  async function handleKeydown(event: KeyboardEvent, index: number) {
    const item = items[index];
    if (item === undefined) return;
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      select(index);
      onactivate?.(item.id);
      return;
    }
    const next = nextIndex(event.key, index, items.length, "vertical");
    if (next === null) return;
    event.preventDefault();
    select(next);
    await tick();
    options[next]?.focus();
  }

  function handleClick(index: number) {
    const item = items[index];
    if (item === undefined) return;
    select(index);
    onactivate?.(item.id);
  }
</script>

<ul class="list" role="listbox" aria-label={label}>
  {#each items as item, index (item.id)}
    <li
      bind:this={options[index]}
      class="option"
      class:bare={!hasLead}
      role="option"
      aria-selected={item.id === selected}
      tabindex={index === focusIndex ? 0 : -1}
      onclick={() => handleClick(index)}
      onkeydown={(event) => void handleKeydown(event, index)}
    >
      {#if hasLead}<span class="lead">{item.lead ?? ""}</span>{/if}
      <span class="text">{item.label}</span>
      <span class="meta">{item.meta ?? ""}</span>
    </li>
  {/each}
</ul>

<style>
  .list {
    margin: 0;
    padding: 0;
    list-style: none;
    border-top: var(--border-width) solid var(--color-line);
  }

  .option {
    display: grid;
    grid-template-columns: minmax(var(--space-6), auto) minmax(0, 1fr) auto;
    gap: var(--space-2);
    align-items: baseline;
    padding: var(--space-2) var(--space-2);
    border-bottom: var(--border-width) solid var(--color-line);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
    cursor: pointer;
  }

  .option:hover {
    background: var(--color-selected);
  }

  .option.bare {
    grid-template-columns: minmax(0, 1fr) auto;
  }

  .option[aria-selected="true"] {
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }

  .option[aria-selected="true"] .text {
    font-weight: var(--font-weight-strong);
  }

  .option:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .lead,
  .meta {
    color: var(--color-text-muted);
  }

  .meta {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>

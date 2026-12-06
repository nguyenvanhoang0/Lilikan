<!-- Tab (phiếu P-B06; L3 §6 cho nhãn): mũi tên trái/phải, Home, End đổi tab ngay; Tab đi từ tab
     đang chọn vào nội dung. Nhãn dài cắt bớt, chú giải hiện đủ tên. -->
<script lang="ts">
  import type { TabItem } from "./types";
  import { tick, type Snippet } from "svelte";
  import { nextIndex } from "./roving";

  interface Props {
    // Tên truy cập của nhóm tab, đã dịch.
    label: string;
    tabs: readonly TabItem[];
    selected?: string;
    onselect?: (id: string) => void;
    // Nội dung của tab đang chọn.
    panel: Snippet<[string]>;
  }

  let {
    label,
    tabs,
    selected = $bindable(tabs[0]?.id ?? ""),
    onselect,
    panel,
  }: Props = $props();

  const id = $props.id();
  let buttons: HTMLElement[] = $state([]);

  const current = $derived(
    Math.max(
      0,
      tabs.findIndex((tab) => tab.id === selected),
    ),
  );

  function choose(index: number) {
    const tab = tabs[index];
    if (tab === undefined || tab.id === selected) return;
    selected = tab.id;
    onselect?.(tab.id);
  }

  async function handleKeydown(event: KeyboardEvent, index: number) {
    const next = nextIndex(event.key, index, tabs.length, "horizontal");
    if (next === null) return;
    event.preventDefault();
    choose(next);
    await tick();
    buttons[next]?.focus();
  }
</script>

<div class="tabs">
  <div class="tablist" role="tablist" aria-label={label}>
    {#each tabs as tab, index (tab.id)}
      <button
        bind:this={buttons[index]}
        type="button"
        class="tab"
        role="tab"
        id={`${id}-tab-${tab.id}`}
        aria-selected={index === current}
        aria-controls={`${id}-panel`}
        tabindex={index === current ? 0 : -1}
        title={tab.label}
        onclick={() => choose(index)}
        onkeydown={(event) => void handleKeydown(event, index)}
      >
        <span class="label">{tab.label}</span>
      </button>
    {/each}
  </div>
  <div
    class="panel"
    role="tabpanel"
    id={`${id}-panel`}
    aria-labelledby={`${id}-tab-${tabs[current]?.id ?? ""}`}
    tabindex="0"
  >
    {@render panel(tabs[current]?.id ?? "")}
  </div>
</div>

<style>
  .tablist {
    display: flex;
    gap: var(--space-1);
    min-inline-size: 0;
    overflow-x: auto;
    border-bottom: var(--border-width) solid var(--color-line);
  }

  .tab {
    flex: 0 1 auto;
    min-inline-size: 0;
    max-inline-size: calc(var(--space-8) * 3);
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: 0;
    border-bottom: var(--focus-ring-width) solid transparent;
    background: none;
    color: var(--color-text-muted);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    cursor: pointer;
  }

  .tab[aria-selected="true"] {
    border-bottom-color: var(--color-accent);
    color: var(--color-text);
    font-weight: var(--font-weight-strong);
  }

  .label {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab:focus-visible,
  .panel:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .panel {
    padding: var(--space-4) 0;
  }
</style>

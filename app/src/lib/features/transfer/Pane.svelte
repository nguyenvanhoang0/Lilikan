<!-- Khung một bước của nhập gói và xuất Markdown (phiếu P-B85; B4 `.pane`): tiêu đề, nội dung, hàng nút luôn thấy. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    // Bước có bảng dùng hết bề ngang của trang.
    wide?: boolean;
    // Phần nằm cùng hàng với tiêu đề.
    aside?: Snippet;
    children: Snippet;
    actions: Snippet;
  }

  let { title, wide = false, aside, children, actions }: Props = $props();

  const id = $props.id();
  let heading: HTMLHeadingElement;

  export function focus(): void {
    heading.focus();
  }
</script>

<section class="pane" class:wide aria-labelledby={`${id}-title`}>
  <header>
    <h1 bind:this={heading} id={`${id}-title`} tabindex="-1">{title}</h1>
    {@render aside?.()}
  </header>
  {@render children()}
  <div class="actions" data-pane-actions>{@render actions()}</div>
</section>

<style>
  .pane {
    box-sizing: border-box;
    inline-size: 100%;
    /* Nửa bề ngang của bảng B4 (`.g2`): 640 px. */
    max-inline-size: calc(var(--space-6) * 20);
    padding: var(--space-5) var(--space-5) 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
    box-shadow: var(--shadow-overlay);
  }

  .wide {
    max-inline-size: none;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-3);
    margin-block-end: var(--space-1);
  }

  h1 {
    margin: 0;
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  h1:focus-visible {
    border-radius: var(--radius-control);
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .pane :global(p) {
    margin: 0 0 var(--space-3);
    overflow-wrap: anywhere;
  }

  .pane :global(.note) {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Cửa sổ thấp vẫn thấy hàng nút. */
  .actions {
    position: sticky;
    z-index: 1;
    inset-block-end: 0;
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
    padding-block: var(--space-4) var(--space-5);
    border-end-start-radius: var(--radius-panel);
    border-end-end-radius: var(--radius-panel);
    background: var(--color-paper);
  }
</style>

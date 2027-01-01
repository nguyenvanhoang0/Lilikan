<!-- Sơ đồ bên trái, danh sách cùng dữ liệu bên phải (phiếu P-E64; A18 `.rq-main`). -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    label: string;
    title: string;
    diagram: Snippet;
    children: Snippet;
  }

  let { label, title, diagram, children }: Props = $props();
</script>

<div class="split">
  <div class="diagram">{@render diagram()}</div>
  <aside aria-label={label}>
    <h2>{title}</h2>
    <div class="scroll">{@render children()}</div>
  </aside>
</div>

<style>
  .split {
    display: grid;
    grid-template-columns: minmax(0, 7fr) minmax(0, 4fr);
    gap: var(--space-4);
  }

  .diagram {
    min-inline-size: 0;
  }

  aside {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
    padding-inline-start: var(--space-4);
    border-inline-start: var(--border-width) solid var(--color-line);
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
    overflow-wrap: anywhere;
  }

  .scroll {
    max-block-size: calc(var(--space-8) * 8);
    overflow-y: auto;
  }
</style>

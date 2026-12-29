<!-- Một dòng cài đặt: tên và mô tả bên trái, điều khiển bên phải; chỗ hẹp thì điều khiển xuống dòng (A22 `.row`). -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    label: string;
    description?: string;
    children: Snippet;
  }

  let { label, description, children }: Props = $props();
</script>

<div class="row">
  <div class="text">
    <span class="label">{label}</span>
    {#if description}<p>{description}</p>{/if}
  </div>
  <div class="controls">{@render children()}</div>
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-3) 0 var(--space-3) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .text {
    flex: 1 1 calc(4 * var(--space-8));
    min-inline-size: 0;
  }

  .label {
    font-weight: var(--font-weight-medium);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: 0;
  }
</style>

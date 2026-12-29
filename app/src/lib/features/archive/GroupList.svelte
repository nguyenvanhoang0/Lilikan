<!-- Danh sách nhóm mục đi kèm của hộp xem trước (phiếu P-B80; A20 `.grpl`). -->
<script lang="ts">
  import type { GroupLine } from "./group-line";

  let { lines }: { lines: readonly GroupLine[] } = $props();
</script>

<ul>
  {#each lines as line (line.title)}
    <li>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d={line.icon} /></svg>
      <span>
        {line.title}
        {#if line.detail}<small>{line.detail}</small>{/if}
      </span>
      <b>{line.value}</b>
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 0;
    padding: 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  li + li {
    border-block-start: var(--border-width) solid var(--color-line);
  }

  span {
    flex: 1;
    min-inline-size: 0;
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  b {
    font-weight: var(--font-weight-strong);
    font-variant-numeric: tabular-nums;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: var(--color-text-muted);
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>

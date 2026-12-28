<!-- Bốn số của một mục, xếp hai cột (phiếu P-B98; A0 `.ck-st`). -->
<script lang="ts">
  import type { TotalItem } from "./rows";

  let { items }: { items: readonly TotalItem[] } = $props();
</script>

<dl>
  {#each items as { label, value, unit } (label)}
    <div>
      <dt>{label}</dt>
      <dd>
        {value}
        {#if unit}<small>{unit}</small>{/if}
      </dd>
    </div>
  {/each}
</dl>

<style>
  dl {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-2) var(--space-3);
    margin: 0;
  }

  div {
    min-inline-size: 0;
  }

  dt,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
    line-height: var(--line-height-label);
  }

  dd {
    margin: 0;
    font-size: var(--font-size-heading);
    font-variant-numeric: tabular-nums;
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }
</style>

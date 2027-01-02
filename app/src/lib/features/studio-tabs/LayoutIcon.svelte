<!-- Hình thu nhỏ của một bố cục trên nút Bố cục (phiếu P-B63; A0 `.lg`). -->
<script lang="ts">
  import { CELL_COUNT, type LayoutId } from "../../workspace/layout";

  let { layout }: { layout: LayoutId } = $props();
</script>

<span class={["icon", layout]} aria-hidden="true">
  {#each Array.from({ length: CELL_COUNT[layout] }, (_, index) => index) as cell (cell)}
    <i></i>
  {/each}
</span>

<style>
  .icon {
    display: grid;
    gap: calc(var(--space-1) / 2);
    width: 22px;
    height: var(--space-4);
  }

  i {
    border: var(--selected-ring-width) solid var(--color-text-muted);
    border-radius: calc(var(--space-1) / 2);
  }

  .col2,
  .main2 {
    grid-template-columns: 3fr 2fr;
  }

  .col3 {
    grid-template-columns: 2fr 1fr 1fr;
  }

  .main2 i:first-child {
    grid-row: span 2;
  }

  .top2 {
    grid-template: 3fr 2fr / 1fr 1fr;
  }

  .top2 i:last-child {
    grid-column: span 2;
  }
</style>

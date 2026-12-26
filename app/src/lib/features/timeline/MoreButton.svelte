<!-- Nút ⋯ không viền của tab Timeline (phiếu P-B70; A25 `.btn.ghost.mb`). Không ghi được thì nút mờ, không có menu. -->
<script lang="ts">
  import Button from "../../ui/basic/Button.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";

  interface Props {
    // Đã qua t().
    label: string;
    items: readonly MenuItem[];
    disabled?: boolean;
    onselect: (id: string) => void;
  }

  let { label, items, disabled = false, onselect }: Props = $props();
</script>

<span class="more">
  {#if disabled}
    <Button {label} icon={dots} iconOnly disabled />
  {:else}
    <MenuButton {label} {items} {onselect} children={dots} />
  {/if}
</span>

{#snippet dots()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M5 12h.01M12 12h.01M19 12h.01" />
  </svg>
{/snippet}

<style>
  .more {
    flex: none;
  }

  .more :global(button),
  .more :global(button:disabled) {
    inline-size: var(--control-height);
    padding: 0;
    border: 0;
    background: transparent;
  }

  .more :global(button:not(:disabled):hover),
  .more :global(button[aria-expanded="true"]) {
    background: var(--color-selected);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 3;
    stroke-linecap: round;
  }
</style>

<!-- Dải báo có một nút ở cuối (phiếu P-B67; A20 `.ban.warn`, `.ban.err`). `error` được đọc ngay. -->
<script lang="ts">
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    tone: "warn" | "error";
    // Hai chữ dưới đều đã qua t().
    message: string;
    action?: string;
    onaction?: () => void;
  }

  let { tone, message, action, onaction }: Props = $props();
</script>

<div class="band {tone}" role={tone === "error" ? "alert" : "status"}>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    {#if tone === "error"}
      <path d="M12 4 2.5 20h19L12 4ZM12 10v4M12 17h.01" />
    {:else}
      <path d="M3 5h18v4H3zM5 9v10h14V9M10 13h4" />
    {/if}
  </svg>
  <span>{message}</span>
  {#if action}
    <Button label={action} onclick={onaction} />
  {/if}
</div>

<style>
  .band {
    --band-color: var(--color-warm);
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--band-color) 30%, transparent);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
    color: var(--color-text);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .error {
    --band-color: var(--color-error);
    background: var(--color-error-bg);
    color: var(--color-error);
  }

  span {
    flex: 1;
    min-inline-size: 0;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: var(--band-color);
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>

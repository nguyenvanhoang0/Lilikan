<!-- Dải báo kèm nút, chép từ `wiki-usage/Band.svelte` vì `RG-06` (phiếu P-E05; A20 `.ban.warn`, `.ban.err`). -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    // `error` được trình đọc màn hình đọc ngay.
    tone: "warn" | "error";
    // Đã qua t().
    message: string;
    actions?: Snippet;
  }

  let { tone, message, actions }: Props = $props();
</script>

<div class="band {tone}" role={tone === "error" ? "alert" : "status"}>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 4 2.5 20h19L12 4ZM12 10v4M12 17h.01" />
  </svg>
  <span>{message}</span>
  {@render actions?.()}
</div>

<style>
  .band {
    --band-color: var(--color-warm);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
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
    min-inline-size: calc(var(--space-8) * 3);
    overflow-wrap: anywhere;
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

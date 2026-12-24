<!-- Dải báo có biểu tượng ở đầu (phiếu P-B81; A26 mục 1 `.ban.info`, A20 mục 3 `.ban.err`). `error` được đọc
     ngay. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    tone: "info" | "error";
    children: Snippet;
  }

  let { tone, children }: Props = $props();
</script>

<div class="band {tone}" role={tone === "error" ? "alert" : "status"}>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    {#if tone === "error"}
      <path d="M12 4 2.5 20h19L12 4ZM12 10v4M12 17h.01" />
    {:else}
      <path d="M4 6h10M4 12h16M4 18h7M17 4v4M11 10v4M14 16v4" />
    {/if}
  </svg>
  <div class="text">{@render children()}</div>
</div>

<style>
  .band {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    color: var(--color-text);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .error {
    border-color: color-mix(in srgb, var(--color-error) 30%, transparent);
    background: var(--color-error-bg);
    color: var(--color-error);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
  }

  .text :global(p) {
    margin: 0;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>

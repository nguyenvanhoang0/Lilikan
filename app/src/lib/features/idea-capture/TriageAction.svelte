<!-- Nút của Duyệt nhanh, có thể kèm phím (phiếu P-B69; A26 `.racts .btn .kbd`); `quiet` là nút không viền
     (`.btn.ghost`). -->
<script lang="ts">
  interface Props {
    // Đã qua t().
    label: string;
    // Phím hiện trên nút, và tên phím cho trình đọc màn hình.
    shortcut?: string;
    ariaShortcut?: string;
    quiet?: boolean;
    disabled?: boolean;
    onclick: () => void;
  }

  let {
    label,
    shortcut,
    ariaShortcut = shortcut,
    quiet = false,
    disabled = false,
    onclick,
  }: Props = $props();
</script>

<button
  type="button"
  class:quiet
  aria-keyshortcuts={ariaShortcut}
  {disabled}
  {onclick}
>
  {label}
  {#if shortcut}<kbd aria-hidden="true">{shortcut}</kbd>{/if}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-weight: var(--font-weight-medium);
    white-space: nowrap;
    cursor: pointer;
  }

  .quiet {
    border-color: transparent;
    background: transparent;
  }

  button:hover:not(:disabled) {
    background: var(--color-selected);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  button:disabled {
    background: var(--color-bg);
    color: var(--color-text-muted);
    cursor: default;
  }

  kbd {
    padding: 0 var(--space-1);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--space-1);
    color: var(--color-text-muted);
    font-family: inherit;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>

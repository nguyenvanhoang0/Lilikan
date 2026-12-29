<!-- Một mục của thanh trạng thái (phiếu P-B76; A0 `.si`): chữ và chú giải đã dịch, bấm thì gọi hàm truyền vào. -->
<script lang="ts">
  interface Props {
    text: string;
    tip: string;
    tone?: "plain" | "ok" | "warn" | "error";
    // Chấm màu trước chữ; màu không đứng một mình vì chữ đã nói đủ.
    dot?: boolean;
    // Vắng thì mục chỉ là chữ.
    onclick?: () => void;
  }

  let { text, tip, tone = "plain", dot = false, onclick }: Props = $props();
</script>

{#if onclick}
  <button type="button" class={tone} title={tip} {onclick}>
    {#if dot}<i aria-hidden="true"></i>{/if}{text}
  </button>
{:else}
  <span class={tone} title={tip}>
    {#if dot}<i aria-hidden="true"></i>{/if}{text}
  </span>
{/if}

<style>
  button,
  span {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    /* 24 px: đích bấm nhỏ nhất, vừa lòng thanh Gọn 26 px. */
    block-size: var(--space-5);
    min-inline-size: var(--space-5);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  button {
    cursor: pointer;
  }

  button:hover {
    background: var(--color-selected);
    color: var(--color-text);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .warn {
    color: var(--color-warm);
  }

  .error {
    color: var(--color-error);
  }

  i {
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: currentColor;
  }

  .ok i {
    background: var(--color-accent);
  }
</style>

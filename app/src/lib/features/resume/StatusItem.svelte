<!-- Một mục của thanh trạng thái (phiếu P-B76; A0 `.si`): chữ và chú giải đã dịch, bấm thì gọi hàm truyền vào. -->
<script lang="ts">
  interface Props {
    text: string;
    tip: string;
    tone?: "plain" | "ok" | "warn" | "error";
    // Dấu trước chữ, khác hình chứ không chỉ khác màu (A1.1 §3): ổn là chấm đặc, đang chờ là vòng rỗng, lỗi là ô
    // vuông kèm chữ đậm.
    dot?: boolean;
    // Vắng thì mục chỉ là chữ.
    onclick?: () => void;
  }

  let { text, tip, tone = "plain", dot = false, onclick }: Props = $props();
</script>

{#if onclick}
  <button type="button" class="item {tone}" title={tip} {onclick}>
    {#if dot}<i aria-hidden="true"></i>{/if}<span data-status-text>{text}</span>
  </button>
{:else}
  <span class="item {tone}" title={tip}>
    {#if dot}<i aria-hidden="true"></i>{/if}<span data-status-text>{text}</span>
  </span>
{/if}

<style>
  .item {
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

  /* Chữ đứng đủ, trừ khi nơi chứa hẹp lại. */
  .item > span {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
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
    font-weight: var(--font-weight-strong);
  }

  i {
    box-sizing: border-box;
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: currentColor;
  }

  .ok i {
    background: var(--color-accent);
  }

  .warn i {
    border: calc(2 * var(--border-width)) solid currentColor;
    background: transparent;
  }

  .error i {
    border-radius: 0;
  }
</style>

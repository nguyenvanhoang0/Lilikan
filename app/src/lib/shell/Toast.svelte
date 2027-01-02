<!-- Thông báo ngắn ở đáy cửa sổ (phiếu P-B62; A20 `.toast`). Không lấy focus. Tự ẩn sau `cua_so.thong_bao_tu_an`;
     nơi giữ dựng lại thành phần cho mỗi thông báo nên thời gian tính lại từ đầu. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../i18n/translate";
  import { PARAMS } from "../types/gen/params";
  import { iconTip } from "../ui/overlay/icon-tip.svelte";

  interface Props {
    // Câu đã dịch.
    message: string;
    onundo?: () => void;
    // Nút Hoàn tác có gợi ý phím Ctrl+Z.
    undoKey?: boolean;
    // Có thì hiện nút xem.
    onview?: () => void;
    // Nhãn đã dịch của nút xem; không có thì là «Xem trong Lưu trữ».
    viewLabel?: string;
    ondismiss: () => void;
  }

  let {
    message,
    onundo,
    undoKey = false,
    onview,
    viewLabel,
    ondismiss,
  }: Props = $props();

  let root: HTMLDivElement;
  // Nút đã gọi ra thông báo, để trả focus khi nút đang bấm trong thông báo biến mất.
  let opener: HTMLElement | null = null;
  let closed = false;

  // Mỗi thông báo kết thúc đúng một lần dù bấm nhanh hai lần hay hết giờ đúng lúc bấm. Đóng trước, chạy việc
  // sau: việc đó có thể tự hiện thông báo mới.
  function close(action?: () => void) {
    if (closed) return;
    closed = true;
    const doc = root.ownerDocument;
    const hadFocus = root.contains(doc.activeElement);
    ondismiss();
    action?.();
    // Việc vừa chạy đã tự chuyển focus, hoặc nút cũ không còn, thì thôi.
    if (hadFocus)
      void tick().then(() => {
        const lost =
          doc.activeElement === null || doc.activeElement === doc.body;
        if (lost && opener?.isConnected) opener.focus();
      });
  }

  onMount(() => {
    const doc = root.ownerDocument;
    if (doc.activeElement !== doc.body)
      opener = doc.activeElement as HTMLElement | null;
    const timer = globalThis.setTimeout(
      () => close(),
      PARAMS.cua_so.thong_bao_tu_an,
    );
    return () => globalThis.clearTimeout(timer);
  });
</script>

<div class="toast" role="status" data-toast bind:this={root}>
  <span>{message}</span>
  {#if onundo}
    <button
      type="button"
      {@attach undoKey ? iconTip(t("shell.toast.undo_key")) : undefined}
      onclick={() => close(onundo)}
    >
      {t("shell.toast.undo")}
    </button>
  {/if}
  {#if onview}
    <button type="button" onclick={() => close(onview)}>
      {viewLabel ?? t("shell.toast.view_archive")}
    </button>
  {/if}
</div>

<style>
  /* A20 `.toast`: giữa cửa sổ, cách đáy 46 px (32 + 12 + 2), rộng nhất 640 px (32 × 20). */
  .toast {
    position: fixed;
    inset-block-end: calc(var(--space-6) + var(--space-3) + var(--space-1) / 2);
    inset-inline: var(--space-4);
    z-index: 40;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    box-sizing: border-box;
    inline-size: fit-content;
    max-inline-size: min(
      calc(var(--space-6) * 20),
      calc(100% - var(--space-4) * 2)
    );
    margin-inline: auto;
    padding: var(--space-2) var(--space-3) var(--space-2) var(--space-4);
    /* Tương phản cao bỏ bóng và nền: viền trong suốt khi đó hiện thành đường bao. */
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: var(--color-toast);
    color: var(--color-on-toast);
    box-shadow: var(--shadow-overlay);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  span {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  button {
    flex: none;
    min-block-size: calc(var(--space-5) + var(--space-1));
    padding: 0 var(--space-3);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: color-mix(in srgb, currentColor 14%, transparent);
    color: inherit;
    font: inherit;
    font-weight: var(--font-weight-strong);
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid currentColor;
    outline-offset: var(--focus-ring-width);
  }
</style>

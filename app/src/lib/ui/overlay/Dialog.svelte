<!--
  Dialog chặn thao tác, theo A11 §3 (hộp xác nhận, xem trước tác động, cửa sổ vừa) (phiếu P-B07).
  Dùng `<dialog>` gốc ở chế độ modal để phần còn lại của trang không bấm được; bẫy focus tự làm
  để Tab và Shift+Tab quay vòng trong dialog. Mở: focus vào phần tử Tab tới được đầu tiên.
  Đóng (Esc, nút ×, nút trong chân): trả focus về phần tử đã mở.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import { isComposing, tabbables } from "./keyboard";

  // Cỡ theo A11 §1: hộp xác nhận 420 px, cửa sổ vừa 480 px, xem trước tác động 640 px. Xem trước chỗ dùng
  // 560 px theo A20 (`.dlg2.wide`, phiếu P-B67). Cửa sổ hai khung 760 px theo A20 (`.dlg2.xl`, phiếu P-B81):
  // thân hộp không cuộn, mỗi khung bên trong tự cuộn.
  type DialogSize = "confirm" | "medium" | "preview" | "impact" | "wide";

  interface Props {
    open: boolean;
    // Tiêu đề, đã qua t().
    title: string;
    size?: DialogSize;
    // Gọi khi người dùng đóng bằng Esc hoặc nút ×; nơi dùng coi như Hủy.
    oncancel?: () => void;
    children: Snippet;
    footer?: Snippet;
  }

  let {
    open = $bindable(),
    title,
    size = "confirm",
    oncancel,
    children,
    footer,
  }: Props = $props();

  const id = $props.id();
  let dialog = $state<HTMLDialogElement>();
  // Phần tử có focus trước khi mở; trả focus về đây khi đóng.
  let opener: HTMLElement | undefined;

  $effect(() => {
    const node = dialog;
    if (!node) return;
    if (open && !node.open) {
      const focused = node.ownerDocument.activeElement;
      opener = focused instanceof HTMLElement ? focused : undefined;
      node.showModal();
      const first = tabbables(node)[0];
      if (first) first.focus();
      else node.focus();
    } else if (!open && node.open) {
      node.close();
    }
  });

  function cancel(): void {
    open = false;
    oncancel?.();
  }

  // Sự kiện `close` đến từ mọi đường đóng; đồng bộ lại `open` và trả focus khi chưa nơi nào khác nhận.
  function onClose(): void {
    const node = dialog;
    // Sự kiện đến sau khi hộp đã đóng; hộp vừa mở lại thì `close` này thuộc lần trước.
    if (!node || node.open) return;
    open = false;
    const focused = node.ownerDocument.activeElement;
    // `<dialog>` gốc đã tự trả focus trước đó; người dùng có thể đã chuyển sang phần tử khác trước lúc `close` tới.
    const canRestore =
      !focused || focused === node.ownerDocument.body || node.contains(focused);
    if (canRestore && opener?.isConnected) opener.focus();
    opener = undefined;
  }

  function onCancel(event: Event): void {
    event.preventDefault();
    cancel();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) {
      // Esc lúc đang gõ tổ hợp chỉ hủy tổ hợp: chặn yêu cầu đóng mặc định của `<dialog>` (hồi quy B07-2).
      if (event.key === "Escape") event.preventDefault();
      return;
    }
    if (event.key !== "Tab" || !dialog) return;
    const items = tabbables(dialog);
    const first = items[0];
    const last = items[items.length - 1];
    if (!first || !last) {
      event.preventDefault();
      return;
    }
    const current = dialog.ownerDocument.activeElement;
    if (event.shiftKey && (current === first || !dialog.contains(current))) {
      event.preventDefault();
      last.focus();
    } else if (
      !event.shiftKey &&
      (current === last || !dialog.contains(current))
    ) {
      event.preventDefault();
      first.focus();
    }
  }
</script>

<dialog
  bind:this={dialog}
  class={size}
  aria-labelledby={`${id}-title`}
  tabindex="-1"
  oncancel={onCancel}
  onclose={onClose}
  onkeydown={onKeydown}
>
  <header>
    <h2 id={`${id}-title`}>{title}</h2>
    <button
      type="button"
      class="close"
      aria-label={t("ui.overlay.dialog.close")}
      title={t("ui.overlay.dialog.close")}
      onclick={cancel}
    >
      <span aria-hidden="true"></span>
    </button>
  </header>
  <div class="body">
    {@render children()}
  </div>
  {#if footer}
    <footer>
      {@render footer()}
    </footer>
  {/if}
</dialog>

<style>
  dialog {
    /* Giá trị lấy từ A11 §1; chưa có token cỡ cửa sổ (xem câu hỏi ở Bàn giao P-B07). */
    --dialog-width: 420px;
    box-sizing: border-box;
    width: min(var(--dialog-width), 100vw - 2 * var(--space-4));
    max-height: calc(100vh - 2 * var(--space-4));
    padding: 0;
    background: var(--color-paper);
    color: var(--color-text);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    box-shadow: var(--shadow-overlay);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  dialog.medium {
    --dialog-width: 480px;
  }

  dialog.preview {
    --dialog-width: 560px;
  }

  dialog.impact {
    --dialog-width: 640px;
  }

  dialog.wide {
    --dialog-width: 760px;
  }

  dialog:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  dialog::backdrop {
    background: rgb(var(--shadow-rgb) / 0.32);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-4) var(--space-2) var(--space-5);
  }

  h2 {
    flex: 1;
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
    font-weight: var(--font-weight-strong);
  }

  .close {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--control-height);
    height: var(--control-height);
    padding: 0;
    background: transparent;
    color: var(--color-text-muted);
    border: 0;
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  .close:hover {
    background: var(--color-selected);
  }

  .close:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  /* Dấu × vẽ bằng hai vạch chéo để không thành chữ hiện. */
  .close span {
    position: relative;
    width: var(--space-3);
    height: var(--space-3);
  }

  .close span::before,
  .close span::after {
    content: "";
    position: absolute;
    top: 50%;
    left: 0;
    width: 100%;
    height: var(--focus-ring-width);
    background: currentColor;
    transform: rotate(45deg);
  }

  .close span::after {
    transform: rotate(-45deg);
  }

  .body {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: var(--space-2) var(--space-5) var(--space-4);
  }

  .wide .body {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-5) var(--space-4);
    border-top: var(--border-width) solid var(--color-line);
  }
</style>

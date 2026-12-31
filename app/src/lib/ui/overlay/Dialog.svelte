<!--
  Dialog chặn thao tác, theo A11 §3 (hộp xác nhận, xem trước tác động, cửa sổ vừa) (phiếu P-B07).
  Dùng `<dialog>` gốc ở chế độ modal để phần còn lại của trang không bấm được; bẫy focus tự làm
  để Tab và Shift+Tab quay vòng trong dialog. Mở: focus vào trường nhập đầu tiên, không có thì
  vào phần tử Tab tới được đầu tiên (phiếu P-F11).
  Đóng (Esc, nút ×, nút trong chân): trả focus về phần tử đã mở.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import { ModalFocus, holdEscape, trapFocus } from "./modal";

  // Cỡ theo A11 §1: hộp xác nhận 420 px, cửa sổ vừa 480 px, xem trước tác động 640 px. Xem trước chỗ dùng
  // 560 px theo A20 (`.dlg2.wide`, phiếu P-B67). Cửa sổ hai khung 760 px theo A20 (`.dlg2.xl`, phiếu P-B81):
  // thân hộp không cuộn, mỗi khung bên trong tự cuộn.
  type DialogSize = "confirm" | "medium" | "preview" | "impact" | "wide";

  interface Props {
    open: boolean;
    // Tiêu đề, đã qua t().
    title: string;
    size?: DialogSize;
    // Đang ghi: Esc và nút × không đóng hộp, để lỗi về sau còn chỗ hiện (phiếu P-B58).
    busy?: boolean;
    // Hộp đổi tên: bôi sẵn chữ cũ để gõ đè được ngay (phiếu P-F42). Mặc định con trỏ ở cuối chữ.
    selectOnOpen?: boolean;
    // Hộp hỏi hay báo kết quả: con trỏ ở nút chính, Enter là đi tiếp (phiếu P-F42).
    primaryOnOpen?: boolean;
    // Gọi khi người dùng đóng bằng Esc hoặc nút ×; nơi dùng coi như Hủy.
    oncancel?: () => void;
    children: Snippet;
    footer?: Snippet;
  }

  let {
    open = $bindable(),
    title,
    size = "confirm",
    busy = false,
    selectOnOpen = false,
    primaryOnOpen = false,
    oncancel,
    children,
    footer,
  }: Props = $props();

  const id = $props.id();
  let dialog = $state<HTMLDialogElement>();
  const focus = new ModalFocus();

  $effect(() => {
    const start = primaryOnOpen ? "primary" : selectOnOpen ? "select" : "field";
    if (dialog) focus.sync(dialog, open, start);
  });

  function cancel(): void {
    if (busy) return;
    open = false;
    oncancel?.();
  }

  // Sự kiện `close` đến từ mọi đường đóng; đồng bộ lại `open` và trả focus khi chưa nơi nào khác nhận.
  function onClose(): void {
    const node = dialog;
    // Sự kiện đến sau khi hộp đã đóng; hộp vừa mở lại thì `close` này thuộc lần trước.
    if (!node || node.open) return;
    open = false;
    focus.restore(node);
  }

  function onCancel(event: Event): void {
    event.preventDefault();
    cancel();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (dialog) trapFocus(event, dialog);
  }
</script>

<svelte:window
  onkeydown={(event: KeyboardEvent) => holdEscape(event, open && busy)}
/>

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
      aria-disabled={busy || undefined}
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

  @media (forced-colors: active) {
    .close span::before,
    .close span::after {
      forced-color-adjust: none;
      background: ButtonText;
    }
  }
</style>

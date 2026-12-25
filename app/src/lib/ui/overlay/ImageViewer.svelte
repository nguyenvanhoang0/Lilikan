<!--
  Khung xem ảnh trọn cửa sổ trên nền tối (phiếu P-B58). Focus và bàn phím giống Dialog; ảnh do nơi dùng đưa vào,
  khung bảo đảm vùng ảnh nằm trong khung nhìn và không cuộn. Esc, «Đóng» hoặc bấm ra ngoài ảnh thì đóng.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../basic/Button.svelte";
  import { ModalFocus, holdEscape, trapFocus } from "./modal";

  interface Props {
    open: boolean;
    // Tên truy cập của khung, đã qua t().
    label: string;
    // Ảnh, tự co trong vùng đã có chiều cao xác định.
    children: Snippet;
    // Nút đứng trước «Đóng», và lỗi của các nút đó.
    actions?: Snippet;
    // Đang ghi: Esc, «Đóng» và bấm ra ngoài không đóng khung, để lỗi về sau còn chỗ hiện.
    busy?: boolean;
  }

  let {
    open = $bindable(),
    label,
    children,
    actions,
    busy = false,
  }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let stage = $state<HTMLElement>();
  const focus = new ModalFocus();

  $effect(() => {
    if (dialog) focus.sync(dialog, open);
  });

  function close(): void {
    if (busy) return;
    open = false;
  }

  // Mọi đường đóng đều qua sự kiện này. Hộp vừa mở lại thì `close` này thuộc lần trước.
  function onClose(): void {
    if (!dialog || dialog.open) return;
    open = false;
    focus.restore(dialog);
  }

  function onCancel(event: Event): void {
    event.preventDefault();
    close();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (dialog) trapFocus(event, dialog);
  }

  // Bấm nền chỉ là đường tắt của chuột; bàn phím dùng Esc hoặc «Đóng».
  function closeOutside(event: MouseEvent): void {
    if (event.target === dialog || event.target === stage) close();
  }
</script>

<svelte:window
  onkeydown={(event: KeyboardEvent) => holdEscape(event, open && busy)}
/>

<dialog
  bind:this={dialog}
  aria-label={label}
  tabindex="-1"
  oncancel={onCancel}
  onclose={onClose}
  onkeydown={onKeydown}
  onclick={closeOutside}
>
  <div class="stage" bind:this={stage}>
    {#if open}{@render children()}{/if}
  </div>
  <div class="bar">
    {@render actions?.()}
    <Button
      label={t("ui.overlay.image_viewer.close")}
      disabled={busy}
      onclick={close}
    />
  </div>
</dialog>

<style>
  dialog {
    box-sizing: border-box;
    inline-size: 100vw;
    max-inline-size: none;
    block-size: 100vh;
    max-block-size: none;
    padding: var(--space-4);
    overflow: hidden;
    background: transparent;
    border: 0;
    font-family: var(--font-ui);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  dialog:focus-visible {
    outline: none;
  }

  /* Nền tối ở mọi chủ đề; chưa có token, ghi nợ hình. */
  dialog::backdrop {
    background: rgb(0 0 0 / 0.86);
  }

  .stage {
    position: relative;
    flex: 1;
    min-block-size: 0;
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
  }
</style>

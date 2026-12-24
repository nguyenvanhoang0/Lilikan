<!--
  Khung xem ảnh trọn cửa sổ trên nền tối (phiếu P-B58). Focus và bàn phím giống Dialog; ảnh do nơi dùng đưa vào,
  khung bảo đảm vùng ảnh nằm trong khung nhìn và không cuộn. Esc, «Đóng» hoặc bấm ra ngoài ảnh thì đóng.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../basic/Button.svelte";
  import { ModalFocus, trapFocus } from "./modal";

  interface Props {
    open: boolean;
    // Tên truy cập của khung, đã qua t().
    label: string;
    // Ảnh, tự co trong vùng đã có chiều cao xác định.
    children: Snippet;
    // Nút đứng trước «Đóng», và lỗi của các nút đó.
    actions?: Snippet;
  }

  let { open = $bindable(), label, children, actions }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  const focus = new ModalFocus();

  $effect(() => {
    if (dialog) focus.sync(dialog, open);
  });

  function close(): void {
    open = false;
  }

  // Mọi đường đóng đều qua sự kiện này. Hộp vừa mở lại thì `close` này thuộc lần trước.
  function onClose(): void {
    if (dialog?.open) return;
    open = false;
    focus.restore();
  }

  function onCancel(event: Event): void {
    event.preventDefault();
    close();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (dialog) trapFocus(event, dialog);
  }

  function closeOutside(event: MouseEvent): void {
    if (!(event.target instanceof HTMLImageElement)) close();
  }
</script>

<dialog
  bind:this={dialog}
  aria-label={label}
  tabindex="-1"
  oncancel={onCancel}
  onclose={onClose}
  onkeydown={onKeydown}
>
  <!-- Bấm nền chỉ là đường tắt của chuột; bàn phím dùng Esc hoặc «Đóng». -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="stage" onclick={closeOutside}>
    {#if open}{@render children()}{/if}
  </div>
  <div class="bar">
    {@render actions?.()}
    <Button label={t("ui.overlay.image_viewer.close")} onclick={close} />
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

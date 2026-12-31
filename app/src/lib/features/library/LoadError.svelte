<!-- Lỗi khi nạp trang Thư viện, Truyện, Quyển (phiếu P-B03, vòng 1 B03-R3). Mã có `hien = "dialog"` trong
     loi.toml mở Dialog P-B07 tại nơi dùng (Hợp đồng §4, quyết định B06-Q2); đóng hộp thoại thì lỗi còn lại
     trên trang bằng ErrorState. Mức khác (toast, banner, inline) giao thẳng cho ErrorState. Giá trị ngoài
     danh mục coi là `internal.bug` (MHT-03), xác thực bằng bộ kiểm sinh sẵn. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import { ERROR_CODE } from "../../types/gen/codes";
  import { ERROR_CATALOG } from "../../types/gen/error-catalog";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";

  interface Props {
    error: unknown;
    onretry?: () => void;
    // Mở lại chính kho đang mở; chỉ dùng khi kho bị chương trình khác giữ, thay cho «Thử lại» (phiếu P-E73).
    onreopen?: () => void;
    // Đích focus trên trang lỗi khi đóng hộp thoại mà phần tử đã mở nó không còn trên trang
    // (hộp thoại mở tự động lúc nạp; liên kết của trang trước đã bị tháo). Duyệt vòng 2.
    focusFallback?: HTMLElement;
  }

  let { error, onretry, onreopen, focusFallback }: Props = $props();

  const code = $derived(
    isAppError(error) ? error.code : ERROR_CODE["internal.bug"],
  );
  const asDialog = $derived(
    ERROR_CATALOG[code as keyof typeof ERROR_CATALOG].presentation === "dialog",
  );
  // Mỗi trang dựng lại thành phần này cho mỗi lần nạp lỗi, nên mở hộp thoại một lần lúc dựng.
  let dialogOpen = $state(untrack(() => asDialog));
  // Dialog P-B07 trả focus về phần tử đã mở nếu còn trên trang; không còn thì focus rơi về BODY. Kiểm
  // sau sự kiện `close` (bắt ở pha capture trên vỏ bọc) và sau khi mọi trình xử lý của lượt đó chạy xong:
  // lúc ấy trình duyệt đã hoàn tất đóng và trả focus. Focus đã về một phần tử hợp lệ thì giữ nguyên.
  function onDialogClose(event: Event) {
    const wrapper = event.currentTarget as HTMLElement;
    const view = wrapper.ownerDocument.defaultView;
    view?.setTimeout(() => {
      const doc = wrapper.ownerDocument;
      const active = doc.activeElement;
      const lost =
        active === null ||
        active === doc.body ||
        !active.isConnected ||
        wrapper.contains(active);
      if (lost && focusFallback?.isConnected) focusFallback.focus();
    }, 0);
  }

  // Cùng câu mặc định với ErrorState: khóa `loi.<code>`, thiếu thì câu chung.
  const message = $derived.by(() => {
    const key = `loi.${code}`;
    const text = t(key);
    return text === key ? t("ui.basic.error_state.message") : text;
  });
</script>

<div class="dialog-host" onclosecapture={onDialogClose}>
  <Dialog bind:open={dialogOpen} title={t("library.error.dialog_title")}>
    {#if dialogOpen}
      <p>{message}</p>
    {/if}
    {#snippet footer()}
      <Button
        variant="primary"
        label={t("library.error.close")}
        onclick={() => (dialogOpen = false)}
      />
    {/snippet}
  </Dialog>
</div>

{#if !dialogOpen}
  {#if onreopen && code === ERROR_CODE["vault.locked"]}
    <ErrorState {error} />
    <div>
      <Button
        variant="primary"
        label={t("library.error.reopen")}
        onclick={onreopen}
      />
    </div>
  {:else}
    <ErrorState {error} {onretry} />
  {/if}
{/if}

<style>
  /* Vỏ bọc chỉ để bắt sự kiện `close`, không tham gia bố cục. */
  .dialog-host {
    display: contents;
  }
</style>

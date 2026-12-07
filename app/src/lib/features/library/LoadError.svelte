<!-- Lỗi khi nạp trang Thư viện, Truyện, Quyển (phiếu P-B03, vòng 1 B03-R3). Mã có `hien = "dialog"` trong
     loi.toml mở Dialog P-B07 tại nơi dùng (Hợp đồng §4, quyết định B06-Q2); đóng hộp thoại thì lỗi còn lại
     trên trang bằng ErrorState. Mức khác (toast, banner, inline) giao thẳng cho ErrorState. Giá trị ngoài
     danh mục coi là `internal.bug` (MHT-03), xác thực bằng bộ kiểm sinh sẵn. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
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
    // Đích focus trên trang lỗi khi đóng hộp thoại mà phần tử đã mở nó không còn trên trang
    // (hộp thoại mở tự động lúc nạp; liên kết của trang trước đã bị tháo). Duyệt vòng 2.
    focusFallback?: HTMLElement;
  }

  let { error, onretry, focusFallback }: Props = $props();

  const code = $derived(
    isAppError(error) ? error.code : ERROR_CODE["internal.bug"],
  );
  const asDialog = $derived(
    ERROR_CATALOG[code as keyof typeof ERROR_CATALOG].presentation === "dialog",
  );
  // Mỗi trang dựng lại thành phần này cho mỗi lần nạp lỗi, nên mở hộp thoại một lần lúc dựng.
  let dialogOpen = $state(untrack(() => asDialog));
  // Dialog P-B07 trả focus về phần tử đã mở nếu còn trên trang; không còn thì focus rơi về BODY.
  let wasOpen = untrack(() => dialogOpen);
  $effect(() => {
    const open = dialogOpen;
    if (wasOpen && !open) void focusFallbackIfLost();
    wasOpen = open;
  });

  async function focusFallbackIfLost() {
    await tick();
    const doc = focusFallback?.ownerDocument;
    if (!focusFallback || !doc) return;
    if (doc.activeElement === null || doc.activeElement === doc.body) {
      focusFallback.focus();
    }
  }

  // Cùng câu mặc định với ErrorState: khóa `loi.<code>`, thiếu thì câu chung.
  const message = $derived.by(() => {
    const key = `loi.${code}`;
    const text = t(key);
    return text === key ? t("ui.basic.error_state.message") : text;
  });
</script>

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

{#if !dialogOpen}
  <ErrorState {error} {onretry} />
{/if}

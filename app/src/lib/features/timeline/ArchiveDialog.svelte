<!-- Hỏi lại trước khi đưa cảnh hoặc Arc vào Lưu trữ (phiếu P-B70). Chỉ nêu điều màn này biết. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";

  interface Props {
    open: boolean;
    // Chữ đã qua t().
    title: string;
    lead: string;
    confirm: string;
    // Số Chương thuộc Arc; null thì không hiện dòng này.
    chapterCount: number | null;
    // Đang chờ lõi: hộp ở lại và không gửi thêm.
    busy: boolean;
    // Câu báo của lượt gửi vừa lỗi, đã qua t(); rỗng khi không có.
    error: string;
    onconfirm: () => void;
  }

  let {
    open = $bindable(),
    title,
    lead,
    confirm,
    chapterCount,
    busy,
    error,
    onconfirm,
  }: Props = $props();

  let cancelSlot = $state<HTMLElement>();

  // Hộp vừa mở đưa focus vào nút ×; thao tác xóa thì bắt đầu ở «Hủy» như bản sao.
  $effect(() => {
    if (open)
      void tick().then(() => cancelSlot?.querySelector("button")?.focus());
  });
</script>

<Dialog {busy} bind:open {title}>
  <p>{lead}</p>
  {#if chapterCount !== null}
    <p>{t("timeline.archive.chapters", { count: chapterCount })}</p>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#snippet footer()}
    <span bind:this={cancelSlot}>
      <Button
        label={t("timeline.cancel")}
        disabled={busy}
        onclick={() => (open = false)}
      />
    </span>
    <span class="danger">
      <Button
        label={confirm}
        variant="primary"
        disabled={busy}
        onclick={onconfirm}
      />
    </span>
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 var(--space-2);
  }

  /* `.btn.dng` */
  .danger :global(button) {
    border-color: var(--color-error);
    background: var(--color-error);
    color: var(--color-paper);
  }

  .error {
    margin: 0;
    color: var(--color-error);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>

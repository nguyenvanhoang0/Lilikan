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
    onconfirm: () => void;
  }

  let {
    open = $bindable(),
    title,
    lead,
    confirm,
    chapterCount,
    onconfirm,
  }: Props = $props();

  let cancelSlot = $state<HTMLElement>();

  // Hộp vừa mở đưa focus vào nút ×; thao tác xóa thì bắt đầu ở «Hủy» như bản sao.
  $effect(() => {
    if (open)
      void tick().then(() => cancelSlot?.querySelector("button")?.focus());
  });
</script>

<Dialog bind:open {title}>
  <p>{lead}</p>
  {#if chapterCount !== null}
    <p>{t("timeline.archive.chapters", { count: chapterCount })}</p>
  {/if}
  {#snippet footer()}
    <span bind:this={cancelSlot}>
      <Button label={t("timeline.cancel")} onclick={() => (open = false)} />
    </span>
    <span class="danger">
      <Button label={confirm} variant="primary" onclick={onconfirm} />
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
</style>

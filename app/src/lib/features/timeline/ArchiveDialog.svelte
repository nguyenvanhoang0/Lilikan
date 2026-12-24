<!-- Hỏi lại trước khi đưa cảnh hoặc Arc vào Lưu trữ (phiếu P-B70). Chỉ nêu điều màn này biết. -->
<script lang="ts">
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
</script>

<Dialog bind:open {title}>
  <p>{lead}</p>
  {#if chapterCount !== null}
    <p>{t("timeline.archive.chapters", { count: chapterCount })}</p>
  {/if}
  {#snippet footer()}
    <Button label={t("timeline.cancel")} onclick={() => (open = false)} />
    <Button label={confirm} variant="primary" onclick={onconfirm} />
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 var(--space-2);
  }
</style>

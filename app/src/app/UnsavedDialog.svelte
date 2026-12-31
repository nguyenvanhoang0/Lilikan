<!-- Hộp «… khi chưa lưu?» dùng chung (phiếu P-E60, P-F25); việc chờ và trả lời ở `UnsavedQuestion`. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../lib/i18n/translate";
  import Button from "../lib/ui/basic/Button.svelte";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import type { UnsavedQuestion } from "./unsaved-question.svelte";

  let { question }: { question: UnsavedQuestion } = $props();

  let stayButton = $state<HTMLSpanElement>();
  const words = $derived(
    {
      close: {
        title: t("studio.close.title"),
        description: t("studio.close.description"),
        discard: t("studio.close.discard"),
      },
      leave: {
        title: t("shell.unsaved.leave_title"),
        description: t("shell.unsaved.leave_description"),
        discard: t("shell.unsaved.discard"),
      },
      switch: {
        title: t("shell.unsaved.switch_title"),
        description: t("shell.unsaved.switch_description"),
        discard: t("shell.unsaved.discard"),
      },
    }[question.purpose],
  );

  // Mở thì focus vào nút chính, để Enter là ở lại. Hộp đang mở thì yêu cầu mới chỉ đưa focus về hộp, như hộp của
  // Soạn thảo.
  let shown = false;
  $effect(() => {
    void question.requests;
    const opening = question.open && !shown;
    shown = question.open;
    if (question.open)
      void tick().then(() => {
        const dialog = stayButton?.closest("dialog");
        if (opening || !dialog?.contains(dialog.ownerDocument.activeElement))
          stayButton?.querySelector("button")?.focus();
      });
  });
</script>

<Dialog
  bind:open={question.open}
  title={words.title}
  oncancel={() => question.stay()}
>
  <p>{words.description}</p>
  {#snippet footer()}
    <span class="danger">
      <Button label={words.discard} onclick={() => void question.drop()} />
    </span>
    <span bind:this={stayButton}>
      <Button
        variant="primary"
        label={t("studio.close.stay")}
        onclick={() => question.stay()}
      />
    </span>
  {/snippet}
</Dialog>

<style>
  /* Nút bỏ chữ: màu cảnh báo tô tại chỗ, như hộp xem trước của Lưu trữ (P-F28). */
  .danger :global(button) {
    border-color: var(--color-error);
    background: var(--color-error);
    color: var(--color-paper);
  }
</style>

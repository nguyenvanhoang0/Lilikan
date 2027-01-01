<!-- Thẻ việc nền của nhập gói và xuất Markdown (phiếu P-B85; B4 mục 7) ở góc dưới phải, thu gọn được. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import BackgroundJob from "../../ui/basic/BackgroundJob.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import {
    jobActive,
    jobTrouble,
    type MapTransferError,
    type TransferError,
    type TransferJob,
  } from "./transfer";

  interface Props {
    job: TransferJob;
    // Câu của việc đã xong, đã có số.
    doneStatus: string;
    // Thay câu đếm mục khi việc không có số mục để đếm.
    runningStatus?: string;
    // Câu khi việc bị dừng, nhận câu chung của mã lỗi.
    stoppedMessage?: (message: string) => string;
    mapError: MapTransferError;
    // Đang không ghi được: nút chạy lại mờ đi.
    blocked: boolean;
    onaction: (action: TransferError["action"]) => void;
    oncancel: () => void;
    onclose: () => void;
    // Nút «Mở thư mục» của việc xuất đã xong.
    onopenfolder?: () => void;
  }

  let {
    job,
    doneStatus,
    runningStatus,
    stoppedMessage = (message) => message,
    mapError,
    blocked,
    onaction,
    oncancel,
    onclose,
    onopenfolder,
  }: Props = $props();

  let slot: HTMLDivElement;
  let chip = $state<HTMLButtonElement>();
  let minimized = $state(false);

  const active = $derived(jobActive(job));
  const error = $derived(job.error ? mapError(job.error) : null);
  const trouble = $derived(jobTrouble(job));
  const alarming = $derived(job.phase === "failed" || trouble !== null);
  const status = $derived(
    job.phase === "done"
      ? doneStatus
      : job.phase === "running" && runningStatus !== undefined
        ? runningStatus
        : t(`settings.job.${job.phase}`, { count: job.item_count }),
  );
  const message = $derived.by(() => {
    if (trouble) return mapError(trouble).message;
    if (error)
      return job.phase === "cancelled"
        ? stoppedMessage(error.message)
        : error.message;
    return job.phase === "running" ? t("settings.job.keep_writing") : undefined;
  });

  export function focus(): void {
    slot.focus();
  }

  async function setMinimized(value: boolean): Promise<void> {
    minimized = value;
    await tick();
    if (value) chip?.focus();
    else focus();
  }

  // Nút đang có focus biến mất khi việc đổi trạng thái: giữ focus ở thẻ.
  $effect.pre(() => {
    void job.phase;
    if (!slot?.contains(slot.ownerDocument.activeElement)) return;
    void tick().then(() => {
      if (slot && slot.ownerDocument.activeElement === slot.ownerDocument.body)
        focus();
    });
  });
</script>

<div class="slot" bind:this={slot} tabindex="-1" data-job-slot>
  {#if minimized}
    <button
      bind:this={chip}
      type="button"
      class="chip"
      class:failed={alarming}
      onclick={() => void setMinimized(false)}
    >
      <strong>{job.title}</strong><span>{status}</span>
    </button>
  {:else}
    <BackgroundJob
      title={job.title}
      {status}
      {message}
      running={active}
      failed={alarming}
      onminimize={() => void setMinimized(true)}
    >
      {#snippet actions()}
        {#if active}
          {#if job.checkError}
            <Button
              label={t("settings.job.check_again")}
              onclick={() => onaction("retry")}
            />
          {/if}
          <Button label={t("settings.common.cancel")} onclick={oncancel} />
        {:else}
          <Button label={t("settings.common.close")} onclick={onclose} />
          {#if job.phase === "done" && onopenfolder}
            <Button
              label={t("transfer.export.open_folder")}
              onclick={onopenfolder}
            />
          {/if}
          {#if error && error.action !== "close"}
            <Button
              variant="primary"
              label={error.label}
              disabled={blocked && error.action === "retry"}
              onclick={() => onaction(error.action)}
            />
          {/if}
        {/if}
      {/snippet}
    </BackgroundJob>
  {/if}
</div>

<style>
  /* Cùng chỗ và bề rộng với thẻ việc nền của Cài đặt (B4 `.job`: 340 px). */
  .slot {
    position: fixed;
    z-index: 2;
    inset-inline-end: var(--job-inset-end);
    inset-block-end: calc(var(--space-6) + var(--space-3));
    display: flex;
    justify-content: flex-end;
    inline-size: var(--job-width);
    border-radius: var(--radius-control);
  }

  .slot:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .chip {
    display: flex;
    gap: var(--space-2);
    min-inline-size: 0;
    min-block-size: var(--control-height);
    align-items: center;
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: var(--font-size-label) / var(--line-height-label) var(--font-ui);
    cursor: pointer;
  }

  .chip strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chip span {
    flex: none;
    max-inline-size: 60%;
    text-align: start;
  }

  .failed {
    border-color: var(--color-error);
    background: var(--color-error-bg);
  }

  .chip:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>

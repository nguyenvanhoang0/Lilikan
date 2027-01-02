<!-- Thẻ việc nền của nối lại, dựng lại thư mục kho (phiếu P-F42, Phần 2 hàng 2b2). Lõi không có biên hủy nên thẻ không
     có nút Hủy. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import BackgroundJob from "../../ui/basic/BackgroundJob.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import { backupError } from "./backup-text";
  import type { RecoveryKind, RecoveryRun } from "./recovery-run.svelte";

  interface Props {
    recovery: RecoveryRun;
    onminimize: () => void;
    onclose: () => void;
    // Chọn lại thư mục cho đúng việc vừa lỗi.
    onchoose: (kind: RecoveryKind) => void;
  }

  let { recovery, onminimize, onclose, onchoose }: Props = $props();

  const job = $derived(recovery.run.job);
  const error = $derived(job?.status.error ?? null);
  const advice = $derived(error ? backupError(error) : null);
  const message = $derived.by(() => {
    if (error?.code === "vault.id_mismatch")
      return t("settings.recovery.mismatch_description");
    if (advice) return advice.message;
    if (job?.status.phase === "done")
      return t("settings.recovery.success", {
        path: job.status.receipt?.vault_folder ?? "",
      });
    return recovery.run.unread
      ? t("settings.recovery.unread", { job: title })
      : t("settings.job.keep_writing");
  });
  const title = $derived(
    job ? t(`settings.recovery.job.${job.intent.kind}`) : "",
  );
</script>

{#if job}
  <BackgroundJob
    {title}
    status={t(`settings.job.${job.status.phase}`, {
      count: job.status.item_count,
    })}
    running={job.status.phase === "running"}
    failed={error !== null}
    {message}
    {onminimize}
  >
    {#snippet actions()}
      {#if recovery.run.polling === null}
        <Button label={t("settings.common.close")} onclick={onclose} />
        {#if advice?.action === "retry" || advice?.action === "choose"}
          <Button
            variant="primary"
            label={advice.label}
            busy={recovery.run.busy}
            onclick={() => {
              if (advice.action === "choose") onchoose(job.intent.kind);
              else void recovery.submit(job.intent);
            }}
          />
        {/if}
      {:else if recovery.run.unread}
        <Button
          variant="primary"
          label={t("settings.backup.retry")}
          onclick={() => recovery.run.askNow()}
        />
      {/if}
    {/snippet}
  </BackgroundJob>
{/if}

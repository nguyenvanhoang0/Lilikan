<script lang="ts">
  import { untrack } from "svelte";
  import type {
    BackupRecoverySource,
    JobSubmission,
  } from "../../bridge/backup-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import type { OpId } from "../../types/gen/OpId";
  import { PARAMS } from "../../types/gen/params";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import {
    asAppError,
    backupError,
    middlePath,
    unansweredSubmission,
  } from "./backup-text";

  interface Props {
    sample: BackupRecoverySource;
    relink: boolean;
    rebuild: boolean;
    pending: boolean;
    onclose: () => void;
    ondone: () => void;
  }

  let {
    sample,
    relink = $bindable(),
    rebuild = $bindable(),
    pending = $bindable(),
    onclose,
    ondone,
  }: Props = $props();
  let destination = $state<string | null>(null);
  let error = $state<AppError | null>(null);
  let failureOpen = $state(false);
  let result = $state<string | null>(null);
  let resultOpen = $state(false);
  type RecoveryKind = "relink" | "rebuild";
  interface RecoveryAttempt {
    kind: RecoveryKind;
    folder: string;
    opId: OpId;
    jobId: string | null;
  }

  let retryKind = $state<RecoveryKind>("relink");
  let attempt: RecoveryAttempt | null = null;

  function showError(failure: AppError) {
    error = failure;
    failureOpen = true;
  }

  async function runResult(jobId: string) {
    const req = { job_id: jobId };
    let status = await sample.commands.vaultJobStatus(req);
    while (status.phase === "queued" || status.phase === "running") {
      await new Promise<void>((resolve) =>
        globalThis.setTimeout(resolve, PARAMS.goi.chu_ky_hoi_tien_do),
      );
      status = await sample.commands.vaultJobStatus(req);
    }
    attempt = null;
    if (status.error) {
      showError(status.error);
    } else if (status.phase === "done" && status.receipt?.vault_folder) {
      result = status.receipt.vault_folder;
      resultOpen = true;
    }
  }

  async function recover(kind: RecoveryKind) {
    if (pending) return;
    if (attempt !== null && attempt.kind !== kind) {
      failureOpen = true;
      return;
    }
    pending = true;
    retryKind = kind;
    try {
      if (attempt === null) {
        const folder =
          kind === "relink" ? await sample.chooseFolder("relink") : destination;
        if (folder === null) {
          onclose();
          return;
        }
        attempt = { kind, folder, opId: newOpId(), jobId: null };
      }
      if (attempt.jobId === null) {
        const { folder, opId } = attempt;
        let submission: JobSubmission;
        try {
          submission = await (kind === "relink"
            ? sample.commands.vaultFolderRelink({
                vault_folder: folder,
                op_id: opId,
              })
            : sample.commands.vaultRebuildFolder({
                destination: folder,
                op_id: opId,
              }));
        } catch (reason) {
          const failure = asAppError(reason);
          // Giữ cả đích lẫn ID tới khi có kết quả cho lượt gửi (MHT-06).
          if (!unansweredSubmission(failure)) attempt = null;
          showError(failure);
          return;
        }
        if (submission.status === "cancelled") {
          attempt = null;
          onclose();
          return;
        }
        attempt.jobId = submission.job_id;
      }
      // Có biên nhận rồi thì lỗi đọc chỉ yêu cầu đọc lại việc cũ.
      await runResult(attempt.jobId);
    } catch (reason) {
      showError(asAppError(reason));
    } finally {
      pending = false;
    }
  }

  $effect(() => {
    if (relink) {
      relink = false;
      untrack(() => void recover("relink"));
    }
  });

  async function choose() {
    destination = (await sample.chooseFolder("rebuild")) ?? destination;
  }

  function startRebuild() {
    rebuild = false;
    void recover("rebuild");
  }

  function closeRebuild() {
    rebuild = false;
    destination = null;
  }
</script>

<Dialog
  bind:open={rebuild}
  title={t("settings.recovery.rebuild_title")}
  oncancel={closeRebuild}
>
  <p>{t("settings.recovery.rebuild_description")}</p>
  <div class="target">
    <strong>{t("settings.recovery.destination")}</strong>
    <span class="path" title={destination ?? undefined}>
      {destination
        ? middlePath(destination)
        : t("settings.recovery.no_destination")}
    </span>
    <Button
      label={t("settings.recovery.choose")}
      onclick={() => void choose()}
    />
  </div>
  {#snippet footer()}
    <Button label={t("settings.common.cancel")} onclick={closeRebuild} />
    <Button
      variant="primary"
      label={t("settings.recovery.rebuild_confirm")}
      disabled={destination === null || pending}
      onclick={startRebuild}
    />
  {/snippet}
</Dialog>

{#if error}
  {@const presentation = backupError(error)}
  <Dialog
    bind:open={failureOpen}
    title={error.code === "vault.id_mismatch"
      ? t("settings.recovery.mismatch")
      : t("settings.backup.error_title")}
    oncancel={onclose}
  >
    <p role="alert">
      {error.code === "vault.id_mismatch"
        ? t("settings.recovery.mismatch_description")
        : presentation.message}
    </p>
    {#snippet footer()}
      <Button
        label={t("settings.common.cancel")}
        onclick={() => {
          failureOpen = false;
          onclose();
        }}
      />
      <Button
        variant="primary"
        label={presentation.label}
        onclick={() => {
          failureOpen = false;
          if (presentation.action === "close") onclose();
          else if (attempt !== null || retryKind === "relink")
            void recover(retryKind);
          else rebuild = true;
        }}
      />
    {/snippet}
  </Dialog>
{/if}

{#if result !== null}
  <Dialog
    bind:open={resultOpen}
    title={t(
      retryKind === "relink"
        ? "settings.recovery.relinked"
        : "settings.recovery.rebuilt",
    )}
    oncancel={ondone}
  >
    <p>{t("settings.recovery.success", { path: result })}</p>
    {#snippet footer()}
      <Button
        variant="primary"
        label={t("settings.common.done")}
        onclick={ondone}
      />
    {/snippet}
  </Dialog>
{/if}

<style>
  .target {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .path {
    flex: 1;
    min-inline-size: 0;
    padding: calc(var(--space-1) + var(--border-width)) var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
  }
  p,
  span {
    overflow-wrap: anywhere;
  }
</style>

<script lang="ts">
  import { untrack } from "svelte";
  import type {
    BackupSample,
    JobSubmission,
  } from "../../bridge/backup-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import { PARAMS } from "../../types/gen/params";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { asAppError, backupError, middlePath } from "./backup-text";

  interface Props {
    sample: BackupSample;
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
  let retryKind = $state<"relink" | "rebuild">("relink");

  async function runResult(submission: JobSubmission) {
    if (submission.status === "cancelled") return;
    const req = { job_id: submission.job_id };
    let status = await sample.commands.vaultJobStatus(req);
    while (status.phase === "queued" || status.phase === "running") {
      await new Promise<void>((resolve) =>
        globalThis.setTimeout(resolve, PARAMS.goi.chu_ky_hoi_tien_do),
      );
      status = await sample.commands.vaultJobStatus(req);
    }
    if (status.error) {
      error = status.error;
      failureOpen = true;
    } else if (status.phase === "done" && status.receipt?.vault_folder) {
      result = status.receipt.vault_folder;
      resultOpen = true;
    }
  }

  async function pickAndRelink() {
    if (pending) return;
    pending = true;
    retryKind = "relink";
    try {
      const path = await sample.chooseFolder("relink");
      if (path === null) onclose();
      else
        await runResult(
          await sample.commands.vaultFolderRelink({
            vault_folder: path,
            op_id: newOpId(),
          }),
        );
    } catch (reason) {
      error = asAppError(reason);
      failureOpen = true;
    } finally {
      pending = false;
    }
  }

  $effect(() => {
    if (relink) {
      relink = false;
      untrack(() => void pickAndRelink());
    }
  });

  async function choose() {
    destination = (await sample.chooseFolder("rebuild")) ?? destination;
  }

  async function startRebuild() {
    if (pending || destination === null) return;
    pending = true;
    retryKind = "rebuild";
    rebuild = false;
    try {
      await runResult(
        await sample.commands.vaultRebuildFolder({
          destination,
          op_id: newOpId(),
        }),
      );
    } catch (reason) {
      error = asAppError(reason);
      failureOpen = true;
    } finally {
      pending = false;
    }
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
    <span title={destination ?? undefined}>
      {destination
        ? middlePath(destination)
        : t("settings.backup.ask_destination")}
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
      onclick={() => void startRebuild()}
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
          else if (retryKind === "relink") void pickAndRelink();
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
  p,
  span {
    overflow-wrap: anywhere;
  }
</style>

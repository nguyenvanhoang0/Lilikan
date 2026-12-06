<script lang="ts">
  import { tick } from "svelte";
  import { vaultStatus } from "../lib/bridge/vault";
  import type { AppError } from "../lib/types/gen/AppError";
  import { ERROR_CATALOG } from "../lib/types/gen/error-catalog";
  import type { VaultStatusRes } from "../lib/types/gen/VaultStatusRes";
  import { errorMessage, t } from "./shell-text";

  let status = $state<VaultStatusRes | null>(null);
  let error = $state<AppError | null>(null);
  let pending = $state(false);
  let errorDialog: HTMLDialogElement;
  // Giữ lượt mở hộp thoại đến khi sự kiện close đã dọn xong trạng thái.
  let errorTrigger = $state<HTMLButtonElement | null>(null);
  const busy = $derived(pending || errorTrigger !== null);
  const errorPresentation = $derived(
    error &&
      ERROR_CATALOG[error.code as keyof typeof ERROR_CATALOG].presentation,
  );

  async function checkStatus(trigger: HTMLButtonElement, path: string | null) {
    if (busy) return;

    status = null;
    error = null;
    pending = true;

    try {
      status = await vaultStatus({ path });
    } catch (received) {
      // Bridge luôn chuẩn hóa giá trị bị từ chối thành AppError.
      error = received as AppError;
      if (errorPresentation === "dialog") {
        errorTrigger = trigger;
        await tick();
        errorDialog.showModal();
      }
    } finally {
      pending = false;
    }
  }

  function closeError() {
    const trigger = errorTrigger;
    error = null;
    errorTrigger = null;
    trigger?.focus();
  }
</script>

<main>
  <h1>{t("shell.vault_status.title")}</h1>
  <p>{t("shell.vault_status.description")} <code>vault_status</code>.</p>

  <div>
    <button
      type="button"
      aria-disabled={busy}
      onclick={(event) => void checkStatus(event.currentTarget, null)}
    >
      {t("shell.vault_status.invoke")}
    </button>
    <button
      type="button"
      aria-disabled={busy}
      onclick={(event) =>
        void checkStatus(event.currentTarget, "missing-vault")}
    >
      {t("shell.vault_status.simulate_error")}
    </button>
  </div>

  {#if pending}
    <p role="status">{t("shell.vault_status.pending")}</p>
  {:else if error && errorPresentation !== "dialog"}
    <p role="alert">{errorMessage(error.code)}</p>
  {:else if status}
    <section aria-label={t("shell.vault_status.result")}>
      <dl>
        <dt>{t("shell.vault_status.folder")}</dt>
        <dd>
          {t(
            status.folder_exists
              ? "shell.vault_status.exists"
              : "shell.vault_status.missing",
          )}
        </dd>
        <dt>{t("shell.vault_status.mode")}</dt>
        <dd>
          {t(
            status.read_only
              ? "shell.vault_status.read_only"
              : "shell.vault_status.read_write",
          )}
        </dd>
        <dt>{t("shell.vault_status.last_backup")}</dt>
        <dd>
          {status.last_backup_utc_ms === null
            ? t("shell.vault_status.no_backup")
            : new Date(status.last_backup_utc_ms).toLocaleString("vi-VN")}
        </dd>
      </dl>
    </section>
  {:else if !error}
    <p>{t("shell.vault_status.empty")}</p>
  {/if}

  <dialog
    bind:this={errorDialog}
    aria-labelledby="vault-error-title"
    aria-describedby="vault-error-message"
    onclose={closeError}
  >
    {#if error && errorPresentation === "dialog"}
      <h2 id="vault-error-title">{t("shell.vault_status.failed")}</h2>
      <p id="vault-error-message">{errorMessage(error.code)}</p>
      <form method="dialog">
        <button type="submit">{t("shell.vault_status.close")}</button>
      </form>
    {/if}
  </dialog>
</main>

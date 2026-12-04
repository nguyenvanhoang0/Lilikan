<script lang="ts">
  import { vaultStatus, type VaultStatusRes } from "../lib/bridge/vault";
  import type { AppError } from "../lib/types/gen/AppError";
  import { t } from "./shell-text";

  let status = $state<VaultStatusRes | null>(null);
  let error = $state<AppError | null>(null);
  let pending = $state(false);

  async function checkStatus(path?: string) {
    status = null;
    error = null;
    pending = true;

    try {
      status = await vaultStatus(path === undefined ? {} : { path });
    } catch (received) {
      // Bridge luôn chuẩn hóa giá trị bị từ chối thành AppError.
      error = received as AppError;
    } finally {
      pending = false;
    }
  }
</script>

<main>
  <h1>{t("shell.vault_status.title")}</h1>
  <p>{t("shell.vault_status.description")} <code>vault_status</code>.</p>

  <div>
    <button type="button" disabled={pending} onclick={() => void checkStatus()}>
      {t("shell.vault_status.invoke")}
    </button>
    <button
      type="button"
      disabled={pending}
      onclick={() => void checkStatus("missing-vault")}
    >
      {t("shell.vault_status.simulate_error")}
    </button>
  </div>

  {#if error}
    <p role="alert">
      {t("shell.vault_status.failed")} · <code>{error.code}</code>
    </p>
  {:else if pending}
    <p role="status">{t("shell.vault_status.pending")}</p>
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
  {:else}
    <p>{t("shell.vault_status.empty")}</p>
  {/if}
</main>

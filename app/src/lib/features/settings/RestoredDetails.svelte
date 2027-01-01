<!-- Bước «Đã phục hồi»: bản cũ cất ở đâu, thiết lập có mất không, nơi sao lưu trước đây (phiếu P-G11, ca 9, 10). -->
<script lang="ts">
  import type { JobReceipt } from "../../bridge/backup-commands";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import { shownPath } from "./vault-path";

  interface Props {
    receipt: JobReceipt;
    // Kho vừa thay đã mở lại: trước đó chưa có kho nào để mở chỗ cất hay đổi nơi sao lưu.
    ready: boolean;
    // Nơi sao lưu tác giả đã chọn ở bước này.
    destination: string | null;
    onkeep: () => void;
    onchoose: () => Promise<unknown>;
    onshow: () => Promise<unknown>;
  }

  let { receipt, ready, destination, onkeep, onchoose, onshow }: Props =
    $props();
  let busy = $state(false);
  let failure = $state<unknown>(null);
  const waiting = $derived(receipt.replaced === true && !ready);

  async function run(action: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    failure = null;
    try {
      await action();
    } catch (received) {
      failure = received;
    } finally {
      busy = false;
    }
  }
</script>

{#if receipt.old_copy_kept}
  <div class="row" data-old-copy>
    <p>{t("settings.restore.replace.old_copy")}</p>
    <Button
      label={t("settings.restore.replace.show")}
      disabled={waiting || busy}
      onclick={() => void run(onshow)}
    />
  </div>
{/if}
{#if receipt.settings_lost}
  <p>{t("settings.restore.replace.settings_lost")}</p>
{/if}
{#if destination !== null}
  <p role="status">
    {t("settings.restore.destination.chosen", {
      path: shownPath(destination),
    })}
  </p>
{:else if receipt.backup_destination}
  <div class="row" data-previous-destination>
    <p>
      {t("settings.restore.destination.previous", {
        path: shownPath(receipt.backup_destination),
      })}
    </p>
    <Button
      label={t("settings.restore.destination.keep")}
      disabled={waiting || busy}
      onclick={onkeep}
    />
    <Button
      label={t("settings.restore.destination.choose")}
      disabled={waiting || busy}
      onclick={() => void run(onchoose)}
    />
  </div>
{/if}
{#if failure !== null}<ErrorState error={failure} />{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-block-end: var(--space-3);
  }
  .row p {
    flex: 1 1 calc(var(--space-6) * 6);
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
  }
  p:not(.row p) {
    margin-block-end: var(--space-3);
  }
</style>

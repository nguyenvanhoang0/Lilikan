<!-- Chương đọc lỗi: kiểm kho đang mở, hỏng thật thì có lối phục hồi (phiếu P-G11, ca 6c). -->
<script lang="ts">
  import { untrack } from "svelte";
  import {
    mayBeDamaged,
    vaultDamage,
  } from "../lib/features/settings/vault-damage.svelte";
  import { t } from "../lib/i18n/translate";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";

  interface Props {
    error: unknown;
    // Tên Chương đang đọc lỗi, để hộp phục hồi nói rõ.
    title: string;
  }

  let { error, title }: Props = $props();
  const damage = vaultDamage();
  const suspect = $derived(damage !== undefined && mayBeDamaged(error));
  let busy = $state(false);
  let failure = $state<unknown>(null);

  $effect(() => {
    if (suspect) untrack(() => void damage?.inspect(null));
  });

  async function restore() {
    if (busy || !damage) return;
    busy = true;
    failure = null;
    try {
      await damage.restore(title);
    } catch (received) {
      failure = received;
    } finally {
      busy = false;
    }
  }
</script>

{#if suspect && damage?.state === "damaged"}
  <div class="damaged" data-damaged-chapter>
    <p role="status">{t("shell.vault.damaged.chapter")}</p>
    <Button
      label={t("shell.vault.restore")}
      {busy}
      onclick={() => void restore()}
    />
    {#if damage.problem !== null}<p role="alert">{damage.problem}</p>{/if}
    {#if failure !== null}<ErrorState error={failure} />{/if}
  </div>
{:else if suspect && damage?.state === "busy"}
  <p class="damaged" role="status">{t("shell.vault.damaged.busy")}</p>
{/if}

<style>
  .damaged {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    font: var(--font-size-body) / var(--line-height-body) var(--font-ui);
  }
  p {
    margin: 0;
  }
</style>

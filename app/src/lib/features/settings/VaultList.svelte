<!-- Các kho trên máy (phiếu P-G43, ca 8, 10): tên thư mục, lần mở cuối, «Mở»; và lối «Mở kho khác…». Bản thiết kế
     P10 chưa vẽ danh sách này; hàng theo khuôn danh sách của khối «Kho và sao lưu». -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import { backupDate, middlePath } from "./backup-text";
  import type { VaultRegistryItem } from "../../types/gen/VaultRegistryItem";
  import { vaultKey, type VaultListSource } from "./vault-list";
  import { folderName, shownPath } from "./vault-path";

  interface Props {
    source: VaultListSource;
    // Đổi khi kho đang mở đổi hoặc vừa phục hồi xong một kho: đọc lại danh sách.
    current: string | null;
    added: string | null;
    onopen: (item: VaultRegistryItem) => void;
  }

  let { source, current, added, onopen }: Props = $props();

  const titleId = $props.id();

  $effect(() => {
    void [current, added];
    untrack(() => source.reload());
  });
</script>

<div class="vaults" data-vault-list>
  <div class="head">
    <h4 id={titleId}>{t("settings.vault.list")}</h4>
    <Button
      label={t("settings.vault.open_other")}
      disabled={source.busy}
      onclick={source.onother}
    />
  </div>
  {#if source.pickError !== null}
    <ErrorState error={source.pickError} />
  {/if}
  {#if source.error !== null}
    <ErrorState error={source.error} onretry={source.reload} />
  {/if}
  <ul aria-labelledby={titleId}>
    {#each source.items as item (vaultKey(item))}
      {@const name = folderName(item.vault_folder)}
      <li aria-label={name} data-current={item.is_current || undefined}>
        <div class="names">
          <strong title={shownPath(item.vault_folder)}>{name}</strong>
          <span class="path">{middlePath(shownPath(item.vault_folder))}</span>
          <span class="path">
            {item.last_opened_utc_ms === null
              ? t("settings.vault.never_opened")
              : t("settings.vault.last_opened", {
                  date: backupDate(item.last_opened_utc_ms),
                })}
            {#if item.copy_of !== null}
              · {t("settings.vault.copy")}
            {:else if item.primary_folder !== null}
              · {t("settings.vault.replaced")}
            {/if}
            {#if !item.folder_exists}
              · {t("settings.vault.folder_missing")}
            {/if}
          </span>
        </div>
        {#if item.is_current}
          <span class="current">{t("settings.vault.current")}</span>
        {:else}
          <Button
            label={t("settings.vault.open")}
            disabled={source.busy}
            onclick={() => onopen(item)}
          />
        {/if}
      </li>
    {/each}
  </ul>
</div>

<style>
  .vaults {
    margin-block-start: var(--space-3);
    padding-inline-start: var(--space-3);
  }

  .head,
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  h4 {
    margin: 0;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    font-weight: var(--font-weight-strong);
  }

  ul {
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    padding-block: var(--space-2);
    border-block-start: 1px solid var(--color-line);
  }

  .names {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .path,
  .current {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .current {
    flex: none;
  }
</style>

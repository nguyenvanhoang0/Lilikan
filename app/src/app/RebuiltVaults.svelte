<!-- Các kho tìm lại được sau khi sổ kho bị mất (phiếu P-C47, ca 2b, 2c). Không đoán kho nào đang viết: nêu lần sửa
     cuối và số Chương để tác giả nhận ra. Bản thiết kế chưa vẽ màn này; hàng theo khuôn danh sách kho ở Cài đặt. -->
<script lang="ts">
  import { backupDate } from "../lib/features/settings/backup-text";
  import { vaultKey } from "../lib/features/settings/vault-list";
  import { folderName, shownPath } from "../lib/features/settings/vault-path";
  import { t } from "../lib/i18n/translate";
  import type { VaultRegistryItem } from "../lib/types/gen/VaultRegistryItem";
  import Button from "../lib/ui/basic/Button.svelte";

  interface Props {
    vaults: readonly VaultRegistryItem[];
    busy: boolean;
    onopen: (item: VaultRegistryItem) => void;
  }

  let { vaults, busy, onopen }: Props = $props();

  function facts(item: VaultRegistryItem): string[] {
    const edited = item.last_modified_utc_ms;
    return [
      ...(edited === null
        ? []
        : [t("shell.vault.last_modified", { date: backupDate(edited) })]),
      ...(item.chapter_count === null
        ? [t("shell.vault.unread")]
        : [t("library.count.chapters", { count: item.chapter_count })]),
      ...(item.folder_exists ? [] : [t("settings.vault.folder_missing")]),
    ];
  }
</script>

<ul aria-label={t("settings.vault.list")} data-rebuilt-vaults>
  {#each vaults as item (vaultKey(item))}
    {@const name = folderName(item.vault_folder)}
    <li aria-label={name}>
      <div class="names">
        <strong>{name}</strong>
        <span>{shownPath(item.vault_folder)}</span>
        <span>{facts(item).join(" · ")}</span>
      </div>
      <Button
        label={t("settings.vault.open")}
        {busy}
        onclick={() => onopen(item)}
      />
    </li>
  {/each}
</ul>

<style>
  ul {
    inline-size: 100%;
    max-inline-size: 36rem;
    margin: 0 0 var(--space-3);
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding-block: var(--space-2);
    border-block-start: 1px solid var(--color-line);
  }

  .names {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  span {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>

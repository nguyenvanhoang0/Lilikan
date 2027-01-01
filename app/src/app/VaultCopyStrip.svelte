<!-- Dải báo đang ở kho bản sao hoặc kho cũ (phiếu P-G43, ca 8b), ở đầu Thư viện và Soạn thảo. Bản thiết kế chưa vẽ. -->
<script lang="ts">
  import { backupDate } from "../lib/features/settings/backup-text";
  import { folderName, shownPath } from "../lib/features/settings/vault-path";
  import { t } from "../lib/i18n/translate";
  import type { VaultRegistryItem } from "../lib/types/gen/VaultRegistryItem";
  import Button from "../lib/ui/basic/Button.svelte";
  import MenuButton from "../lib/ui/overlay/MenuButton.svelte";

  interface Props {
    item: VaultRegistryItem;
    // Kho chính mà «Về kho đang viết» mở.
    primary: string;
    // Nơi sao lưu riêng của kho cũ, khi đang hỏi có dùng tiếp không.
    asking: string | null;
    busy: boolean;
    onreturn: () => void;
    onkeep: () => void;
    ontake: () => void;
    onchoose: () => void;
  }

  let {
    item,
    primary,
    asking,
    busy,
    onreturn,
    onkeep,
    ontake,
    onchoose,
  }: Props = $props();

  // Đã có chữ mới ở bản sao: nói trước rằng lần sau app không vào đây (phiếu P-F88, ca 24).
  const written = $derived(
    item.copy_of !== null && item.last_written_utc_ms !== null,
  );
  const notice = $derived(
    item.copy_of === null
      ? t("shell.vault.copy.replaced", { name: folderName(primary) })
      : written
        ? t("shell.vault.copy.written", { name: folderName(primary) })
        : t("shell.vault.copy.notice", {
            date: backupDate(item.copy_of.backup_utc_ms),
          }),
  );
</script>

<div
  class="strip"
  role="region"
  aria-label={t(
    item.copy_of === null
      ? "shell.vault.copy.label_replaced"
      : "shell.vault.copy.label",
  )}
  data-vault-copy
>
  <p title={shownPath(primary)}>{notice}</p>
  {#if written}
    <Button
      label={t("shell.vault.copy.keep")}
      disabled={busy}
      onclick={onkeep}
    />
  {/if}
  <Button
    label={t("shell.vault.copy.return")}
    disabled={busy}
    onclick={onreturn}
  />
  {#if !written}
    <MenuButton
      variant="quiet"
      label={t("shell.vault.copy.more")}
      items={[
        { id: "keep", label: t("shell.vault.copy.keep"), disabled: busy },
      ]}
      onselect={onkeep}
    >
      <span aria-hidden="true">⋯</span>
    </MenuButton>
  {/if}
  {#if asking !== null}
    <div class="ask" role="status">
      <p>{t("shell.vault.copy.old_backup", { path: shownPath(asking) })}</p>
      <Button
        label={t("shell.vault.copy.take_backup")}
        disabled={busy}
        onclick={ontake}
      />
      <Button
        label={t("shell.vault.copy.choose_backup")}
        disabled={busy}
        onclick={onchoose}
      />
    </div>
  {/if}
</div>

<style>
  .strip,
  .ask {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .strip {
    flex: none;
    margin-block-end: var(--space-4);
    padding: var(--space-2) var(--space-4);
    border-block-end: 1px solid var(--color-line);
    background: var(--color-bg-side);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .ask {
    flex: 1 0 100%;
  }

  p {
    flex: 1 1 auto;
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>

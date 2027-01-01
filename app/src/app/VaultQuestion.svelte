<!--
  Hỏi khi tác giả chọn một thư mục chưa có trong sổ kho của máy (phiếu P-E71): nói app nhận ra gì ở đó rồi để
  tác giả chọn. Khuôn hộp theo A11 §3; A19 hình 4a chưa vẽ các hộp này.
-->
<script lang="ts">
  import {
    backupDate,
    backupError,
  } from "../lib/features/settings/backup-text";
  import { t } from "../lib/i18n/translate";
  import type { AppError } from "../lib/types/gen/AppError";
  import type { VaultFolderBackup } from "../lib/types/gen/VaultFolderBackup";
  import Button from "../lib/ui/basic/Button.svelte";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import type { VaultPurpose } from "./vault-purpose";

  interface Props {
    folder: string;
    purpose: VaultPurpose;
    backup: VaultFolderBackup;
    // Lỗi khi vừa thử dựng kho ở đây: chỉ còn lối chọn thư mục khác (phiếu P-F88, ca 4b).
    refused?: AppError;
    oncancel: () => void;
    oncreate: () => void;
    // Chọn thư mục khác cho cùng việc.
    onpick: () => void;
    onrestore: () => void;
    // Mở kho đang có trên máy.
    onopen: (folder: string) => void;
    // Chỉ có khi đang mở kho: gói của một Truyện thì nhập vào kho đó (phiếu P-F88, ca 21).
    onimport?: () => void;
  }

  let {
    folder,
    purpose,
    backup,
    refused,
    oncancel,
    oncreate,
    onpick,
    onrestore,
    onopen,
    onimport,
  }: Props = $props();

  const title = $derived(
    refused
      ? t("shell.vault.found.in_use_title")
      : backup.kind === "none"
        ? t(
            purpose === "restore"
              ? "shell.vault.found.nothing_title"
              : "shell.vault.found.create_title",
          )
        : t(`shell.vault.found.${backup.kind}_title`),
  );
  // Gói cũ không ghi số Truyện: chỉ nêu ngày.
  const summary = $derived.by(() => {
    const newest = backup.kind === "library" ? backup.generations[0] : null;
    if (!newest) return null;
    const date = backupDate(newest.published_utc_ms);
    return newest.story_count === null
      ? t("shell.vault.found.library_date", { date })
      : t("shell.vault.found.library_summary", {
          count: newest.story_count,
          date,
        });
  });
</script>

<Dialog open primaryOnOpen {title} size="medium" {oncancel}>
  <p class="path">{folder}</p>
  {#if refused}
    <p role="alert">{backupError(refused).message}</p>
  {:else if backup.kind === "library"}
    <p>{summary}</p>
    {#if backup.newer_unreadable}
      <p>{t("shell.vault.found.newer_unreadable")}</p>
    {/if}
    {#if backup.other_vaults}
      <p>{t("shell.vault.found.other_vaults")}</p>
    {/if}
    {#if backup.registered_folder !== null}
      <p>
        {t("shell.vault.found.registered", { path: backup.registered_folder })}
      </p>
    {/if}
    {#if purpose === "create"}
      <p>{t("shell.vault.found.keeps_backup")}</p>
    {/if}
  {:else if backup.kind === "unreadable"}
    <p role="alert">{backupError(backup.error).message}</p>
    <p>{t("shell.vault.found.unreadable_hint")}</p>
  {:else if backup.kind === "stories_only"}
    <p>
      {t(
        onimport
          ? "shell.vault.found.stories_only_import"
          : "shell.vault.found.stories_only_hint",
      )}
    </p>
  {:else}
    <p>
      {t(
        purpose === "restore"
          ? "shell.vault.found.nothing_hint"
          : "shell.vault.found.create_hint",
      )}
    </p>
  {/if}
  {#snippet footer()}
    <Button label={t("settings.common.cancel")} onclick={oncancel} />
    {#if refused}
      <Button
        variant="primary"
        label={t("settings.backup.choose_other")}
        onclick={onpick}
      />
    {:else if backup.kind === "library"}
      {@const registered = backup.registered_folder}
      {#if purpose === "create"}
        <Button
          label={t("shell.vault.found.create_anyway")}
          onclick={oncreate}
        />
      {/if}
      {#if registered !== null}
        <!-- Bản sao lưu của chính một kho trên máy: vẫn dựng được kho thứ hai từ nó (P-G43, ca 9b). -->
        <Button
          label={t("shell.vault.found.restore_copy")}
          onclick={onrestore}
        />
        <Button
          variant="primary"
          label={t("shell.vault.found.open_registered")}
          onclick={() => onopen(registered)}
        />
      {:else}
        <Button
          variant="primary"
          label={t("shell.vault.found.restore")}
          onclick={onrestore}
        />
      {/if}
    {:else if backup.kind === "unreadable" || (backup.kind === "none" && purpose === "restore")}
      <Button
        variant="primary"
        label={t("settings.backup.choose_other")}
        onclick={onpick}
      />
    {:else if backup.kind === "stories_only" && onimport}
      <Button
        variant="primary"
        label={t("library.page.import")}
        onclick={onimport}
      />
    {:else}
      <Button
        variant="primary"
        label={t("shell.vault.found.create")}
        onclick={oncreate}
      />
    {/if}
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 var(--space-3);
    overflow-wrap: anywhere;
  }

  .path {
    font-weight: var(--font-weight-strong);
  }
</style>

<!-- Bảng độ phủ sao lưu theo phạm vi ở Cài đặt › Dữ liệu (B4; tách từ `SettingsPage`, phiếu P-F42). Nhiều Truyện thì
     chỉ hiện Truyện cần chú ý, phần còn lại sau «Xem cả». -->
<script lang="ts">
  import { scopeKey } from "../../bridge/backup-commands";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { backupDate, oldBackupsNote } from "./backup-text";
  import CoverageRow from "./CoverageRow.svelte";
  import { rowsInShort, type ScopeRow } from "./scope-rows";
  import StateMark from "./StateMark.svelte";

  interface Props {
    rows: readonly ScopeRow[];
    // Gói nằm trong thư mục kho đang mất: chưa biết có gói hay không.
    unread: boolean;
    disabled: boolean;
    // Vì sao chưa sao lưu được, làm chú giải của nút.
    reason: string | undefined;
    // Dòng tác giả vừa bấm.
    kept: string | null;
    onbackup: (row: ScopeRow) => void;
  }

  let { rows, unread, disabled, reason, kept, onbackup }: Props = $props();

  let all = $state(false);
  const short = $derived(rowsInShort(rows, kept));
  const shown = $derived(all ? rows : short);

  function latest({ listing }: ScopeRow): string {
    if (unread) return t("settings.backup.unread_package");
    const published = listing.generations.find(
      ({ id }) => id === listing.coverage?.generation_id,
    );
    return published
      ? backupDate(published.published_utc_ms)
      : t("settings.backup.never");
  }
</script>

<div class="coverage" role="table" aria-label={t("settings.backup.coverage")}>
  <CoverageRow />
  {#each shown as row (scopeKey(row.scope))}
    <CoverageRow>
      <span role="cell"><strong title={row.title}>{row.title}</strong></span>
      <span role="cell" class="when">
        {latest(row)}
        {#if oldBackupsNote(row.listing.unreadable)}
          <small data-old-backups>
            {oldBackupsNote(row.listing.unreadable)}
          </small>
        {/if}
      </span>
      <span
        role="cell"
        class="state"
        class:failed={row.listing.state === "failed"}
      >
        <StateMark state={row.listing.state} />{t(
          `settings.backup.state.${row.listing.state}`,
        )}
      </span>
      <span role="cell" title={reason}>
        <Button
          label={t("settings.backup.now")}
          target={row.title}
          atLimit={disabled || row.listing.state === "running"}
          onclick={() => onbackup(row)}
        />
      </span>
    </CoverageRow>
  {/each}
</div>
{#if short.length < rows.length}
  <div class="more">
    <Button
      label={all
        ? t("settings.backup.show_fewer")
        : t("settings.backup.show_all", { count: rows.length - 1 })}
      onclick={() => (all = !all)}
    />
  </div>
{/if}

<style>
  .coverage {
    margin-block-start: var(--space-3);
  }
  /* Một dòng dù tên dài: khung chờ giữ đúng chỗ của bảng. Đủ tên ở chú giải. */
  strong {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .when {
    color: var(--color-text-muted);
    white-space: nowrap;
  }
  .when small {
    display: block;
    font-size: inherit;
    white-space: normal;
  }
  .state {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-weight: var(--font-weight-strong);
  }
  .state.failed {
    color: var(--color-error-text);
    font-weight: bold;
  }

  .more {
    margin-block-start: var(--space-2);
  }
</style>

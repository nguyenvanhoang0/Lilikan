<!-- Bảng độ phủ sao lưu theo phạm vi ở Cài đặt › Dữ liệu (B4; tách từ `SettingsPage`, phiếu P-F42). Nhiều Truyện thì
     chỉ hiện Truyện cần chú ý, phần còn lại sau «Xem cả». -->
<script lang="ts">
  import { scopeKey } from "../../bridge/backup-commands";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { backupDate } from "./backup-text";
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
  <div class="coverage-row coverage-header" role="row">
    <span role="columnheader">{t("settings.backup.scope")}</span>
    <span role="columnheader">{t("settings.backup.latest")}</span>
    <span role="columnheader">{t("settings.backup.state")}</span>
    <span role="columnheader" aria-label={t("settings.backup.actions")}></span>
  </div>
  {#each shown as row (scopeKey(row.scope))}
    <div class="coverage-row" role="row">
      <span role="cell"><strong>{row.title}</strong></span>
      <span role="cell" class="when">{latest(row)}</span>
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
    </div>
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
  .coverage-row {
    display: grid;
    grid-template-columns:
      minmax(0, 1fr) minmax(
        0,
        calc(2 * var(--space-8) + var(--space-7) + var(--space-2))
      )
      minmax(0, calc(2 * var(--space-8) + var(--space-5) + var(--space-1) / 2))
      minmax(
        0,
        calc(
          var(--space-8) + var(--space-7) + var(--space-2) + var(--space-1) / 2
        )
      );
    box-sizing: border-box;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-6) + var(--space-3));
    padding: var(--space-1) var(--space-1) var(--space-1)
      calc(var(--space-3) + var(--space-1) / 2);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    overflow-wrap: anywhere;
  }

  .coverage-header {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    min-block-size: calc(var(--space-6) - var(--space-1) / 2);
    color: var(--color-text-muted);
    font-weight: var(--font-weight-strong);
  }

  .when {
    color: var(--color-text-muted);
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

  /* Cột nút rộng cố định: mỗi hàng là một lưới riêng, `auto` thì hàng tiêu đề (ô trống) lệch hàng dữ liệu. */
  @container (width < 1080px) {
    .coverage-row {
      grid-template-columns:
        minmax(0, 1.2fr) minmax(0, 1fr) minmax(0, 1fr)
        calc(2 * var(--space-8) + var(--space-2));
    }
  }
  @container (width < 540px) {
    .coverage-row {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .coverage-header {
      padding-block: var(--space-2);
    }
  }

  .more {
    margin-block-start: var(--space-2);
  }
</style>

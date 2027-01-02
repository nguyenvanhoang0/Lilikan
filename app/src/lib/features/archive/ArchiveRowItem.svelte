<!-- Một hàng của trang Lưu trữ (phiếu P-B80; A20 `.lr`). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { ArchiveRow } from "./archive";
  import { ICONS } from "./icons";
  import { dayText, kindName, placeText, rowName } from "./labels";

  interface Props {
    row: ArchiveRow;
    today: string;
    readOnly: boolean;
    highlighted: boolean;
    // Chưa khôi phục được vì công cụ đang tắt: lý do đã qua t() và địa chỉ của Bộ công cụ (phiếu P-F97).
    blocked?: { readonly reason: string; readonly href: string } | undefined;
    // Không có thì hàng chỉ để xem (loại lạ, phiếu P-E20).
    onrestore?: () => void;
    // Không có thì không vẽ nút: lõi chưa có lệnh xóa vĩnh viễn (phiếu P-E20).
    onpurge?: () => void;
  }

  let {
    row,
    today,
    readOnly,
    highlighted,
    blocked,
    onrestore,
    onpurge,
  }: Props = $props();

  const reasonId = $props.id();
  const name = $derived(rowName(row));
</script>

<li data-row={row.id} data-highlighted={highlighted || undefined}>
  <span class="badge">
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d={ICONS[row.kind]} />
    </svg>
  </span>
  <span class="name">
    <b>{name}</b>
    <small>
      {row.story_title ?? t("archive.list.free")}
      {#if row.carrier}
        · {t("archive.row.along", { number: row.carrier.number })}
      {/if}
    </small>
    {#if blocked}
      <small>
        <span id={reasonId}>{blocked.reason}</span>
        · <a href={blocked.href}>{t("archive.row.toolset")}</a>
      </small>
    {/if}
  </span>
  <span class="text">{kindName(row.kind)}</span>
  <span class="text" data-place>{placeText(row)}</span>
  <span class="text day">{dayText(row.day, today)}</span>
  <span class="actions">
    {#if row.carrier && onrestore}
      <button
        type="button"
        data-restore
        disabled={readOnly}
        aria-label={t("archive.row.restore_volume_name", {
          number: row.carrier.number,
          name,
        })}
        onclick={onrestore}
      >
        {t("archive.row.restore_volume", { number: row.carrier.number })}
      </button>
    {:else}
      {#if onpurge}
        <button
          type="button"
          class="purge"
          disabled={readOnly}
          aria-label={t("archive.row.purge_name", { name })}
          onclick={onpurge}
        >
          {t("archive.row.purge")}
        </button>
      {/if}
      {#if onrestore}
        <button
          type="button"
          data-restore
          disabled={readOnly || blocked !== undefined}
          aria-label={t("archive.row.restore_name", { name })}
          aria-describedby={blocked && reasonId}
          onclick={onrestore}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M4 12a8 8 0 1 0 2.3-5.7M4 4v4h4" />
          </svg>
          {t("archive.row.restore")}
        </button>
      {/if}
    {/if}
  </span>
</li>

<style>
  /* Cột lấy từ `ArchivePage` để hàng tiêu đề và hàng dữ liệu luôn thẳng nhau. */
  li {
    display: grid;
    grid-template-columns: var(--archive-columns);
    align-items: center;
    gap: var(--space-3);
    /* A20 `.lr`: hàng cao ít nhất 50 px. */
    min-block-size: calc(var(--space-7) + var(--space-1) / 2);
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  li:hover,
  li:focus-within {
    background: color-mix(in srgb, var(--color-selected) 50%, transparent);
  }

  li[data-highlighted] {
    outline: var(--focus-ring-width) solid var(--color-accent);
    outline-offset: calc(-1 * var(--focus-ring-width));
    background: var(--color-selected);
  }

  .badge {
    display: grid;
    place-items: center;
    inline-size: var(--control-height);
    block-size: var(--control-height);
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }

  .name {
    min-inline-size: 0;
  }

  .name b,
  .name small {
    display: block;
    overflow-wrap: anywhere;
  }

  .name b {
    font-weight: var(--font-weight-medium);
  }

  .name small,
  .day {
    color: var(--color-text-muted);
  }

  a {
    color: var(--color-accent);
  }

  a:focus-visible {
    border-radius: var(--radius-control);
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .name small {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .text {
    min-inline-size: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .day {
    font-variant-numeric: tabular-nums;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-1);
  }

  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-block-size: calc(var(--control-height) - var(--space-1) / 2);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    white-space: nowrap;
    cursor: pointer;
  }

  button:hover {
    background: var(--color-selected);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  /* Hiện khi rê hoặc Tab vào hàng. Dùng độ mờ để Tab vẫn tới được nút. */
  button.purge {
    opacity: 0;
  }

  li:hover .purge:enabled,
  li:focus-within .purge:enabled {
    opacity: 1;
  }

  li:hover .purge:disabled {
    opacity: 0.45;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>

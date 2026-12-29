<!-- Bảng năm cột của một cặp ở một trạng thái (phiếu P-E12, A28 `.ttb`). Dựng dần theo cuộn để 2.000 mục vẫn gõ
     lọc mượt. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { TrTermPair } from "../../types/gen/TrTermPair";
  import type { TrTermRow } from "../../types/gen/TrTermRow";
  import type { TrTermStatus } from "../../types/gen/TrTermStatus";
  import Button from "../../ui/basic/Button.svelte";
  import ContextMenu from "../../ui/overlay/ContextMenu.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { longPair, shortLanguage } from "./labels";
  import ProfileChip from "./ProfileChip.svelte";
  import { differingWikiName, ROW_BATCH } from "./terms";

  interface Props {
    rows: readonly TrTermRow[];
    pair: TrTermPair;
    // Đổi khóa thì bảng về lượt đầu; đọc lại cùng bảng thì giữ chỗ đang xem.
    viewKey: string;
    wikiOff: boolean;
    writable: boolean;
    onstatus: (row: TrTermRow, status: TrTermStatus) => void;
    onedit: (row: TrTermRow, pickProfile: boolean) => void;
    onunlink: (row: TrTermRow) => void;
    onopenprofile?: (profileId: string) => void;
  }

  let {
    rows,
    pair,
    viewKey,
    wikiOff,
    writable,
    onstatus,
    onedit,
    onunlink,
    onopenprofile,
  }: Props = $props();

  let limit = $derived.by(() => {
    void viewKey;
    return ROW_BATCH;
  });
  let body = $state<HTMLDivElement>();
  let end = $state<HTMLParagraphElement>();
  let menuRow = $state.raw<TrTermRow>();
  const shown = $derived(rows.slice(0, limit));

  // Dựng lại bộ theo dõi sau mỗi lượt: cuối bảng vẫn còn trong khung nhìn thì nạp tiếp ngay.
  $effect(() => {
    if (!end || limit >= rows.length) return;
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) limit += ROW_BATCH;
    });
    observer.observe(end);
    return () => observer.disconnect();
  });

  function menuItems(row: TrTermRow | undefined): MenuItem[] {
    if (!row) return [];
    const items: MenuItem[] = [
      { id: "edit", label: t("translation_terms.row.edit") },
    ];
    if (row.status === "approved")
      items.push({ id: "reject", label: t("translation_terms.row.reject") });
    if (!wikiOff)
      items.push(
        row.profile_id === null
          ? { id: "link", label: t("translation_terms.row.link") }
          : { id: "unlink", label: t("translation_terms.row.unlink") },
      );
    if (!wikiOff && row.profile && onopenprofile)
      items.push({
        id: "open",
        label: t("translation_terms.row.open_profile", {
          name: row.profile.title,
        }),
        separatorBefore: true,
      });
    return items;
  }

  function run(command: string, row: TrTermRow | undefined): void {
    if (!row) return;
    if (command === "edit") onedit(row, false);
    else if (command === "link") onedit(row, true);
    else if (command === "unlink") onunlink(row);
    else if (command === "open" && row.profile)
      onopenprofile?.(row.profile.profile_id);
    else if (command === "reject") onstatus(row, "rejected");
  }

  // Menu chuột phải và Shift+F10 dùng chung một menu, nên ghi lại hàng trước khi menu mở.
  function rememberRow(event: Event): void {
    if (!(event.target instanceof Element)) return;
    const id = event.target.closest<HTMLElement>("[data-term]")?.dataset.term;
    menuRow = shown.find(({ term_id }) => term_id === id);
  }
</script>

{#snippet dots()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M6 12h.01M12 12h.01M18 12h.01" />
  </svg>
{/snippet}

<div
  class="table"
  class:no-wiki={wikiOff}
  role="table"
  aria-label={t("translation_terms.table", { pair: longPair(pair) })}
>
  <div role="rowgroup">
    <div class="row head" role="row">
      <span role="columnheader">
        {t("translation_terms.column.source", {
          language: shortLanguage(pair.source_lang),
        })}
      </span>
      <span role="columnheader">
        {t("translation_terms.column.target", {
          language: shortLanguage(pair.target_lang),
        })}
      </span>
      {#if !wikiOff}
        <span role="columnheader">{t("translation_terms.column.profile")}</span>
      {/if}
      <span role="columnheader">{t("translation_terms.column.note")}</span>
      <span
        role="columnheader"
        aria-label={t("translation_terms.column.actions")}
      ></span>
    </div>
  </div>
  <div
    bind:this={body}
    role="rowgroup"
    oncontextmenucapture={rememberRow}
    onkeydowncapture={rememberRow}
  >
    {#each shown as row (row.term_id)}
      {@const wikiName = differingWikiName(row)}
      <!-- Nhấp đôi chỉ là lối tắt; bàn phím dùng «Sửa…» trong menu của hàng. -->
      <div
        class="row"
        class:rejected={row.status === "rejected"}
        role="row"
        tabindex="-1"
        data-term={row.term_id}
        ondblclick={() => writable && onedit(row, false)}
      >
        <span role="cell"><b>{row.source_text}</b></span>
        <span role="cell">
          <b>{row.target_text}</b>
          {#if !wikiOff && wikiName !== null}
            <small class="differs">
              {t("translation_terms.row.wiki_name", { name: wikiName })}
            </small>
          {/if}
        </span>
        {#if !wikiOff}
          <span role="cell">
            {#if row.profile}
              <ProfileChip
                title={row.profile.title}
                archived={row.profile.archived}
              />
            {:else}
              <span class="none">
                {t(
                  row.profile_id === null
                    ? "translation_terms.profile.none"
                    : "translation_terms.profile.gone",
                )}
              </span>
            {/if}
          </span>
        {/if}
        <span role="cell" class="note">
          {row.note ?? t("translation_terms.row.no_note")}
        </span>
        <span role="cell" class="actions">
          {#if row.status === "pending"}
            <Button
              label={t("translation_terms.row.approve")}
              disabled={!writable}
              onclick={() => onstatus(row, "approved")}
            />
            <span class="quiet">
              <Button
                label={t("translation_terms.row.reject")}
                disabled={!writable}
                onclick={() => onstatus(row, "rejected")}
              />
            </span>
          {:else if row.status === "rejected"}
            <span class="quiet">
              <Button
                label={t("translation_terms.row.restore")}
                disabled={!writable}
                onclick={() => onstatus(row, "pending")}
              />
            </span>
          {/if}
          <span class="more">
            {#if writable}
              <MenuButton
                label={t("translation_terms.row.menu", {
                  name: row.source_text,
                })}
                items={menuItems(row)}
                onselect={(command: string) => run(command, row)}
                children={dots}
              />
            {:else}
              <Button
                label={t("translation_terms.row.menu", {
                  name: row.source_text,
                })}
                icon={dots}
                iconOnly
                disabled
              />
            {/if}
          </span>
        </span>
      </div>
    {/each}
  </div>
</div>
<ContextMenu
  target={writable ? body : undefined}
  items={menuItems(menuRow)}
  label={t("translation_terms.row.menu", { name: menuRow?.source_text ?? "" })}
  onselect={(command: string) => run(command, menuRow)}
/>
{#if limit < rows.length}
  <p bind:this={end} class="more-rows">
    {t("translation_terms.shown", { shown: shown.length, total: rows.length })}
  </p>
{/if}

<style>
  .table {
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
    overflow: hidden;
  }

  /* Tỉ lệ cột của A28 `.tr2`; cột lệnh rộng 196 px. */
  .row {
    display: grid;
    grid-template-columns:
      minmax(0, 1.1fr) minmax(0, 1.2fr) minmax(0, 1fr) minmax(0, 1.4fr)
      196px;
    align-items: center;
    gap: var(--space-3);
    min-block-size: 52px;
    box-sizing: border-box;
    padding: var(--space-1) var(--space-3);
    border-block-start: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .no-wiki .row {
    grid-template-columns:
      minmax(0, 1.1fr) minmax(0, 1.2fr) minmax(0, 1.4fr)
      196px;
  }

  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .head {
    min-block-size: 36px;
    border-block-start: 0;
    background: var(--color-bg-side);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
  }

  [role="cell"] {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .rejected b {
    color: var(--color-text-muted);
    text-decoration: line-through;
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  .differs {
    color: var(--color-warning);
    font-size: var(--font-size-label);
  }

  .none {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  .note {
    color: var(--color-text-soft);
  }

  [role="cell"].actions {
    flex-direction: row;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-1);
  }

  /* ⋯ hiện khi rê hoặc focus hàng, và khi menu đang mở. */
  .more {
    opacity: 0;
  }

  .row:hover .more,
  .row:focus-within .more,
  .more:has(:global([aria-expanded="true"])) {
    opacity: 1;
  }

  .more :global(button) {
    inline-size: var(--control-height);
    padding: 0;
    justify-content: center;
  }

  .more :global(button),
  .quiet :global(button) {
    border-color: transparent;
    background: transparent;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
  }

  .more-rows {
    margin: 0;
    color: var(--color-text-soft);
    font-size: var(--font-size-label);
  }
</style>

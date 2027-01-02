<!-- Bộ danh sách: Thẻ Wiki, Nhãn loại, Loại cảnh (phiếu P-B78, A22 mục 2). Dùng cho cả Thư viện và Truyện; Truyện
     Tham chiếu chỉ đọc. Dữ liệu và việc ghi do nơi gọi đưa vào. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { COLOR_TOKENS } from "./colors";
  import ItemDialog from "./ItemDialog.svelte";
  import { listName, listOptions, useCount } from "./labels";
  import {
    filterItems,
    type ListChange,
    type ListCode,
    type ListItemView,
    type ListsView,
  } from "./lists";

  interface Props {
    lists: ListsView;
    references: number | null;
    // Truyện Tham chiếu: không có lệnh ghi nào.
    readonly?: boolean;
    // Kho không ghi được: lệnh ghi mờ đi.
    disabled?: boolean;
    crumb: (list: string) => string;
    initialList?: ListCode;
    initialQuery?: string;
    focusId?: string | null;
    onchange: (list: ListCode, change: ListChange) => void;
  }

  let {
    lists,
    references,
    readonly = false,
    disabled = false,
    crumb,
    initialList = "tag",
    initialQuery = "",
    focusId = null,
    onchange,
  }: Props = $props();

  let list = $state(untrack(() => initialList));
  let query = $state(untrack(() => initialQuery));
  let dialog = $state.raw<{
    item: ListItemView | null;
    hiding: boolean;
  } | null>(null);
  let root: HTMLElement;
  let search: HTMLInputElement;

  const items = $derived(lists[list]);
  const visible = $derived(filterItems(items, query));

  function row(id: string): HTMLElement | null {
    return root.querySelector(`[data-item="${CSS.escape(id)}"]`);
  }

  function describe(item: ListItemView): string {
    const count = item.usedBy.length;
    return [
      t(`settings_writing.color.${item.color}`),
      count ? useCount(list, count) : t("settings_writing.item.unused"),
      ...(item.hidden ? [t("settings_writing.item.hidden")] : []),
      ...(item.onlyHere ? [t("settings_writing.item.only_here")] : []),
    ].join(" · ");
  }

  function toggleHidden(item: ListItemView): void {
    if (item.hidden) onchange(list, { kind: "show", id: item.id });
    else if (item.usedBy.length) dialog = { item, hiding: true };
    else onchange(list, { kind: "hide", id: item.id });
  }

  async function closed(change: ListChange | null): Promise<void> {
    dialog = null;
    if (!change) return;
    onchange(list, change);
    await tick();
    // Hàng đã mở hộp có thể vừa rời danh sách (gộp, hoặc tên mới không khớp ô tìm): focus không được rơi về trang.
    if (root.contains(root.ownerDocument.activeElement)) return;
    const target = change.kind === "merge" ? row(change.target) : null;
    (target?.querySelector("button") ?? search).focus();
  }

  onMount(() => {
    const target = focusId === null ? null : row(focusId);
    target?.scrollIntoView({ block: "nearest" });
    target?.focus();
  });
</script>

{#snippet searchIcon()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path
      d="M15.6 15.6 21 21M17.6 10.8a6.8 6.8 0 1 1-13.6 0 6.8 6.8 0 0 1 13.6 0Z"
    />
  </svg>
{/snippet}

{#snippet addIcon()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 5v14M5 12h14" />
  </svg>
{/snippet}

<div class="set" bind:this={root}>
  <div class="top">
    <SegmentedControl
      label={t("settings_writing.list.label")}
      options={listOptions}
      value={list}
      onchange={(value: ListCode) => (list = value)}
    />
    <label class="search">
      {@render searchIcon()}
      <input
        bind:this={search}
        type="search"
        aria-label={t("settings_writing.list.search")}
        placeholder={t("settings_writing.list.search")}
        bind:value={query}
      />
    </label>
    {#if !readonly}
      <Button
        label={t("settings_writing.add")}
        icon={addIcon}
        {disabled}
        onclick={() => (dialog = { item: null, hiding: false })}
      />
    {/if}
  </div>
  {#if items.length === 0}
    <p class="empty">
      {t(
        readonly
          ? "settings_writing.list.empty_reference"
          : "settings_writing.list.empty",
      )}
    </p>
  {:else if visible.length === 0}
    <p class="empty" role="status">{t("settings_writing.list.no_match")}</p>
  {:else}
    <ul class="items" aria-label={listName(list)}>
      {#each visible as item (item.id)}
        <li
          data-item={item.id}
          tabindex="-1"
          style:--item-color={COLOR_TOKENS[item.color]}
        >
          <span class="dot" aria-hidden="true"></span>
          <span class="name" class:hidden={item.hidden}>
            <b>{item.name}</b>
            <small>{describe(item)}</small>
          </span>
          {#if !readonly}
            <span class="actions">
              <button
                type="button"
                {disabled}
                aria-label={t("settings_writing.item.edit_of", {
                  name: item.name,
                })}
                onclick={() => (dialog = { item, hiding: false })}
              >
                {t("settings_writing.item.edit")}
              </button>
              <button
                type="button"
                {disabled}
                aria-label={t(
                  item.hidden
                    ? "settings_writing.item.show_of"
                    : "settings_writing.item.hide_of",
                  { name: item.name },
                )}
                onclick={() => toggleHidden(item)}
              >
                {t(
                  item.hidden
                    ? "settings_writing.item.show"
                    : "settings_writing.item.hide",
                )}
              </button>
            </span>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

{#if dialog}
  <ItemDialog
    {items}
    {list}
    crumb={crumb(listName(list))}
    item={dialog.item}
    hiding={dialog.hiding}
    {references}
    onclosed={(change: ListChange | null) => void closed(change)}
  />
{/if}

<style>
  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    margin-block-start: var(--space-2);
  }

  .search {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    inline-size: calc(3 * var(--space-8) + var(--space-7) - var(--space-1));
    max-inline-size: 100%;
    min-block-size: var(--control-height);
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .search:focus-within {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .search input {
    flex: 1;
    min-inline-size: 0;
    min-block-size: calc(var(--control-height) - var(--space-1) / 2);
    padding: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: inherit;
    font: inherit;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .empty {
    margin: var(--space-4) 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .items {
    max-block-size: calc(6 * var(--space-8));
    margin: var(--space-3) 0 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: var(--space-4) minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    box-sizing: border-box;
    min-block-size: var(--space-7);
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  li:focus {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
    border-radius: var(--radius-control);
  }

  .dot {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    box-sizing: border-box;
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--radius-pill);
    background: var(--item-color);
  }

  .name {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .hidden {
    color: var(--color-text-muted);
  }

  b,
  small {
    display: block;
  }

  b {
    font-weight: var(--font-weight-medium);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-1);
  }

  .actions button {
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    white-space: nowrap;
    cursor: pointer;
  }

  .actions button:hover:enabled {
    background: var(--color-selected);
  }

  .actions button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .actions button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  @media (forced-colors: active) {
    .dot {
      forced-color-adjust: none;
    }
  }
</style>

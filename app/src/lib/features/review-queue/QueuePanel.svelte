<!-- Khung A26 dùng chung cho kho đang mở và bản mẫu. -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import {
    DEFAULT_PAGE_SIZE,
    isDefaultFilter,
    type ReviewFilter,
  } from "./queue";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Band from "./Band.svelte";

  interface Props {
    story: string;
    root?: HTMLDivElement;
    heading?: HTMLHeadingElement;
    situation: ViewState;
    showHidden: boolean;
    hiddenCount: number;
    view: ReviewFilter;
    sourceChoices: { value: string; label: string }[];
    stateChoices: { value: string; label: string }[];
    filterBy: (change: Partial<ReviewFilter>) => void;
    clearFilter: () => void;
    openPage: (next: number) => void;
    // Thiếu: màn nằm trong hàng tab của trang Truyện, tên Truyện và lối về đã ở trên (phiếu P-F18).
    onback?: () => void;
    onlibrary: () => void;
    retry: () => void;
    page: number;
    pages: number;
    total: number;
    hasRows: boolean;
    refreshing?: boolean;
    problem?: string;
    archived?: boolean;
    failed?: boolean;
    // Đọc lỗi mà trước đó không ghi gì: nói rõ chưa có gì bị đổi.
    unchanged?: boolean;
    children: Snippet;
  }
  let {
    story,
    root = $bindable(),
    heading = $bindable(),
    situation,
    showHidden,
    hiddenCount,
    view,
    sourceChoices,
    stateChoices,
    filterBy,
    clearFilter,
    openPage,
    onback,
    onlibrary,
    retry,
    page,
    pages,
    total,
    hasRows,
    refreshing = false,
    problem,
    archived,
    failed,
    unchanged = false,
    children,
  }: Props = $props();
  const unread = $derived(situation === "busy" || situation === "locked");
  const loading = $derived(situation === "loading");
  // Lỗi đọc đứng ở chỗ danh sách, dưới bộ lọc; lỗi ghi đứng trên cùng.
  const readFailed = $derived(!!failed && !archived && !refreshing);
  const filtered = $derived(!isDefaultFilter(view));

  // Đọc lỗi thì danh sách biến mất: tiêu điểm đang ở đó thì về nút Thử lại. Ô lọc còn nguyên nên giữ tiêu điểm
  // (phiếu P-E56, ca 8; phiếu P-F78).
  $effect.pre(() => {
    if (!failed || !root?.contains(root.ownerDocument.activeElement)) return;
    void tick().then(() => {
      if (root && root.ownerDocument.activeElement === root.ownerDocument.body)
        root.querySelector<HTMLElement>('[role="alert"] button')?.focus();
    });
  });
</script>

{#snippet problemBand()}
  <Band tone="error">
    <p>{problem}</p>
    {#if failed && unchanged}<p>{t("review_queue.error.unchanged")}</p>{/if}
    {#if archived}<Button
        label={t("review_queue.action.library")}
        onclick={onlibrary}
      />
    {:else if failed}<Button
        label={t("review_queue.action.retry")}
        onclick={retry}
      />{/if}
  </Band>
{/snippet}

<div class="queue" bind:this={root}>
  {#if onback}
    <header>
      <div>
        <p class="crumb">{t("review_queue.crumb", { story })}</p>
        <h1 tabindex="-1" bind:this={heading}>{t("review_queue.title")}</h1>
      </div>
      <Button
        label={t("review_queue.back_to_story", { story })}
        onclick={onback}
      />
    </header>
  {:else}
    <h2 class="hidden" tabindex="-1" bind:this={heading}>
      {t("review_queue.title")}
    </h2>
  {/if}

  {#if problem && !readFailed}{@render problemBand()}{/if}
  <ViewStateNotice state={situation} onretry={retry} onreopen={retry} />
  {#if !unread && !archived}
    {#if showHidden && !loading && !readFailed}
      <Band tone="info">
        <p>{t("review_queue.off.text")}</p>
        {#if hiddenCount > 0}
          <p>{t("review_queue.off.hidden", { count: hiddenCount })}</p>
        {/if}
      </Band>
    {/if}
    <div class="filters">
      <Dropdown
        label={t("review_queue.column.source")}
        options={sourceChoices}
        value={view.source}
        disabled={loading}
        onchange={(source: string) =>
          filterBy({ source: source as ReviewFilter["source"] })}
      />
      <Dropdown
        label={t("review_queue.column.state")}
        options={stateChoices}
        value={view.state}
        disabled={loading}
        onchange={(state: string) =>
          filterBy({ state: state as ReviewFilter["state"] })}
      />
      {#if filtered}
        <Button
          label={t("review_queue.action.clear_filter")}
          onclick={clearFilter}
        />
      {/if}
      {#if !loading && !readFailed}
        <span class="count" role="status" data-count>
          {t("review_queue.count", { count: total })}
        </span>
      {/if}
    </div>

    {#if readFailed}{@render problemBand()}
    {:else if loading || refreshing}
      <div aria-busy="true"><LoadingState /></div>
    {:else if hasRows}
      <div class="table">
        <div class="columns" aria-hidden="true">
          <span>{t("review_queue.column.item")}</span>
          <span>{t("review_queue.column.source")}</span>
          <span>{t("review_queue.column.state")}</span>
        </div>
        <ul aria-label={t("review_queue.list")}>
          {@render children()}
        </ul>
      </div>
      <Pagination
        label={t("review_queue.pagination")}
        summary={t("review_queue.page_summary", {
          count: total,
          size: DEFAULT_PAGE_SIZE,
        })}
        {page}
        {pages}
        onchange={openPage}
      />
    {:else}
      <div class="empty-card">
        {#if filtered}
          <EmptyState
            title={t("review_queue.no_match.title")}
            description={t("review_queue.no_match.description")}
          >
            {#snippet actions()}
              <Button
                label={t("review_queue.action.clear_filter")}
                onclick={clearFilter}
              />
            {/snippet}
          </EmptyState>
        {:else}
          <EmptyState
            title={t("review_queue.first.title")}
            description={t("review_queue.first.description")}
          >
            {#snippet actions()}
              <Button
                label={t("review_queue.action.library")}
                onclick={onlibrary}
              />
            {/snippet}
          </EmptyState>
        {/if}
      </div>
    {/if}
  {/if}
</div>

<style>
  .queue {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--space-4);
  }

  .crumb {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* Tiêu đề 28 px của bản sao, gấp đôi cỡ chữ thường. */
  h1 {
    margin: 0;
    font-size: calc(var(--font-size-body) * 2);
    font-weight: var(--font-weight-strong);
    line-height: 1.2;
  }

  h1:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  /* `.empty` của A26: thẻ viền đứt, rộng nhất 620 px, cách phần trên 40 px. */
  .empty-card {
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: 620px;
    margin-block-start: calc(var(--space-6) + var(--space-2));
    padding-inline: var(--space-6);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-panel);
  }

  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .count {
    margin-inline-start: auto;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-variant-numeric: tabular-nums;
  }

  /* Bốn cột của `th4`, `tr4` ở A26: 1,6 / 1 phần, 150 px và 190 px. Cột cuối nới cho nút dài nhất cùng ⋯. */
  .table {
    --review-columns: minmax(0, 1.6fr) minmax(0, 1fr) calc(var(--space-8) * 2)
      calc(var(--space-8) * 2 + var(--space-7));
  }

  .columns {
    display: grid;
    grid-template-columns: var(--review-columns);
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--space-6);
    padding-inline: var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>

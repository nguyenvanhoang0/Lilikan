<!-- Danh sách Cần xử lý của một Truyện (phiếu P-B81; A26 mục 1). -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Band from "./Band.svelte";
  import {
    DEFAULT_FILTER,
    DEFAULT_PAGE_SIZE,
    filterItems,
    isDefaultFilter,
    REVIEW_SOURCES,
    type RelinkResult,
    type ReviewCommand,
    type ReviewFilter,
    type ReviewItem,
    type ReviewSource,
    type ReviewState,
  } from "./queue";
  import { queueState, type QueueView } from "./queue-state";
  import RelinkDialog from "./RelinkDialog.svelte";
  import ReviewRow from "./ReviewRow.svelte";

  interface Props {
    story: string;
    items: readonly ReviewItem[];
    // Nguồn của công cụ đang tắt: việc giữ trong kho nhưng không hiện.
    hiddenSources: readonly ReviewSource[];
    situation: ViewState;
    // Việc cần đưa tới ngay khi mở màn, từ nút «Mở việc».
    focusId: string | null;
    // Đã đưa tới việc đó: nơi gọi bỏ yêu cầu để quay lại màn không áp lại lần nữa.
    onfocused: () => void;
    onstate: (id: string, state: ReviewState) => void;
    onrelink: (id: string, paragraphId: string) => RelinkResult;
    // Tác giả bấm nút làm tiếp của một việc.
    onfollow: (item: ReviewItem) => void;
    onretry: () => void;
    onback: () => void;
    onlibrary: () => void;
  }

  let {
    story,
    items,
    hiddenSources,
    situation,
    focusId,
    onfocused,
    onstate,
    onrelink,
    onfollow,
    onretry,
    onback,
    onlibrary,
  }: Props = $props();

  const readOnly = $derived(situation === "read_only");
  const unread = $derived(situation === "busy" || situation === "locked");
  const shown = $derived(
    items.filter((item) => !hiddenSources.includes(item.source_part)),
  );
  const hiddenCount = $derived(
    items.filter(
      (item) =>
        item.state === "open" && hiddenSources.includes(item.source_part),
    ).length,
  );

  // `no_match` mở với bộ lọc không việc nào khớp, `first` với bộ lọc mặc định; hai tình huống này không đọc và
  // không ghi bộ lọc đã nhớ.
  const remembered = untrack(
    () => situation !== "no_match" && situation !== "first",
  );
  let view = $state(untrack(startingView));
  let currentId = $state<string | null>(null);
  let relinkId = $state<string | null>(null);
  let root: HTMLDivElement;
  let heading: HTMLHeadingElement;

  const matches = $derived(filterItems(shown, view));
  const pages = $derived(
    Math.max(1, Math.ceil(matches.length / DEFAULT_PAGE_SIZE)),
  );
  const page = $derived(Math.min(view.page, pages));
  const visible = $derived(
    matches.slice((page - 1) * DEFAULT_PAGE_SIZE, page * DEFAULT_PAGE_SIZE),
  );
  const filtered = $derived(!isDefaultFilter(view));
  const relinking = $derived(items.find((item) => item.item_id === relinkId));

  const sourceChoices = [
    { value: "", label: t("review_queue.source.all") },
    ...REVIEW_SOURCES.map((value) => ({
      value,
      label: t(`review_queue.source.${value}`),
    })),
  ];
  // «Đang mở» là mặc định nên đứng trước «Mọi tình trạng», như bản sao.
  const stateChoices = ["open", "", "done", "dismissed", "stale"].map(
    (value) => ({
      value,
      label: t(`review_queue.state.${value === "" ? "all" : value}`),
    }),
  );

  $effect(() => {
    if (remembered) queueState.view = $state.snapshot(view);
  });

  function startingView(): QueueView {
    if (remembered) return { ...queueState.view };
    const source = situation === "no_match" ? "xc" : DEFAULT_FILTER.source;
    return { ...DEFAULT_FILTER, source, page: 1 };
  }

  // Bấm nhanh hai lần: lần đầu làm hàng dời chỗ thì lần sau rơi vào thứ khác vừa trôi tới dưới con trỏ. Bỏ lần
  // sau, cả việc nó lấy mất focus khi rơi vào chỗ trống.
  let moved = false;

  function guardRepeatedPress(event: MouseEvent) {
    if (event.detail <= 1) {
      if (event.type === "mousedown") moved = false;
    } else if (moved) {
      event.preventDefault();
      event.stopPropagation();
    }
  }

  function filterBy(change: Partial<ReviewFilter>) {
    Object.assign(view, change, { page: 1 });
    currentId = null;
  }

  function openPage(next: number) {
    view.page = next;
    currentId = null;
  }

  function followButton(id: string): HTMLElement | null {
    return root.querySelector<HTMLElement>(
      `[data-item-id="${CSS.escape(id)}"] [data-follow] button`,
    );
  }

  async function clearFilter() {
    moved = true;
    filterBy(DEFAULT_FILTER);
    // Nút «Bỏ lọc» biến mất theo bộ lọc.
    await tick();
    root.querySelector<HTMLElement>("[role=combobox]")?.focus();
  }

  async function retry() {
    onretry();
    await tick();
    heading.focus();
  }

  function follow(item: ReviewItem) {
    moved = true;
    onfollow(item);
    if (item.relink && item.state === "open") {
      currentId = null;
      relinkId = item.item_id;
    } else {
      currentId = currentId === item.item_id ? null : item.item_id;
    }
  }

  async function leaveGuide(item: ReviewItem) {
    moved = true;
    currentId = null;
    await tick();
    followButton(item.item_id)?.focus();
  }

  // Hàng còn thì ở lại hàng; hàng rời danh sách thì sang hàng thế chỗ, hết hàng thì về tiêu đề.
  async function focusRow(id: string, index: number) {
    await tick();
    const next = visible[Math.min(index, visible.length - 1)];
    const target =
      followButton(id) ?? (next ? followButton(next.item_id) : null) ?? heading;
    target.focus();
  }

  function announceWithUndo(
    message: string,
    id: string,
    previous: ReviewState,
    index: number,
  ) {
    showToast({
      message,
      onundo: () => {
        onstate(id, previous);
        showToast({
          message: t(
            previous === "open"
              ? "review_queue.toast.undone_open"
              : "review_queue.toast.undone",
          ),
        });
        // Tác giả có thể đã sang màn khác khi bấm Hoàn tác.
        if (root?.isConnected) void focusRow(id, index);
      },
    });
  }

  async function changeState(
    item: ReviewItem,
    state: ReviewState,
    message: string,
  ) {
    const previous = item.state;
    const index = visible.indexOf(item);
    moved = true;
    currentId = null;
    onstate(item.item_id, state);
    await focusRow(item.item_id, index);
    announceWithUndo(message, item.item_id, previous, index);
  }

  function runCommand(item: ReviewItem, command: ReviewCommand) {
    if (command === "dismiss")
      void changeState(item, "dismissed", t("review_queue.toast.dismissed"));
    else if (command === "close")
      void changeState(item, "done", t("review_queue.toast.closed"));
    else void changeState(item, "open", t("review_queue.toast.reopened"));
  }

  // Chỗ của việc lúc bấm lưu: khi hộp đóng xong thì hàng đã rời danh sách.
  let relinkIndex = 0;

  function relink(id: string, paragraphId: string): RelinkResult {
    relinkIndex = visible.findIndex((item) => item.item_id === id);
    return onrelink(id, paragraphId);
  }

  async function relinkClosed(saved: string | null) {
    const id = relinkId;
    relinkId = null;
    if (id === null || saved === null) return;
    await focusRow(id, relinkIndex);
    announceWithUndo(saved, id, "open", relinkIndex);
  }

  // Việc bị gỡ hẳn từ nơi khác, như Hoàn tác lần thêm ở thông báo: không còn gì giữ focus thì sang hàng thế chỗ.
  let lastVisible: readonly ReviewItem[] = [];

  $effect(() => {
    const removed = lastVisible.findIndex(
      ({ item_id }) => !items.some((item) => item.item_id === item_id),
    );
    const id = lastVisible[removed]?.item_id;
    lastVisible = visible;
    if (id === undefined) return;
    void tick().then(() => {
      const { activeElement, body } = root.ownerDocument;
      if (activeElement === null || activeElement === body)
        void focusRow(id, removed);
    });
  });

  function openRequested(id: string) {
    const item = shown.find(({ item_id }) => item_id === id);
    if (!item) return;
    const filter: ReviewFilter = { source: "", state: item.state };
    const index = filterItems(shown, filter).indexOf(item);
    filterBy(filter);
    view.page = Math.floor(index / DEFAULT_PAGE_SIZE) + 1;
    if (!item.relink) currentId = item.item_id;
    void tick().then(() => followButton(item.item_id)?.focus());
  }

  $effect(() => {
    if (focusId === null) return;
    const id = focusId;
    untrack(() => {
      openRequested(id);
      onfocused();
    });
  });
</script>

<svelte:window
  onmousedowncapture={guardRepeatedPress}
  onclickcapture={guardRepeatedPress}
/>

<div class="queue" bind:this={root}>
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

  <ViewStateNotice state={situation} onretry={retry} onreopen={retry} />
  {#if situation === "loading"}
    <LoadingState />
  {:else if !unread}
    {#if hiddenSources.length > 0}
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
        onchange={(source: string) =>
          filterBy({ source: source as ReviewFilter["source"] })}
      />
      <Dropdown
        label={t("review_queue.column.state")}
        options={stateChoices}
        value={view.state}
        onchange={(state: string) =>
          filterBy({ state: state as ReviewFilter["state"] })}
      />
      {#if filtered}
        <Button
          label={t("review_queue.action.clear_filter")}
          onclick={clearFilter}
        />
      {/if}
      <span class="count" role="status" data-count>
        {t("review_queue.count", { count: matches.length })}
      </span>
    </div>

    {#if visible.length > 0}
      <div class="table">
        <div class="columns" aria-hidden="true">
          <span>{t("review_queue.column.item")}</span>
          <span>{t("review_queue.column.source")}</span>
          <span>{t("review_queue.column.state")}</span>
        </div>
        <ul aria-label={t("review_queue.list")}>
          {#each visible as item (item.item_id)}
            <ReviewRow
              {item}
              current={currentId === item.item_id}
              {readOnly}
              onfollow={() => follow(item)}
              onleave={() => leaveGuide(item)}
              onconfirm={() =>
                changeState(
                  item,
                  "done",
                  t("review_queue.toast.confirmed", { title: item.title }),
                )}
              oncommand={(command: ReviewCommand) => runCommand(item, command)}
            />
          {/each}
        </ul>
      </div>
      <Pagination
        label={t("review_queue.pagination")}
        summary={t("review_queue.page_summary", {
          count: matches.length,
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

{#if relinking?.relink}
  {@const { item_id, relink: target } = relinking}
  {#key item_id}
    <RelinkDialog
      {target}
      {readOnly}
      onsave={(paragraphId: string) => relink(item_id, paragraphId)}
      onclosed={relinkClosed}
    />
  {/key}
{/if}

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

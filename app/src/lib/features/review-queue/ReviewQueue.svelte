<!-- Danh sách Cần xử lý của một Truyện (phiếu P-B81; A26 mục 1). -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import QueuePanel from "./QueuePanel.svelte";
  import {
    DEFAULT_FILTER,
    DEFAULT_PAGE_SIZE,
    filterItems,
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
  let root = $state<HTMLDivElement>()!;
  let heading = $state<HTMLHeadingElement>()!;

  const matches = $derived(filterItems(shown, view));
  const pages = $derived(
    Math.max(1, Math.ceil(matches.length / DEFAULT_PAGE_SIZE)),
  );
  const page = $derived(Math.min(view.page, pages));
  const visible = $derived(
    matches.slice((page - 1) * DEFAULT_PAGE_SIZE, page * DEFAULT_PAGE_SIZE),
  );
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

<QueuePanel
  {story}
  bind:root
  bind:heading
  {situation}
  showHidden={hiddenSources.length > 0}
  {hiddenCount}
  {view}
  {sourceChoices}
  {stateChoices}
  {filterBy}
  {clearFilter}
  {openPage}
  {onback}
  {onlibrary}
  {retry}
  {page}
  {pages}
  total={matches.length}
  hasRows={visible.length > 0}
>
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
</QueuePanel>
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

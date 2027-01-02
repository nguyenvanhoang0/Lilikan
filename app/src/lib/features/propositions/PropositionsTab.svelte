<!-- Tab Mệnh đề (phiếu P-E21; A8 mục 1, 2, 4): danh sách có câu lọc, mở một mệnh đề ra bảng người × lượt. -->
<script lang="ts">
  import { onDestroy, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { askAboutForm } from "../../workspace/pending-form.svelte";
  import { Drafts } from "./drafts.svelte";
  import NewPropositionDialog from "./NewPropositionDialog.svelte";
  import PropositionDetail from "./PropositionDetail.svelte";
  import PropositionList from "./PropositionList.svelte";
  import {
    canWrite,
    NO_FILTERS,
    type Board,
    type ClosingKind,
    type ClosingOptions,
    type ClosingPlace,
    type ClosingSuggestion,
    type Filters,
    type GroupKey,
    type ListView,
    type LiveActions,
    type PropositionFields,
    type SortKey,
    type TurnEntry,
  } from "./propositions";

  interface Props {
    board: Board;
    situation: ViewState;
    // Timeline tắt: chỗ kể ghi theo Chương.
    byChapter: boolean;
    // Cảnh đang viết, để đoán chỗ bắt đầu của mệnh đề mới.
    currentSceneId: string;
    // Như trên, nhưng trống khi không mở từ bài đang viết.
    writingSceneId?: string;
    // Mở thẳng một mệnh đề.
    initialId: string | null;
    // Trả về ID vừa tạo.
    oncreate: (fields: PropositionFields) => Promise<string>;
    onaddturn: (id: string, entry: TurnEntry) => Promise<string>;
    onremoveturn: (id: string, turnId: string) => unknown;
    onswitchturn: (id: string, turnId: string, on: boolean) => void;
    onsetfinal: (id: string, answerId: string, final: boolean) => void;
    suggestClosing: (
      id: string,
      place: ClosingPlace,
      options: ClosingOptions,
    ) => ClosingSuggestion | null | Promise<ClosingSuggestion | null>;
    onclose: (id: string, place: ClosingPlace, kind: ClosingKind) => void;
    onreopen: (id: string) => void;
    onkeepclosed: (id: string) => void;
    // Có thì hiện nút «Công cụ và kiểm tra» khi Mệnh đề tắt.
    onopentools?: () => void;
    // Mệnh đề đang mở, và câu lọc: nơi gọi đọc thêm điều mà danh sách không có.
    onopened?: (id: string | null) => void;
    onfilter?: (filters: Filters) => void;
    // Câu lọc đã nhớ, tới sau khi đọc xong; và lượt đổi để nơi gọi nhớ lại.
    savedView?: ListView | null;
    onview?: (view: ListView) => void;
    // Chương mà danh sách đang tính tới, trống là cuối truyện. Có `onreading` mới hiện ô chọn.
    reading?: string;
    onreading?: (chapter: string) => void;
    actions?: LiveActions;
    // Công cụ tắt mà vẫn đọc được dữ liệu cũ: dải báo ở trên, màn chỉ đọc.
    readableOff?: boolean;
  }

  let {
    board,
    situation,
    byChapter,
    currentSceneId,
    writingSceneId = "",
    initialId,
    oncreate,
    onaddturn,
    onremoveturn,
    onswitchturn,
    onsetfinal,
    suggestClosing,
    onclose,
    onreopen,
    onkeepclosed,
    onopentools,
    onopened,
    onfilter,
    savedView = null,
    onview,
    reading = "",
    onreading,
    actions,
    readableOff = false,
  }: Props = $props();

  // Tình huống «không khớp»: ở Chương 1 không mệnh đề nào của bản mẫu đã đóng mà có người tin sai.
  const NO_MATCH: Filters = {
    ...NO_FILTERS,
    status: "closed",
    role: "wrong",
    to: "1",
  };

  let root = $state<HTMLElement>();
  let openId = $state(untrack(() => initialId));
  // Lượt có đáp án xung đột cần tô khi mở từ dải báo.
  let markedTurn = $state<string | null>(null);
  let filters = $state(
    untrack(() => (situation === "no_match" ? NO_MATCH : NO_FILTERS)),
  );
  let sort = $state<SortKey>("created");
  let group = $state<GroupKey>("none");
  // Chỗ đã bấm ở danh sách, để Quay lại trả về đúng nút và vị trí cuộn.
  let returnTo: { key: string; scroll: number } | null = null;
  // Mỗi lần mở là một hộp mới; hộp nằm lại sau khi đóng vì nó trả focus ở sự kiện `close`.
  let dialogKey = $state(0);
  let dialogOpen = $state(false);

  const drafts = new Drafts(() => void returnFocus("heading"));
  onDestroy(() => drafts.forgetDropped());

  $effect(() => {
    const id = openId;
    untrack(() => onopened?.(id));
  });
  // Đặt lại câu lọc đã nhớ đúng một lần, trước khi báo hay nhớ lượt đổi nào của tác giả.
  let restored = $state(false);
  $effect(() => {
    if (!savedView || restored) return;
    const saved = savedView;
    untrack(() => {
      ({ filters, sort, group } = saved);
      restored = true;
    });
  });
  $effect(() => {
    const now = $state.snapshot(filters);
    untrack(() => onfilter?.(now));
  });
  $effect(() => {
    const now = { filters: $state.snapshot(filters), sort, group };
    if (restored) untrack(() => onview?.(now));
  });

  // Nút vừa bấm mất theo lượt Hoàn tác: đưa focus về khung Điểm kết thúc, không có thì tiêu đề trang.
  export async function returnFocus(
    part: "closing" | "heading",
  ): Promise<void> {
    await tick();
    const doc = root?.ownerDocument;
    if (!doc || (doc.activeElement && doc.activeElement !== doc.body)) return;
    const closing =
      part === "closing"
        ? root?.querySelector<HTMLElement>("[data-closing]")
        : null;
    if (closing) closing.focus({ preventScroll: true });
    else focusHeading();
  }

  const writable = $derived(canWrite(situation));
  // Hộp đã đóng mà còn nháp thì đổi màn hay đóng app vẫn phải hỏi; hộp đang mở tự hỏi.
  askAboutForm({
    open: () => writable,
    dirty: () =>
      drafts.isLeft(
        board.propositions.map(({ proposition_id }) => proposition_id),
      ),
    discard: () => drafts.clear(),
  });
  const loading = $derived(situation === "loading");
  const opened = $derived(
    board.propositions.find(({ proposition_id }) => proposition_id === openId),
  );

  // Trang hoặc khung gần nhất đang cuộn màn này.
  function scroller(): Element | null {
    const view = root?.ownerDocument.defaultView;
    let node = root?.parentElement ?? null;
    while (view && node) {
      const { overflowY } = view.getComputedStyle(node);
      const scrolls = overflowY === "auto" || overflowY === "scroll";
      if (scrolls && node.scrollHeight > node.clientHeight) return node;
      node = node.parentElement;
    }
    return root?.ownerDocument.scrollingElement ?? null;
  }

  async function open(
    id: string,
    key: string,
    turnId: string | null,
  ): Promise<void> {
    returnTo = { key, scroll: scroller()?.scrollTop ?? 0 };
    markedTurn = turnId;
    openId = id;
    await tick();
    scroller()?.scrollTo({ top: 0 });
    // Mở từ dải xung đột thì bảng tự đưa focus tới hàng được tô.
    if (!turnId) focusHeading();
  }

  function focusHeading(): void {
    root?.querySelector<HTMLElement>("h1")?.focus({ preventScroll: true });
  }

  async function close(): Promise<void> {
    const target = returnTo;
    openId = null;
    markedTurn = null;
    returnTo = null;
    await tick();
    const opener =
      target &&
      root?.querySelector<HTMLElement>(
        `[data-return="${CSS.escape(target.key)}"]`,
      );
    if (target) scroller()?.scrollTo({ top: target.scroll });
    if (opener) opener.focus({ preventScroll: true });
    else focusHeading();
  }

  // Hàng vừa cất mất cùng nút ⋯ của nó.
  async function archiveRow(id: string): Promise<void> {
    if (!(await actions?.archive(id))) return;
    await returnFocus("heading");
  }

  function openDialog(): void {
    dialogKey += 1;
    dialogOpen = true;
  }

  // Hộp vừa đóng còn trả focus về nút mở nó ở sự kiện `close`; chờ xong rồi mới đưa focus sang mệnh đề.
  async function openFromDialog(id: string): Promise<void> {
    dialogOpen = false;
    await tick();
    root?.ownerDocument.defaultView?.requestAnimationFrame(
      () => void open(id, "", null),
    );
  }
</script>

<div class="page" data-propositions bind:this={root}>
  {#if situation === "off" && readableOff && board.propositions.length > 0}
    <div class="off" role="status" data-off-notice>
      <b>{t("propositions.off.title")}</b>
      <span>{t("propositions.off.read_only")}</span>
      {#if onopentools}
        <Button label={t("propositions.off.open")} onclick={onopentools} />
      {/if}
    </div>
    {@render content()}
  {:else if situation === "off"}
    <EmptyState
      title={t("propositions.off.title")}
      description={t("propositions.off.hint")}
    >
      {#snippet actions()}
        {#if onopentools}
          <Button label={t("propositions.off.open")} onclick={onopentools} />
        {/if}
      {/snippet}
    </EmptyState>
  {:else}
    {@render content()}
  {/if}
</div>

{#snippet content()}
  {#if openId !== null && !loading}
    <div>
      <Button
        label={t("propositions.back")}
        icon={arrow}
        onclick={() => void close()}
      />
    </div>
    <ViewStateNotice state={situation} />
    {#if opened}
      {#key opened.proposition_id}
        <PropositionDetail
          {board}
          proposition={opened}
          {byChapter}
          {writable}
          {markedTurn}
          {writingSceneId}
          readingChapter={reading === "" ? null : Number(reading)}
          onaddturn={(entry: TurnEntry) =>
            onaddturn(opened.proposition_id, entry)}
          onremoveturn={(turnId: string) =>
            onremoveturn(opened.proposition_id, turnId)}
          onswitchturn={(turnId: string, on: boolean) =>
            onswitchturn(opened.proposition_id, turnId, on)}
          onsetfinal={(answerId: string, final: boolean) =>
            onsetfinal(opened.proposition_id, answerId, final)}
          suggestClosing={(place: ClosingPlace, options: ClosingOptions) =>
            suggestClosing(opened.proposition_id, place, options)}
          onclose={(place: ClosingPlace, kind: ClosingKind) =>
            onclose(opened.proposition_id, place, kind)}
          onreopen={() => onreopen(opened.proposition_id)}
          onkeepclosed={() => onkeepclosed(opened.proposition_id)}
          {drafts}
          {actions}
          onarchive={() => void close()}
        />
      {/key}
    {:else}
      <EmptyState title={t("propositions.missing")} />
    {/if}
  {:else}
    <header>
      <div class="heading">
        <h1 tabindex="-1">{t("propositions.title")}</h1>
        <p>{t("propositions.lead")}</p>
      </div>
      <Button
        label={t("propositions.add.title")}
        icon={plus}
        variant={board.propositions.length ? "secondary" : "primary"}
        disabled={!writable}
        onclick={openDialog}
      />
    </header>
    <ViewStateNotice state={situation} />
    {#if loading}
      <div class="skeletons" aria-busy="true">
        <LoadingState />
        <div></div>
        <div></div>
        <div></div>
      </div>
    {:else if board.propositions.length === 0}
      <EmptyState
        title={t("propositions.first.title")}
        description={t("propositions.first.hint")}
      />
    {:else}
      <PropositionList
        {board}
        {byChapter}
        bind:filters
        bind:sort
        bind:group
        {reading}
        {onreading}
        onopen={(id: string, key: string, turnId: string | null) =>
          void open(id, key, turnId)}
        onarchive={actions && writable
          ? (id: string) => void archiveRow(id)
          : undefined}
      />
    {/if}
  {/if}
{/snippet}

{#snippet arrow()}
  <svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6" /></svg>
{/snippet}

{#snippet plus()}
  <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
{/snippet}

{#if dialogKey > 0}
  {#key dialogKey}
    <NewPropositionDialog
      bind:open={dialogOpen}
      {board}
      {byChapter}
      {currentSceneId}
      oncreate={async (fields: PropositionFields) =>
        openFromDialog(await oncreate(fields))}
      onopenexisting={(id: string) => void openFromDialog(id)}
      oncopyprofile={actions?.copyProfile}
    />
  {/key}
{/if}

<style>
  .page {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
    padding: var(--space-5);
  }

  .off {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-chrome);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  header {
    display: flex;
    align-items: flex-end;
    gap: var(--space-3);
  }

  .heading {
    flex: 1;
    min-inline-size: 0;
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-body) * 2);
    font-weight: var(--font-weight-medium);
    line-height: 1.2;
  }

  h1:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .skeletons {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .skeletons > div:empty {
    block-size: calc(var(--space-7) + var(--space-5));
    border-radius: var(--radius-panel);
    background: var(--color-chrome);
  }
</style>

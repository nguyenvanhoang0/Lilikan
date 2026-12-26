<!-- Trang Lưu trữ của Thư viện: tìm, lọc, khôi phục và xóa vĩnh viễn (phiếu P-B80; A20 mục 1). Màn chỉ nhận dữ liệu
     và hàm xử lý qua props; phiếu nối lệnh thay nguồn, không sửa màn. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    ALL,
    FREE,
    filterRows,
    isFiltered,
    ITEM_KINDS,
    MODULE_KINDS,
    nextFocus,
    NO_FILTER,
    pageCount,
    type ArchiveCommand,
    type ArchiveFilter,
    type ArchiveRow,
    type CommandOutcome,
    type StoryRef,
  } from "./archive";
  import ArchiveRowItem from "./ArchiveRowItem.svelte";
  import { kindName, restoredText, rowName } from "./labels";
  import PurgeDialog from "./PurgeDialog.svelte";
  import RestoreDialog from "./RestoreDialog.svelte";
  import { dropUndo, showUndo } from "./undo-toast";

  // Bằng mặc định của `lib.page_size` trong danh_muc_ma.toml.
  const PAGE_SIZE = 24;

  type Undo = (() => Promise<void>) | null;

  interface Props {
    rows: readonly ArchiveRow[];
    stories: readonly StoryRef[];
    situation: ViewState;
    // Ngày hôm nay, dạng YYYY-MM-DD.
    today: string;
    initialFilter?: ArchiveFilter;
    // Mục cần tô khi tới từ «Xem trong Lưu trữ».
    focusId?: string | null;
    // Lượt ghi đã hỏng vì kho bận trước khi mở màn.
    failed?: ArchiveCommand | null;
    onrun: (command: ArchiveCommand) => Promise<CommandOutcome>;
    // Một hộp vừa mở và đang cho xem tác động.
    onpreview: () => void;
    onreopen: () => void;
    // Mở Cần xử lý, lọc đúng các việc của lượt xóa hồ sơ này.
    onreview: (profileId: string) => void;
  }

  let {
    rows,
    stories,
    situation,
    today,
    initialFilter = NO_FILTER,
    focusId = null,
    failed: failedBefore = null,
    onrun,
    onpreview,
    onreopen,
    onreview,
  }: Props = $props();

  const shown = $derived(
    situation === "off"
      ? rows.filter((row) => !MODULE_KINDS.includes(row.kind))
      : rows,
  );
  let filter = $state.raw(untrack(() => initialFilter));
  let page = $state(
    untrack(() => {
      const at = shown.findIndex((row) => row.id === focusId);
      return at < 0 ? 1 : Math.floor(at / PAGE_SIZE) + 1;
    }),
  );
  let failed = $state.raw(untrack(() => failedBefore));
  let box = $state.raw<{
    kind: "purge" | "restore";
    row: ArchiveRow;
  } | null>(null);
  let purged = $state.raw<ArchiveRow | null>(null);
  let running = false;
  let list = $state<HTMLUListElement>();
  let root: HTMLElement;

  const readOnly = $derived(situation === "read_only");
  const matches = $derived(filterRows(shown, filter, foldVi));
  const pages = $derived(pageCount(matches.length, PAGE_SIZE));
  // Trang cuối vừa trống thì về trang trước.
  const current = $derived(Math.min(page, pages));
  const visible = $derived(
    matches.slice((current - 1) * PAGE_SIZE, current * PAGE_SIZE),
  );
  // Bản mới nhất của mục sắp xóa vĩnh viễn, để hộp biết tác động đã đổi. Lệnh vừa xong thì mục đã rời danh sách mà hộp còn đang đóng: giữ bản cũ.
  const purgeRow = $derived(
    rows.find((row) => row.id === box?.row.id) ?? box?.row,
  );
  const kindOptions = $derived([
    { value: ALL, label: t("archive.kind.all") },
    ...ITEM_KINDS.filter(
      (kind) => situation !== "off" || !MODULE_KINDS.includes(kind),
    ).map((kind) => ({ value: kind, label: kindName(kind) })),
  ]);
  const storyOptions = $derived([
    { value: ALL, label: t("archive.list.all_stories") },
    ...stories.map(({ id, title }) => ({ value: id, label: title })),
    { value: FREE, label: t("archive.list.free") },
  ]);

  // Hoàn tác vẫn chạy khi đã rời màn, chỉ không còn chỗ để đưa focus tới.
  let mounted = true;
  onMount(() => {
    if (focusId !== null) void focusRow(focusId);
    return () => (mounted = false);
  });

  function setFilter(next: Partial<ArchiveFilter>): void {
    filter = { ...filter, ...next };
    page = 1;
  }

  // Mang trang của hàng ra trước rồi mới focus, vì hàng kế có thể ở trang bên.
  async function focusRow(id: string | null): Promise<void> {
    const at = matches.findIndex((row) => row.id === id);
    if (at >= 0) page = Math.floor(at / PAGE_SIZE) + 1;
    await tick();
    if (!mounted) return;
    const row = list?.querySelector<HTMLElement>(`[data-row="${id ?? ""}"]`);
    row?.scrollIntoView({ block: "nearest" });
    const target =
      row?.querySelector<HTMLElement>("[data-restore]") ??
      root.querySelector<HTMLElement>("input, button");
    target?.focus();
  }

  async function undoWith(
    undos: readonly Undo[],
    id: string,
    message: string,
  ): Promise<void> {
    for (const undo of undos) await undo?.();
    showToast({ message });
    // Hàng về lại mà bộ lọc đang giấu thì để focus nguyên chỗ.
    if (mounted && matches.some((row) => row.id === id)) await focusRow(id);
  }

  // Báo xong một lượt khôi phục; `before` là danh sách lúc bấm, để tìm hàng kế còn lại.
  function announceRestored(
    row: ArchiveRow,
    before: readonly ArchiveRow[],
    undos: readonly Undo[],
    message: string,
    undone: string,
    clicked = row.id,
  ): void {
    failed = null;
    purged = null;
    showUndo([row.id], {
      message,
      onundo: () => void undoWith(undos, row.id, undone),
    });
    if (mounted) void focusRow(nextFocus(before, matches, clicked));
  }

  // Khôi phục thẳng, không cần hỏi. Hàng đi cùng Quyển thì khôi phục Quyển của nó.
  async function restore(row: ArchiveRow, clicked = row.id): Promise<void> {
    if (running) return;
    running = true;
    const before = matches;
    const command: ArchiveCommand = {
      kind: "restore",
      id: row.id,
      outside_volume: false,
    };
    const outcome = await onrun(command);
    running = false;
    if (outcome.kind === "busy") {
      failed = command;
      return;
    }
    announceRestored(
      row,
      before,
      [outcome.undo],
      restoredText(row, false),
      t("archive.toast.restore_undone", { name: rowName(row) }),
      clicked,
    );
  }

  function onrestore(row: ArchiveRow): void {
    const target = row.carrier
      ? rows.find((item) => item.id === row.carrier?.id)
      : row;
    if (!target) return;
    if (target.parent) box = { kind: "restore", row: target };
    else void restore(target, row.id);
  }

  // Việc báo sau khi hộp đóng, giữ theo dữ liệu lúc bấm nút chính.
  let afterBox: (() => void) | undefined;

  // Hộp hỏi: đặt ngoài Quyển là một lượt; khôi phục Quyển trước là hai lượt, lượt sau có thể hỏng riêng.
  async function restoreFromBox(
    row: ArchiveRow,
    volume: ArchiveRow,
    outsideVolume: boolean,
  ): Promise<CommandOutcome> {
    const before = matches;
    const name = rowName(row);
    const own: ArchiveCommand = {
      kind: "restore",
      id: row.id,
      outside_volume: outsideVolume,
    };
    if (outsideVolume) {
      const outcome = await onrun(own);
      if (outcome.kind === "done")
        afterBox = () =>
          announceRestored(
            row,
            before,
            [outcome.undo],
            restoredText(row, true),
            t("archive.toast.restore_undone", { name }),
          );
      return outcome;
    }
    const first = await onrun({
      kind: "restore",
      id: volume.id,
      outside_volume: false,
    });
    if (first.kind === "busy") return first;
    const second = await onrun(own);
    const values = {
      volume: rowName(volume),
      name,
      story: volume.story_title ?? "",
    };
    afterBox = () => {
      if (second.kind === "done") {
        announceRestored(
          row,
          before,
          [second.undo, first.undo],
          t("archive.toast.restored_both", values),
          t("archive.toast.restore_both_undone", values),
        );
        return;
      }
      // Quyển trở lại Lưu trữ thì lượt của Chương không còn gì để thử lại.
      const undoVolume = async () => {
        await first.undo?.();
        if (failed === own) failed = null;
      };
      announceRestored(
        volume,
        before,
        [undoVolume],
        t("archive.toast.restored_half", values),
        t("archive.toast.restore_undone", { name: rowName(volume) }),
      );
      failed = own;
      if (mounted) void focusRow(row.id);
    };
    return first;
  }

  async function purgeFromBox(row: ArchiveRow): Promise<CommandOutcome> {
    const before = matches;
    const members = rows
      .filter((item) => item.carrier?.id === row.id)
      .map(({ id }) => id);
    const outcome = await onrun({ kind: "purge", id: row.id });
    afterBox = () => finishPurge(row, [row.id, ...members], before);
    return outcome;
  }

  function finishPurge(
    row: ArchiveRow,
    ids: readonly string[],
    before: readonly ArchiveRow[],
  ): void {
    failed = null;
    dropUndo(ids);
    purged = row.uses > 0 ? row : null;
    if (row.uses === 0)
      showToast({
        message: t("archive.toast.purged", { name: rowName(row) }),
      });
    if (mounted) void focusRow(nextFocus(before, matches, row.id));
  }

  // Dải kho bận làm lại đúng việc đã hỏng. Đi qua `onrestore` vì từ lúc hỏng, Quyển cũ có thể đã vào Lưu trữ và phải
  // hỏi lại.
  function retry(): void {
    const row = rows.find((item) => item.id === failed?.id);
    failed = null;
    if (row) onrestore(row);
  }
</script>

{#snippet clear()}
  <Button
    label={t("archive.list.clear")}
    onclick={() => setFilter(NO_FILTER)}
  />
{/snippet}

<section aria-label={t("archive.title")} bind:this={root}>
  <p class="hint">{t("archive.list.hint")}</p>
  {#if failed}
    <ViewStateNotice state="busy" onretry={retry} />
  {:else if situation !== "busy"}
    <ViewStateNotice state={situation} {onreopen} />
  {/if}
  {#if situation === "off"}
    <p class="hint" role="status">{t("archive.list.off")}</p>
  {/if}
  {#if purged}
    {@const { id, uses } = purged}
    <div class="result" role="status">
      <span>
        {t("archive.purge.done_uses", { name: rowName(purged), count: uses })}
      </span>
      <Button
        label={t("archive.purge.review", { count: uses })}
        onclick={() => onreview(id)}
      />
    </div>
  {/if}

  {#if situation === "loading"}
    <LoadingState label={t("archive.list.loading")} />
  {:else if situation === "locked"}
    <!-- Chưa đọc được kho: chỉ có dải báo ở trên. -->
  {:else if shown.length === 0}
    <EmptyState
      title={t("archive.list.first.title")}
      description={t("archive.list.first.description")}
    />
  {:else}
    <div class="tools">
      <div class="search">
        <TextField
          label={t("archive.list.search")}
          value={filter.query}
          oninput={(query: string) => setFilter({ query })}
        />
      </div>
      <Dropdown
        label={t("archive.list.kind")}
        options={kindOptions}
        value={filter.kind}
        onchange={(kind: string) => setFilter({ kind })}
      />
      <Dropdown
        label={t("archive.list.story")}
        options={storyOptions}
        value={filter.story}
        onchange={(story: string) => setFilter({ story })}
      />
      {#if isFiltered(filter)}{@render clear()}{/if}
      <span class="count" role="status">
        {isFiltered(filter)
          ? t("archive.list.count_filtered", {
              count: matches.length,
              total: shown.length,
            })
          : t("archive.list.count", { count: shown.length })}
      </span>
    </div>
    {#if matches.length === 0}
      <EmptyState
        title={t("archive.list.no_match.title")}
        description={t("archive.list.no_match.description", {
          total: shown.length,
        })}
        actions={clear}
      />
    {:else}
      <div class="table">
        <div class="head" aria-hidden="true">
          <span></span>
          <span>{t("archive.list.column.name")}</span>
          <span>{t("archive.list.column.kind")}</span>
          <span>{t("archive.list.column.place")}</span>
          <span>{t("archive.list.column.day")}</span>
          <span></span>
        </div>
        <ul aria-label={t("archive.list.rows")} bind:this={list}>
          {#each visible as row (row.id)}
            <ArchiveRowItem
              {row}
              {today}
              {readOnly}
              highlighted={row.id === focusId}
              onrestore={() => onrestore(row)}
              onpurge={() => (box = { kind: "purge", row })}
            />
          {/each}
        </ul>
      </div>
      {#if pages > 1}
        <Pagination
          label={t("archive.list.pages")}
          summary={t("archive.list.page_summary", {
            count: matches.length,
            size: PAGE_SIZE,
          })}
          page={current}
          {pages}
          onchange={(next: number) => (page = next)}
        />
      {/if}
    {/if}
  {/if}
</section>

{#if box?.kind === "purge" && purgeRow}
  {@const row = purgeRow}
  <PurgeDialog
    {row}
    onopened={onpreview}
    onsubmit={() => purgeFromBox(row)}
    onclosed={() => (box = null)}
    ondone={() => afterBox?.()}
  />
{:else if box?.kind === "restore" && box.row.parent}
  <!-- Giữ bản lúc mở: khôi phục xong Quyển thì hàng không còn Quyển đang ở Lưu trữ mà hộp chưa đóng. -->
  {@const { row } = box}
  {@const { parent: volume } = box.row}
  <RestoreDialog
    {row}
    {volume}
    onopened={onpreview}
    onsubmit={(outsideVolume: boolean) =>
      restoreFromBox(row, volume, outsideVolume)}
    onclosed={() => (box = null)}
    ondone={() => afterBox?.()}
  />
{/if}

<style>
  section {
    /* A20 `.lr`: biểu tượng, Tên, Loại, Vị trí cũ, Ngày lưu trữ, Thao tác. */
    --archive-columns: calc(var(--space-6) + var(--space-2)) minmax(0, 1fr)
      calc(var(--space-7) * 2 + var(--space-4)) minmax(0, 0.9fr)
      calc(var(--space-7) * 2) calc(var(--space-7) * 5);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .result {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .result span {
    flex: 1;
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-3);
  }

  /* A20 `.ltool .sbox`: ô tìm 280 px. */
  .search {
    inline-size: calc(var(--space-7) * 6 - var(--space-2));
  }

  .count {
    margin-inline-start: auto;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--control-height);
    font-variant-numeric: tabular-nums;
  }

  .head {
    display: grid;
    grid-template-columns: var(--archive-columns);
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--control-height);
    padding: 0 var(--space-2);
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

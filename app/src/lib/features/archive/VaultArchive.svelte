<!-- Trang Lưu trữ trên kho đang mở (phiếu P-E20; A20 mục 1). Đọc từng trang theo con trỏ của lõi, nên không giả định
     Quyển gốc của một hàng cũng đang hiện. Chưa có lệnh xóa vĩnh viễn thì không vẽ nút đó. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { paintPart } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  import { showToast } from "../../shell/toast";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { localDay } from "../journey/journey";
  import {
    ALL,
    filterRows,
    isFiltered,
    NO_FILTER,
    pageCount,
    type ArchiveFilter,
    type ArchiveRow,
    type CommandOutcome,
  } from "./archive";
  import ArchiveRowItem from "./ArchiveRowItem.svelte";
  import ArchiveTable from "./ArchiveTable.svelte";
  import ArchiveTools from "./ArchiveTools.svelte";
  import { kindName, restoredText, rowName } from "./labels";
  import PageStepper from "./PageStepper.svelte";
  import RestoreDialog from "./RestoreDialog.svelte";
  import { showUndo } from "./undo-toast";
  import {
    extendListing,
    openListing,
    PAGE_SIZE,
    READ_LIMIT,
    readOff,
    readPlaces,
    type ArchivePlaces,
    type Listing,
  } from "./vault-list";
  import {
    errorCode,
    errorText,
    isChanged,
    isRefused,
    RestoreCommands,
    runRestore,
    undoRestore,
    undoStep,
    views,
    type RestoreCommand,
    type RestoreStep,
  } from "./vault-restore";
  import {
    offText,
    toolsetHref,
    toolsetParams,
    type OffPlace,
  } from "./tool-off";
  import { KIND_TOOLS, slidIn, VAULT_KINDS, type VaultRow } from "./vault-rows";

  // `?focus=` là mục cần chỉ ra: tới trang có nó, tô và cuộn tới (phiếu P-F20).
  let { params }: FeatureViewProps = $props();
  const focus = $derived(params.get("focus"));

  const app = appCommands();
  const commands = new RestoreCommands();

  // Đã xem trong phiên thì hiện ngay danh sách, bộ lọc và số trang lần trước rồi đọc lại ngầm (phiếu P-E79).
  interface Seen {
    readonly places: ArchivePlaces;
    readonly listing: Listing;
    readonly filter: ArchiveFilter;
    readonly page: number;
  }
  const memory = remembered<Seen>(app, "archive.list");
  // Mở để tới một mục vừa lưu trữ thì xem từ đầu danh sách, vì bộ lọc cũ có thể giấu mục đó.
  const seen = untrack(() => params.has("focus")) ? null : memory.data;
  const settle = paintPart(seen !== null);

  let places = $state.raw<ArchivePlaces | null>(seen?.places ?? null);
  let listing = $state.raw<Listing | null>(seen?.listing ?? null);
  let filter = $state.raw<ArchiveFilter>(seen?.filter ?? NO_FILTER);
  let page = $state(seen?.page ?? 1);
  let placesCurrent = false;
  let today = $state(localDay(Date.now()));
  let reading = $state(true);
  let readError = $state<string | null>(null);
  // Lõi báo kho chỉ đọc giữa chừng: khóa nút như khi mở kho chỉ đọc.
  let refusedWrites = $state(false);
  let failed = $state.raw<{
    command: RestoreCommand;
    clicked: string;
    message: string;
  } | null>(null);
  let box = $state.raw<{ row: VaultRow; volume: ArchiveRow } | null>(null);
  let list = $state<HTMLUListElement>();
  let root: HTMLElement;
  let running = false;
  let mounted = true;
  let generation = 0;
  // Mục của `?focus=` còn phải tìm; tìm thấy, đọc hết hay tác giả đổi bộ lọc thì thôi.
  let sought = $derived(focus);

  const readOnly = $derived(app.readOnly() || refusedWrites);
  const typed = $derived(filter.query.trim() !== "");
  const matches = $derived.by((): readonly VaultRow[] => {
    const rows = listing?.rows ?? [];
    if (!typed) return rows;
    const names = { ...NO_FILTER, query: filter.query };
    const found = new Set(filterRows(rows, names, foldVi));
    return rows.filter((row) => found.has(row));
  });
  // Tìm theo tên làm ở màn, nên chỉ kết luận khi đã đọc hết các trang của bộ lọc.
  const searching = $derived(
    typed && listing !== null && listing.next !== null,
  );
  const count = $derived(typed ? matches.length : (listing?.matching ?? 0));
  const pages = $derived(pageCount(count, PAGE_SIZE));
  const visible = $derived(
    matches.slice((page - 1) * PAGE_SIZE, page * PAGE_SIZE),
  );
  const kindOptions = [
    { value: ALL, label: t("archive.kind.all") },
    ...VAULT_KINDS.map((kind) => ({ value: kind, label: kindName(kind) })),
  ];

  onMount(() => {
    const view = (returned: ArchiveRow | null) => void onoutside(returned);
    views.add(view);
    void refresh();
    return () => {
      mounted = false;
      generation += 1;
      views.delete(view);
    };
  });

  const needed = () => (typed ? Infinity : page * PAGE_SIZE);

  // Chỉ lượt đọc mới nhất được ghi vào màn: kết quả của bộ lọc cũ về muộn thì bỏ.
  async function read(open: () => Promise<Listing>): Promise<boolean> {
    const ticket = ++generation;
    reading = true;
    readError = null;
    try {
      const next = await open();
      // Lượt đầu của màn có thể phải đợi các phần khác để hiện cùng một nhịp.
      await new Promise<void>((show) => settle(show));
      if (ticket !== generation) return false;
      listing = next;
      page = Math.min(page, pages);
      today = localDay(Date.now());
      return true;
    } catch (error) {
      settle();
      if (ticket === generation) readError = errorText(error);
      return false;
    } finally {
      if (ticket === generation) reading = false;
    }
  }

  const refresh = (): Promise<boolean> =>
    read(async () => {
      if (placesCurrent && places)
        return openListing(app, places, filter, needed());
      // Bản của lần trước đủ để đọc danh sách, nên hai lượt không đợi nhau.
      const reading = readPlaces(app).then((read) => {
        if (mounted) places = read;
        return read;
      });
      const listed = await openListing(
        app,
        places ?? (await reading),
        filter,
        needed(),
      );
      await reading;
      placesCurrent = true;
      return listed;
    });

  $effect(() => {
    if (places && listing) memory.data = { places, listing, filter, page };
  });

  // Đang tìm mà chưa đọc hết, kể cả khi chữ được gõ giữa một lượt đọc khác: đọc nốt.
  $effect(() => {
    if (!searching || reading || readError !== null) return;
    untrack(() => {
      const from = listing;
      if (from && places) {
        const known = places;
        void read(() => extendListing(app, known, from, Infinity));
      }
    });
  });

  // Mục có thể ở trang sau: đọc tiếp tới khi gặp. Đọc hết mà không thấy thì chỉ biết mục không còn ở đây.
  $effect(() => {
    const id = sought;
    const from = listing;
    if (id === null || from === null || reading || readError !== null) return;
    const index = from.rows.findIndex((row) => row.id === id);
    if (index < 0 && from.next !== null) {
      untrack(() => {
        const known = places;
        const needed = from.rows.length + READ_LIMIT;
        if (known) void read(() => extendListing(app, known, from, needed));
      });
      return;
    }
    sought = null;
    if (index < 0) showToast({ message: t("archive.toast.gone") });
    else void reveal(index, id);
  });

  async function reveal(index: number, id: string): Promise<void> {
    page = Math.floor(index / PAGE_SIZE) + 1;
    await tick();
    list
      ?.querySelector(`[data-row="${id}"]`)
      ?.scrollIntoView({ block: "center" });
  }

  function setFilter(next: Partial<ArchiveFilter>): void {
    sought = null;
    const { kind, story } = filter;
    filter = { ...filter, ...next };
    page = 1;
    if (filter.kind !== kind || filter.story !== story) {
      listing = null;
      void refresh();
    }
  }

  async function goTo(next: number): Promise<void> {
    if (reading) return;
    const from = listing;
    const asked = filter;
    const end = Math.min(next * PAGE_SIZE, count);
    const known = places;
    if (
      from &&
      known &&
      !typed &&
      from.rows.length < end &&
      !(await read(() => extendListing(app, known, from, next * PAGE_SIZE)))
    )
      return;
    // Bộ lọc đổi trong lúc đọc thì đã về trang 1.
    if (filter !== asked) return;
    page = next;
    list?.scrollIntoView({ block: "nearest" });
  }

  async function focusAt(index: number): Promise<void> {
    if (index >= 0) page = Math.floor(index / PAGE_SIZE) + 1;
    await tick();
    if (!mounted) return;
    const id = matches[index]?.id ?? "";
    const row = list?.querySelector<HTMLElement>(`[data-row="${id}"]`);
    row?.scrollIntoView({ block: "nearest" });
    const target =
      row?.querySelector<HTMLElement>("[data-restore]:enabled") ??
      root.querySelector<HTMLElement>("input, button:enabled") ??
      root;
    target.focus();
  }

  // Đọc lại sau một lượt ghi rồi đưa focus về hàng trượt vào chỗ của `id`.
  async function readAgain(
    before: readonly VaultRow[],
    id: string,
  ): Promise<void> {
    if (!mounted) {
      for (const view of views) view(null);
      return;
    }
    await refresh();
    if (mounted && !readError) await focusAt(slidIn(before, matches, id));
  }

  // Mục đã rời Lưu trữ thì biến khỏi màn ngay, kể cả khi lượt đọc lại sau đó hỏng.
  function dropRows(steps: readonly RestoreStep[]): void {
    if (!listing) return;
    const gone = new Set(steps.map(({ row }) => row.id));
    const rows = listing.rows.filter((row) => !gone.has(row.root_id));
    const removed = listing.rows.length - rows.length;
    listing = {
      ...listing,
      rows,
      matching: Math.max(rows.length, listing.matching - removed),
      total: Math.max(rows.length, listing.total - removed),
    };
  }

  // Lượt khôi phục từ nơi khác vừa hoàn tác, hoặc vừa xong sau khi trang cũ đã đóng.
  async function onoutside(returned: ArchiveRow | null): Promise<void> {
    // Mục về lại đứng đầu danh sách; bộ lọc đang giấu nó thì để nguyên chỗ.
    const shown =
      returned !== null && filterRows([returned], filter, foldVi).length > 0;
    if (shown) page = 1;
    if (!(await refresh()) || !shown) return;
    const index = matches.findIndex((row) => row.id === returned.id);
    if (index >= 0) await focusAt(index);
  }

  // `null` là xong hết các bước.
  async function run(command: RestoreCommand): Promise<unknown> {
    running = true;
    try {
      await runRestore(app, command);
      commands.close(command);
      return null;
    } catch (error) {
      if (isRefused(error)) commands.close(command);
      if (errorCode(error) === "module.off") app.features.invalidate();
      if (errorCode(error) === "vault.read_only") refusedWrites = true;
      return error;
    } finally {
      running = false;
    }
  }

  async function finish(
    command: RestoreCommand,
    clicked: string,
  ): Promise<void> {
    failed = null;
    const row = command.steps.at(-1)!.row;
    const step = undoStep(command);
    const [first] = command.steps;
    const message =
      command.steps.length > 1 && first
        ? t("archive.toast.restored_both", {
            volume: rowName(first.row),
            name: rowName(row),
            story: row.story_title ?? "",
          })
        : restoredText(row, first?.outside_volume ?? false);
    if (step) showUndo([row.id], { message, onundo: () => void undo(step) });
    else showToast({ message });
    const before = matches;
    dropRows(command.steps);
    await readAgain(before, clicked);
  }

  // Công cụ tắt ở đâu khi lõi từ chối. Cảnh còn có thể thuộc một Quyển tắt Timeline trong khi Truyện vẫn bật; hàng của
  // lõi không nói cảnh thuộc Quyển nào, nên chỉ biết được lúc này. `null`: không rõ.
  async function findOff(row: ArchiveRow): Promise<OffPlace | null> {
    const tool = KIND_TOOLS[row.kind];
    if (!tool || !places) return null;
    const own = { ...row, target: row, root_id: row.id };
    const { story_id } = row;
    if ((await readOff(app, places, [own])).has(row.id))
      return { ...tool, story_id, in_volume: false };
    return row.kind === "tl_scene"
      ? { ...tool, story_id, in_volume: true }
      : null;
  }

  // Lượt ghi hỏng mà chưa bước nào xong.
  async function report(
    command: RestoreCommand,
    error: unknown,
    clicked: string,
  ): Promise<void> {
    const { row } = command.steps.at(-1)!;
    const name = rowName(row);
    const off = errorCode(error) === "module.off" ? await findOff(row) : null;
    if (off) {
      failed = null;
      showToast({
        message: t("archive.toast.off", {
          name,
          reason: offText(row.kind, off),
        }),
        viewLabel: t("archive.row.toolset"),
        onview: () =>
          app.navigate({
            page: "feature",
            id: "toolset",
            params: toolsetParams(off),
          }),
      });
      // Nút vừa bấm mờ đi cùng hàng thì focus sang lối tới Bộ công cụ của chính hàng đó.
      if (mounted && !off.in_volume && (await refresh())) {
        await tick();
        list?.querySelector<HTMLElement>(`[data-row="${clicked}"] a`)?.focus();
      }
      return;
    }
    if (isChanged(error)) {
      failed = null;
      showToast({ message: t("archive.toast.changed", { name }) });
      await readAgain(matches, clicked);
      return;
    }
    const reason = errorText(error);
    if (
      !mounted ||
      (isRefused(error) && errorCode(error) !== "vault.read_only")
    )
      showToast({
        message: t("archive.list.restore_failed", { name, reason }),
      });
    // Kho chỉ đọc đã có dải báo riêng.
    failed = isRefused(error) ? null : { command, clicked, message: reason };
  }

  async function restore(
    command: RestoreCommand,
    clicked: string,
  ): Promise<void> {
    if (running || readOnly) return;
    const error = await run(command);
    if (error === null) await finish(command, clicked);
    else await report(command, error, clicked);
  }

  function onrestore(row: VaultRow): void {
    const { target } = row;
    if (!target || running) return;
    if (target.parent) box = { row, volume: target.parent };
    else void restore(commands.for([target]), row.id);
  }

  // Việc báo sau khi hộp đóng, giữ theo dữ liệu lúc bấm nút chính.
  let afterBox: (() => void) | undefined;

  // Hộp hỏi: đặt ngoài Quyển là một bước; khôi phục Quyển trước là hai bước, bước sau có thể hỏng riêng.
  async function restoreFromBox(
    row: VaultRow,
    volume: ArchiveRow,
    outsideVolume: boolean,
  ): Promise<CommandOutcome> {
    const command = outsideVolume
      ? commands.for([row], true)
      : commands.for([volume, row]);
    const error = await run(command);
    const closed: CommandOutcome = { kind: "done", undo: null };
    if (error === null) {
      afterBox = () => void finish(command, row.id);
      return closed;
    }
    if (command.done > 0) {
      afterBox = () => void finishHalf(command, error, row);
      return closed;
    }
    // Hộp đang nói về trạng thái cũ, hoặc màn đã đóng: hết việc của hộp, báo ở ngoài.
    if (isRefused(error) || !mounted) {
      afterBox = () => void report(command, error, row.id);
      return closed;
    }
    return errorCode(error) === "db.busy"
      ? { kind: "busy" }
      : { kind: "busy", message: errorText(error) };
  }

  async function finishHalf(
    command: RestoreCommand,
    error: unknown,
    row: VaultRow,
  ): Promise<void> {
    const [first] = command.steps;
    if (!first) return;
    showToast({
      message: t("archive.toast.restored_half_only", {
        volume: rowName(first.row),
        story: row.story_title ?? "",
        name: rowName(row),
      }),
    });
    failed = isRefused(error)
      ? null
      : { command, clicked: row.id, message: errorText(error) };
    dropRows([first]);
    await readAgain(matches, row.id);
  }

  async function undo(step: RestoreStep): Promise<void> {
    const name = rowName(step.row);
    try {
      await undoRestore(app, step);
    } catch (error) {
      if (isChanged(error))
        showToast({ message: t("archive.toast.undo_changed", { name }) });
      else if (isRefused(error)) showToast({ message: errorText(error) });
      else
        showUndo([step.row.id], {
          message: t("archive.toast.undo_failed", {
            name,
            reason: errorText(error),
          }),
          onundo: () => void undo(step),
        });
      return;
    }
    showToast({ message: t("archive.toast.restore_undone", { name }) });
    for (const view of views) view(step.row);
  }

  function retry(): void {
    if (!failed) return;
    const { command, clicked } = failed;
    void restore(command, clicked);
  }
</script>

{#snippet clear()}
  <Button
    label={t("archive.list.clear")}
    onclick={() => setFilter(NO_FILTER)}
  />
{/snippet}

{#snippet problem(message: string, again: () => void)}
  <div class="problem" role="alert">
    <span>{message}</span>
    <Button label={t("shell.vault.retry")} onclick={again} />
  </div>
{/snippet}

{#snippet readProblem(reason: string)}
  {@render problem(
    t("archive.list.read_failed", { reason }),
    () => void refresh(),
  )}
{/snippet}

<section aria-label={t("archive.title")} tabindex="-1" bind:this={root}>
  <p class="hint">{t("archive.list.vault_hint")}</p>
  <!-- Lõi vừa báo chỉ đọc thì trang chứa chưa có dải nào, `ViewStateNotice` tự xét. -->
  {#if readOnly}<ViewStateNotice state="read_only" />{/if}
  {#if failed}
    {@render problem(
      t("archive.list.restore_failed", {
        name: rowName(failed.command.steps.at(-1)!.row),
        reason: failed.message,
      }),
      retry,
    )}
  {/if}

  {#if listing?.total === 0 && !isFiltered(filter)}
    <!-- Đọc lại lỗi thì câu «chưa có mục nào» của lần trước ở lại, không nói là do bộ lọc (phiếu P-E79). -->
    {#if readError}{@render readProblem(readError)}{/if}
    <EmptyState
      title={t("archive.list.first.title")}
      description={t("archive.list.first.description")}
    />
  {:else}
    {#if places}
      <ArchiveTools
        {filter}
        {kindOptions}
        stories={places.stories}
        count={listing === null || searching
          ? ""
          : typed || filter.kind !== ALL
            ? t("archive.list.count_filtered", { count, total: listing.total })
            : t("archive.list.count", { count })}
        onfilter={setFilter}
      />
    {/if}
    {#if readError}{@render readProblem(readError)}{/if}
    <!-- Đọc lại lỗi thì danh sách đang hiện ở lại, lỗi đứng trên nó (phiếu P-E79). -->
    {#if readError && (listing === null || searching)}
      <!-- Chưa có gì để hiện dưới dòng báo lỗi. -->
    {:else if listing === null}
      <LoadingState label={t("archive.list.loading")} />
    {:else if searching}
      <LoadingState label={t("archive.list.searching")} />
    {:else if count === 0}
      <EmptyState
        title={t("archive.list.no_match.title")}
        description={listing.total > 0
          ? t("archive.list.no_match.description", { total: listing.total })
          : t("archive.list.no_match.other_story")}
        actions={clear}
      />
    {:else}
      <ArchiveTable bind:list>
        {#each visible as row (row.id)}
          {@const off = listing.off.get(row.id)}
          <ArchiveRowItem
            {row}
            {today}
            {readOnly}
            highlighted={row.id === focus}
            blocked={off && {
              reason: offText(row.kind, off),
              href: toolsetHref(off),
            }}
            onrestore={row.target ? () => onrestore(row) : undefined}
          />
        {/each}
      </ArchiveTable>
      {#if pages > 1}
        <PageStepper
          label={t("archive.list.pages")}
          summary={t("archive.list.page_summary", { count, size: PAGE_SIZE })}
          {page}
          {pages}
          busy={reading}
          onchange={goTo}
        />
      {/if}
    {/if}
  {/if}
</section>

{#if box}
  {@const { row, volume } = box}
  <!-- Khôi phục Quyển trước thì Chương cùng Quyển cũng về, số của hàng này có thể đổi: không đưa số vào hộp. -->
  <RestoreDialog
    row={{ ...row, number: null }}
    {volume}
    onopened={() => (afterBox = undefined)}
    onsubmit={(outsideVolume: boolean) =>
      restoreFromBox(row, volume, outsideVolume)}
    onclosed={() => (box = null)}
    ondone={() => afterBox?.()}
  />
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  section:focus {
    outline: none;
  }

  .hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .problem {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-error) 30%, transparent);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .problem span {
    flex: 1;
  }
</style>

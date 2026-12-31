<!-- Khung «Danh sách và trang đọc» dùng chung (phiếu P-F73; A1.1, Danh sách; A1.2 #121): cột trái để chọn, trang giấy
     bên phải để đọc và làm. Bấm hay ↑ ↓ là xem, Enter hoặc bấm đúp là làm việc chính. Khung không biết mục là gì:
     nơi dùng đưa nhóm, cách vẽ dòng, cách vẽ trang đọc, việc chính và hàm lọc. -->
<script
  lang="ts"
  generics="T extends import('./layout').ListEntry, D = undefined"
>
  import { tick, untrack, type Snippet } from "svelte";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import Button from "../basic/Button.svelte";
  import LoadingState from "../basic/LoadingState.svelte";
  import { nextIndex } from "../basic/roving";
  import { isComposing } from "../overlay/keyboard";
  import {
    HEAD_HEIGHT,
    headKey,
    itemKey,
    layoutOf,
    neighbour,
    visibleRows,
    type GroupLayout,
    type ListGroup,
    type ListRow,
  } from "./layout";
  import { viewMemory } from "./view-memory";

  interface Props {
    // Mã màn, khóa của phần nhớ trong phiên. Màn có dữ liệu theo kho thì ghép thêm kho vào mã.
    view: string;
    // Tên truy cập của danh sách, đã dịch.
    label: string;
    groups: readonly ListGroup<T>[];
    row: (item: T) => ListRow;
    // Chiều cao một dòng (px), chung cho cả danh sách.
    rowHeight: number;
    // Là danh sách để sau này chọn nhiều mục mà không đổi kiểu; nay luôn có tối đa một mục.
    selected?: readonly string[];
    // Enter, bấm đúp. Mục không có việc chính thì nơi dùng không làm gì.
    onprimary?: (item: T) => void;
    // Có hàm lọc thì đầu cột có ô tìm.
    filter?: (item: T, query: string) => boolean;
    // Chỗ của «Nhóm theo» và nút thêm ở đầu cột trái.
    tools?: Snippet;
    loading?: boolean;
    // Lỗi đọc danh sách; khác `undefined` là đang lỗi.
    error?: unknown;
    onretry?: () => void;
    // Lời ở cột trái khi chưa có mục nào.
    empty?: Snippet;
    // Đọc thêm dữ liệu cho trang đọc. Khung bỏ kết quả về trễ, báo lỗi và thử lại tại trang đọc.
    load?: (item: T) => Promise<D>;
    title?: (item: T) => string;
    // Chữ phụ, nút việc chính và ⋯ ở đầu trang đọc. Còn nguyên khi thân đang đọc hoặc lỗi.
    readerHead?: Snippet<[T]>;
    reader: Snippet<[T, D]>;
  }

  let {
    view,
    label,
    groups,
    row,
    rowHeight,
    selected = $bindable([]),
    onprimary,
    filter,
    tools,
    loading = false,
    error,
    onretry,
    empty,
    load,
    title,
    readerHead,
    reader,
  }: Props = $props();

  // Dưới ngưỡng này, đo theo vùng khung, chỉ còn một nửa (A1.1).
  const NARROW_WIDTH = 860;
  // Phím phải đứng yên chừng này thì trang đọc mới đổi; cũng là lúc bắt đầu báo «Đang tải…».
  const SETTLE_MS = 150;

  type Shown =
    | { readonly state: "ready"; readonly item: T; readonly detail: D }
    | { readonly state: "loading"; readonly item: T }
    | { readonly state: "error"; readonly item: T; readonly error: unknown };

  const kept = untrack(() => viewMemory.get(view));
  if (kept && untrack(() => selected.length === 0)) selected = kept.selected;

  let root = $state<HTMLElement>();
  let listPane = $state<HTMLElement>();
  let scroller = $state<HTMLElement>();
  let readerPane = $state<HTMLElement>();
  let searchInput = $state<HTMLInputElement>();

  let width = $state(0);
  let viewport = $state(0);
  let scrollTop = $state(kept?.scrollTop ?? 0);
  let collapsed = $state.raw<readonly string[]>(kept?.collapsed ?? []);
  // Nhóm gập riêng trong lượt tìm: tìm thì mọi nhóm mở ra để thấy chỗ khớp, bỏ tìm thì về như trước.
  let searchCollapsed = $state.raw<readonly string[]>([]);
  let query = $state(kept?.query ?? "");
  let reading = $state(kept?.reading ?? false);
  // Chỗ Tab dừng trong danh sách, là khóa của một mục hoặc một đầu nhóm.
  let cursor = $state<string | null>(null);
  let previewId = $state<string | null>(untrack(() => selected[0] ?? null));
  let shown = $state.raw<Shown | null>(null);
  let attempt = $state(0);
  let settleDelay = 0;

  const narrow = $derived(width > 0 && width < NARROW_WIDTH);
  const inReader = $derived(narrow && reading);
  const failed = $derived(error !== undefined);
  const ready = $derived(!loading && !failed);
  const searching = $derived(filter !== undefined && query.trim() !== "");
  const total = $derived(
    groups.reduce((count, { items }) => count + items.length, 0),
  );
  const byId = $derived(
    new Map(
      groups.flatMap(({ items }) => items.map((item) => [item.id, item])),
    ),
  );
  const matched = $derived.by(() => {
    const matches = filter;
    if (!searching || !matches) return groups;
    return groups.map((group) => ({
      ...group,
      items: group.items.filter((item) => matches(item, query.trim())),
    }));
  });
  const closed = $derived(searching ? searchCollapsed : collapsed);
  const layout = $derived(
    layoutOf(matched, rowHeight, (id) => !closed.includes(id)),
  );
  const stopIndex = $derived(
    new Map(layout.stops.map(({ key }, index) => [key, index])),
  );
  const isStop = (key: string) =>
    stopIndex.has(key) ||
    layout.groups.some((group) => headKey(group.id) === key);
  // Danh sách chỉ có một điểm dừng Tab, như `SelectableList`.
  const tabStop = $derived.by(() => {
    if (cursor !== null && isStop(cursor)) return cursor;
    const first = selected[0];
    if (first !== undefined && stopIndex.has(itemKey(first)))
      return itemKey(first);
    return layout.stops[0]?.key ?? null;
  });
  // Danh sách vừa ngắn đi thì trình duyệt chỉnh chỗ cuộn ở khung hình sau; tính theo chỗ đã chỉnh để không vẽ trống.
  const offset = $derived(
    Math.min(scrollTop, Math.max(0, layout.height - viewport)),
  );
  const drawn = $derived(
    layout.groups
      .map((group) => ({
        group,
        rows: visibleRows(group, rowHeight, offset, viewport, pinnedIn(group)),
      }))
      .filter(
        ({ group, rows }) =>
          rows.length > 0 ||
          tabStop === headKey(group.id) ||
          (group.top < offset + viewport + HEAD_HEIGHT &&
            group.top + group.height > offset - HEAD_HEIGHT),
      ),
  );
  const previewItem = $derived(
    previewId === null ? undefined : byId.get(previewId),
  );
  // Ở vùng hẹp trang đọc vừa thay chỗ danh sách, nên không để lộ mục đọc trước đó.
  const page = $derived(
    inReader && shown?.item.id !== selected[0] ? null : shown,
  );

  function pinnedIn(group: GroupLayout<T>): number {
    const index = tabStop === null ? undefined : stopIndex.get(tabStop);
    const stop = index === undefined ? undefined : layout.stops[index];
    if (!stop?.itemId || stop.groupId !== group.id || index === undefined)
      return -1;
    const first = group.items[0];
    return first ? index - (stopIndex.get(itemKey(first.id)) ?? 0) : -1;
  }

  $effect(() => {
    viewMemory.set(view, { collapsed, selected, scrollTop, query, reading });
  });

  // Mục đang chọn biến mất: chọn mục kế đang hiện, hết phía sau thì mục trước.
  let order: readonly string[] = [];
  $effect.pre(() => {
    if (!ready) return;
    const alive = byId;
    const visible = stopIndex;
    untrack(() => {
      const left = selected.filter((id) => alive.has(id));
      const gone = selected[0];
      if (gone !== undefined && left.length === 0) {
        const next =
          neighbour(order, gone, (id) => visible.has(itemKey(id))) ??
          neighbour(order, gone, (id) => alive.has(id));
        selected = next === null ? [] : [next];
        cursor = next === null ? null : itemKey(next);
        settleDelay = 0;
        if (next === null) reading = false;
      } else if (left.length < selected.length) {
        selected = left;
      }
    });
    order = [...alive.keys()];
  });

  // Phần tử giữ focus sắp bị gỡ (mục biến mất, đổi trang đọc, đổi nửa ở vùng hẹp): đưa focus tới chỗ gần nhất.
  let drawnPage: string | undefined;
  $effect.pre(() => {
    void [layout, ready, inReader];
    const samePage = drawnPage === shown?.item.id;
    drawnPage = shown?.item.id;
    const active = root?.ownerDocument.activeElement;
    if (!active || !root?.contains(active)) return;
    const fromReader = readerPane?.contains(active) ?? false;
    void tick().then(() => {
      if (active.isConnected || !root) return;
      const { activeElement, body } = root.ownerDocument;
      if (activeElement !== null && activeElement !== body) return;
      if (fromReader && samePage) readerPane?.focus();
      else void focusCurrent();
    });
  });

  $effect(() => {
    const id = selected[0] ?? null;
    const delay = settleDelay;
    settleDelay = 0;
    if (delay === 0) {
      previewId = id;
      return;
    }
    const timer = globalThis.setTimeout(() => (previewId = id), delay);
    return () => globalThis.clearTimeout(timer);
  });

  $effect(() => {
    const item = previewItem;
    // Chỉ mục đổi hay bấm Thử lại mới đọc lại, không theo trạng thái mà hàm của nơi dùng đọc tới.
    const read = untrack(() => load);
    void attempt;
    if (!item) {
      shown = null;
      return;
    }
    if (!read) {
      shown = { state: "ready", item, detail: undefined as D };
      return;
    }
    let live = true;
    // Giữ trang cũ trong chốc lát thay vì chớp «Đang tải…» ở mỗi mục đọc nhanh.
    const waiting = globalThis.setTimeout(() => {
      if (shown?.item.id !== item.id) shown = { state: "loading", item };
    }, SETTLE_MS);
    void (async () => {
      let next: Shown;
      try {
        next = {
          state: "ready",
          item,
          detail: await untrack(() => read(item)),
        };
      } catch (reason) {
        next = { state: "error", item, error: reason };
      }
      if (!live) return;
      globalThis.clearTimeout(waiting);
      shown = next;
    })();
    return () => {
      live = false;
      globalThis.clearTimeout(waiting);
    };
  });

  // Sang mục khác thì dựng lại trang đọc: cuộn từ đầu, và chữ đang gõ dở ở mục này không trôi sang mục kia.
  const pageId = $derived(page?.item.id);

  function restoreScroll(node: HTMLElement): void {
    node.scrollTop = untrack(() => scrollTop);
  }

  const errorText = (reason: unknown) =>
    t(isAppError(reason) ? `loi.${reason.code}` : "loi.internal.bug");

  function select(id: string, delay = 0): void {
    settleDelay = delay;
    selected = [id];
    cursor = itemKey(id);
  }

  function reveal(key: string): void {
    const at = stopIndex.get(key);
    const stop = at === undefined ? undefined : layout.stops[at];
    const head = layout.groups.find(
      (group) => headKey(group.id) === key || group.id === stop?.groupId,
    );
    if (!scroller || !head) return;
    // Mục đầu nhóm kéo theo đầu nhóm, để đi lên hết là thấy tên nhóm.
    const isFirst = !stop?.itemId || stop.top === head.top + HEAD_HEIGHT;
    const top = isFirst ? head.top : stop.top;
    const bottom = stop?.itemId ? stop.top + rowHeight : head.top + HEAD_HEIGHT;
    const height = scroller.clientHeight;
    if (top < scroller.scrollTop) scroller.scrollTop = top;
    else if (bottom > scroller.scrollTop + height)
      scroller.scrollTop = bottom - height;
    scrollTop = scroller.scrollTop;
  }

  async function focusStop(key: string): Promise<void> {
    cursor = key;
    reveal(key);
    await tick();
    const node = scroller?.querySelector<HTMLElement>("[data-stop]");
    // Đang đọc hay lỗi thì không có dòng nào để đứng.
    if (!node) {
      listPane?.focus();
      return;
    }
    node.focus({ preventScroll: true });
    // Danh sách có thể nằm dưới mép màn; vùng cuộn của chính nó thì `reveal` đã lo.
    node.scrollIntoView({ block: "nearest" });
  }

  async function focusCurrent(): Promise<void> {
    if (inReader) readerPane?.focus();
    else if (tabStop === null) listPane?.focus();
    else await focusStop(tabStop);
  }

  async function toggle(groupId: string): Promise<void> {
    const next = closed.includes(groupId)
      ? closed.filter((id) => id !== groupId)
      : [...closed, groupId];
    if (searching) searchCollapsed = next;
    else collapsed = next;
    await tick();
    await focusStop(headKey(groupId));
  }

  async function move(key: string, from: number): Promise<void> {
    const next = nextIndex(key, from, layout.stops.length, "vertical");
    const stop = next === null ? undefined : layout.stops[next];
    if (!stop) return;
    if (stop.itemId !== null) select(stop.itemId, SETTLE_MS);
    await focusStop(stop.key);
  }

  // Alt+← là quay lại của ứng dụng; chữ đang ghép thuộc bộ gõ.
  const isForeign = (event: KeyboardEvent) =>
    event.altKey || event.metaKey || isComposing(event);
  const isMove = (key: string) =>
    ["ArrowUp", "ArrowDown", "Home", "End"].includes(key);

  function onitemkey(
    event: KeyboardEvent,
    item: T,
    group: GroupLayout<T>,
  ): void {
    if (isForeign(event)) return;
    if (isMove(event.key))
      void move(event.key, stopIndex.get(itemKey(item.id)) ?? 0);
    else if (event.key === "ArrowLeft") void toggle(group.id);
    else if (event.key === " ") void read(item);
    else if (event.key === "Enter") {
      select(item.id);
      onprimary?.(item);
    } else return;
    event.preventDefault();
  }

  function onheadkey(event: KeyboardEvent, group: GroupLayout<T>): void {
    if (isForeign(event)) return;
    const first = group.items[0];
    const at =
      stopIndex.get(
        group.open && first ? itemKey(first.id) : headKey(group.id),
      ) ?? 0;
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      if (group.open === (event.key === "ArrowLeft")) void toggle(group.id);
      else if (group.open) void move("ArrowDown", at - 1);
    } else if (isMove(event.key)) {
      // Đầu nhóm đang mở đứng ngay trước mục đầu của nhóm, nên ↓ là chính mục đó.
      const isDown = event.key === "ArrowDown" && group.open;
      void move(event.key, isDown ? at - 1 : at);
    } else return;
    event.preventDefault();
  }

  // Tab vào danh sách chưa chọn gì thì xem luôn mục đầu, để bàn phím không phải đi qua mục thứ hai rồi quay lại.
  function onitemfocus(id: string): void {
    if (selected.length === 0) select(id);
  }

  let clicked: T | null = null;

  async function read(item: T): Promise<void> {
    select(item.id);
    if (!narrow) return;
    reading = true;
    await tick();
    readerPane?.focus();
  }

  function onitemclick(item: T): void {
    clicked = narrow ? item : null;
    void read(item);
  }

  // Ở vùng hẹp, lần bấm đầu đã đổi sang trang đọc nên lần bấm thứ hai rơi vào chỗ khác của khung.
  function onsecondclick(event: MouseEvent): void {
    const item = clicked;
    clicked = null;
    if (item === null || event.detail !== 2) return;
    event.preventDefault();
    event.stopPropagation();
    onprimary?.(item);
  }

  async function backToList(): Promise<void> {
    reading = false;
    await tick();
    await focusCurrent();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || !inReader) return;
    if (event.defaultPrevented || isComposing(event)) return;
    event.preventDefault();
    void backToList();
  }

  async function search(value: string): Promise<void> {
    query = value;
    searchCollapsed = [];
    cursor = null;
    await tick();
    const first = selected[0];
    if (value.trim() !== "") {
      if (scroller) scroller.scrollTop = 0;
      scrollTop = 0;
    } else if (first !== undefined) reveal(itemKey(first));
  }

  async function clearSearch(): Promise<void> {
    // Đưa focus đi trước khi nút vừa bấm bị gỡ.
    searchInput?.focus();
    await search("");
  }

  function retryPage(): void {
    if (shown) shown = { state: "loading", item: shown.item };
    attempt += 1;
  }
</script>

<!-- Chỉ nghe phím Esc và lần bấm thứ hai nổi lên từ các điều khiển bên trong. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={root}
  bind:clientWidth={width}
  class="frame"
  class:narrow
  data-list-reader={view}
  {onkeydown}
  onclickcapture={onsecondclick}
>
  {#if !inReader}
    <div bind:this={listPane} class="list" tabindex="-1">
      {#if tools || filter}
        <div class="tools">
          {#if filter}
            <input
              bind:this={searchInput}
              type="search"
              aria-label={t("ui.list_reader.search")}
              placeholder={t("ui.list_reader.search")}
              value={query}
              oninput={(event) => void search(event.currentTarget.value)}
            />
          {/if}
          {@render tools?.()}
        </div>
      {/if}
      {#if failed}
        <div class="message">
          <p role="alert">{errorText(error)}</p>
          {#if onretry}
            <Button
              label={t("ui.basic.error_state.retry")}
              onclick={() => onretry()}
            />
          {/if}
        </div>
      {:else if loading}
        <div class="message"><LoadingState /></div>
      {:else if total === 0}
        <div class="message">{@render empty?.()}</div>
      {:else if layout.groups.length === 0}
        <div class="message">
          <p role="status">
            {t("ui.list_reader.no_match", { query: query.trim() })}
          </p>
          <Button
            label={t("ui.list_reader.clear_search")}
            onclick={() => void clearSearch()}
          />
        </div>
      {:else}
        <div
          bind:this={scroller}
          bind:clientHeight={viewport}
          {@attach restoreScroll}
          class="scroller"
          role="listbox"
          aria-label={label}
          tabindex="-1"
          onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
        >
          <div
            class="canvas"
            role="presentation"
            style:block-size={`${String(layout.height)}px`}
          >
            {#each drawn as { group, rows } (group.id)}
              <div
                class="group"
                role="group"
                aria-label={group.label}
                style:inset-block-start={`${String(group.top)}px`}
                style:block-size={`${String(group.height)}px`}
              >
                <button
                  type="button"
                  class="head"
                  aria-expanded={group.open}
                  tabindex={tabStop === headKey(group.id) ? 0 : -1}
                  data-group={group.id}
                  data-stop={tabStop === headKey(group.id) ? "" : undefined}
                  onclick={() => void toggle(group.id)}
                  onkeydown={(event) => onheadkey(event, group)}
                >
                  <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M9 6l6 6-6 6" />
                  </svg>
                  <span>{group.label}</span>
                  <small>{group.items.length}</small>
                </button>
                {#each rows as index (group.items[index]?.id)}
                  {@const item = group.items[index]}
                  {#if item}
                    {@const { number, name, fact, dot } = row(item)}
                    {@const current = tabStop === itemKey(item.id)}
                    <div
                      class="row"
                      role="option"
                      aria-selected={selected.includes(item.id)}
                      aria-posinset={group.before + index + 1}
                      aria-setsize={layout.shown}
                      tabindex={current ? 0 : -1}
                      data-item={item.id}
                      data-stop={current ? "" : undefined}
                      title={dot ? `${name} · ${dot.label}` : name}
                      style:inset-block-start={`${String(HEAD_HEIGHT + index * rowHeight)}px`}
                      style:block-size={`${String(rowHeight)}px`}
                      onclick={() => onitemclick(item)}
                      ondblclick={() => {
                        if (!narrow) onprimary?.(item);
                      }}
                      onfocus={() => onitemfocus(item.id)}
                      onkeydown={(event) => onitemkey(event, item, group)}
                    >
                      <span class="number">{number ?? ""}</span>
                      <span class="name">{name}</span>
                      <span class="fact">
                        {fact ?? ""}
                        {#if dot}
                          <span
                            class="dot {dot.kind}"
                            role="img"
                            aria-label={dot.label}
                          ></span>
                        {/if}
                      </span>
                    </div>
                  {/if}
                {/each}
              </div>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  {/if}
  {#if !narrow || reading}
    <section
      bind:this={readerPane}
      class="reader"
      aria-label={t("ui.list_reader.reader")}
      tabindex="-1"
      data-list-reader-page
    >
      {#if narrow || (page && readerHead)}
        <header>
          {#if narrow}
            <Button
              label={t("ui.list_reader.back")}
              onclick={() => void backToList()}
            >
              {#snippet icon()}
                <svg viewBox="0 0 24 24">
                  <path d="M19 12H5M11 6l-6 6 6 6" />
                </svg>
              {/snippet}
            </Button>
          {/if}
          {#key pageId}
            {#if page}{@render readerHead?.(page.item)}{/if}
          {/key}
        </header>
      {/if}
      {#key pageId}
        <div class="body">
          {#if page}
            {#if title}<h3>{title(page.item)}</h3>{/if}
            {#if page.state === "ready"}
              {@render reader(page.item, page.detail)}
            {:else if page.state === "loading"}
              <LoadingState />
            {:else}
              <p role="alert">{errorText(page.error)}</p>
              <Button
                label={t("ui.basic.error_state.retry")}
                onclick={retryPage}
              />
            {/if}
          {:else if ready && total > 0 && selected.length === 0}
            <div class="nothing">
              <b>{t("ui.list_reader.none_title")}</b>
              <p>{t("ui.list_reader.none_hint")}</p>
            </div>
          {/if}
        </div>
      {/key}
    </section>
  {/if}
</div>

<style>
  /* `.ls`: cột trái 380–520 px, còn lại là trang đọc. Cao bằng vùng nhìn để hai nửa tự cuộn và đổi mục không làm
     trang nhảy; nơi dùng có khung cao sẵn thì đặt `--list-reader-height`. */
  .frame {
    display: grid;
    grid-template-columns:
      clamp(calc(var(--space-1) * 95), 36%, calc(var(--space-1) * 130))
      minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    box-sizing: border-box;
    block-size: var(
      --list-reader-height,
      max(
        calc(var(--space-6) * 10),
        calc(
          100dvh - var(--frame-height, 0px) - 2 * var(--space-6) -
            var(--space-8)
        )
      )
    );
    border: var(--border-width) solid var(--color-line);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
  }

  .frame.narrow {
    grid-template-columns: minmax(0, 1fr);
  }

  .list,
  .reader {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: 0;
  }

  .list {
    border-inline-end: var(--border-width) solid var(--color-line);
  }

  .narrow .list {
    border-inline-end: 0;
  }

  /* Hai nửa và vùng cuộn chỉ nhận focus bằng mã, khi phần tử đang giữ focus bị gỡ. */
  .list:focus,
  .reader:focus,
  .scroller:focus {
    outline: none;
  }

  .tools {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4) var(--space-2) var(--space-5);
  }

  input {
    box-sizing: border-box;
    flex: 1;
    min-inline-size: 0;
    block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: inherit;
    font: inherit;
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .message {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-5);
    overflow: auto;
  }

  .message p,
  .body p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .scroller {
    position: relative;
    flex: 1;
    min-block-size: 0;
    padding-inline: var(--space-3);
    overflow: auto;
  }

  .canvas {
    position: relative;
  }

  .group,
  .row {
    position: absolute;
    inset-inline: 0;
  }

  /* `.ls-g`: 32 px, cách nhóm trên 10 px và dòng đầu 2 px, cộng lại là HEAD_HEIGHT. */
  .head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    box-sizing: border-box;
    inline-size: 100%;
    block-size: var(--space-6);
    margin-block: calc(var(--space-2) + var(--space-1) / 2)
      calc(var(--space-1) / 2);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-soft);
    font-family: var(--font-writing);
    font-size: var(--font-size-body);
    font-style: italic;
    text-align: start;
    cursor: pointer;
  }

  .head span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .head svg {
    flex: none;
    inline-size: var(--space-4);
    color: var(--color-text-muted);
  }

  .head[aria-expanded="true"] svg {
    rotate: 90deg;
  }

  .head small {
    margin-inline-start: auto;
    color: var(--color-text-muted);
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
    font-style: normal;
    font-variant-numeric: tabular-nums;
  }

  /* `.ls-r`: số 28 px, tên, dữ kiện kèm chấm. */
  .row {
    display: grid;
    grid-template-columns:
      calc(var(--space-6) - var(--space-1)) minmax(0, 1fr)
      auto;
    align-items: center;
    gap: var(--space-2);
    box-sizing: border-box;
    padding-inline: var(--space-2);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  .head:hover,
  .row:hover {
    background: color-mix(in srgb, var(--color-text) 6%, transparent);
  }

  .row[aria-selected="true"] {
    background: var(--color-selected);
  }

  .row[aria-selected="true"]::before {
    content: "";
    position: absolute;
    inset-block: var(--space-2);
    inset-inline-start: 0;
    border-inline-start: calc(var(--space-1) * 0.75) solid var(--color-accent);
    border-radius: var(--radius-highlight);
  }

  .head:focus-visible,
  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .number,
  .fact {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-variant-numeric: tabular-nums;
  }

  .number {
    text-align: end;
  }

  .name {
    overflow: hidden;
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-heading) * 1.1);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .fact {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
  }

  .dot {
    box-sizing: border-box;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border: calc(var(--border-width) * 1.5) solid var(--color-text-muted);
    border-radius: var(--radius-pill);
  }

  .dot.done {
    border-color: var(--color-accent);
    background: var(--color-accent);
  }

  .dot.active {
    border-color: var(--color-warning);
    background: var(--color-warning);
  }

  .dot.planned {
    border-style: dotted;
  }

  .reader {
    background: var(--color-paper);
  }

  header {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    box-sizing: border-box;
    min-block-size: calc(var(--space-7) + var(--space-1));
    padding: var(--space-2) calc(var(--space-4) + var(--space-1));
    border-block-end: var(--border-width) solid var(--color-line);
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

  /* `.ls-pb`: cột chữ 620 px đứng giữa trang giấy. */
  .body {
    flex: 1;
    min-block-size: 0;
    padding: var(--space-6)
      max(var(--space-6), calc((100% - var(--space-1) * 155) / 2))
      calc(var(--space-6) + var(--space-2));
    overflow: auto;
  }

  h3 {
    margin: 0 0 var(--space-4);
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-page-title) * 0.675);
    font-weight: var(--font-weight-medium);
    line-height: 1.25;
    overflow-wrap: anywhere;
  }

  .body p[role="alert"] {
    margin-block-end: var(--space-3);
  }

  .nothing {
    display: grid;
    place-items: center;
    align-content: center;
    gap: var(--space-2);
    block-size: 100%;
    color: var(--color-text-soft);
    text-align: center;
  }

  .nothing b {
    color: var(--color-text);
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-heading) * 1.4);
    font-weight: var(--font-weight-medium);
  }

  @media (forced-colors: active) {
    .row[aria-selected="true"] {
      outline: var(--border-width) solid Highlight;
    }

    .row:focus-visible {
      outline-width: var(--focus-ring-width);
    }
  }
</style>

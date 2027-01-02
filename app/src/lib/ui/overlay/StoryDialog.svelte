<!-- Hộp chọn Truyện cho «Dùng trong Truyện…» và «Sao chép…», dùng chung cho Ý tưởng và Wiki (phiếu P-F12, P-F16).
     Truyện không chọn được vẫn hiện, mờ và nói lý do. Mọi chữ do nơi gọi đưa vào, đã qua t(). -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../basic/Button.svelte";
  import { nextIndex } from "../basic/roving";
  import TextField from "../basic/TextField.svelte";
  import Dialog from "./Dialog.svelte";
  import { SearchPick } from "./search-pick";

  interface Story {
    readonly id: string;
    readonly label: string;
  }
  // `reason` có chữ thì Truyện đó không chọn được.
  type Row = Story & { readonly reason?: string };

  interface Labels {
    readonly search: string;
    readonly list: string;
    readonly loading: string;
    readonly empty: string;
    readonly noMatch: string;
    readonly cancel: string;
    readonly retry: string;
  }

  interface Props {
    open: boolean;
    title: string;
    crumb: string;
    hint: string;
    // Câu nói trước điều không đi theo, nằm dưới `hint`.
    note?: string;
    submitLabel: string;
    labels: Labels;
    load: () => Promise<readonly Row[]>;
    // Trả câu lỗi thì hộp ở lại. Trả hàm là đã xong: hàm chạy sau khi hộp đóng và trả focus.
    onsubmit: (story: Story) => Promise<string | (() => void)>;
    // Câu cho lỗi mà `load` ném ra.
    formatError: (error: unknown) => string;
  }

  let {
    open = $bindable(),
    title,
    crumb,
    hint,
    note,
    submitLabel,
    labels,
    load,
    onsubmit,
    formatError,
  }: Props = $props();

  let rows = $state.raw<readonly Row[]>([]);
  let query = $state("");
  let chosen = $state("");
  let loading = $state(false);
  let sending = $state(false);
  let loadError = $state("");
  let error = $state("");
  let list = $state<HTMLElement>();
  let search = $state<HTMLElement>();
  const searchPick = new SearchPick();
  let generation = 0;

  const visible = $derived.by(() => {
    const needle = foldVi(query.trim());
    return rows.filter((row) => foldVi(row.label).includes(needle));
  });
  const target = $derived(
    visible.find((row) => row.id === chosen && !row.reason),
  );
  const entry = $derived(
    Math.max(
      0,
      visible.findIndex((row) => row.id === chosen),
    ),
  );

  $effect(() => {
    if (open) untrack(() => void read());
    else generation += 1;
  });

  async function read(): Promise<void> {
    const current = ++generation;
    rows = [];
    searchPick.reset();
    query = chosen = loadError = error = "";
    loading = true;
    try {
      const result = await load();
      if (current === generation) rows = result;
    } catch (problem) {
      if (current === generation) loadError = formatError(problem);
    } finally {
      if (current === generation) loading = false;
    }
  }

  function choose(row: Row): void {
    if (sending || row.reason) return;
    chosen = row.id;
    error = "";
  }

  const firstRow = (): number => visible.findIndex((row) => !row.reason);

  function focusRow(index: number): void {
    list?.querySelectorAll<HTMLElement>('[role="option"]')[index]?.focus();
  }

  function onSearchKeydown(event: KeyboardEvent): void {
    searchPick.onkeydown(event, {
      enter: () => focusRow(firstRow()),
      pick: () => {
        const row = visible[firstRow()];
        if (row) choose(row);
        return row !== undefined;
      },
      submit: () => void submit(),
    });
  }

  function onKeydown(event: KeyboardEvent, index: number): void {
    const row = visible[index];
    // Enter ở dòng đã chọn là nút chính.
    if (row && event.key === "Enter" && target?.id === row.id) {
      event.preventDefault();
      if (!event.repeat) void submit();
      return;
    }
    if (row && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      choose(row);
      return;
    }
    const next = nextIndex(event.key, index, visible.length, "vertical");
    if (next === null) return;
    event.preventDefault();
    focusRow(next);
  }

  async function submit(): Promise<void> {
    const sent = target;
    if (!sent || sending) return;
    sending = true;
    error = "";
    const outcome = await onsubmit(sent);
    sending = false;
    if (typeof outcome === "string") {
      error = outcome;
      await tick();
      // Gửi bằng Enter ở ô tìm: ô bị khóa lúc gửi nên đã mất focus.
      if (globalThis.document.activeElement === globalThis.document.body)
        search?.querySelector("input")?.focus();
      return;
    }
    open = false;
    await tick();
    outcome();
  }
</script>

<Dialog bind:open {title} size="medium" busy={sending}>
  <div class="body">
    <p class="crumb" title={crumb}>{crumb}</p>
    <p>{hint}</p>
    {#if note}<p>{note}</p>{/if}
    <div role="presentation" bind:this={search} onkeydown={onSearchKeydown}>
      <TextField
        label={labels.search}
        bind:value={query}
        disabled={sending}
        oninput={() => searchPick.reset()}
      />
    </div>
    {#if loading}
      <p role="status">{labels.loading}</p>
    {:else if loadError}
      <div role="alert">
        {loadError}
        <Button label={labels.retry} onclick={() => void read()} />
      </div>
    {:else if visible.length === 0}
      <p>{rows.length ? labels.noMatch : labels.empty}</p>
    {:else}
      <ul role="listbox" aria-label={labels.list} bind:this={list}>
        {#each visible as row, index (row.id)}
          <li
            role="option"
            tabindex={index === entry ? 0 : -1}
            aria-selected={row.id === chosen}
            aria-disabled={row.reason ? true : undefined}
            onclick={() => choose(row)}
            onkeydown={(event) => onKeydown(event, index)}
          >
            <span>{row.label}</span>
            {#if row.reason}<small>{row.reason}</small>{/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </div>
  {#snippet footer()}
    <Button
      label={labels.cancel}
      disabled={sending}
      onclick={() => (open = false)}
    />
    <Button
      variant="primary"
      label={error ? labels.retry : submitLabel}
      disabled={!target}
      busy={sending}
      onclick={() => void submit()}
    />
  {/snippet}
</Dialog>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  p,
  ul {
    margin: 0;
    padding: 0;
    overflow-wrap: anywhere;
  }

  /* Tên dài (ý không tên lấy cả đoạn đầu) vẫn chỉ một dòng; đủ chữ ở chú giải. */
  .crumb {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Chỉ danh sách cuộn, nên nút chính luôn ở trong hộp. */
  ul {
    max-block-size: calc(var(--space-8) * 3);
    overflow-y: auto;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  li {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2);
    cursor: pointer;
    list-style: none;
  }

  li span {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  li small {
    flex: none;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Nền chọn chỉ hơn nền giấy chút ít, nên có thêm viền và dấu ✓. */
  li[aria-selected="true"] {
    background: var(--color-selected);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-accent);
  }

  li[aria-selected="true"]::after {
    content: "";
    flex: none;
    align-self: center;
    inline-size: var(--space-1);
    block-size: var(--space-2);
    margin-inline: var(--space-1);
    border-inline-end: var(--focus-ring-width) solid var(--color-accent);
    border-block-end: var(--focus-ring-width) solid var(--color-accent);
    transform: rotate(45deg);
  }

  li[aria-disabled] {
    color: var(--color-text-muted);
    cursor: default;
  }

  li:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  @media (forced-colors: active) {
    li[aria-selected="true"] {
      outline: var(--border-width) solid Highlight;
      outline-offset: calc(-1 * var(--border-width));
    }

    li:focus-visible {
      outline: var(--focus-ring-width) solid Highlight;
      outline-offset: calc(-1 * var(--focus-ring-width));
    }
  }
</style>

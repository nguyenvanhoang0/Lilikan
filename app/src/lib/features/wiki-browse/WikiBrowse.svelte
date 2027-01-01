<!-- Danh sách hồ sơ Wiki của mọi Truyện và Dùng chung (phiếu P-B65; khuôn hàng `sh-row` của B1). -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { pageScroller } from "../../shell/scroll-pane";
  import type { ViewState } from "../../shell/view-state";
  import type { WikiProfileMatch } from "../../types/gen/WikiProfileMatch";
  import type { WikiProfileSearchRes } from "../../types/gen/WikiProfileSearchRes";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    DEFAULT_PAGE_SIZE,
    matchGroups,
    tagOptions,
    typeOptions,
    type WikiFilter,
  } from "./browse";
  import { browseState as sampleState, type BrowseState } from "./browse-state";
  import Highlight from "../search/Highlight.svelte";
  import { otherNameText, sourceText, typeNames } from "./labels";
  import type { WikiProfileRow, WikiTypeEntry } from "./sample";

  interface Props {
    rows: readonly WikiProfileRow[];
    types: readonly WikiTypeEntry[];
    situation: ViewState;
    // Mới đọc được một phần: tag đang lọc có thể nằm ở phần chưa đọc.
    partial?: boolean;
    profileHref: (id: string) => string;
    memory?: BrowseState;
    // Nhận nguồn đang lọc, để hồ sơ mới vào đúng nơi đang xem.
    oncreate?: (source: WikiFilter["source"]) => void;
    onretry: () => void;
    // Tìm trong nội dung hồ sơ ở lõi. Không có thì chỉ lọc theo tên.
    find?: (text: string) => Promise<WikiProfileSearchRes>;
  }

  let {
    memory: browseState = sampleState,
    rows,
    types,
    situation,
    partial = false,
    profileHref,
    oncreate,
    onretry,
    find,
  }: Props = $props();

  const DATE = new Intl.DateTimeFormat("vi", {
    day: "numeric",
    month: "numeric",
    year: "numeric",
  });

  let view = $state({ ...untrack(() => browseState.view) });
  let list = $state<HTMLElement>();
  // Chữ đang ghép (Telex, VNI) chưa phải chữ tìm: danh sách chỉ lọc theo chữ đã chốt.
  let composing = false;
  let query = $state(untrack(() => browseState.view.query));

  const tags = $derived(tagOptions(rows));
  // Tag đang lọc vừa rời khỏi hồ sơ cuối cùng thì trở về mọi tag.
  const tag = $derived(
    tags.some(({ value }) => value === view.tag) ? view.tag : "",
  );
  $effect(() => {
    // Danh sách trống hoặc thiếu trang có thể là chưa đọc xong, chưa nói được tag đã mất.
    if (rows.length > 0 && !partial && view.tag !== tag) filterBy({ tag });
  });

  // Chờ tác giả ngừng gõ rồi mới hỏi lõi; nhóm khớp tên không chờ.
  const TYPING_PAUSE_MS = 200;
  // Chỉ mục bắt kịp ở nền thì đọc lại.
  const INDEX_RECHECK_MS = 1000;
  const text = $derived(query.trim());
  let content = $state.raw(untrack(() => browseState.content));
  let failure = $state.raw<{ query: string; error: unknown } | null>(null);
  let attempt = $state(0);
  const answer = $derived(
    text !== "" && content?.query === text ? content.result : null,
  );
  const error = $derived(failure?.query === text ? failure.error : null);
  const searching = $derived(
    find !== undefined && text !== "" && !answer && !error,
  );

  $effect(() => {
    // Hồ sơ vừa đổi thì chỗ khớp có thể đổi theo.
    void rows;
    void attempt;
    const query = text;
    const search = find;
    if (!search || !query) return;
    let current = true;
    let timer = globalThis.setTimeout(ask, TYPING_PAUSE_MS);
    function ask() {
      void search?.(query).then(
        (result) => {
          if (!current) return;
          failure = null;
          browseState.content = content = { query, result };
          if (result.index_updating)
            timer = globalThis.setTimeout(ask, INDEX_RECHECK_MS);
        },
        (error: unknown) => {
          if (current) failure = { query, error };
        },
      );
    }
    return () => {
      current = false;
      globalThis.clearTimeout(timer);
    };
  });

  const groups = $derived(
    situation === "no_match"
      ? []
      : matchGroups(
          rows,
          { query, type: view.type, source: view.source, tag },
          answer?.matches ?? [],
        ),
  );
  const matches = $derived(groups.flatMap((group) => group.matches));
  const grouped = $derived(
    groups.some(({ key, matches }) => key === "content" && matches.length > 0),
  );
  const pages = $derived(
    Math.max(1, Math.ceil(matches.length / DEFAULT_PAGE_SIZE)),
  );
  const page = $derived(Math.min(view.page, pages));
  const start = $derived((page - 1) * DEFAULT_PAGE_SIZE);
  const visible = $derived(matches.slice(start, start + DEFAULT_PAGE_SIZE));
  const shownGroups = $derived(
    groups
      .map(({ key, matches }) => ({
        key,
        matches: matches.filter((match) => visible.includes(match)),
      }))
      .filter(({ matches }) => matches.length > 0),
  );

  const typeChoices = $derived([
    { value: "", label: t("wiki_browse.filter.type_all") },
    ...typeOptions(types).map(({ type_code, name }) => ({
      value: type_code,
      label: name,
    })),
  ]);
  const sourceChoices = [
    { value: "", label: t("wiki_browse.filter.source_all") },
    { value: "story", label: t("wiki_browse.filter.source_story") },
    { value: "shared", label: t("wiki_browse.filter.source_shared") },
  ];

  function search(text: string) {
    view.query = text;
    if (composing || text === query) return;
    query = text;
    view.page = 1;
  }

  function finishComposing() {
    composing = false;
    search(view.query);
  }

  function filterBy(change: Partial<WikiFilter>) {
    Object.assign(view, change, { page: 1 });
  }

  $effect(() => {
    browseState.view = $state.snapshot(view);
  });

  // Quay lại từ hồ sơ: trả focus về hàng vừa mở, đặt hàng đúng khoảng cách với đỉnh khung nhìn như lúc rời.
  onMount(() => {
    const { opened } = browseState;
    browseState.opened = null;
    const link = opened
      ? list?.querySelector<HTMLElement>(
          `[data-profile-id="${CSS.escape(opened.id)}"]`,
        )
      : null;
    if (!opened || !link) return;
    const scroller = pageScroller(link);
    link.focus({ preventScroll: true });
    scroller.scrollBy({
      top: link.getBoundingClientRect().top - opened.viewportTop,
    });
    link.scrollIntoView({ block: "nearest" });
  });
</script>

{#snippet place(found: WikiProfileMatch)}
  <span class="found">
    {#if found.place === "summary"}
      <b>{t("wiki_browse.list.summary")}</b>
    {:else if found.label}
      <b>{found.label}</b>
    {/if}
    {#if found.section_hidden}
      <span class="hidden">{t("wiki_browse.list.section_hidden")}</span>
    {/if}
    <span class="excerpt">
      <Highlight text={found.excerpt} range={found.matches_utf16} />
    </span>
  </span>
{/snippet}

{#snippet create()}
  {#if oncreate}
    <Button
      label={t("wiki_browse.list.create")}
      disabled={situation === "read_only"}
      onclick={() => oncreate(view.source)}
    />
  {/if}
{/snippet}

<div class="browse">
  <ViewStateNotice state={situation} {onretry} />
  {#if situation === "loading"}
    <LoadingState label={t("wiki_browse.loading")} />
  {:else if situation === "off"}
    <EmptyState
      title={t("wiki_browse.off.title")}
      description={t("wiki_browse.off.description")}
    />
  {:else if rows.length === 0 && !oncreate}
    <p role="status">{t("wiki_browse.first.title")}</p>
  {:else if rows.length === 0}
    <EmptyState
      title={t("wiki_browse.first.title")}
      description={t("wiki_browse.first.description")}
      actions={create}
    />
  {:else}
    <div class="head">
      <span class="count" role="status">
        {t("wiki_browse.list.count", { count: matches.length })}
      </span>
      {@render create()}
    </div>
    <div class="filters">
      <div
        class="search"
        oncompositionstart={() => (composing = true)}
        oncompositionend={finishComposing}
      >
        <TextField
          label={t("wiki_browse.list.search")}
          value={view.query}
          oninput={search}
        />
      </div>
      <Dropdown
        label={t("wiki_browse.filter.type")}
        options={typeChoices}
        value={view.type}
        onchange={(type: string) => filterBy({ type })}
      />
      <Dropdown
        label={t("wiki_browse.filter.source")}
        options={sourceChoices}
        value={view.source}
        onchange={(value: string) =>
          filterBy({ source: value as WikiFilter["source"] })}
      />
      {#if tags.length > 0}
        <Dropdown
          label={t("wiki_browse.filter.tag")}
          options={[
            { value: "", label: t("wiki_browse.filter.tag_all") },
            ...tags,
          ]}
          value={tag}
          onchange={(value: string) => filterBy({ tag: value })}
        />
      {/if}
    </div>
    {#if answer?.index_updating}
      <p class="note" role="status">{t("wiki_browse.list.updating")}</p>
    {/if}
    {#if error}
      <ErrorState {error} onretry={() => attempt++} />
    {/if}
    {#if visible.length === 0 && searching}
      <p class="note" role="status">{t("wiki_browse.list.searching")}</p>
    {:else if visible.length === 0}
      <!-- Chỉ mục chưa kịp thì chưa nói được là không có. -->
      {#if !answer?.index_updating}
        <EmptyState
          title={t("wiki_browse.no_match")}
          actions={oncreate ? create : undefined}
        />
      {/if}
    {:else}
      <div class="groups" bind:this={list}>
        {#each shownGroups as group (group.key)}
          {#if grouped}
            <h2>{t(`wiki_browse.list.group_${group.key}`)}</h2>
          {/if}
          <ul
            class="rows"
            aria-label={t(
              grouped
                ? `wiki_browse.list.group_${group.key}`
                : "wiki_browse.list.label",
            )}
          >
            {#each group.matches as { row, matched, found } (row.id)}
              <li>
                <a
                  class="row"
                  href={profileHref(row.id)}
                  data-profile-id={row.id}
                  onclick={(event) =>
                    (browseState.opened = {
                      id: row.id,
                      viewportTop:
                        event.currentTarget.getBoundingClientRect().top,
                    })}
                >
                  <span class="mark" aria-hidden="true">
                    <svg viewBox="0 0 24 24">
                      <path
                        d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3ZM5 17a3 3 0 0 1 3-3h11"
                      />
                    </svg>
                  </span>
                  <span class="text">
                    <span class="name" data-profile-name>{row.title}</span>
                    {#if matched.length > 0}
                      <span class="matched">
                        {t("wiki_browse.list.matched", {
                          names: matched.map(otherNameText).join(", "),
                        })}
                      </span>
                    {/if}
                    {#if found}{@render place(found)}
                    {:else}<span class="summary">{row.summary}</span>{/if}
                  </span>
                  <span class="type">{typeNames(types, row.types)}</span>
                  <span class="source">{sourceText(row.source)}</span>
                  <span class="updated">
                    {t("wiki_browse.list.updated", {
                      date: DATE.format(row.updated_utc_ms),
                    })}
                  </span>
                </a>
              </li>
            {/each}
          </ul>
        {/each}
      </div>
      {#if pages > 1}
        <Pagination
          label={t("wiki_browse.list.pagination")}
          summary={t("wiki_browse.list.page_summary", {
            first: start + 1,
            last: start + visible.length,
            count: matches.length,
          })}
          {page}
          {pages}
          onchange={(next: number) => (view.page = next)}
        />
      {/if}
    {/if}
  {/if}
</div>

<style>
  .browse {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .count {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-variant-numeric: tabular-nums;
  }

  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-3);
  }

  .search {
    flex: 1;
    min-inline-size: calc(var(--space-8) * 3);
  }

  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .groups {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  h2 {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
  }

  .rows + h2 {
    margin-block-start: var(--space-3);
  }

  .rows {
    margin: 0;
    padding: 0;
    border-block-start: var(--border-width) solid var(--color-line);
    list-style: none;
  }

  .rows li {
    border-block-end: var(--border-width) solid var(--color-line);
  }

  /* Bốn cột của `sh-row` ở B1, thêm cột nguồn. */
  .row {
    display: grid;
    grid-template-columns:
      auto minmax(0, 1fr) calc(var(--space-8) * 2) calc(var(--space-8) * 2)
      calc(var(--space-7) * 2);
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-6) + var(--space-3));
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-control);
    color: inherit;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    text-decoration: none;
  }

  .row:hover {
    background: var(--color-selected);
  }

  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .mark {
    display: grid;
    place-items: center;
    inline-size: var(--space-6);
    block-size: var(--space-6);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    color: var(--color-text-muted);
  }

  .mark svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .text {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }

  .name {
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-body);
  }

  .name,
  .matched,
  .type,
  .source {
    overflow-wrap: anywhere;
  }

  .summary {
    overflow: hidden;
    color: var(--color-text-muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .found {
    display: flex;
    gap: var(--space-2);
    min-inline-size: 0;
    color: var(--color-text-muted);
  }

  .found b {
    flex-shrink: 0;
    max-inline-size: 40%;
    overflow: hidden;
    font-weight: var(--font-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hidden {
    flex-shrink: 0;
    font-style: italic;
  }

  .excerpt {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .source,
  .updated {
    color: var(--color-text-muted);
  }

  .updated {
    font-variant-numeric: tabular-nums;
    text-align: end;
  }
</style>

<!-- Danh sách hồ sơ Wiki của mọi Truyện và Dùng chung (phiếu P-B65; khuôn hàng `sh-row` của B1). -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { pageScroller } from "../../shell/scroll-pane";
  import type { ViewState } from "../../shell/view-state";
  import type { WikiProfileSearchRes } from "../../types/gen/WikiProfileSearchRes";
  import { PARAMS } from "../../types/gen/params";
  import { placeText } from "../../text/match-place";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import Highlight from "../../ui/basic/Highlight.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import {
    DEFAULT_PAGE_SIZE,
    groupMatches,
    tagOptions,
    typeOptions,
    type WikiFilter,
  } from "./browse";
  import { browseState as sampleState, type BrowseState } from "./browse-state";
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
    // Tìm trong nội dung ở lõi; vắng thì chỉ lọc theo tên.
    find?: (text: string) => Promise<WikiProfileSearchRes>;
    // Nhận nguồn đang lọc, để hồ sơ mới vào đúng nơi đang xem.
    oncreate?: (source: WikiFilter["source"]) => void;
    onretry: () => void;
  }

  let {
    memory: browseState = sampleState,
    rows,
    types,
    situation,
    partial = false,
    profileHref,
    find,
    oncreate,
    onretry,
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

  // Cùng nhịp đọc lại của trang Ý tưởng.
  const INDEX_RECHECK_MS = 1000;
  const asked = $derived(query.trim());
  let found = $state.raw(untrack(() => browseState.found));
  let findError = $state.raw<unknown>();
  let attempt = $state(0);
  let slow = $state(false);
  // Kết quả của câu trước không đứng cạnh câu đang gõ.
  const current = $derived(
    find && asked && found?.query === asked ? found : null,
  );
  const finding = $derived(Boolean(find && asked && !current && !findError));
  $effect(() => {
    const text = asked;
    // Đọc lại danh sách nghĩa là hồ sơ vừa đổi, nên tìm lại cả nội dung.
    void rows;
    void attempt;
    findError = undefined;
    if (!find || !text) return;
    let active = true;
    let recheck: ReturnType<typeof globalThis.setTimeout> | undefined;
    const delay = globalThis.setTimeout(
      () => (slow = true),
      PARAMS.tim.hien_dang_tim,
    );
    const settle = () => {
      globalThis.clearTimeout(delay);
      slow = false;
    };
    void find(text).then(
      (result) => {
        if (!active) return;
        settle();
        found = browseState.found = { ...result, query: text };
        if (result.index_updating)
          recheck = globalThis.setTimeout(() => attempt++, INDEX_RECHECK_MS);
      },
      (reason: unknown) => {
        if (!active) return;
        settle();
        findError = reason;
      },
    );
    return () => {
      active = false;
      settle();
      globalThis.clearTimeout(recheck);
    };
  });

  const groups = $derived(
    situation === "no_match"
      ? { names: [], contents: [] }
      : groupMatches(
          rows,
          { query, type: view.type, source: view.source, tag },
          current?.items ?? [],
        ),
  );
  const matches = $derived([...groups.names, ...groups.contents]);
  const pages = $derived(
    Math.max(1, Math.ceil(matches.length / DEFAULT_PAGE_SIZE)),
  );
  const page = $derived(Math.min(view.page, pages));
  const start = $derived((page - 1) * DEFAULT_PAGE_SIZE);
  const visible = $derived(matches.slice(start, start + DEFAULT_PAGE_SIZE));
  // Chỉ chia nhóm khi có hồ sơ khớp nội dung; số ở tiêu đề tính trên mọi trang.
  // Khóa nhóm cố định: tiêu đề mang số đếm, lấy làm khóa thì đổi số là dựng lại hàng và mất focus.
  const sections = $derived(
    groups.contents.length === 0
      ? [{ key: "names", heading: undefined, items: visible }]
      : [
          {
            key: "names",
            heading: t("wiki_browse.list.group_name", {
              count: groups.names.length,
            }),
            items: visible.filter(({ content }) => !content),
          },
          {
            key: "contents",
            heading: t("wiki_browse.list.group_content", {
              count: groups.contents.length,
            }),
            items: visible.filter(({ content }) => content),
          },
        ].filter(({ items }) => items.length > 0),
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
    {#if findError !== undefined}
      <ErrorState error={findError} onretry={() => attempt++} />
    {:else if current?.index_updating}
      <p class="count" role="status">{t("wiki_browse.list.updating")}</p>
    {/if}
    {#if visible.length === 0 && finding}
      <p class="count" role="status">
        {slow ? t("wiki_browse.list.searching") : ""}
      </p>
    {:else if visible.length === 0 && findError === undefined && !current?.index_updating}
      <EmptyState
        title={t("wiki_browse.no_match")}
        actions={oncreate ? create : undefined}
      />
    {:else if visible.length > 0}
      <div class="groups" bind:this={list}>
        {#each sections as { key, heading, items } (key)}
          {#if heading}<h2 class="group">{heading}</h2>{/if}
          <ul class="rows" aria-label={heading ?? t("wiki_browse.list.label")}>
            {#each items as { row, matched, content } (row.id)}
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
                    {#if content}
                      <span class="found" data-content-match>
                        {placeText(content.place)}:
                        <Highlight
                          text={content.excerpt}
                          range={content.match_utf16}
                        />
                        {#if content.hidden}
                          <span class="hidden">
                            {t("wiki_browse.match.hidden")}
                          </span>
                        {/if}
                      </span>
                    {:else}
                      <span class="summary">{row.summary}</span>
                    {/if}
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

  .groups {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .group {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    font-variant-numeric: tabular-nums;
  }

  .rows + .group {
    margin-block-start: var(--space-3);
  }

  .hidden {
    padding-inline: var(--space-1);
    border-radius: var(--radius-control);
    background: var(--color-chip);
    color: var(--color-text-muted);
    white-space: nowrap;
  }

  .name,
  .matched,
  .found,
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

  .source,
  .updated {
    color: var(--color-text-muted);
  }

  .updated {
    font-variant-numeric: tabular-nums;
    text-align: end;
  }
</style>

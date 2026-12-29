<!-- Trang Ý tưởng của Thư viện (phiếu P-B68; A26 mục 1): bộ lọc, danh sách 24 ý một trang và cột chi tiết. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import Pagination from "../../ui/basic/Pagination.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { DetailActions, TagActions } from "./actions";
  import IdeaDetail from "./IdeaDetail.svelte";
  import {
    DEFAULT_PAGE_SIZE,
    filterIdeas,
    LIFECYCLE_FILTERS,
    NO_FILTER,
    SCOPE_FILTERS,
    tagChoices,
    USE_FILTERS,
    type AttachTarget,
    type Idea,
    type IdeaFilter,
    type IdeaScope,
    type OpenPlace,
    type ScopedTag,
  } from "./ideas";
  import { lifecycleLabel, scopeLabel, tagLine, useLine } from "./labels";
  import TagManager from "./TagManager.svelte";

  interface Props extends DetailActions, TagActions {
    ideas: readonly Idea[];
    tags: readonly ScopedTag[];
    scopes: readonly IdeaScope[];
    targets: readonly AttachTarget[];
    place: OpenPlace;
    situation: ViewState;
    initialFilter?: IdeaFilter;
    onrecover: () => void;
    // Không truyền thì không có nút «Duyệt nhanh», «Ghi ý».
    ontriage?: () => void;
    oncapture?: () => void;
  }

  let {
    ideas,
    tags,
    scopes,
    targets,
    place,
    situation,
    initialFilter = NO_FILTER,
    onrecover,
    ontriage,
    oncapture,
    onrenametag,
    onremovetag,
    ...detailActions
  }: Props = $props();

  // svelte-ignore state_referenced_locally
  let filter = $state.raw(initialFilter);
  // Chữ trong ô tìm; chữ đang ghép (Telex, VNI) chưa vào bộ lọc.
  // svelte-ignore state_referenced_locally
  let typed = $state(initialFilter.query);
  let composing = false;
  let wantedPage = $state(1);
  let openId = $state<string>();
  let managing = $state(false);
  let root = $state<HTMLElement>();

  const writable = $derived(situation !== "read_only");
  const tagOptions = $derived(tagChoices(ideas, filter.lifecycle));
  // Tag đang lọc vừa bị bỏ, đổi tên hoặc không có ở nhóm đang xem thì trở về mọi tag.
  const tag = $derived(
    tagOptions.some((option) => option.value === filter.tag) ? filter.tag : "",
  );
  const matches = $derived(filterIdeas(ideas, { ...filter, tag }, place));
  const pages = $derived(
    Math.max(1, Math.ceil(matches.length / DEFAULT_PAGE_SIZE)),
  );
  const page = $derived(Math.min(wantedPage, pages));
  const visible = $derived(
    matches.slice((page - 1) * DEFAULT_PAGE_SIZE, page * DEFAULT_PAGE_SIZE),
  );
  const opened = $derived(ideas.find((idea) => idea.id === openId));

  const scopeOptions = SCOPE_FILTERS.map((value) => ({
    value,
    label: t(`ideas.filter.scope.${value}`),
  }));
  const lifecycleOptions = LIFECYCLE_FILTERS.map((value) => ({
    value,
    label: t(
      value === "all"
        ? "ideas.filter.lifecycle.all"
        : `ideas.lifecycle.${value}`,
    ),
  }));
  const useOptions = USE_FILTERS.map((value) => ({
    value,
    label: t(value === "all" ? "ideas.filter.use.all" : `ideas.use.${value}`),
  }));

  function filterBy(change: Partial<IdeaFilter>): void {
    filter = { ...filter, tag, ...change };
    wantedPage = 1;
  }

  function search(text: string): void {
    typed = text;
    if (!composing && text !== filter.query) filterBy({ query: text });
  }

  function finishComposing(): void {
    composing = false;
    search(typed);
  }

  const focusSearch = (): void =>
    root?.querySelector<HTMLElement>("[data-search] input")?.focus();

  async function clearFilter(): Promise<void> {
    typed = "";
    filterBy(NO_FILTER);
    await tick();
    focusSearch();
  }

  const taken = (scopeId: string): string =>
    t("ideas.tag_name.taken", { scope: scopeLabel(scopes, scopeId) });

  // Trả về tag đã có nghĩa là tên trùng, không có gì được tạo.
  function createTag(scopeId: string, name: string): string | undefined {
    const known = tags;
    const { id } = detailActions.oncreatetag(scopeId, name);
    return known.some((item) => item.id === id) ? taken(scopeId) : undefined;
  }

  // Trả focus về nút của hàng đang đứng; hàng đã ra khỏi danh sách thì về ô tìm.
  async function closeDetail(): Promise<void> {
    const id = openId;
    openId = undefined;
    await tick();
    const row = root?.querySelector<HTMLElement>(
      `[data-idea-id="${CSS.escape(id ?? "")}"] button`,
    );
    if (row) row.focus();
    else focusSearch();
  }
</script>

{#snippet plus()}
  <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
{/snippet}

{#snippet capture()}
  {#if oncapture}
    <Button
      variant="primary"
      icon={plus}
      label={t("ideas.list.capture")}
      disabled={!writable}
      onclick={oncapture}
    />
  {/if}
{/snippet}

{#snippet clear()}
  <Button label={t("ideas.no_match.clear")} onclick={clearFilter} />
{/snippet}

<div class="page" bind:this={root}>
  <div class="main" data-ideas-main>
    <ViewStateNotice
      state={situation}
      onretry={onrecover}
      onreopen={onrecover}
    />
    {#if situation === "loading"}
      <div
        class="skeleton"
        aria-busy="true"
        role="status"
        aria-label={t("ideas.loading")}
      >
        <span></span><span></span><span></span><span></span>
      </div>
    {:else if situation === "off"}
      <EmptyState
        title={t("ideas.off.title")}
        description={t("ideas.off.description")}
      />
    {:else if situation !== "busy" && situation !== "locked"}
      <div class="tools">
        <div
          class="search"
          data-search
          oncompositionstart={() => (composing = true)}
          oncompositionend={finishComposing}
        >
          <TextField
            label={t("ideas.list.search")}
            value={typed}
            oninput={search}
          />
        </div>
        <Dropdown
          label={t("ideas.filter.scope")}
          options={scopeOptions}
          value={filter.scope}
          onchange={(value: string) =>
            filterBy({ scope: value as IdeaFilter["scope"] })}
        />
        <Dropdown
          label={t("ideas.filter.lifecycle")}
          options={lifecycleOptions}
          value={filter.lifecycle}
          onchange={(value: string) =>
            filterBy({ lifecycle: value as IdeaFilter["lifecycle"] })}
        />
        <Dropdown
          label={t("ideas.filter.use")}
          options={useOptions}
          value={filter.use}
          onchange={(value: string) =>
            filterBy({ use: value as IdeaFilter["use"] })}
        />
        <Dropdown
          label={t("ideas.filter.tag")}
          options={[
            { value: "", label: t("ideas.filter.tag.all") },
            ...tagOptions,
          ]}
          value={tag}
          onchange={(value: string) => filterBy({ tag: value })}
        />
        <span class="end">
          {#if ontriage}
            <Button label={t("ideas.list.triage")} onclick={ontriage} />
          {/if}
          {@render capture()}
          <MenuButton
            label={t("ideas.list.menu")}
            items={[{ id: "tags", label: t("ideas.list.manage_tags") }]}
            onselect={() => (managing = true)}
          >
            <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 12h.01M12 12h.01M18 12h.01" />
            </svg>
          </MenuButton>
        </span>
      </div>
      {#if ideas.length === 0}
        <EmptyState
          title={t("ideas.first.title")}
          description={t("ideas.first.description")}
          actions={oncapture ? capture : undefined}
        />
      {:else if visible.length === 0}
        <EmptyState
          title={t("ideas.no_match.title")}
          description={t("ideas.no_match.description")}
          actions={clear}
        />
      {:else}
        <div class="table">
          <div class="row head" aria-hidden="true">
            <span>{t("ideas.list.head_idea")}</span>
            <span>{t("ideas.list.head_tag")}</span>
            <span>{t("ideas.list.head_use")}</span>
          </div>
          <ul aria-label={t("ideas.list.label")}>
            {#each visible as idea (idea.id)}
              <li
                class="row"
                class:current={idea.id === openId}
                aria-label={idea.title}
                aria-current={idea.id === openId || undefined}
                data-idea-id={idea.id}
              >
                <span class="name">
                  <b>{idea.title}</b>
                  <small>{idea.body}</small>
                </span>
                <span>{tagLine(idea, scopes)}</span>
                <span>{lifecycleLabel(idea)} · {useLine(idea)}</span>
                <span class="open">
                  <Button
                    label={t("ideas.list.open")}
                    onclick={() => (openId = idea.id)}
                  />
                </span>
              </li>
            {/each}
          </ul>
        </div>
        <Pagination
          label={t("ideas.list.pagination")}
          summary={t("ideas.list.summary", {
            count: matches.length.toLocaleString("vi"),
            size: DEFAULT_PAGE_SIZE,
          })}
          {page}
          {pages}
          onchange={(next: number) => (wantedPage = next)}
        />
      {/if}
    {/if}
  </div>
  {#if opened}
    {#key opened.id}
      <IdeaDetail
        idea={opened}
        {tags}
        {scopes}
        {targets}
        writable={writable && !opened.archived}
        onclose={closeDetail}
        {...detailActions}
      />
    {/key}
  {/if}
</div>

<TagManager
  bind:open={managing}
  {tags}
  {scopes}
  {writable}
  oncreate={createTag}
  onrename={(tag: ScopedTag, name: string) =>
    onrenametag(tag.id, name) ? undefined : taken(tag.scope_id)}
  onremove={(tag: ScopedTag) => {
    onremovetag(tag.id);
    return undefined;
  }}
  oncount={(tag: ScopedTag) =>
    ideas.filter((idea) => idea.tags.some((item) => item.id === tag.id)).length}
/>

<style>
  .page {
    display: flex;
    align-items: flex-start;
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
  }

  .main {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-4);
    min-inline-size: 0;
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-2);
  }

  .search {
    flex: 1;
    min-inline-size: calc(var(--space-8) * 2);
  }

  .end {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-inline-start: auto;
  }

  .dots {
    display: block;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Bốn cột của `.tr4.i` ở A26. */
  .row {
    display: grid;
    grid-template-columns:
      minmax(0, 1.7fr) minmax(0, 1fr) minmax(0, 1fr)
      calc(var(--space-7) + var(--space-6));
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-7) + var(--space-1));
    box-sizing: border-box;
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .head {
    min-block-size: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .current {
    background: var(--color-selected);
  }

  .name {
    min-inline-size: 0;
  }

  .name b,
  .name small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name b {
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  .name small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .open {
    display: flex;
    justify-content: flex-end;
  }

  .skeleton {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .skeleton span {
    block-size: var(--space-7);
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }
</style>

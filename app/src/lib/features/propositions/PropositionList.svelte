<!-- Danh sách mệnh đề (phiếu P-E21; A8 mục 2, A23 mục 4): câu lọc «Hiện … mà …», cách xếp, nhóm và các hàng. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { chapterLabel, personName } from "./labels";
  import PropositionRow from "./PropositionRow.svelte";
  import {
    filterPropositions,
    groupPropositions,
    isFiltering,
    NO_FILTERS,
    READER,
    sortPropositions,
    type Board,
    type Filters,
    type GroupKey,
    type PersonRole,
    type SortKey,
  } from "./propositions";

  interface Props {
    board: Board;
    byChapter: boolean;
    filters: Filters;
    sort: SortKey;
    group: GroupKey;
    reading: string;
    onreading?: (chapter: string) => void;
    // `key` là chỗ đã bấm; `turnId` có khi mở từ dải xung đột.
    onopen: (id: string, key: string, turnId: string | null) => void;
  }

  let {
    board,
    byChapter,
    filters = $bindable(),
    sort = $bindable(),
    group = $bindable(),
    reading,
    onreading,
    onopen,
  }: Props = $props();

  let bar = $state<HTMLElement>();

  const matching = $derived(
    sortPropositions(filterPropositions(board, filters), board.scenes, sort),
  );
  const reader = $derived({
    id: READER,
    name: t("propositions.reader"),
    note: "",
  });
  const groups = $derived(
    groupPropositions(matching, [...board.people, reader], group),
  );
  const chapterChoices = $derived(
    board.scenes
      .filter(
        ({ chapter_no, scene_id, before_story }, index, all) =>
          all.findIndex((other) => other.chapter_no === chapter_no) === index &&
          // «Trước truyện» chỉ là một mục lọc khi có câu hỏi bắt đầu ở đó.
          (!before_story ||
            board.propositions.some((p) => p.start_scene_id === scene_id)),
      )
      .map((scene) => ({
        value: String(scene.chapter_no),
        label: chapterLabel(scene),
      })),
  );
  const chapters = $derived([
    { value: "", label: t("propositions.filter.any_chapter") },
    ...chapterChoices,
  ]);
  const readings = $derived([
    { value: "", label: t("propositions.filter.at_end") },
    // «Trước truyện» đứng trước mọi Chương nên không phải chỗ để tính tới.
    ...chapterChoices.filter(({ value }) => value !== "0"),
  ]);
  const people = $derived([
    { value: "", label: t("propositions.filter.any_person") },
    ...[...board.people, reader].map(({ id, name, note }) => ({
      value: id,
      label: name,
      description: note || undefined,
    })),
  ]);
  const statuses = [
    { value: "all", label: t("propositions.filter.all") },
    { value: "open", label: t("propositions.filter.open") },
    { value: "reopen", label: t("propositions.filter.reopen") },
    { value: "closed", label: t("propositions.filter.closed") },
  ];
  // Lõi xét «biết đúng», «tin sai» theo từng người, nên hai vai đó chỉ có khi đã chọn người.
  const asksCore = $derived(board.standing !== undefined);
  const roles = $derived(
    (["any", "right", "wrong", "speak"] as const)
      .filter((role) => !asksCore || filters.person !== "" || !isJudged(role))
      .map((role) => ({
        value: role,
        label: t(`propositions.filter.role_${role}`),
        description: t(
          role === "wrong" && onreading
            ? "propositions.filter.role_wrong_hint_at"
            : `propositions.filter.role_${role}_hint`,
        ),
      })),
  );

  const isJudged = (role: PersonRole) => role === "right" || role === "wrong";

  function setPerson(person: string): void {
    const drop = asksCore && person === "" && isJudged(filters.role);
    set({ person, ...(drop ? { role: "any" } : {}) });
  }

  function set(change: Partial<Filters>): void {
    filters = { ...filters, ...change };
  }

  // Khoảng Chương luôn xuôi: đổi một đầu vượt đầu kia thì kéo đầu kia theo.
  function setFrom(from: string): void {
    const after = from && filters.to && Number(from) > Number(filters.to);
    set({ from, to: after ? from : filters.to });
  }

  function setTo(to: string): void {
    const before = to && filters.from && Number(to) < Number(filters.from);
    set({ to, from: before ? to : filters.from });
  }

  // Nút Xóa lọc biến mất cùng lượt bấm, nên đưa focus về đầu câu lọc.
  function clear(): void {
    filters = NO_FILTERS;
    bar?.querySelector<HTMLElement>("button")?.focus();
  }

  function groupTitle(key: string): string {
    return group === "status"
      ? t(`propositions.status.${key}`)
      : personName(board, key);
  }
</script>

<div class="bar" bind:this={bar}>
  <div
    class="sentence"
    role="group"
    aria-label={t("propositions.filter.label")}
  >
    <span>{t("propositions.filter.show")}</span>
    <Dropdown
      variant="field"
      label={t("propositions.filter.status")}
      options={statuses}
      value={filters.status}
      onchange={(value: string) => set({ status: value as Filters["status"] })}
    />
    <span>{t("propositions.filter.that")}</span>
    <Dropdown
      variant="field"
      label={t("propositions.filter.person")}
      options={people}
      value={filters.person}
      onchange={setPerson}
    />
    <Dropdown
      variant="field"
      label={t("propositions.filter.role")}
      options={roles}
      value={filters.role}
      onchange={(value: string) => set({ role: value as PersonRole })}
    />
    <span>{t("propositions.filter.from")}</span>
    <Dropdown
      variant="field"
      label={t("propositions.filter.chapter_from")}
      options={chapters}
      value={filters.from}
      onchange={setFrom}
    />
    <span>{t("propositions.filter.to")}</span>
    <Dropdown
      variant="field"
      label={t("propositions.filter.chapter_to")}
      options={chapters}
      value={filters.to}
      onchange={setTo}
    />
    {#if onreading}
      <span data-reading>
        <Dropdown
          label={t("propositions.filter.at")}
          options={readings}
          value={reading}
          onchange={onreading}
        />
      </span>
    {/if}
  </div>
  <div class="controls">
    <span>{t("propositions.filter.sort")}</span>
    <SegmentedControl
      label={t("propositions.filter.sort")}
      options={[
        { value: "created", label: t("propositions.filter.sort_created") },
        { value: "latest", label: t("propositions.filter.sort_latest") },
      ]}
      value={sort}
      onchange={(value: SortKey) => (sort = value)}
    />
    <span>{t("propositions.filter.group")}</span>
    <SegmentedControl
      label={t("propositions.filter.group")}
      options={[
        { value: "none", label: t("propositions.filter.group_none") },
        { value: "status", label: t("propositions.filter.group_status") },
        { value: "person", label: t("propositions.filter.group_person") },
      ]}
      value={group}
      onchange={(value: GroupKey) => (group = value)}
    />
    <span class="count" role="status" data-shown-count>
      {t("propositions.filter.count", {
        shown: matching.length,
        total: board.propositions.length,
      })}
    </span>
    {#if isFiltering(filters) && matching.length > 0}
      <Button label={t("propositions.filter.clear")} onclick={clear} />
    {/if}
  </div>
</div>

{#if matching.length === 0}
  <EmptyState title={t("propositions.filter.no_match")}>
    {#snippet actions()}
      <Button label={t("propositions.filter.clear")} onclick={clear} />
    {/snippet}
  </EmptyState>
{:else}
  {#each groups as section (section.key)}
    <section data-group={section.key || undefined}>
      {#if section.key}
        <h2>
          {groupTitle(section.key)}
          <small>{section.propositions.length}</small>
        </h2>
      {/if}
      <ul>
        {#each section.propositions as proposition (proposition.proposition_id)}
          <PropositionRow
            {board}
            {proposition}
            {byChapter}
            level={section.key ? 3 : 2}
            groupKey={section.key}
            {onopen}
          />
        {/each}
      </ul>
    </section>
  {/each}
{/if}

<style>
  .bar {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .sentence,
  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .controls {
    padding-block-start: var(--space-2);
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .controls > span {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .count {
    margin-inline-start: auto;
  }

  h2 {
    margin: 0 0 var(--space-2);
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  small {
    margin-inline-start: var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>

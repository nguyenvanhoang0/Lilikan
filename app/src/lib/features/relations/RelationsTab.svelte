<!-- Tab Quan hệ của một hồ sơ (phiếu P-E37; A18 mức Cơ bản): danh sách và mạng quan hệ theo mốc đang chọn, thêm, sửa
     khoảng, gỡ và lấy lại. Dữ liệu và việc ghi đều qua props để phiếu P-E38 chỉ thay nguồn. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { Gender } from "./family";
  import AddRelationDialog from "./AddRelationDialog.svelte";
  import FamilyView from "./FamilyView.svelte";
  import { momentOptions, sentence, typeName } from "./labels";
  import PlacesView from "./PlacesView.svelte";
  import RanksView from "./RanksView.svelte";
  import RelationList from "./RelationList.svelte";
  import RelationMap from "./RelationMap.svelte";
  import {
    ALWAYS,
    boundFromKey,
    canWrite,
    chapterMoment,
    involves,
    rowsFor,
    viewsFor,
    type DraftIssue,
    type Relation,
    type RelationBoard,
    type RelationDraft,
    type Span,
  } from "./relations";
  import RemoveDialog from "./RemoveDialog.svelte";
  import SkillsView from "./SkillsView.svelte";
  import SpansDialog from "./SpansDialog.svelte";
  import TreePanel from "./TreePanel.svelte";

  interface Props {
    board: RelationBoard;
    situation: ViewState;
    profileId: string | null;
    profileHref: (id: string) => string;
    // Lõi kiểm bản nháp; màn không tự xét luật.
    oncheck: (draft: RelationDraft) => DraftIssue | null;
    onadd: (draft: RelationDraft) => void;
    onspans: (relationId: string, spans: readonly Span[]) => void;
    onremove: (relationId: string, attitudeIds: readonly string[]) => void;
    onrestore: (relationId: string) => void;
    onrestoretype: (typeId: string) => void;
    ongender: (profileId: string, gender: Gender) => void;
  }

  let {
    board,
    situation,
    profileId,
    profileHref,
    oncheck,
    onadd,
    onspans,
    onremove,
    onrestore,
    onrestoretype,
    ongender,
  }: Props = $props();

  type Action = "add" | "edit" | "remove";

  let heading = $state<HTMLElement>();
  let chosen = $state("list");
  let moment = $state(ALWAYS);
  let selected = $state<string | null>(null);
  // Mỗi lần mở là một hộp mới; hộp nằm lại sau khi đóng vì nó trả focus ở sự kiện `close`.
  let action = $state<Action | null>(null);
  let target = $state<Relation | null>(null);
  let dialogKey = $state(0);
  let dialogOpen = $state(false);

  const profile = $derived(profileId ? board.profiles.get(profileId) : null);
  const views = $derived(profile ? viewsFor(board, profile.type_code) : []);
  const view = $derived(views.find((item) => item === chosen) ?? "list");
  const chapter = $derived(chapterMoment(board.chapters, moment));
  const writable = $derived(canWrite(situation));
  const rows = $derived(
    profile
      ? rowsFor(
          board,
          profile.profile_id,
          moment === ALWAYS ? null : boundFromKey(board, moment),
        )
      : [],
  );
  const hasAny = $derived(
    profile !== null &&
      profile !== undefined &&
      board.relations.some((item) => involves(item, profile.profile_id)),
  );
  const picked = $derived(
    rows.filter(({ other }) => other.profile_id === selected),
  );
  const removed = $derived(
    profile
      ? board.removed.filter(({ relation }) =>
          involves(relation, profile.profile_id),
        )
      : [],
  );

  function openDialog(next: Action, relation: Relation | null = null): void {
    action = next;
    target = relation;
    dialogKey += 1;
    dialogOpen = true;
  }

  // Nút đã mở có thể biến mất cùng dòng vừa gỡ; khi đó focus về tiêu đề của tab.
  async function keepFocus(): Promise<void> {
    await tick();
    const document = heading?.ownerDocument;
    document?.defaultView?.requestAnimationFrame(() => {
      const focused = document.activeElement;
      if (
        !focused ||
        focused === document.body ||
        focused.closest("dialog:not([open])")
      )
        heading?.focus();
    });
  }

  function finish(run: () => void): void {
    run();
    dialogOpen = false;
    void keepFocus();
  }

  const openAdd = () => openDialog("add");
  const openEdit = (relation: Relation) => openDialog("edit", relation);
  const openRemove = (relation: Relation) => openDialog("remove", relation);
</script>

<div class="page" data-relations>
  {#if situation === "off"}
    <EmptyState title={t("relations.off")} />
  {:else if !profile}
    <EmptyState title={t("relations.missing")} />
  {:else}
    <header>
      <p class="muted">
        {t("relations.crumb", { story: board.story, profile: profile.title })}
      </p>
      <h1 bind:this={heading} tabindex="-1">
        {t("relations.heading", { profile: profile.title })}
      </h1>
      <p class="muted">{typeName(profile.type_code)}</p>
    </header>
    <ViewStateNotice state={situation} />
    {#if situation === "loading"}
      <div aria-busy="true"><LoadingState /></div>
    {:else}
      <div class="bar">
        <Dropdown
          label={t("relations.view.label")}
          options={views.map((value) => ({
            value,
            label: t(`relations.view.${value}`),
          }))}
          value={view}
          onchange={(next: string) => (chosen = next)}
        />
        <Dropdown
          label={t("relations.moment.label")}
          options={[
            { value: ALWAYS, label: t("relations.moment.always") },
            ...momentOptions(board),
          ]}
          bind:value={moment}
        />
        <span class="count" role="status">
          {#if view === "list" || view === "map"}
            {t("relations.count", { count: rows.length })}
          {/if}
        </span>
        <Button
          label={t("relations.add.open")}
          variant="primary"
          disabled={!writable}
          onclick={openAdd}
        />
      </div>
      {#if view === "family"}
        <FamilyView
          {board}
          {profile}
          moment={chapter}
          {writable}
          {profileHref}
          {ongender}
        />
      {:else if view === "ranks"}
        <RanksView {board} {profile} {moment} />
      {:else if view === "skills"}
        <SkillsView {board} {profile} {moment} />
      {:else if view === "places"}
        <PlacesView {board} {profile} moment={chapter} {profileHref} />
      {:else if !hasAny}
        <EmptyState title={t("relations.first.title")} />
      {:else if rows.length === 0}
        <EmptyState title={t("relations.no_match")}>
          {#snippet actions()}
            <Button
              label={t("relations.show_always")}
              onclick={() => {
                moment = ALWAYS;
                void keepFocus();
              }}
            />
          {/snippet}
        </EmptyState>
      {:else if view === "list"}
        <RelationList
          {board}
          {profile}
          {rows}
          {writable}
          {profileHref}
          onedit={openEdit}
          onremove={openRemove}
        />
      {:else}
        <TreePanel
          label={t("relations.map.panel")}
          title={picked[0]
            ? t("relations.map.with", { profile: picked[0].other.title })
            : t("relations.map.all")}
        >
          {#snippet diagram()}
            <RelationMap
              {profile}
              {rows}
              selected={picked.length > 0 ? selected : null}
              onselect={(id: string | null) => (selected = id)}
            />
          {/snippet}
          <RelationList
            {board}
            {profile}
            rows={picked.length > 0 ? picked : rows}
            level={3}
            {writable}
            {profileHref}
            onedit={openEdit}
            onremove={openRemove}
          />
        </TreePanel>
      {/if}
    {/if}
    {#if situation !== "loading" && removed.length > 0}
      <details class="removed" data-removed>
        <summary>
          {t("relations.removed.title", { count: removed.length })}
        </summary>
        <ul>
          {#each removed as { relation, attitudes } (relation.relation_id)}
            <li>
              <span>
                {sentence(board, relation)}
                {#if attitudes.length > 0}
                  <span class="muted">
                    {t("relations.removed.with", { count: attitudes.length })}
                  </span>
                {/if}
              </span>
              <Button
                label={t("relations.removed.restore")}
                disabled={!writable}
                onclick={() => {
                  onrestore(relation.relation_id);
                  void keepFocus();
                }}
              />
            </li>
          {/each}
        </ul>
      </details>
    {/if}
  {/if}
</div>

{#if profile && action}
  {#key dialogKey}
    {#if action === "add"}
      <AddRelationDialog
        bind:open={dialogOpen}
        {board}
        {profile}
        {moment}
        {oncheck}
        {onrestoretype}
        onsave={(draft: RelationDraft) => finish(() => onadd(draft))}
      />
    {:else if target && action === "edit"}
      {@const relation = target}
      <SpansDialog
        bind:open={dialogOpen}
        {board}
        {relation}
        onsave={(spans: readonly Span[]) =>
          finish(() => onspans(relation.relation_id, spans))}
      />
    {:else if target}
      {@const relation = target}
      <RemoveDialog
        bind:open={dialogOpen}
        {board}
        {relation}
        onremove={(ids: readonly string[]) =>
          finish(() => onremove(relation.relation_id, ids))}
      />
    {/if}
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

  h1,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  h1 {
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-body) * 2);
    font-weight: var(--font-weight-medium);
    line-height: 1.2;
  }

  h1:focus-visible,
  summary:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .muted,
  .count,
  summary {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .count {
    margin-inline-end: auto;
  }

  summary {
    min-block-size: var(--space-5);
    cursor: pointer;
  }

  .removed ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
  }

  .removed li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
</style>

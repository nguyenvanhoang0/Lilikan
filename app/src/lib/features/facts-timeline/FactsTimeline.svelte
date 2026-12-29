<!-- Tab Wiki × Timeline (phiếu P-E24): khung trang theo A25 mục 4, lưới băng giá trị theo A5 mục 1. Chỉ có trục Được
     kể, lớp Trạng thái và góc nhìn Sự thật. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import AtPanel from "./AtPanel.svelte";
  import FactDialog from "./FactDialog.svelte";
  import FactsGrid from "./FactsGrid.svelte";
  import {
    canWrite,
    gridLines,
    lineKey,
    type EditFields,
    type FactBoard,
    type FactItem,
    type RecordFields,
  } from "./facts";
  import { chapterName, sentence, typeName } from "./labels";

  interface Props {
    board: FactBoard;
    situation: ViewState;
    // Công cụ nào tắt khi tình huống là `off`.
    offCause: "timeline" | "facts";
    // Mở đúng giao điểm; ID lạ thì về ô đầu.
    initialProfileId: string | null;
    initialChapterId: string | null;
    // `false` khi đã có nhiều bản ghi bắt đầu ở đúng Chương đó.
    onrecord: (fields: RecordFields) => boolean;
    onedit: (fact: FactItem, fields: EditFields) => void;
    // Kèm Chương đang xem để báo giá trị còn lại ở đó.
    onremove: (fact: FactItem, chapter: number) => void;
  }

  let {
    board,
    situation,
    offCause,
    initialProfileId,
    initialChapterId,
    onrecord,
    onedit,
    onremove,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let grid = $state<{ focusActive: () => void }>();
  let panel = $state<{ focusHeading: () => void }>();
  // `null` là mặc định: các hồ sơ có bản ghi.
  let chosen = $state<string[] | null>(untrack(startingFilter));
  let selected = $state(untrack(startingPoint));
  let panelOpen = $state(false);
  // Mỗi lần mở là một hộp mới; hộp nằm lại sau khi đóng vì nó trả focus ở sự kiện `close`.
  let dialogKey = $state(0);
  let dialogOpen = $state(false);
  let editing = $state<FactItem | null>(null);

  const writable = $derived(canWrite(situation));
  const withFacts = $derived(
    new Set(board.rows.map(({ profile_id }) => profile_id)),
  );
  const shown = $derived(
    board.profiles.filter(({ profile_id }) =>
      chosen ? chosen.includes(profile_id) : withFacts.has(profile_id),
    ),
  );
  const lines = $derived(gridLines(board, shown));
  // Hàng của trường vừa gỡ hết bản ghi thì về hàng đầu của hồ sơ, hồ sơ không còn hiện thì về hàng đầu lưới.
  const line = $derived.by(() => {
    const find = (key: string) => lines.findIndex((item) => item.key === key);
    const exact = find(lineKey(selected.profileId, selected.code));
    return Math.max(0, exact < 0 ? find(selected.profileId) : exact);
  });
  const current = $derived(lines[line]);
  const profileRows = $derived(
    board.rows.filter(
      ({ profile_id }) => profile_id === current?.profile.profile_id,
    ),
  );
  const readRows = $derived(current?.row ? [current.row] : profileRows);
  const chapter = $derived(selected.chapter);
  // Lối sửa ngay ở dòng đọc cho bản ghi mất Chương làm mốc.
  const lostFact = $derived.by(() => {
    const state = current?.row?.states[chapter];
    return state?.reason === "boundary_missing"
      ? state.fact_ids
          .flatMap((id) => board.facts.get(id) ?? [])
          .find(({ start, end }) =>
            [start, end].some(
              (bound) =>
                bound.mode === "chapter" &&
                !board.chapters.some(
                  ({ chapter_id }) => chapter_id === bound.chapter_id,
                ),
            ),
          )
      : undefined;
  });
  const pickerGroups = $derived([
    {
      title: t("facts_timeline.filter.group"),
      options: board.profiles.map(({ profile_id, title, type_code }) => ({
        value: profile_id,
        label: title,
        description: typeName(type_code),
      })),
    },
  ]);

  function startingFilter(): string[] | null {
    const owners = new Set(board.rows.map(({ profile_id }) => profile_id));
    if (situation === "no_match")
      return board.profiles
        .map(({ profile_id }) => profile_id)
        .filter((id) => !owners.has(id));
    // Hồ sơ mở bằng địa chỉ mà chưa có bản ghi thì vẫn phải thấy được.
    const known = board.profiles.some(
      ({ profile_id }) => profile_id === initialProfileId,
    );
    return known && initialProfileId && !owners.has(initialProfileId)
      ? [...owners, initialProfileId]
      : null;
  }

  function startingPoint(): {
    profileId: string;
    code: string | null;
    chapter: number;
  } {
    const chapterAt = board.chapters.findIndex(
      ({ chapter_id }) => chapter_id === initialChapterId,
    );
    const target =
      board.rows.find(({ profile_id }) => profile_id === initialProfileId) ??
      (initialProfileId === null ? board.rows[0] : undefined);
    return {
      profileId: target?.profile_id ?? initialProfileId ?? "",
      code: target?.attribute_code ?? null,
      chapter: Math.max(0, chapterAt),
    };
  }

  function select(nextLine: number, nextChapter: number): void {
    const item = lines[nextLine];
    if (item)
      selected = {
        profileId: item.profile.profile_id,
        code: item.row?.attribute_code ?? null,
        chapter: nextChapter,
      };
    else selected = { ...selected, chapter: nextChapter };
  }

  async function openPanel(): Promise<void> {
    panelOpen = true;
    await tick();
    panel?.focusHeading();
  }

  async function closePanel(): Promise<void> {
    panelOpen = false;
    await tick();
    grid?.focusActive();
  }

  function openDialog(fact: FactItem | null): void {
    editing = fact;
    dialogKey += 1;
    dialogOpen = true;
  }

  // Nút đã mở có thể biến mất cùng bản ghi; khi đó hộp vừa đóng vẫn còn giữ focus.
  async function keepFocus(): Promise<void> {
    await tick();
    const document = root?.ownerDocument;
    document?.defaultView?.requestAnimationFrame(() => {
      const focused = document.activeElement;
      const lost =
        !focused ||
        focused === document.body ||
        focused.closest("dialog:not([open])");
      if (!lost) return;
      if (panel) panel.focusHeading();
      else grid?.focusActive();
    });
  }

  function save(fields: RecordFields | EditFields): boolean {
    if (editing && "start" in fields) {
      onedit(editing, fields);
    } else if ("profile_id" in fields) {
      if (!onrecord(fields)) return false;
      if (chosen && !chosen.includes(fields.profile_id))
        chosen = [...chosen, fields.profile_id];
      selected = {
        profileId: fields.profile_id,
        code: fields.attribute_code,
        chapter: Math.max(
          0,
          board.chapters.findIndex(
            ({ chapter_id }) => chapter_id === fields.chapter_id,
          ),
        ),
      };
    }
    dialogOpen = false;
    void keepFocus();
    return true;
  }

  function remove(fact: FactItem): void {
    onremove(fact, chapter);
    void keepFocus();
  }
</script>

<div class="page" data-facts-timeline bind:this={root}>
  {#if situation === "off"}
    <EmptyState title={t(`facts_timeline.off.${offCause}`)} />
  {:else}
    <header>
      <p class="crumb">{t("facts_timeline.crumb", { story: board.story })}</p>
      <div class="heading">
        <h1>{t("facts_timeline.title")}</h1>
        <span class="layer">{t("facts_timeline.layer")}</span>
      </div>
    </header>
    <ViewStateNotice state={situation} />
    {#if situation === "loading"}
      <div aria-busy="true"><LoadingState /></div>
    {:else}
      <div class="filter">
        <Picker
          label={t("facts_timeline.filter.label")}
          unit={t("facts_timeline.filter.unit")}
          groups={pickerGroups}
          multiple
          value={shown.map(({ profile_id }) => profile_id)}
          onchange={(ids: string[]) => (chosen = ids)}
        />
      </div>
      {#if board.rows.length === 0}
        <EmptyState title={t("facts_timeline.first.title")}>
          {#snippet actions()}
            <Button
              label={t("facts_timeline.first.action")}
              variant="primary"
              disabled={!writable}
              onclick={() => openDialog(null)}
            />
          {/snippet}
        </EmptyState>
      {:else if !shown.some(({ profile_id }) => withFacts.has(profile_id))}
        <EmptyState
          title={t(
            shown.length
              ? "facts_timeline.no_match"
              : "facts_timeline.filter.none",
          )}
        >
          {#snippet actions()}
            <Button
              label={t("facts_timeline.filter.default")}
              onclick={() => {
                chosen = null;
                void keepFocus();
              }}
            />
          {/snippet}
        </EmptyState>
      {/if}
      {#if current}
        <FactsGrid
          bind:this={grid}
          {board}
          {lines}
          {line}
          {chapter}
          onselect={select}
          onopen={() => void openPanel()}
        />
        <div
          class="legend"
          role="note"
          aria-label={t("facts_timeline.legend.label")}
        >
          {#each ["value", "undetermined", "conflict"] as kind (kind)}
            <span>
              <i data-kind={kind}></i>{t(`facts_timeline.legend.${kind}`)}
            </span>
          {/each}
          <span>{t("facts_timeline.legend.empty")}</span>
          <span>{t("facts_timeline.legend.ongoing")}</span>
        </div>
        <div class="reading">
          <p role="status" data-reading>
            {#each readRows as row (row.attribute_code)}
              <span>{sentence(board, current.profile, row, chapter)}</span>
            {:else}
              <span>
                {t("facts_timeline.sentence.no_facts", {
                  profile: current.profile.title,
                  chapter: chapterName(board.chapters[chapter]),
                })}
              </span>
            {/each}
          </p>
          {#if lostFact}
            <Button
              label={t("facts_timeline.panel.edit")}
              disabled={!writable}
              onclick={() => openDialog(lostFact)}
            />
          {/if}
          <Button
            label={t("facts_timeline.open_at")}
            onclick={() => void openPanel()}
          />
          <Button
            label={t("facts_timeline.record")}
            disabled={!writable}
            onclick={() => openDialog(null)}
          />
        </div>
        {#if panelOpen}
          <AtPanel
            bind:this={panel}
            {board}
            profile={current.profile}
            rows={profileRows}
            code={current.row?.attribute_code ?? null}
            {chapter}
            {writable}
            onjump={(next: number) => select(line, next)}
            onedit={openDialog}
            onremove={remove}
            onclose={() => void closePanel()}
          />
        {/if}
      {/if}
    {/if}
  {/if}
</div>

{#if dialogKey > 0}
  {#key dialogKey}
    <FactDialog
      bind:open={dialogOpen}
      {board}
      fact={editing}
      profileId={current?.profile.profile_id ?? ""}
      code={current?.row?.attribute_code ?? null}
      {chapter}
      onsave={save}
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

  .crumb,
  h1,
  .reading p {
    margin: 0;
  }

  .crumb,
  .layer {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .heading {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-3);
  }

  h1 {
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-body) * 2);
    font-weight: var(--font-weight-medium);
    line-height: 1.2;
  }

  .filter {
    display: flex;
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .legend span {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .legend i {
    inline-size: var(--space-5);
    block-size: var(--space-3);
    border-inline-start: calc(var(--border-width) * 3) solid var(--color-accent);
    background: color-mix(in srgb, var(--color-accent) 18%, var(--color-paper));
  }

  .legend i[data-kind="undetermined"] {
    border-color: var(--color-text-muted);
    background: repeating-linear-gradient(
      135deg,
      var(--color-paper) 0 var(--space-1),
      var(--color-line) var(--space-1) calc(var(--space-1) * 1.5)
    );
  }

  .legend i[data-kind="conflict"] {
    border: var(--border-width) dashed var(--color-error);
    border-inline-start: calc(var(--border-width) * 3) solid var(--color-error);
    background: var(--color-error-bg);
  }

  .reading {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .reading p {
    display: flex;
    flex: 1 1 calc(var(--space-7) * 6);
    flex-direction: column;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }
</style>

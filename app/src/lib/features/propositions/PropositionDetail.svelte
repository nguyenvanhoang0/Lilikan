<!-- Một mệnh đề đang mở (phiếu P-E21; `.md-card` của A8): đáp án cuối, bảng người × lượt, lịch sử của một người, các
     lượt và điểm kết thúc. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import AnswerBoard from "./AnswerBoard.svelte";
  import ClosingPanel from "./ClosingPanel.svelte";
  import HistoryPanel from "./HistoryPanel.svelte";
  import { answerText, personName, placeLabel } from "./labels";
  import {
    columnsOf,
    historyOf,
    isCounted,
    lastReady,
    type Board,
    type ClosingKind,
    type ClosingOptions,
    type ClosingPlace,
    type ClosingSuggestion,
    type PropositionView,
    type TurnFields,
  } from "./propositions";
  import TurnDialog from "./TurnDialog.svelte";
  import TurnList from "./TurnList.svelte";

  interface Props {
    board: Board;
    proposition: PropositionView;
    byChapter: boolean;
    writable: boolean;
    // Lượt có đáp án xung đột cần tô.
    markedTurn: string | null;
    onaddturn: (fields: TurnFields) => Promise<string>;
    onremoveturn: (turnId: string) => unknown;
    onswitchturn: (turnId: string, on: boolean) => void;
    onsetfinal: (answerId: string, answer: string) => void;
    suggestClosing: (
      place: ClosingPlace,
      options: ClosingOptions,
    ) => ClosingSuggestion | null | Promise<ClosingSuggestion | null>;
    onclose: (place: ClosingPlace, kind: ClosingKind) => void;
    onreopen: () => void;
    onkeepclosed: () => void;
  }

  let {
    board,
    proposition,
    byChapter,
    writable,
    markedTurn,
    onaddturn,
    onremoveturn,
    onswitchturn,
    onsetfinal,
    suggestClosing,
    onclose,
    onreopen,
    onkeepclosed,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let mode = $state<"detail" | "compact">("detail");
  // Cột đang xem; trống thì theo lượt cuối có kết quả.
  let picked = $state(untrack(() => markedTurn));
  let person = $state(untrack(() => Math.max(rowOf(markedTurn), 0)));
  let historyOpen = $state(false);
  let dialogKey = $state(0);
  let dialogOpen = $state(false);

  const columns = $derived(columnsOf(proposition, board.scenes));
  const current = $derived(
    columns.find((column) => column.key === picked && isCounted(column)) ??
      lastReady(columns),
  );
  const finals = $derived(proposition.answers.filter((item) => item.is_final));
  const choices = $derived(
    proposition.answers
      .filter(({ answer_id }) => proposition.final_choices.includes(answer_id))
      .map(({ answer_id, text }) => ({
        value: answer_id,
        label: text,
        disabled: !writable,
      })),
  );
  const conflictTurn = $derived(
    proposition.turns.find(
      ({ turn_id }) => turn_id === proposition.conflict_turn_id,
    ),
  );
  const history = $derived(historyOf(columns, person));

  // Hàng của một lượt là người nhận đầu tiên của lượt đó.
  function rowOf(turnId: string | null): number {
    const turn = proposition.turns.find(({ turn_id }) => turn_id === turnId);
    return proposition.table.people.indexOf(turn?.to[0].subject ?? "");
  }

  function place(sceneId: string): string {
    const scene = board.scenes.find(({ scene_id }) => scene_id === sceneId);
    return placeLabel(scene ?? null, byChapter);
  }

  function focusRow(): void {
    root
      ?.querySelector<HTMLElement>(`[data-person-button="${person}"]`)
      ?.focus();
  }

  onMount(() => {
    if (!markedTurn) return;
    root
      ?.querySelector(`[data-column="${CSS.escape(markedTurn)}"]`)
      ?.scrollIntoView({ block: "nearest", inline: "center" });
    focusRow();
  });

  async function openHistory(): Promise<void> {
    historyOpen = true;
    await tick();
    root?.querySelector<HTMLElement>("[data-history] h2")?.focus();
  }

  async function showConflict(): Promise<void> {
    if (!conflictTurn) return;
    picked = conflictTurn.turn_id;
    person = Math.max(rowOf(picked), 0);
    await tick();
    focusRow();
  }

  function setFinal(answerId: string): void {
    const answer = proposition.answers.find(
      ({ answer_id }) => answer_id === answerId,
    );
    if (answer && !answer.is_final) onsetfinal(answerId, answer.text);
  }

  async function addTurn(fields: TurnFields): Promise<void> {
    const id = await onaddturn(fields);
    dialogOpen = false;
    // Xem ngay cột vừa thêm.
    picked = id;
  }

  // Nút xóa biến mất cùng lượt, nên đưa focus về nút Thêm lượt.
  async function removeTurn(turnId: string): Promise<void> {
    await onremoveturn(turnId);
    await tick();
    root?.querySelector<HTMLElement>("[data-add-turn] button")?.focus();
  }
</script>

<article data-proposition-detail bind:this={root}>
  <header>
    <div class="heading">
      <h1 tabindex="-1">{proposition.question}</h1>
      <p>
        {t("propositions.row.start", {
          place: place(proposition.start_scene_id),
        })}
        {#if proposition.subjects.length > 0}
          · {t("propositions.subjects", {
            names: proposition.subjects
              .map((id) => personName(board, id))
              .join(", "),
          })}
        {/if}
      </p>
      {#if proposition.note}<p class="note">{proposition.note}</p>{/if}
    </div>
    <span class="badge" data-status={proposition.status}>
      {t(`propositions.status.${proposition.status}`)}
    </span>
    <SegmentedControl
      label={t("propositions.board.mode")}
      options={[
        { value: "compact", label: t("propositions.board.compact") },
        { value: "detail", label: t("propositions.board.detail") },
      ]}
      value={mode}
      onchange={(value: "detail" | "compact") => (mode = value)}
    />
  </header>

  {#if conflictTurn}
    {#if picked === conflictTurn.turn_id}
      <p class="conflict" role="status" data-conflict-here>
        {t("propositions.conflict_here", {
          place: place(conflictTurn.scene_id),
        })}
      </p>
    {:else}
      <button
        type="button"
        class="conflict"
        data-conflict
        onclick={() => void showConflict()}
      >
        {t("propositions.conflict", { place: place(conflictTurn.scene_id) })}
      </button>
    {/if}
  {/if}

  <div class="truth" data-truth>
    <span>{t("propositions.truth.label")}</span>
    <b>
      {finals.length
        ? finals.map(({ text }) => text).join(", ")
        : t("propositions.truth.none")}
    </b>
    {#if choices.length > 1}
      <span class="change">
        {#if usesDropdown(choices.length)}
          <Dropdown
            label={t("propositions.truth.change")}
            options={choices}
            value={finals[0]?.answer_id ?? ""}
            disabled={!writable}
            onchange={setFinal}
          />
        {:else}
          <span>{t("propositions.truth.change")}</span>
          <SegmentedControl
            label={t("propositions.truth.change")}
            options={choices}
            value={finals[0]?.answer_id ?? ""}
            onchange={setFinal}
          />
        {/if}
      </span>
    {/if}
  </div>
  <ul class="answers" aria-label={t("propositions.answers.label")}>
    {#each proposition.answers as answer (answer.answer_id)}
      <li>{answer.text}</li>
    {/each}
    <li>{answerText(proposition, "unknown")}</li>
  </ul>

  <div class="columns">
    <div class="board">
      <AnswerBoard
        {board}
        {proposition}
        {columns}
        {byChapter}
        compact={mode === "compact"}
        currentKey={current?.key ?? null}
        marked={picked && picked === proposition.conflict_turn_id
          ? { key: picked, person: rowOf(picked) }
          : null}
        bind:person
        onpickcolumn={(key: string) => (picked = key)}
        onopenhistory={() => void openHistory()}
      />
      {#if historyOpen}
        <HistoryPanel
          {board}
          {proposition}
          {byChapter}
          name={personName(board, proposition.table.people[person])}
          entries={history}
          onclose={() => {
            historyOpen = false;
            focusRow();
          }}
        />
      {/if}
    </div>
    <TurnList
      {board}
      {proposition}
      {columns}
      {byChapter}
      {writable}
      currentKey={current?.key ?? null}
      {onswitchturn}
      onremoveturn={(turnId: string) => void removeTurn(turnId)}
    >
      {#snippet add()}
        <span data-add-turn>
          <Button
            label={t("propositions.new_turn.add")}
            disabled={!writable}
            onclick={() => {
              dialogKey += 1;
              dialogOpen = true;
            }}
          />
        </span>
      {/snippet}
    </TurnList>
  </div>

  <ClosingPanel
    {board}
    {proposition}
    {byChapter}
    {writable}
    currentSceneId={current?.scene?.scene_id ?? proposition.start_scene_id}
    suggest={suggestClosing}
    {onclose}
    {onreopen}
    onkeep={onkeepclosed}
  />
</article>

{#if dialogKey > 0}
  {#key dialogKey}
    <TurnDialog
      bind:open={dialogOpen}
      {board}
      {proposition}
      {byChapter}
      onsave={addTurn}
    />
  {/key}
{/if}

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-3);
  }

  .heading {
    flex: 1;
    min-inline-size: 0;
  }

  h1,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  /* `.md-ch h3`: 19 px, đậm. */
  h1 {
    font-size: calc(var(--font-size-heading) * 1.25);
    font-weight: var(--font-weight-strong);
    line-height: 1.35;
  }

  h1:focus-visible,
  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .heading p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .heading .note {
    color: var(--color-text);
    white-space: pre-line;
  }

  .badge {
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
  }

  .conflict {
    align-self: flex-start;
    min-block-size: var(--space-5);
    padding: var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-error);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    text-align: start;
  }

  button.conflict {
    cursor: pointer;
  }

  .truth {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-bg);
  }

  .truth span {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .change {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    margin-inline-start: auto;
  }

  .answers {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .answers li {
    padding: calc(var(--space-1) / 2) var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-pill);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* `.md-cgrid`: khung Lượt rộng 380 px, cách bảng một đường kẻ. */
  .columns {
    display: grid;
    grid-template-columns:
      minmax(0, 1fr)
      minmax(0, calc(var(--space-7) * 8));
    gap: var(--space-4);
    align-items: start;
  }

  .board {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  @media (width < 1280px) {
    .columns {
      grid-template-columns:
        minmax(0, 1fr)
        minmax(0, calc(var(--space-7) * 6));
    }
  }
</style>

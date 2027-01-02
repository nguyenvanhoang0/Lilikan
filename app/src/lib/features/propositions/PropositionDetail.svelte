<!-- Một mệnh đề đang mở (phiếu P-E21; `.md-card` của A8): đáp án cuối, bảng người × lượt, lịch sử của một người, các
     lượt và điểm kết thúc. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { message } from "../../workspace/idea-writes";
  import { askAboutForm } from "../../workspace/pending-form.svelte";
  import AnswerBoard from "./AnswerBoard.svelte";
  import type { Drafts } from "./drafts.svelte";
  import ClosingPanel from "./ClosingPanel.svelte";
  import HistoryPanel from "./HistoryPanel.svelte";
  import LostTurns from "./LostTurns.svelte";
  import NoteEditor from "./NoteEditor.svelte";
  import PlaceDialog from "./PlaceDialog.svelte";
  import { answerText, personName, placeLabel, startText } from "./labels";
  import {
    columnsOf,
    historyOf,
    isCounted,
    lastReady,
    statusOf,
    type Board,
    type ClosingKind,
    type ClosingOptions,
    type ClosingPlace,
    type ClosingSuggestion,
    type LiveActions,
    type PropositionView,
    type Turn,
    type TurnDraft,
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
    // Nơi gọi giữ, vì trang này mất khi về danh sách.
    drafts: Drafts;
    actions?: LiveActions;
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
    drafts,
    actions,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let mode = $state<"detail" | "compact">("detail");
  // Cột đang xem; trống thì theo lượt cuối có kết quả.
  let picked = $state(untrack(() => markedTurn));
  let person = $state(untrack(() => Math.max(rowOf(markedTurn), 0)));
  let historyOpen = $state(false);
  let dialogKey = $state(0);
  let dialogOpen = $state(false);
  let keptTurn = $state.raw<TurnDraft | null>(null);

  // Lượt đang chọn lại chỗ. Hộp nằm lại sau khi đóng vì nó trả focus ở sự kiện `close`.
  let placing = $state.raw<Turn | null>(null);
  let placeKey = $state(0);
  let placeOpen = $state(false);
  let keptPlace = $state<string | null>(null);
  let adding = $state(false);
  let typed = $state("");
  let sendingAnswer = $state(false);
  let answerFailure = $state("");

  const id = $derived(proposition.proposition_id);
  const status = $derived(statusOf(proposition));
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

  askAboutForm({
    open: () => adding && writable,
    dirty: () => typed.trim() !== "",
    sending: () => sendingAnswer,
    discard: () => (adding = false),
  });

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

  function openTurn(): void {
    keptTurn = drafts.turn(id).take();
    dialogKey += 1;
    dialogOpen = true;
  }

  function openPlace(turn: Turn): void {
    placing = turn;
    keptPlace = drafts.place(id, turn.turn_id).take();
    placeKey += 1;
    placeOpen = true;
  }

  function placeTurn(turnId: string): void {
    const turn = proposition.turns.find(({ turn_id }) => turn_id === turnId);
    if (turn) openPlace(turn);
  }

  async function savePlace(sceneId: string): Promise<void> {
    if (!placing || !actions) return;
    const turnId = placing.turn_id;
    await actions.moveTurn(id, turnId, sceneId);
    placeOpen = false;
    picked = turnId;
  }

  function showClosing(): void {
    const closing = root?.querySelector<HTMLElement>("[data-closing]");
    closing?.scrollIntoView({ block: "center" });
    closing?.focus({ preventScroll: true });
  }

  async function startAnswer(): Promise<void> {
    adding = true;
    await tick();
    root?.querySelector<HTMLElement>("[data-new-answer]")?.focus();
  }

  async function stopAnswer(): Promise<void> {
    adding = false;
    typed = "";
    answerFailure = "";
    await tick();
    const button = root?.querySelector<HTMLElement>("[data-add-answer] button");
    if (button) button.focus();
    else focusAnswers();
  }

  // Ô và nút của đáp án vừa lưu đã mất: về hàng đáp án, trừ khi tác giả đã sang chỗ khác.
  function focusAnswers(): void {
    const doc = root?.ownerDocument;
    if (doc?.activeElement === doc?.body)
      root?.querySelector<HTMLElement>("[data-answer-row]")?.focus();
  }

  function onAnswerKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (event.key === "Enter") {
      event.preventDefault();
      void addAnswer();
    } else if (event.key === "Escape") {
      // Chặn cả khi còn chữ, để Esc không đưa con trỏ lên tab (HD-567).
      event.preventDefault();
      if (typed.trim() === "" && !sendingAnswer) void stopAnswer();
    }
  }

  async function addAnswer(): Promise<void> {
    const text = typed.trim();
    if (text === "" || sendingAnswer || !actions) return;
    sendingAnswer = true;
    answerFailure = "";
    try {
      await actions.addAnswer(id, text);
      typed = "";
      adding = false;
      await tick();
      focusAnswers();
    } catch (cause) {
      answerFailure = message(cause);
    } finally {
      sendingAnswer = false;
    }
  }

  // Nút xóa biến mất cùng lượt, nên đưa focus về nút Thêm lượt.
  async function removeTurn(turnId: string): Promise<void> {
    await onremoveturn(turnId);
    // Lượt đã mất thì nháp chỗ của nó không còn hộp nào để mở.
    if (!proposition.turns.some(({ turn_id }) => turn_id === turnId))
      drafts.place(id, turnId).keep(null);
    await tick();
    root?.querySelector<HTMLElement>("[data-add-turn] button")?.focus();
  }
</script>

<article data-proposition-detail bind:this={root}>
  <header>
    <div class="heading">
      <h1 tabindex="-1">{proposition.question}</h1>
      <p>
        {startText(board, proposition, byChapter)}
        {#if proposition.subjects.length > 0}
          · {t("propositions.subjects", {
            names: proposition.subjects
              .map((id) => personName(board, id))
              .join(", "),
          })}
        {/if}
      </p>
      <NoteEditor
        note={proposition.note}
        {writable}
        onsave={actions && ((note: string) => actions.saveNote(id, note))}
      />
    </div>
    {#if status === "reopen"}
      <button
        type="button"
        class="badge"
        data-status="reopen"
        aria-label={t("propositions.status.to_closing")}
        onclick={showClosing}
      >
        {t("propositions.status.reopen")}
      </button>
    {:else}
      <span class="badge" data-status={status}>
        {t(`propositions.status.${status}`)}
      </span>
    {/if}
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

  {#if actions}
    <LostTurns
      {board}
      {proposition}
      {writable}
      onplace={openPlace}
      onputaway={(turnId: string, hidden: boolean) =>
        actions.putAway(id, turnId, hidden)}
    />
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
  <ul
    class="answers"
    tabindex="-1"
    data-answer-row
    aria-label={t("propositions.answers.label")}
  >
    {#each proposition.answers as answer (answer.answer_id)}
      <li data-answer={answer.answer_id}>
        {answer.text}
        {#if actions}
          <button
            type="button"
            aria-label={t("propositions.answers.remove", {
              answer: answer.text,
            })}
            disabled={!writable}
            onclick={() => actions.removeAnswer(id, answer.answer_id)}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 6l12 12M18 6 6 18" />
            </svg>
          </button>
        {/if}
      </li>
    {:else}
      <li data-no-answer>{t("propositions.answers.none")}</li>
    {/each}
    <li>{answerText(proposition, "unknown")}</li>
  </ul>
  {#if actions && (adding || proposition.answers.length === 0)}
    <div class="add-answer">
      {#if adding}
        <input
          type="text"
          data-new-answer
          aria-label={t("propositions.add.answer")}
          readonly={sendingAnswer}
          bind:value={typed}
          onkeydown={onAnswerKeydown}
        />
        <Button
          label={t("propositions.answers.add_save")}
          variant="primary"
          disabled={!writable || typed.trim() === ""}
          busy={sendingAnswer}
          onclick={() => void addAnswer()}
        />
        <Button
          label={t("propositions.answers.add_cancel")}
          disabled={sendingAnswer}
          onclick={() => void stopAnswer()}
        />
        {#if answerFailure}
          <p class="failure" role="alert">{answerFailure}</p>
        {/if}
      {:else}
        <span data-add-answer>
          <Button
            label={t("propositions.answers.add")}
            disabled={!writable}
            onclick={() => void startAnswer()}
          />
        </span>
      {/if}
    </div>
  {/if}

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
        onplace={actions && writable ? placeTurn : undefined}
      />
    </div>
    <div class="side">
      <div class="fill">
        {#if historyOpen}
          <div class="history">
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
          </div>
        {/if}
        <TurnList
          {board}
          {proposition}
          {columns}
          {byChapter}
          {writable}
          currentKey={current?.key ?? null}
          {onswitchturn}
          onremoveturn={(turnId: string) => void removeTurn(turnId)}
          onplace={actions && placeTurn}
        >
          {#snippet add()}
            <span data-add-turn>
              <Button
                label={t("propositions.new_turn.add")}
                disabled={!writable}
                onclick={openTurn}
              />
            </span>
          {/snippet}
        </TurnList>
      </div>
    </div>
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
      kept={keptTurn}
      onkeep={drafts.turn(id).keep}
      ondrop={drafts.turn(id).drop}
      onsave={addTurn}
      oncopyprofile={actions?.copyProfile}
    />
  {/key}
{/if}

{#if placing && placeKey > 0}
  {@const slot = drafts.place(id, placing.turn_id)}
  {#key placeKey}
    <PlaceDialog
      bind:open={placeOpen}
      {board}
      {proposition}
      turn={placing}
      {byChapter}
      kept={keptPlace}
      onkeep={slot.keep}
      ondrop={slot.drop}
      onsave={savePlace}
    />
  {/key}
{/if}

<style>
  article {
    container-type: inline-size;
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
  .answers:focus-visible,
  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .heading p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  button.badge {
    min-block-size: var(--space-5);
    border: var(--border-width) solid var(--color-warm);
    color: var(--color-text);
    font-family: inherit;
    cursor: pointer;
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
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .answers button {
    display: inline-grid;
    place-items: center;
    inline-size: var(--space-5);
    block-size: var(--space-5);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    vertical-align: middle;
    cursor: pointer;
  }

  .answers svg {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }

  .add-answer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .add-answer input {
    min-block-size: var(--control-height);
    padding: 0 var(--space-2);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  .failure {
    color: var(--color-error-text);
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
  }

  /* `.md-lgw > .md-lgp`: cột bên cao đúng bằng bảng, ít nhất 420 px, tự cuộn. */
  .side {
    position: relative;
    min-block-size: calc(var(--space-7) * 8.75);
    min-inline-size: 0;
  }

  .fill {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .history {
    flex: 0 1 auto;
    min-block-size: 0;
    max-block-size: 60%;
    overflow: auto;
  }

  .board {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  /* Theo bề rộng của trang mệnh đề, không theo cửa sổ: mở cột công cụ cạnh bảng cũng làm trang hẹp lại (HD-560). */
  @container (width < 1040px) {
    .columns {
      grid-template-columns:
        minmax(0, 1fr)
        minmax(0, calc(var(--space-7) * 6));
    }
  }

  /* Khung Lượt xuống dưới bảng, cao theo nội dung. */
  @container (width < 900px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }

    .side {
      min-block-size: 0;
    }

    .fill {
      position: static;
    }

    .history {
      max-block-size: none;
    }
  }
</style>

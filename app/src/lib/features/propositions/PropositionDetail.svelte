<!-- Một mệnh đề đang mở (phiếu P-E21; `.md-card` của A8): đáp án cuối, bảng người × lượt, lịch sử của một người, các
     lượt và điểm kết thúc. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { showToast } from "../../shell/toast";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { message } from "../../workspace/idea-writes";
  import AnswerBoard from "./AnswerBoard.svelte";
  import AnswersEditor from "./AnswersEditor.svelte";
  import type { Drafts } from "./drafts.svelte";
  import ClosingPanel from "./ClosingPanel.svelte";
  import HistoryPanel from "./HistoryPanel.svelte";
  import LostTurns from "./LostTurns.svelte";
  import NoteEditor from "./NoteEditor.svelte";
  import PlaceDialog from "./PlaceDialog.svelte";
  import QuestionEditor from "./QuestionEditor.svelte";
  import { personName, placeLabel } from "./labels";
  import {
    columnsOf,
    historyOf,
    isCounted,
    lastReadyBy,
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
    type TurnEntry,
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
    // Cảnh có con trỏ, trống khi không mở từ bài đang viết.
    writingSceneId: string;
    // Thứ tự Chương đang tính tới, `null` là cuối truyện.
    readingChapter: number | null;
    onaddturn: (entry: TurnEntry) => Promise<string>;
    onremoveturn: (turnId: string) => unknown;
    onswitchturn: (turnId: string, on: boolean) => void;
    onsetfinal: (answerId: string, final: boolean) => void;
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
    // Cất xong thì về danh sách.
    onarchive?: () => void;
  }

  let {
    board,
    proposition,
    byChapter,
    writable,
    markedTurn,
    writingSceneId,
    readingChapter,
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
    onarchive,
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
  // Lượt đang sửa, trống là thêm lượt mới; `atScene` là cảnh đề nghị cho việc còn gắn cả Chương.
  let edited = $state.raw<{ turn: Turn; atScene?: string } | null>(null);

  // Lượt đang chọn lại chỗ. Hộp nằm lại sau khi đóng vì nó trả focus ở sự kiện `close`.
  let placing = $state.raw<Turn | null>(null);
  let placeKey = $state(0);
  let placeOpen = $state(false);

  const id = $derived(proposition.proposition_id);
  const status = $derived(statusOf(proposition));
  const columns = $derived(columnsOf(proposition, board.scenes));
  const current = $derived(
    columns.find((column) => column.key === picked && isCounted(column)) ??
      lastReadyBy(columns, readingChapter),
  );
  const finals = $derived(proposition.answers.filter((item) => item.is_final));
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

  const slot = $derived(
    edited ? drafts.edit(id, edited.turn.turn_id) : drafts.turn(id),
  );

  function openTurn(next: typeof edited): void {
    edited = next;
    keptTurn = slot.take();
    dialogKey += 1;
    dialogOpen = true;
  }

  function editTurn(turnId: string, pick: boolean): void {
    const turn = proposition.turns.find(({ turn_id }) => turn_id === turnId);
    if (!turn) return;
    const scenes = board.scenes;
    const at = scenes.find(({ scene_id }) => scene_id === turn.scene_id);
    const first = pick
      ? scenes.find(
          ({ chapter_no, whole }) => chapter_no === at?.chapter_no && !whole,
        )
      : undefined;
    openTurn({ turn, ...(first && { atScene: first.scene_id }) });
  }

  async function saveTurn(entry: TurnEntry): Promise<void> {
    if (edited && actions) {
      const { turn_id } = edited.turn;
      await actions.editTurn(id, turn_id, entry.fields);
      dialogOpen = false;
      picked = turn_id;
      return;
    }
    const added = await onaddturn(entry);
    dialogOpen = false;
    // Xem ngay cột vừa thêm.
    picked = added;
  }

  async function archive(): Promise<void> {
    if (await actions?.archive(id)) onarchive?.();
  }

  // Việc bấm thẳng trên trang không có hộp để giữ lỗi: báo ở thông báo.
  async function attempt(write: Promise<void> | undefined): Promise<boolean> {
    try {
      await write;
      return true;
    } catch (cause) {
      showToast({ message: message(cause) });
      return false;
    }
  }

  async function addPerson(profileId: string): Promise<void> {
    if (profileId === "") return;
    if (!(await attempt(actions?.addPerson(id, profileId)))) return;
    await tick();
    person = Math.max(proposition.table.people.indexOf(profileId), 0);
    await tick();
    focusRow();
  }

  async function removePerson(profileId: string): Promise<void> {
    if (!(await attempt(actions?.removePerson(id, profileId)))) return;
    person = 0;
    await tick();
    focusRow();
  }

  function openPlace(turn: Turn): void {
    placing = turn;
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

  // Nút xóa biến mất cùng lượt, nên đưa focus về nút Thêm lượt.
  async function removeTurn(turnId: string): Promise<void> {
    await onremoveturn(turnId);
    // Lượt đã mất thì nháp sửa của nó không còn hộp nào để mở.
    if (!proposition.turns.some(({ turn_id }) => turn_id === turnId))
      drafts.edit(id, turnId).keep(null);
    await tick();
    root?.querySelector<HTMLElement>("[data-add-turn] button")?.focus();
  }
</script>

<article data-proposition-detail bind:this={root}>
  <header>
    <div class="heading">
      <QuestionEditor
        {proposition}
        others={board.propositions}
        {writable}
        onsave={actions &&
          ((question: string) => actions.saveQuestion(id, question))}
      />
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
    {#if actions}
      <span data-detail-menu inert={!writable}>
        <MenuButton
          items={[{ id: "archive", label: t("propositions.archive") }]}
          label={t("propositions.row.more", {
            question: proposition.question,
          })}
          variant="quiet"
          onselect={() => void archive()}
        >
          <span aria-hidden="true">⋯</span>
        </MenuButton>
      </span>
    {/if}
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
  </div>
  <AnswersEditor {board} {proposition} {writable} {onsetfinal} {actions} />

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
        onopenscene={actions?.openScene}
        onaddperson={actions && writable
          ? (profileId: string) => void addPerson(profileId)
          : undefined}
        onremoveperson={actions && writable
          ? (profileId: string) => void removePerson(profileId)
          : undefined}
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
          onopenscene={actions?.openScene}
          onedit={actions && editTurn}
          onstep={(turnId: string, by: -1 | 1) =>
            void attempt(actions?.stepTurn(id, turnId, by))}
        >
          {#snippet add()}
            <span data-add-turn>
              <Button
                label={t("propositions.new_turn.add")}
                disabled={!writable}
                onclick={() => openTurn(null)}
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
      turn={edited?.turn}
      atScene={edited?.atScene}
      {writingSceneId}
      canMoveStart={actions !== undefined}
      kept={keptTurn}
      onkeep={slot.keep}
      ondrop={slot.drop}
      onsave={saveTurn}
      oncopyprofile={actions?.copyProfile}
    />
  {/key}
{/if}

{#if placing && placeKey > 0}
  {#key placeKey}
    <PlaceDialog
      bind:open={placeOpen}
      {board}
      {proposition}
      turn={placing}
      {byChapter}
      onsave={savePlace}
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

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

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

  @media (width < 1280px) {
    .columns {
      grid-template-columns:
        minmax(0, 1fr)
        minmax(0, calc(var(--space-7) * 6));
    }
  }
</style>

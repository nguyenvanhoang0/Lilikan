<!-- Bảng người × lượt (phiếu P-E21; `.md-mx` của A8). Hàng đầu và cột tên giữ khi cuộn; bảng cuộn hai chiều trong khung
     của nó, kéo được bằng chuột. ↑↓ chọn người, Enter mở lịch sử; ←→ đi giữa các cột ở hàng đầu. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { stepIndex } from "../../ui/overlay/keyboard";
  import Picker from "../../ui/overlay/Picker.svelte";
  import {
    answerText,
    cellText,
    columnName,
    personName,
    personNote,
    placeLabel,
    placeTitle,
    shownText,
    verdictLabel,
    verdictSign,
    verdictTone,
  } from "./labels";
  import {
    columnGroups,
    historyOf,
    isCounted,
    isIdle,
    READER,
    type Board,
    type Cell,
    type Column,
    type PropositionView,
  } from "./propositions";

  interface Props {
    board: Board;
    proposition: PropositionView;
    columns: readonly Column[];
    byChapter: boolean;
    compact: boolean;
    currentKey: string | null;
    // Ô có đáp án xung đột cần tô.
    marked: { readonly key: string; readonly person: number } | null;
    person: number;
    onpickcolumn: (key: string) => void;
    onopenhistory: () => void;
    // Có thì cột gắn cả Chương của Chương đã chia cảnh hiện nút «Chọn cảnh…».
    onplace?: (turnId: string) => void;
    onopenscene?: (sceneId: string) => void;
    // Thêm người vào bảng, và bớt người chưa có việc nào.
    onaddperson?: (id: string) => void;
    onremoveperson?: (id: string) => void;
  }

  let {
    board,
    proposition,
    columns,
    byChapter,
    compact,
    currentKey,
    marked,
    person = $bindable(),
    onpickcolumn,
    onopenhistory,
    onplace,
    onopenscene,
    onaddperson,
    onremoveperson,
  }: Props = $props();

  // Rê chưa tới ngưỡng này thì vẫn là bấm, không phải kéo.
  const DRAG_START = 4;

  let frame = $state<HTMLElement>();
  let drag: { x: number; y: number; left: number; top: number } | null = null;
  let dragged = false;

  const groups = $derived(columnGroups(columns, byChapter));
  const numbers = $derived(new Map(columns.map(({ key }, no) => [key, no])));
  const current = $derived(columns.find(({ key }) => key === currentKey));
  const selectable = $derived(columns.filter(isCounted));
  // Chỗ đang tính tới đứng trước mọi cột thì cột đầu nhận phím Tab.
  const tabKey = $derived(currentKey ?? selectable[0]?.key);
  const addable = $derived([
    {
      title: t("propositions.people.others"),
      options: board.people
        .filter(({ id }) => !proposition.table.people.includes(id))
        .map(({ id, name: label, note }) => ({
          value: id,
          label,
          description: note,
        })),
    },
  ]);

  // Chưa có lượt nào được tính: ai cũng chưa rõ (P-M67 Bất biến 4).
  const START: Cell = {
    verdict: "unknown",
    held: "unknown",
    level: null,
    basis: null,
    shown: "unknown",
  };

  // Mở mệnh đề, thêm hay tắt lượt xong thì cột đang xem phải nằm giữa hai cột đứng yên (HD-197).
  $effect(() => {
    void columns.length;
    const key = currentKey;
    const box = frame;
    if (!box || key === null) return;
    const head = box
      .querySelector(`[data-column="${CSS.escape(key)}"]`)
      ?.closest("th");
    const name = box.querySelector("thead .name");
    const now = box.querySelector("thead .now");
    if (!head || !name || !now) return;
    const at = head.getBoundingClientRect();
    const left = name.getBoundingClientRect().right;
    const right = now.getBoundingClientRect().left;
    if (at.left < left) box.scrollLeft -= left - at.left;
    else if (at.right > right) box.scrollLeft += at.right - right;
  });

  function nowCell(index: number): Cell | undefined {
    return current ? current.step?.cells[index] : START;
  }

  // Chỗ câu trả lời đang xem bắt đầu có.
  function since(index: number): string {
    const upTo = columns.slice(0, (numbers.get(currentKey ?? "") ?? -1) + 1);
    const entry = historyOf(upTo, index).at(-1);
    return entry
      ? t("propositions.board.since", {
          place: placeLabel(entry.column.scene, byChapter),
        })
      : "";
  }

  function name(column: Column): string {
    return columnName(column, numbers.get(column.key) ?? 0);
  }

  function onRowKeydown(event: KeyboardEvent, index: number): void {
    const next = stepIndex(proposition.table.people.length, index, event.key);
    if (!["ArrowUp", "ArrowDown", "Home", "End"].includes(event.key)) return;
    event.preventDefault();
    person = next;
    frame
      ?.querySelector<HTMLElement>(`[data-person-button="${next}"]`)
      ?.focus();
  }

  const ALONG: Readonly<Record<string, string>> = {
    ArrowLeft: "ArrowUp",
    ArrowRight: "ArrowDown",
    Home: "Home",
    End: "End",
  };

  function onHeadKeydown(event: KeyboardEvent, column: Column): void {
    const key = ALONG[event.key];
    if (!key) return;
    event.preventDefault();
    const next =
      selectable[stepIndex(selectable.length, selectable.indexOf(column), key)];
    onpickcolumn(next.key);
    frame
      ?.querySelector<HTMLElement>(`[data-column="${CSS.escape(next.key)}"]`)
      ?.focus();
  }

  function startDrag(event: PointerEvent & { currentTarget: HTMLElement }) {
    dragged = false;
    if (event.pointerType !== "mouse" || event.button !== 0) return;
    const { scrollLeft: left, scrollTop: top } = event.currentTarget;
    drag = { x: event.clientX, y: event.clientY, left, top };
  }

  function moveDrag(event: PointerEvent & { currentTarget: HTMLElement }) {
    // Nhả chuột ngoài bảng thì không có `pointerup` ở đây.
    if (event.buttons === 0) drag = null;
    if (!drag) return;
    const dx = event.clientX - drag.x;
    const dy = event.clientY - drag.y;
    if (!dragged && Math.hypot(dx, dy) < DRAG_START) return;
    if (!dragged) {
      dragged = true;
      event.currentTarget.setPointerCapture(event.pointerId);
    }
    event.currentTarget.scrollLeft = drag.left - dx;
    event.currentTarget.scrollTop = drag.top - dy;
  }

  // Chỉ bỏ cú bấm chuột kết thúc lượt kéo; bấm bằng phím có `detail` bằng 0.
  function afterDrag(event: MouseEvent): boolean {
    return dragged && event.detail > 0;
  }
</script>

{#snippet answer(cell: Cell)}
  <span class="sign" aria-hidden="true">{verdictSign(cell)}</span>
  {#if compact}
    {#if shownText(proposition, cell)}
      <span class="sign" aria-hidden="true">
        {t("propositions.sign.shown_differs")}
      </span>
    {/if}
    <span class="hidden">{cellText(proposition, cell)}</span>
  {:else}
    <span class="verdict">{verdictLabel(cell)}</span>
    {#if cell.held !== "unknown"}
      <small>{answerText(proposition, cell.held)}</small>
    {/if}
    {#if shownText(proposition, cell)}
      <small class="shown">{shownText(proposition, cell)}</small>
    {/if}
  {/if}
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="frame"
  data-answer-board
  bind:this={frame}
  onpointerdown={startDrag}
  onpointermove={moveDrag}
  onpointerup={() => (drag = null)}
  onpointercancel={() => (drag = null)}
>
  <table class:compact>
    <caption class="hidden">
      {t("propositions.board.caption", { question: proposition.question })}
    </caption>
    <thead>
      <tr>
        <th class="name" scope="col" rowspan={columns.length ? 2 : 1}>
          {t("propositions.board.person")}
        </th>
        {#each groups as group (group.key)}
          <th
            class="scene"
            scope="colgroup"
            colspan={group.columns.length}
            data-scene={group.scene?.label ?? "implied"}
            title={group.scene ? placeTitle(group.scene, byChapter) : undefined}
          >
            {#if onopenscene && group.scene}
              {@const at = group.scene}
              <button
                type="button"
                class="open"
                data-open-scene
                aria-label={t("propositions.turn.open_scene", {
                  place: placeTitle(at, byChapter),
                })}
                onclick={(event) => {
                  if (!afterDrag(event)) onopenscene(at.scene_id);
                }}
              >
                <b>{placeLabel(at, byChapter)}</b>
              </button>
            {:else}
              <b>{placeLabel(group.scene, byChapter)}</b>
            {/if}
            {#if group.scene && !byChapter && !compact}
              <small>{group.scene.title}</small>
            {/if}
            {#if group.scene?.flashback}
              <small
                class="flashback"
                data-flashback
                title={t("propositions.board.flashback")}
              >
                {t("propositions.board.flashback")}
              </small>
            {/if}
          </th>
        {/each}
        <th class="now" scope="col" rowspan={columns.length ? 2 : 1}>
          {current
            ? t("propositions.board.now_at", {
                place: placeLabel(current.scene, byChapter),
              })
            : t("propositions.board.now")}
          {#if current?.scene?.flashback}
            <small data-flashback>{t("propositions.board.flashback")}</small>
          {/if}
        </th>
      </tr>
      {#if columns.length > 0}
        <tr>
          {#each columns as column (column.key)}
            <th
              class="turn"
              class:current={column.key === currentKey}
              class:off={column.state === "off"}
              class:after={column.state === "after"}
              scope="col"
            >
              <button
                type="button"
                data-column={column.key}
                aria-label={t("propositions.board.see", {
                  place: placeLabel(column.scene, byChapter),
                  turn: name(column),
                })}
                aria-pressed={column.key === currentKey}
                title={name(column)}
                tabindex={column.key === tabKey ? 0 : -1}
                disabled={!isCounted(column)}
                onclick={(event) => {
                  if (!afterDrag(event)) onpickcolumn(column.key);
                }}
                onkeydown={(event) => onHeadKeydown(event, column)}
              >
                {compact && column.turn
                  ? (numbers.get(column.key) ?? 0) + 1
                  : name(column)}
              </button>
              {#if onplace && column.turn && column.scene?.whole}
                {@const turnId = column.turn.turn_id}
                <button
                  type="button"
                  class="place"
                  data-pick-scene
                  onclick={() => onplace(turnId)}
                >
                  {t("propositions.place.pick_scene")}
                </button>
              {/if}
              {#if column.state !== "ready"}
                <small class:hidden={compact}>
                  {t(`propositions.board.${column.state}`)}
                </small>
              {/if}
            </th>
          {/each}
        </tr>
      {/if}
    </thead>
    <tbody>
      {#each proposition.table.people as id, index (id)}
        <!-- Bàn phím mở lịch sử bằng nút ở tên người; bấm chuột thì cả hàng đều được (HD-198). -->
        <tr
          class:selected={index === person}
          class:marked={index === marked?.person}
          data-person={id}
          onclick={(event) => {
            if (afterDrag(event)) return;
            person = index;
            onopenhistory();
          }}
        >
          <th class="name" scope="row">
            <button
              type="button"
              data-person-button={index}
              tabindex={index === person ? 0 : -1}
              onfocus={() => (person = index)}
              onkeydown={(event) => onRowKeydown(event, index)}
            >
              <b>{personName(board, id)}</b>
              <small aria-hidden="true">{personNote(board, id)}</small>
            </button>
            {#if onremoveperson && id !== READER && isIdle(proposition, id)}
              <button
                type="button"
                class="drop"
                data-remove-person
                aria-label={t("propositions.board.remove_person", {
                  name: personName(board, id),
                })}
                title={t("propositions.board.remove_person", {
                  name: personName(board, id),
                })}
                onclick={(event) => {
                  // Bấm vào hàng thì mở lịch sử.
                  event.stopPropagation();
                  onremoveperson(id);
                }}
              >
                ×
              </button>
            {/if}
          </th>
          {#each columns as column (column.key)}
            {@const cell = column.step?.cells[index]}
            <td
              class:current={column.key === currentKey}
              class:off={column.state === "off"}
              class:after={column.state === "after"}
              class:hit={column.key === marked?.key && index === marked.person}
              data-cell={column.key}
              data-tone={cell ? verdictTone(cell) : "none"}
              title={cell ? cellText(proposition, cell) : undefined}
            >
              {#if cell}
                {@render answer(cell)}
              {:else}
                <span class="hidden">
                  {t(`propositions.board.${column.state}`)}
                </span>
              {/if}
            </td>
          {/each}
          {#if nowCell(index)}
            {@const cell = nowCell(index) ?? START}
            <td class="now" data-now data-tone={verdictTone(cell)}>
              <span class="tag">
                <span class="sign" aria-hidden="true">{verdictSign(cell)}</span>
                {verdictLabel(cell)}
              </span>
              <small>
                {[
                  cell.held === "unknown"
                    ? ""
                    : answerText(proposition, cell.held),
                  shownText(proposition, cell),
                  since(index),
                ]
                  .filter(Boolean)
                  .join(" · ")}
              </small>
            </td>
          {:else}
            <td class="now" data-now data-tone="none">
              <small>{t("propositions.board.pending")}</small>
            </td>
          {/if}
        </tr>
      {/each}
      {#if onaddperson}
        <tr data-add-person>
          <!-- Cả hàng, vì cột tên không đủ chỗ cho câu hỏi; nút vẫn đứng yên khi cuộn ngang. -->
          <td class="add" colspan={columns.length + 2}>
            <span>
              <Picker
                label={t("propositions.board.add_person")}
                unit={t("propositions.add.unit_people")}
                groups={addable}
                value=""
                compact
                onchange={onaddperson}
              />
            </span>
          </td>
        </tr>
      {/if}
    </tbody>
  </table>
</div>

<style>
  .frame {
    max-block-size: 65vh;
    overflow: auto;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    cursor: grab;
    user-select: none;
  }

  table {
    inline-size: 100%;
    border-collapse: separate;
    border-spacing: 0;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  th,
  td {
    box-sizing: border-box;
    padding: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
    border-inline-end: var(--border-width) solid var(--color-line);
    background: var(--color-paper);
    font-weight: var(--font-weight-regular);
    text-align: center;
    vertical-align: middle;
  }

  thead {
    position: sticky;
    inset-block-start: 0;
    z-index: 2;
  }

  thead th {
    background: var(--color-bg);
    color: var(--color-text-muted);
  }

  /* Cột tên 170 px. */
  .name {
    position: sticky;
    inset-inline-start: 0;
    z-index: 1;
    min-inline-size: calc(var(--space-7) * 3.5);
    max-inline-size: calc(var(--space-7) * 3.5);
    text-align: start;
  }

  tbody .name {
    padding: 0;
  }

  td.add {
    padding: var(--space-1);
    text-align: start;
  }

  td.add span {
    position: sticky;
    inset-inline-start: var(--space-1);
    display: inline-block;
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-pill);
  }

  /* Nút bớt người nằm đè góc phải ô tên, không làm cột rộng thêm. */
  tbody .drop {
    position: absolute;
    inset-block-start: 0;
    inset-inline-end: 0;
    inline-size: var(--space-5);
    min-block-size: var(--space-5);
    padding: 0;
    text-align: center;
  }

  .scene .open {
    min-block-size: var(--space-5);
    text-decoration: underline;
  }

  .scene .flashback {
    white-space: normal;
  }

  .turn {
    min-inline-size: calc(var(--space-7) * 2.5);
    padding: var(--space-1);
  }

  .now {
    min-inline-size: calc(var(--space-7) * 4);
    text-align: start;
  }

  td.now,
  th.now {
    position: sticky;
    inset-inline-end: 0;
    border-inline-start: var(--border-width) solid var(--color-line);
  }

  .turn .place {
    min-block-size: var(--space-5);
    color: var(--color-accent);
  }

  .compact .turn {
    min-inline-size: calc(var(--space-6) + var(--space-2));
  }

  .compact .now {
    min-inline-size: calc(var(--space-7) * 3);
  }

  .scene b,
  .scene small {
    display: block;
  }

  .scene small {
    max-inline-size: calc(var(--space-7) * 3);
    margin-inline: auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  small {
    color: var(--color-text-muted);
    font-size: inherit;
  }

  td small,
  .turn small {
    display: block;
    overflow-wrap: anywhere;
  }

  .shown {
    font-style: italic;
  }

  button {
    display: block;
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: var(--space-5);
    padding: var(--space-1);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  button:hover:not(:disabled) {
    background: var(--color-selected);
  }

  button:disabled {
    color: var(--color-text-muted);
    cursor: default;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  /* Hàng đầu ghim nên hàng vừa nhận focus phải dừng dưới nó. */
  tbody button {
    min-block-size: calc(var(--space-7) - var(--space-1));
    padding: var(--space-1) var(--space-2);
    text-align: start;
    scroll-margin-block-start: calc(var(--space-7) * 2);
  }

  /* Cột tên ghim nên cột vừa nhận focus phải dừng bên phải nó. */
  .turn button {
    scroll-margin-inline-start: calc(var(--space-7) * 3.5);
  }

  tbody button b {
    display: block;
    font-size: var(--font-size-secondary);
  }

  tbody button small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .selected .name {
    background: var(--color-selected);
  }

  .turn.current button {
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }

  td.current {
    background: var(--color-selected);
  }

  /* Lượt sau điểm kết thúc: nền phẳng, khác vạch chéo của lượt đang tắt. */
  .after,
  .after button {
    background: var(--color-chrome);
    color: var(--color-text-muted);
  }

  .off {
    background: repeating-linear-gradient(
      135deg,
      var(--color-paper) 0 var(--space-1),
      var(--color-line) var(--space-1) calc(var(--space-1) + 1px)
    );
  }

  .marked .name {
    box-shadow: inset var(--space-1) 0 0 var(--color-error);
  }

  .hit {
    box-shadow: inset 0 0 0 var(--focus-ring-width) var(--color-error);
  }

  .sign {
    font-weight: var(--font-weight-strong);
  }

  .verdict,
  .tag {
    font-weight: var(--font-weight-strong);
  }

  [data-tone="good"] :is(.sign, .verdict, .tag) {
    color: var(--color-accent);
  }

  [data-tone="part"] :is(.sign, .verdict, .tag) {
    color: var(--color-warm);
  }

  [data-tone="bad"] :is(.sign, .verdict, .tag) {
    color: var(--color-error);
  }

  [data-tone="none"] :is(.sign, .verdict, .tag) {
    color: var(--color-text-muted);
    font-weight: var(--font-weight-regular);
  }

  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>

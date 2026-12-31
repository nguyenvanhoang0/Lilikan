<!-- Lưới hồ sơ × Chương (phiếu P-E24; A5 dòng 923–987, 1101–1130). Chỉ vẽ phần đang thấy và phần đệm; ô đang chọn luôn
     được vẽ để cuộn đi xa không mất focus. Một điểm dừng Tab, mũi tên đi bốn chiều qua cả tên hồ sơ và đầu cột. Kéo
     chuột ở đâu trong lưới cũng dời lưới (A1.2 #71, phiếu P-F68). -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { isComposing } from "../../ui/overlay/keyboard";
  import {
    columnStarts,
    visibleRange,
    type FactBoard,
    type GridLine,
  } from "./facts";
  import {
    attributeName,
    bandText,
    bandTip,
    chapterName,
    sentence,
    typeName,
  } from "./labels";

  interface Props {
    board: FactBoard;
    lines: readonly GridLine[];
    // Các Chương trong phạm vi xem, theo thứ tự kể; mỗi Chương một cột.
    shown: readonly number[];
    line: number;
    chapter: number;
    // Bề rộng mép phải đang bị khung Tại mốc phủ, 0 khi khung đứng cạnh.
    covered: number;
    onselect: (line: number, chapter: number) => void;
    onopen: () => void;
  }

  let { board, lines, shown, line, chapter, covered, onselect, onopen }: Props =
    $props();

  // Bội của bước khoảng cách 4 px; phép tính phần cần vẽ phải biết trước cỡ hàng và cột.
  const ROW = 36;
  const HEAD = 72;
  const NAME = 224;
  const MIN_COLUMN = 144;
  // Rê chưa quá ngưỡng này thì vẫn là bấm chọn ô, không phải kéo lưới.
  const DRAG_START = 4;

  let scroller = $state<HTMLElement>();
  let width = $state(0);
  let height = $state(0);
  let left = $state(0);
  let top = $state(0);
  // Focus đang ở ô, ở tên hàng hay ở đầu cột.
  let zone = $state<"cell" | "name" | "head">("cell");
  let drag: { x: number; y: number; left: number; top: number } | null = null;
  let dragged = false;

  const count = $derived(shown.length);
  const starts = $derived(columnStarts(shown, board.chapters.length));
  const place = $derived(Math.max(0, shown.indexOf(chapter)));
  // Chỗ cho các cột, không kể phần bị phủ. Ít Chương thì cột giãn cho đầy chỗ này.
  const room = $derived(Math.max(0, width - NAME - covered));
  const column = $derived(
    Math.max(MIN_COLUMN, Math.floor(room / Math.max(1, count))),
  );
  const columns = $derived(
    visibleRange(left, Math.max(0, width - NAME), column, count),
  );
  const range = $derived(
    visibleRange(top, Math.max(0, height - HEAD), ROW, lines.length),
  );
  const drawnColumns = $derived(indexes(columns, place));
  const drawnLines = $derived(indexes(range, line));
  const groups = $derived(
    board.groups
      .map(({ title, from, to }) => ({ title, ...columnsOf({ from, to }) }))
      .filter(isDrawn),
  );

  // Khoảng Chương thành khoảng cột; ngoài phạm vi xem thì rỗng.
  function columnsOf({ from, to }: { from: number; to: number }) {
    return { from: starts[from] ?? 0, to: starts[to] ?? count };
  }

  function isDrawn({ from, to }: { from: number; to: number }): boolean {
    return from < to && from < columns.to && to > columns.from;
  }

  function bandsOf({ row }: GridLine) {
    return (row?.spans ?? [])
      .filter(({ status }) => status !== "empty")
      .map((span) => {
        const { from, to } = columnsOf(span);
        // Cột đầu của băng không phải Chương đầu của giá trị thì giá trị đã có từ trước phạm vi.
        const text = bandText(span, (shown[from] ?? span.from) > span.from);
        return { span, from, to, text };
      })
      .filter(isDrawn);
  }

  function indexes(
    { from, to }: { from: number; to: number },
    active: number,
  ): number[] {
    const list = Array.from({ length: to - from }, (_, index) => from + index);
    if (active < from) return [active, ...list];
    return active >= to ? [...list, active] : list;
  }

  // Hàng đang chọn nằm ngoài phần vẽ thì chỉ cần ô đang chọn.
  function cellsOf(index: number): readonly number[] {
    if (index < range.from || index >= range.to) return [place];
    return index === line
      ? drawnColumns
      : drawnColumns.filter((at) => at >= columns.from && at < columns.to);
  }

  $effect(() => {
    // Đổi phạm vi có thể giữ nguyên số cột của ô đang chọn mà sang Chương khác, hoặc giữ cả hai mà chỉ đổi số Chương.
    void [chapter, count];
    reveal(line, place);
  });

  // Tên hàng và đầu cột che mép trái, mép trên nên phần thấy được bắt đầu sau chúng; khung Tại mốc có thể phủ mép
  // phải. Chỗ hẹp hơn một cột thì ưu tiên mép trái của ô.
  function reveal(toLine: number, toPlace: number): void {
    if (!scroller || !width) return;
    const x = toPlace * column;
    const y = toLine * ROW;
    const roomY = height - HEAD;
    if (x < scroller.scrollLeft) scroller.scrollLeft = x;
    else if (x + column > scroller.scrollLeft + room)
      scroller.scrollLeft = Math.min(x, x + column - room);
    if (y < scroller.scrollTop) scroller.scrollTop = y;
    else if (y + ROW > scroller.scrollTop + roomY)
      scroller.scrollTop = y + ROW - roomY;
  }

  export function focusActive(): void {
    scroller
      ?.querySelector<HTMLElement>("[data-active]")
      ?.focus({ preventScroll: true });
  }

  // Về đúng ô, kể cả khi trước đó focus ở tên hàng hay đầu cột.
  export async function focusCell(): Promise<void> {
    zone = "cell";
    await arrive();
  }

  // Tới lại đúng ô đang chọn thì không có gì đổi để `$effect` chạy, mà lưới có thể đã bị kéo đi xa.
  async function arrive(): Promise<void> {
    await tick();
    reveal(line, place);
    focusActive();
  }

  async function move(
    next: typeof zone,
    toLine: number,
    toPlace: number,
  ): Promise<void> {
    zone = next;
    onselect(toLine, shown[toPlace] ?? chapter);
    await arrive();
  }

  function startDrag(event: PointerEvent): void {
    drag = null;
    dragged = false;
    if (!scroller || event.pointerType !== "mouse" || event.button !== 0)
      return;
    const { clientX: x, clientY: y } = event;
    const frame = scroller.getBoundingClientRect();
    // Thanh cuộn của lưới tự lo lượt kéo của nó.
    if (
      x - frame.left - scroller.clientLeft >= scroller.clientWidth ||
      y - frame.top - scroller.clientTop >= scroller.clientHeight
    )
      return;
    drag = { x, y, left: scroller.scrollLeft, top: scroller.scrollTop };
  }

  function moveDrag(event: PointerEvent): void {
    // Nhả chuột ngoài lưới thì không có `pointerup` ở đây.
    if (event.buttons === 0) drag = null;
    if (!drag || !scroller) return;
    const dx = event.clientX - drag.x;
    const dy = event.clientY - drag.y;
    if (!dragged && Math.hypot(dx, dy) <= DRAG_START) return;
    if (!dragged) {
      dragged = true;
      scroller.setPointerCapture(event.pointerId);
    }
    scroller.scrollLeft = drag.left - dx;
    scroller.scrollTop = drag.top - dy;
  }

  // Nhấn chuột không lấy focus: ô dưới chuột có thể ra khỏi phần được vẽ giữa lượt kéo và làm mất focus. Bấm chọn
  // ô thì `move` đặt focus sau.
  function holdFocus(event: MouseEvent): void {
    if (drag) event.preventDefault();
  }

  // Chỉ bỏ cú bấm chuột kết thúc lượt kéo; bấm bằng phím có `detail` bằng 0.
  function dropDragClick(event: MouseEvent): void {
    if (dragged && event.detail > 0) event.stopPropagation();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (isComposing(event) || event.ctrlKey || event.altKey || event.metaKey)
      return;
    const { key } = event;
    if (key === "Enter") {
      event.preventDefault();
      onopen();
      return;
    }
    let target: [typeof zone, number, number] | undefined;
    if (key === "ArrowRight" && zone === "name") target = ["cell", line, place];
    else if (key === "ArrowRight" && place < count - 1)
      target = [zone, line, place + 1];
    else if (key === "ArrowLeft" && zone === "cell" && place === 0)
      target = ["name", line, place];
    else if (key === "ArrowLeft" && zone !== "name" && place > 0)
      target = [zone, line, place - 1];
    else if (key === "ArrowDown" && zone === "head")
      target = ["cell", line, place];
    else if (key === "ArrowDown" && line < lines.length - 1)
      target = [zone, line + 1, place];
    else if (key === "ArrowUp" && zone === "cell" && line === 0)
      target = ["head", line, place];
    else if (key === "ArrowUp" && zone !== "head" && line > 0)
      target = [zone, line - 1, place];
    else if (key === "Home" && zone !== "name") target = [zone, line, 0];
    else if (key === "End" && zone !== "name") target = [zone, line, count - 1];
    if (!["Arrow", "Home", "End"].some((name) => key.startsWith(name))) return;
    // Giữ cả phím ở mép lưới, kẻo trang cuộn theo.
    event.preventDefault();
    if (target) void move(...target);
  }
</script>

<!-- svelte-ignore a11y_interactive_supports_focus -->
<div
  class="scroller"
  role="grid"
  aria-label={t("facts_timeline.grid.label")}
  aria-rowcount={lines.length + 2}
  aria-colcount={count + 1}
  data-grid
  bind:this={scroller}
  bind:clientWidth={width}
  bind:clientHeight={height}
  onscroll={() => {
    left = scroller?.scrollLeft ?? 0;
    top = scroller?.scrollTop ?? 0;
  }}
  onkeydown={onKeydown}
  onpointerdown={startDrag}
  onpointermove={moveDrag}
  onpointerup={() => (drag = null)}
  onpointercancel={() => (drag = null)}
  onmousedown={holdFocus}
  onclickcapture={dropDragClick}
  style:--row="{ROW}px"
  style:--head="{HEAD}px"
  style:--name="{NAME}px"
  style:--column="{column}px"
>
  <div
    class="head"
    role="rowgroup"
    style:inline-size="{NAME + count * column + covered}px"
  >
    <div class="row" role="row" aria-rowindex={1}>
      <span class="name" role="columnheader" aria-colindex={1}></span>
      {#each groups as group (group.from)}
        <span
          class="group"
          role="columnheader"
          aria-colindex={group.from + 2}
          aria-colspan={group.to - group.from}
          data-group
          style:inset-inline-start="{NAME + group.from * column}px"
          style:inline-size="{(group.to - group.from) * column}px"
        >
          <span>{group.title ?? t("facts_timeline.grid.outside_volume")}</span>
        </span>
      {/each}
    </div>
    <div class="row" role="row" aria-rowindex={2}>
      <span class="name" role="columnheader" aria-colindex={1}>
        {t("facts_timeline.grid.profile")}
      </span>
      {#each drawnColumns as at (at)}
        {@const item = board.chapters[shown[at] ?? -1]}
        {@const active = zone === "head" && at === place}
        <button
          type="button"
          class="chapter"
          role="columnheader"
          aria-colindex={at + 2}
          aria-selected={at === place}
          aria-label={chapterName(item)}
          title={chapterName(item)}
          tabindex={active ? 0 : -1}
          data-active={active ? "" : undefined}
          data-chapter={shown[at]}
          style:inset-inline-start="{NAME + at * column}px"
          onclick={() => void move("head", line, at)}
        >
          {#if item?.chapter_no != null}
            <b>{t("facts_timeline.chapter.short", { no: item.chapter_no })}</b>
          {/if}
          <small>{item?.title}</small>
        </button>
      {/each}
    </div>
  </div>
  <div
    class="body"
    role="rowgroup"
    style:inline-size="{NAME + count * column + covered}px"
    style:block-size="{lines.length * ROW}px"
  >
    <div
      class="current"
      aria-hidden="true"
      style:inset-inline-start="{NAME + place * column}px"
    ></div>
    {#each drawnLines as index (lines[index]?.key)}
      {@const item = lines[index]}
      {#if item}
        {@const nameActive = zone === "name" && index === line}
        <div
          class="row line"
          class:profile={!item.row}
          class:selected={index === line}
          role="row"
          aria-rowindex={index + 3}
          data-line={item.key}
          style:inset-block-start="{index * ROW}px"
        >
          <button
            type="button"
            class="name"
            role="rowheader"
            aria-colindex={1}
            tabindex={nameActive ? 0 : -1}
            data-active={nameActive ? "" : undefined}
            onclick={() => void move("name", index, place)}
          >
            {#if item.row}
              <span>{attributeName(board, item.row.attribute_code)}</span>
            {:else}
              <span>{item.profile.title}</span>
              <small>{typeName(item.profile.type_code)}</small>
            {/if}
          </button>
          {#each bandsOf(item) as { span, from, to, text } (span.from)}
            <span
              class="band"
              aria-hidden="true"
              data-band={span.status}
              data-reason={span.reason}
              style:inset-inline-start="{NAME + from * column}px"
              style:inline-size="{(to - from) * column}px"
            >
              <span>{text}</span>
            </span>
          {/each}
          {#each cellsOf(index) as at (at)}
            {@const cellChapter = shown[at] ?? 0}
            {@const active = zone === "cell" && index === line && at === place}
            {@const label = item.row
              ? sentence(board, item.profile, item.row, cellChapter)
              : `${item.profile.title}, ${chapterName(board.chapters[cellChapter])}`}
            <button
              type="button"
              class="cell"
              role="gridcell"
              aria-colindex={at + 2}
              aria-label={label}
              aria-selected={index === line && at === place}
              title={item.row
                ? (bandTip(board, item.row, cellChapter) ?? label)
                : undefined}
              tabindex={active ? 0 : -1}
              data-active={active ? "" : undefined}
              data-cell={cellChapter}
              style:inset-inline-start="{NAME + at * column}px"
              onclick={() => void move("cell", index, at)}
            ></button>
          {/each}
        </div>
      {/if}
    {/each}
  </div>
</div>

<style>
  .scroller {
    position: relative;
    flex: 1;
    box-sizing: border-box;
    min-inline-size: 0;
    overflow: auto;
    user-select: none;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .head {
    position: sticky;
    inset-block-start: 0;
    z-index: 3;
    box-sizing: border-box;
    block-size: var(--head);
    background: var(--color-chrome);
    box-shadow: 0 var(--border-width) 0 var(--color-line);
  }

  .body {
    position: relative;
  }

  .row {
    position: relative;
    block-size: var(--row);
  }

  .line {
    position: absolute;
    inset-inline: 0;
    box-sizing: border-box;
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .line.profile {
    background: var(--color-chrome);
  }

  .line.selected {
    background: color-mix(in srgb, var(--color-accent) 7%, var(--color-paper));
  }

  .current {
    position: absolute;
    inset-block: 0;
    z-index: 1;
    box-sizing: border-box;
    inline-size: var(--column);
    border-inline: var(--focus-ring-width) solid var(--color-accent);
    pointer-events: none;
  }

  button {
    margin: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .name {
    position: sticky;
    inset-inline-start: 0;
    z-index: 2;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    inline-size: var(--name);
    block-size: 100%;
    padding: 0 var(--space-3);
    border-inline-end: var(--border-width) solid var(--color-line);
    background: var(--color-paper);
    text-align: start;
    white-space: nowrap;
  }

  .head .name,
  .profile .name {
    background: var(--color-chrome);
  }

  .line:not(.profile) .name {
    padding-inline-start: var(--space-6);
  }

  .selected .name {
    background: var(--color-selected);
  }

  .profile .name,
  .group {
    font-weight: var(--font-weight-strong);
  }

  .name span {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .name small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
  }

  .group,
  .chapter,
  .cell,
  .band {
    position: absolute;
    inset-block: 0;
    box-sizing: border-box;
  }

  .group {
    display: flex;
    align-items: center;
    border-inline-end: var(--border-width) solid var(--color-line);
    white-space: nowrap;
  }

  /* Tên Quyển và chữ của băng đứng lại ở mép trái khi đoạn dài hơn phần đang thấy. */
  .group > span,
  .band > span {
    position: sticky;
    inset-inline-start: var(--name);
    max-inline-size: 100%;
    box-sizing: border-box;
    padding-inline: var(--space-2);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .chapter {
    display: flex;
    flex-direction: column;
    justify-content: center;
    inline-size: var(--column);
    padding: 0 var(--space-2);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    text-align: start;
  }

  .chapter > * {
    max-inline-size: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chapter small {
    font-size: inherit;
  }

  .chapter[aria-selected="true"] {
    background: var(--color-selected);
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }

  .cell {
    z-index: 1;
    inline-size: var(--column);
  }

  .cell:hover {
    background: color-mix(in srgb, var(--color-accent) 8%, transparent);
  }

  .cell[aria-selected="true"] {
    box-shadow: inset 0 0 0 var(--focus-ring-width) var(--color-accent);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -2);
  }

  .band {
    display: flex;
    align-items: center;
    inset-block: var(--space-1);
    border-inline-start: calc(var(--border-width) * 3) solid var(--color-accent);
    border-radius: var(--space-1);
    background: color-mix(in srgb, var(--color-accent) 18%, var(--color-paper));
    white-space: nowrap;
  }

  .band[data-band="undetermined"] {
    border-inline-start-color: var(--color-text-muted);
    background: repeating-linear-gradient(
      135deg,
      var(--color-paper) 0 var(--space-2),
      var(--color-line) var(--space-2) calc(var(--space-2) * 1.25)
    );
    font-style: italic;
  }

  .band[data-band="conflict"] {
    border: var(--border-width) dashed var(--color-error);
    border-inline-start: calc(var(--border-width) * 3) solid var(--color-error);
    background: var(--color-error-bg);
    font-weight: var(--font-weight-strong);
  }
</style>

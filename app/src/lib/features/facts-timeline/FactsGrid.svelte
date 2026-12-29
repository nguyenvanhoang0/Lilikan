<!-- Lưới hồ sơ × Chương (phiếu P-E24; A5 dòng 923–987, 1101–1130). Chỉ vẽ phần đang thấy và phần đệm; ô đang chọn luôn
     được vẽ để cuộn đi xa không mất focus. Một điểm dừng Tab, mũi tên đi bốn chiều qua cả tên hồ sơ và đầu cột. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { visibleRange, type FactBoard, type GridLine } from "./facts";
  import {
    attributeName,
    bandText,
    chapterName,
    sentence,
    typeName,
  } from "./labels";

  interface Props {
    board: FactBoard;
    lines: readonly GridLine[];
    line: number;
    chapter: number;
    onselect: (line: number, chapter: number) => void;
    onopen: () => void;
  }

  let { board, lines, line, chapter, onselect, onopen }: Props = $props();

  // Bội của bước khoảng cách 4 px; phép tính phần cần vẽ phải biết trước cỡ hàng và cột.
  const ROW = 36;
  const HEAD = 72;
  const NAME = 224;
  const MIN_COLUMN = 144;

  let scroller = $state<HTMLElement>();
  let width = $state(0);
  let height = $state(0);
  let left = $state(0);
  let top = $state(0);
  // Focus đang ở ô, ở tên hàng hay ở đầu cột.
  let zone = $state<"cell" | "name" | "head">("cell");

  const count = $derived(board.chapters.length);
  // Ít Chương thì cột giãn cho đầy khung.
  const column = $derived(
    Math.max(MIN_COLUMN, Math.floor((width - NAME) / Math.max(1, count))),
  );
  const columns = $derived(
    visibleRange(left, Math.max(0, width - NAME), column, count),
  );
  const range = $derived(
    visibleRange(top, Math.max(0, height - HEAD), ROW, lines.length),
  );
  const drawnColumns = $derived(indexes(columns, chapter));
  const drawnLines = $derived(indexes(range, line));
  const groups = $derived(
    board.groups.filter(
      ({ from, to }) => from < columns.to && to > columns.from,
    ),
  );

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
    if (index < range.from || index >= range.to) return [chapter];
    return index === line
      ? drawnColumns
      : drawnColumns.filter((at) => at >= columns.from && at < columns.to);
  }

  $effect(() => {
    reveal(line, chapter);
  });

  // Tên hàng và đầu cột che mép trái, mép trên nên phần thấy được bắt đầu sau chúng.
  function reveal(toLine: number, toChapter: number): void {
    if (!scroller || !width) return;
    const x = toChapter * column;
    const y = toLine * ROW;
    const roomX = width - NAME;
    const roomY = height - HEAD;
    if (x < scroller.scrollLeft) scroller.scrollLeft = x;
    else if (x + column > scroller.scrollLeft + roomX)
      scroller.scrollLeft = x + column - roomX;
    if (y < scroller.scrollTop) scroller.scrollTop = y;
    else if (y + ROW > scroller.scrollTop + roomY)
      scroller.scrollTop = y + ROW - roomY;
  }

  export function focusActive(): void {
    scroller
      ?.querySelector<HTMLElement>("[data-active]")
      ?.focus({ preventScroll: true });
  }

  async function move(
    next: typeof zone,
    toLine: number,
    toChapter: number,
  ): Promise<void> {
    zone = next;
    onselect(toLine, toChapter);
    await tick();
    focusActive();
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
    if (key === "ArrowRight" && zone === "name")
      target = ["cell", line, chapter];
    else if (key === "ArrowRight" && chapter < count - 1)
      target = [zone, line, chapter + 1];
    else if (key === "ArrowLeft" && zone === "cell" && chapter === 0)
      target = ["name", line, chapter];
    else if (key === "ArrowLeft" && zone !== "name" && chapter > 0)
      target = [zone, line, chapter - 1];
    else if (key === "ArrowDown" && zone === "head")
      target = ["cell", line, chapter];
    else if (key === "ArrowDown" && line < lines.length - 1)
      target = [zone, line + 1, chapter];
    else if (key === "ArrowUp" && zone === "cell" && line === 0)
      target = ["head", line, chapter];
    else if (key === "ArrowUp" && zone !== "head" && line > 0)
      target = [zone, line - 1, chapter];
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
  style:--row="{ROW}px"
  style:--head="{HEAD}px"
  style:--name="{NAME}px"
  style:--column="{column}px"
>
  <div
    class="head"
    role="rowgroup"
    style:inline-size="{NAME + count * column}px"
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
        {@const item = board.chapters[at]}
        {@const active = zone === "head" && at === chapter}
        <button
          type="button"
          class="chapter"
          role="columnheader"
          aria-colindex={at + 2}
          aria-selected={at === chapter}
          aria-label={chapterName(item)}
          title={chapterName(item)}
          tabindex={active ? 0 : -1}
          data-active={active ? "" : undefined}
          data-chapter={at}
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
    style:inline-size="{NAME + count * column}px"
    style:block-size="{lines.length * ROW}px"
  >
    <div
      class="current"
      aria-hidden="true"
      style:inset-inline-start="{NAME + chapter * column}px"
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
            onclick={() => void move("name", index, chapter)}
          >
            {#if item.row}
              <span>{attributeName(board, item.row.attribute_code)}</span>
            {:else}
              <span>{item.profile.title}</span>
              <small>{typeName(item.profile.type_code)}</small>
            {/if}
          </button>
          {#each item.row?.spans ?? [] as span (span.from)}
            {#if span.status !== "empty" && span.from < columns.to && span.to > columns.from}
              <span
                class="band"
                aria-hidden="true"
                data-band={span.status}
                data-reason={span.reason}
                style:inset-inline-start="{NAME + span.from * column}px"
                style:inline-size="{(span.to - span.from) * column}px"
              >
                <span>{bandText(span)}</span>
              </span>
            {/if}
          {/each}
          {#each cellsOf(index) as at (at)}
            {@const active =
              zone === "cell" && index === line && at === chapter}
            {@const label = item.row
              ? sentence(board, item.profile, item.row, at)
              : `${item.profile.title}, ${chapterName(board.chapters[at])}`}
            <button
              type="button"
              class="cell"
              role="gridcell"
              aria-colindex={at + 2}
              aria-label={label}
              aria-selected={index === line && at === chapter}
              title={item.row ? label : undefined}
              tabindex={active ? 0 : -1}
              data-active={active ? "" : undefined}
              data-cell={at}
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
    max-block-size: 60vh;
    overflow: auto;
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

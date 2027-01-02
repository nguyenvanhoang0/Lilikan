<!--
  Vùng khung của một tab: năm bố cục, khe kéo, ô trống và tab con ở ô cuối (phiếu P-B63; L3 mục 7,
  A0 `.frames`, L2 khe kéo). Vị trí đặt tuyệt đối theo `placeFrames`, nên đổi bố cục không dời khung trong
  cây DOM: bộ soạn thảo giữ lịch sử hoàn tác và vị trí cuộn. Khung đang ẩn vẫn sống, chỉ không nhìn thấy.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import { nextIndex } from "../../ui/basic/roving";
  import DocFrame from "./DocFrame.svelte";
  import type { MainReopener } from "./sources";
  import {
    GRIP_STEP,
    moveGrip,
    placeFrames,
    type Grip,
    type LayoutId,
    type LayoutRatios,
  } from "./layout";
  import {
    frameCell,
    shownChild,
    type Frame,
    type NewFrame,
    type StudioTab,
    type Workspace,
  } from "./tabs";
  import type { DocPicker } from "./sources";

  interface Props {
    space: Workspace;
    tab: StudioTab;
    documents: readonly NewFrame[];
    picker?: DocPicker;
    reopen?: MainReopener;
    body: Snippet<[Frame, boolean, boolean]>;
    foot?: Snippet<[Frame]>;
    commands?: Snippet<[Frame]>;
    moving: string | null;
    // Tab này đang mở.
    active: boolean;
    // Còn đúng một khung và là khung Chính thì không cần đầu khung (P-B95).
    bareSingle: boolean;
    readOnly: boolean;
    // Khung hiện bản khác với bản đang viết, theo `id` của khung.
    behind?: (frameId: string) => boolean;
    // Tập trung: chỉ hiện khung này, trọn chỗ; các khung khác giữ chỗ cũ, chỉ ẩn (P-E87).
    solo: string | null;
    onratios: (layout: LayoutId, ratios: LayoutRatios | null) => void;
    onchild: (frameId: string, cellCount: number) => void;
    onopen: (doc: NewFrame) => void;
    onmain: (frameId: string) => void;
    onedit: (frameId: string) => void;
    onswap: (frameId: string, cellCount: number) => void;
    onclose: (frameId: string) => void;
  }

  let {
    space,
    tab,
    documents,
    picker,
    reopen,
    body,
    foot,
    commands,
    moving,
    active,
    bareSingle,
    readOnly,
    behind,
    solo,
    onratios,
    onchild,
    onopen,
    onmain,
    onedit,
    onswap,
    onclose,
  }: Props = $props();

  // Số nút mở trong ô trống (A0).
  const MAX_OPENERS = 3;

  let width = $state(0);
  let height = $state(0);

  const size = $derived({ width, height });
  const placement = $derived(
    placeFrames(tab.layout, tab.ratios, size, space.frameGap),
  );
  const cellCount = $derived(placement.cells.length);
  const flat = $derived(space.frameGap === "line" || cellCount === 1);
  const child = $derived(shownChild(space, tab, cellCount));
  const children = $derived(tab.frames.slice(cellCount - 1));
  const single = $derived(
    space.tabs.reduce((count, item) => count + item.frames.length, 0) === 1,
  );
  const lastCell = $derived(placement.cells[cellCount - 1]);
  const wholeArea = $derived(
    placeFrames("one", tab.ratios, size, space.frameGap).cells[0],
  );

  // Một Doc chỉ ở một khung (N6, ngoài miền phiếu này), nên bản đang mở không hiện ở ô trống.
  const openers = $derived.by(() => {
    const opened = new Set(
      space.tabs.flatMap((item) =>
        item.frames.flatMap((frame) => (frame.snapshot ? [] : [frame.docId])),
      ),
    );
    return documents
      .filter((doc) => !opened.has(doc.docId))
      .slice(0, MAX_OPENERS);
  });

  function isShown(frame: Frame, index: number): boolean {
    if (solo !== null) return frame.id === solo;
    return index < cellCount - 1 || frame.id === child?.id;
  }

  interface Drag {
    readonly grip: Grip;
    readonly from: number;
    readonly layout: LayoutId;
    readonly ratios: StudioTab["ratios"];
  }
  let drag: Drag | null = null;

  const pointerAt = (event: PointerEvent, grip: Grip) =>
    grip.axis === "columns" ? event.clientX : event.clientY;

  function startDrag(
    event: PointerEvent & { currentTarget: HTMLElement },
    grip: Grip,
  ): void {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag = {
      grip,
      from: pointerAt(event, grip),
      layout: placement.layout,
      ratios: tab.ratios,
    };
  }

  // Tính từ tỷ lệ lúc bắt đầu kéo, để con trỏ và khe không lệch dần sau khi chạm mức tối thiểu.
  function onDrag(event: PointerEvent): void {
    if (!drag || drag.layout !== placement.layout) return;
    const { grip, from, layout, ratios } = drag;
    const delta = pointerAt(event, grip) - from;
    onratios(
      layout,
      moveGrip(layout, ratios, size, space.frameGap, grip, { delta }) ??
        ratios[layout] ??
        null,
    );
  }

  function onGripKeydown(event: KeyboardEvent, grip: Grip): void {
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey)
      return;
    const [back, forward] =
      grip.axis === "columns"
        ? ["ArrowLeft", "ArrowRight"]
        : ["ArrowUp", "ArrowDown"];
    const { layout } = placement;
    if (event.key === "Home") {
      event.preventDefault();
      onratios(layout, null);
    } else if (event.key === back || event.key === forward) {
      event.preventDefault();
      const share = event.key === forward ? GRIP_STEP : -GRIP_STEP;
      const next = moveGrip(layout, tab.ratios, size, space.frameGap, grip, {
        share,
      });
      if (next) onratios(layout, next);
    }
  }

  function onChildKeydown(
    event: KeyboardEvent & { currentTarget: HTMLElement },
    index: number,
  ): void {
    const next = nextIndex(event.key, index, children.length, "horizontal");
    const frame = next === null ? undefined : children[next];
    if (next === null || !frame) return;
    event.preventDefault();
    onchild(frame.id, cellCount);
    const buttons =
      event.currentTarget.parentElement?.querySelectorAll<HTMLElement>(
        '[role="tab"]',
      );
    buttons?.[next]?.focus();
  }
</script>

<div
  class="area"
  data-gap={space.frameGap}
  data-layout={placement.layout}
  bind:clientWidth={width}
  bind:clientHeight={height}
>
  {#each tab.frames as frame, index (frame.id)}
    {@const cell = frameCell(index, cellCount)}
    {@const alone = frame.id === solo}
    {@const rect = alone ? wholeArea : placement.cells[cell]}
    {@const shown = isShown(frame, index)}
    {#if rect}
      <div
        class="cell"
        class:hidden={!shown}
        class:stacked={!alone && cell === cellCount - 1 && children.length > 1}
        data-cell={shown ? cell : undefined}
        data-frame={frame.id}
        inert={!shown}
        style:--left={`${rect.left}px`}
        style:--top={`${rect.top}px`}
        style:--width={`${rect.width}px`}
        style:--height={`${rect.height}px`}
      >
        <DocFrame
          {frame}
          editing={space.editFrameId === frame.id &&
            (moving === null || moving === frame.id)}
          shown={active && shown}
          {body}
          {foot}
          {commands}
          alone={tab.frames.length === 1}
          bare={alone ||
            (bareSingle &&
              single &&
              frame.role === "main" &&
              frame.openedBy === undefined)}
          {readOnly}
          behind={behind?.(frame.id)}
          canSwap={cellCount > 1 && tab.frames.length > 1}
          flat={flat || alone}
          single={cellCount === 1 || alone}
          onmain={() => onmain(frame.id)}
          onedit={() => onedit(frame.id)}
          onswap={() => onswap(frame.id, cellCount)}
          onclose={() => onclose(frame.id)}
        />
      </div>
    {/if}
  {/each}

  {#each placement.cells as rect, index (index)}
    {#if solo === null && index >= tab.frames.length}
      <div
        class="cell empty"
        class:flat
        role="group"
        aria-label={t("studio_tabs.empty.title")}
        data-cell={index}
        style:--left={`${rect.left}px`}
        style:--top={`${rect.top}px`}
        style:--width={`${rect.width}px`}
        style:--height={`${rect.height}px`}
      >
        <!-- F6 dừng được ở ô trống kể cả khi không còn bản nào để mở. -->
        <span tabindex="-1" data-frame-body>{t("studio_tabs.empty.text")}</span>
        <div class="openers">
          {#if reopen}
            {#if reopen.resume}
              <button type="button" onclick={reopen.resume.open}>
                {t("studio_tabs.empty.resume", { doc: reopen.resume.name })}
              </button>
            {/if}
            <button type="button" aria-haspopup="dialog" onclick={reopen.pick}>
              {t("studio_tabs.empty.pick_main")}
            </button>
          {:else}
            {#each openers as doc (doc.docId)}
              <button type="button" onclick={() => onopen(doc)}>
                {t("studio_tabs.empty.open", { doc: doc.label })}
              </button>
            {/each}
            {#if picker}
              <button
                type="button"
                aria-haspopup="dialog"
                onclick={picker.open}
              >
                {t(`studio_tabs.empty.pick_${picker.kind}`)}
              </button>
            {/if}
          {/if}
        </div>
      </div>
    {/if}
  {/each}

  {#if solo === null && children.length > 1 && lastCell}
    <div
      class="children"
      role="tablist"
      aria-label={t("studio_tabs.layout.children")}
      style:--left={`${lastCell.left}px`}
      style:--top={`${lastCell.top}px`}
      style:--width={`${lastCell.width}px`}
    >
      {#each children as frame, index (frame.id)}
        <button
          type="button"
          role="tab"
          aria-selected={frame.id === child?.id}
          tabindex={frame.id === child?.id ? 0 : -1}
          title={frame.label}
          onclick={() => onchild(frame.id, cellCount)}
          onkeydown={(event) => onChildKeydown(event, index)}
        >
          {#if frame.role === "main"}
            <span class="star" aria-hidden="true">★</span>
          {/if}
          <span class="child-name">{frame.label}</span>
          {#if space.editFrameId === frame.id}
            <span class="dot" aria-hidden="true"></span>
          {/if}
        </button>
      {/each}
    </div>
  {/if}

  {#each solo === null ? placement.grips : [] as grip (`${placement.layout}-${grip.axis}-${grip.index}`)}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (Khe là vách ngăn kéo được: role separator có focus và giá trị theo WAI-ARIA.) -->
    <div
      class={["grip", grip.axis]}
      role="separator"
      tabindex="0"
      aria-label={t(`studio_tabs.grip.${grip.axis}`)}
      aria-orientation={grip.axis === "columns" ? "vertical" : "horizontal"}
      aria-valuenow={grip.value}
      aria-valuemin={grip.min}
      aria-valuemax={grip.max}
      style:left={`${grip.rect.left}px`}
      style:top={`${grip.rect.top}px`}
      style:width={`${grip.rect.width}px`}
      style:height={`${grip.rect.height}px`}
      onpointerdown={(event) => startDrag(event, grip)}
      onpointermove={onDrag}
      onlostpointercapture={() => (drag = null)}
      ondblclick={() => onratios(placement.layout, null)}
      onkeydown={(event) => onGripKeydown(event, grip)}
    >
      <span aria-hidden="true"></span>
    </div>
  {/each}
</div>

<style>
  .area {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: var(--color-bg);
    font-family: var(--font-ui);
  }

  /* Liền khung: phần hở 1 px giữa các ô chính là đường kẻ. */
  .area[data-gap="line"]:not([data-layout="one"]) {
    background: linear-gradient(var(--color-line), var(--color-line))
      var(--color-paper);
  }

  .cell {
    --strip: 0px;
    position: absolute;
    left: var(--left);
    top: calc(var(--top) + var(--strip));
    width: var(--width);
    height: calc(var(--height) - var(--strip));
  }

  .cell.stacked {
    --strip: var(--control-height);
  }

  /* Không dùng display: none, để vị trí cuộn và bố cục chữ của khung ẩn còn nguyên. */
  .cell.hidden {
    visibility: hidden;
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    box-sizing: border-box;
    padding: var(--space-4);
    border: var(--selected-ring-width) dashed var(--color-control-line);
    border-radius: var(--radius-control);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    text-align: center;
  }

  .empty.flat {
    border: 0;
    border-radius: 0;
    background: var(--color-bg);
  }

  .openers {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-2);
  }

  .openers button {
    min-height: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  .children {
    position: absolute;
    left: var(--left);
    top: var(--top);
    width: var(--width);
    height: var(--control-height);
    display: flex;
    gap: var(--space-1);
    background: var(--color-bg);
  }

  .children button {
    display: flex;
    flex: 0 1 auto;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    padding: 0 var(--space-3);
    border: 0;
    border-bottom: var(--focus-ring-width) solid transparent;
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  .children button[aria-selected="true"] {
    border-bottom-color: var(--color-accent);
    color: var(--color-text);
  }

  .child-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .star {
    color: var(--color-warm);
  }

  .dot {
    flex: none;
    width: var(--dot-size);
    height: var(--dot-size);
    border-radius: 50%;
    background: var(--color-accent);
  }

  button:focus-visible,
  .grip:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .grip {
    position: absolute;
    z-index: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: col-resize;
    touch-action: none;
    user-select: none;
  }

  .grip.rows {
    cursor: row-resize;
  }

  .grip span {
    width: var(--splitter-width);
    height: var(--splitter-length);
    border-radius: var(--radius-pill);
    background: var(--color-control-line);
  }

  .grip.rows span {
    width: var(--splitter-length);
    height: var(--splitter-width);
  }

  /* Đường kẻ 1 px khó bấm trúng: nới vùng bấm ra hai bên, không đổi hình. */
  [data-gap="line"] .grip::before {
    position: absolute;
    inset: 0 calc(-1 * var(--space-1));
    content: "";
  }

  [data-gap="line"] .grip.rows::before {
    inset: calc(-1 * var(--space-1)) 0;
  }

  [data-gap="line"] .grip span {
    display: none;
  }

  [data-gap="line"] .grip:is(:hover, :focus-visible) {
    background: var(--color-accent);
  }

  [data-gap="line"] .grip:focus-visible {
    outline-offset: 0;
  }

  @media (forced-colors: active) {
    .children button:not([aria-selected="true"]) {
      border-bottom-color: Canvas;
    }

    .children button[aria-selected="true"] {
      border-bottom-color: Highlight;
    }

    .dot {
      forced-color-adjust: none;
      background: CanvasText;
    }
  }
</style>

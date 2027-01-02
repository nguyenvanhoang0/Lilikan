<!--
  Ray và cột công cụ của Soạn thảo (phiếu P-B64; A0 `.tcol`, `.tpanel`, `.tray`). Nơi dùng đưa vào các màn
  `place: "tool"` của sổ đăng ký, nên bảng mới chỉ cần đăng ký là có nút. Mỗi lúc một bảng mở.
  Đặt trong một khung `display: flex` cùng vùng viết; cột tự đứng ở phía đối diện thanh điều hướng.
-->
<script lang="ts">
  import { iconTip } from "../../ui/overlay/icon-tip.svelte";
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureView } from "../../shell/registry";
  import Button from "../../ui/basic/Button.svelte";
  import { nextIndex } from "../../ui/basic/roving";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import ArrangeTools from "./ArrangeTools.svelte";
  import { provideToolHost } from "./context";
  import {
    COLUMN_MAX,
    COLUMN_MIN,
    columnByKey,
    columnSide,
    dragColumn,
    footprint,
    mustOverlay,
    RAIL_WIDTH,
    visibleTools,
    type Side,
  } from "./rail";
  import { RailMemory } from "./rail-memory.svelte";
  import RailButton from "./RailButton.svelte";

  interface Props {
    tools: readonly FeatureView[];
    // Phía của thanh điều hướng dọc; cột nằm phía đối diện.
    navSide?: Side;
    // Chuyển nguyên cho bảng đang mở.
    params: URLSearchParams;
    // Chỗ nhớ sống lâu hơn thành phần; thiếu thì chỉ nhớ tới khi rời trang.
    memory?: RailMemory;
    // Tab đang xem: bảng đang mở nhớ theo tab.
    tabId?: string;
    // Vùng viết phải còn ít nhất chừng này, không thì bảng nằm đè lên; thiếu thì bảng luôn đứng cạnh.
    leastRoom?: number;
    // Phần trên cùng mà bảng nằm đè chừa ra, để nút ở hàng tab vẫn bấm được (phiếu P-F63).
    coverTop?: number;
    // Bề rộng ray và cột đang chiếm của bố cục.
    onfootprint?: (width: number) => void;
    // Esc trên ray: trả focus về vùng viết.
    onleave?: () => void;
    // Mở Bộ công cụ của Truyện đang viết (phiếu P-F62). Có `toolsetBlocked` thì nút mờ kèm lý do.
    ontoolset?: () => void;
    toolsetBlocked?: string | undefined;
    // Tập trung: cất cả ray lẫn cột, bảng đang mở giữ nguyên (P-E87).
    tucked?: boolean;
  }

  let {
    tools,
    navSide = "left",
    params,
    memory = new RailMemory(),
    tabId = "",
    leastRoom,
    coverTop = 0,
    onfootprint,
    onleave,
    ontoolset,
    toolsetBlocked,
    tucked = false,
  }: Props = $props();

  const id = $props.id();
  // Bảng đang đi theo một việc sang tab khác.
  let carried = $state<string>();
  const openId = $derived(carried ?? memory.opened.get(tabId));
  const width = $derived(memory.width);
  let root = $state<HTMLElement>();
  // Bề rộng của khung chứa cả vùng viết và cột.
  let room = $state(Infinity);
  let rail = $state<HTMLElement>();
  let panel = $state<HTMLElement>();
  let drag = $state.raw<{ pointer: number; x: number; width: number }>();
  let windowOpen = $state(false);
  // Đổi số thì hộp thoại cũ bị gỡ hẳn, không còn đường trả focus về nút đã mở.
  let windowRun = $state(0);

  const side = $derived(columnSide(navSide));
  const shown = $derived(visibleTools(tools, memory.arrangement));
  const view = $derived(shown.find((tool) => tool.id === openId));

  const overlay = $derived(
    leastRoom !== undefined && mustOverlay(room, width, leastRoom),
  );

  $effect(() => {
    onfootprint?.(footprint(view !== undefined && !overlay, width));
  });

  $effect(() => {
    const frame = root?.parentElement;
    if (leastRoom === undefined || !frame) return;
    const measure = () => {
      room = frame.clientWidth;
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(frame);
    return () => {
      observer.disconnect();
    };
  });

  // Công cụ vừa bị tắt khi đang mở trong cửa sổ lớn: đóng cả cửa sổ.
  $effect(() => {
    if (windowOpen && !view) windowOpen = false;
  });

  function leaveWindow(then: () => void, refocus?: string): void {
    if (!windowOpen) return then();
    windowOpen = false;
    windowRun += 1;
    void tick().then(() => {
      if (refocus !== undefined)
        panel?.querySelector<HTMLElement>(refocus)?.focus();
      then();
    });
  }

  async function carry(run: () => Promise<unknown>): Promise<void> {
    const toolId = openId;
    carried = toolId;
    try {
      await run();
      await tick();
    } finally {
      // Tác giả đã tự đóng bảng trong lúc chờ thì thôi.
      if (toolId !== undefined && carried === toolId)
        memory.opened.set(tabId, toolId);
      carried = undefined;
    }
  }

  provideToolHost({ leaveWindow, carry });

  function openTool(toolId: string): void {
    carried = undefined;
    memory.opened.set(tabId, toolId);
    memory.lastId = toolId;
  }

  // Mở một bảng từ nơi khác, như thanh trạng thái (P-E25). Bảng tác giả đã ẩn thì thôi.
  export function show(toolId: string): void {
    if (shown.some(({ id }) => id === toolId)) openTool(toolId);
  }

  function closePanel(): void {
    carried = undefined;
    memory.opened.delete(tabId);
    drag = undefined;
  }

  // Bảng có thể gọi qua `onback` khi đang nằm trong cửa sổ lớn, nên phải rời cửa sổ trước.
  function closeTool(): void {
    const closed = openId;
    leaveWindow(() => {
      closePanel();
      rail
        ?.querySelector<HTMLElement>(`[data-tool-button="${closed ?? ""}"]`)
        ?.focus();
    });
  }

  // Ctrl+Shift+L thu / giãn cột (T4 §4). Đang viết thì con trỏ ở yên vùng viết; đang ở trong bảng thì về ray.
  function onToggleKey(event: KeyboardEvent): void {
    if (
      event.key.toLowerCase() !== "l" ||
      !event.ctrlKey ||
      !event.shiftKey ||
      event.altKey ||
      event.metaKey ||
      event.repeat ||
      isComposing(event)
    )
      return;
    event.preventDefault();
    const page = rail?.ownerDocument;
    if (!page || page.querySelector("dialog[open]")) return;
    if (view) {
      if (panel?.contains(page.activeElement)) closeTool();
      else closePanel();
      return;
    }
    const next = shown.find((tool) => tool.id === memory.lastId) ?? shown[0];
    if (next) openTool(next.id);
  }

  // ↑ ↓ Home End đi giữa các nút của ray, kể cả «Sắp xếp và ẩn» (T4 §4). Lớp «Sắp xếp và ẩn» đang mở tự nhận Esc trước.
  function onRailKey(event: KeyboardEvent): void {
    if (event.ctrlKey || event.altKey || event.metaKey || isComposing(event))
      return;
    const buttons = Array.from(
      rail?.querySelectorAll<HTMLElement>(
        '[data-tool-button], [data-rail-toolset], button[aria-haspopup="dialog"]',
      ) ?? [],
    );
    const at = buttons.findIndex((button) => button === event.target);
    if (at < 0) return;
    if (event.key === "Escape") {
      // Lớp phủ đang mở: Esc đóng nó trước, ở `onOverlayKey`.
      if (!onleave || (overlay && view)) return;
      event.preventDefault();
      onleave();
      return;
    }
    const next = nextIndex(event.key, at, buttons.length, "vertical");
    if (next === null) return;
    event.preventDefault();
    buttons[next].focus();
  }

  // Lớp phủ che bản văn nên Esc đóng nó dù focus ở đâu (T4 §1). Chờ hết lượt phát phím: ô tìm, thanh nổi, menu và hộp
  // nhận Esc của mình thì đã đánh dấu sự kiện.
  function onOverlayKey(event: KeyboardEvent): void {
    if (event.key !== "Escape" || !overlay || !view || isComposing(event))
      return;
    const page = rail?.ownerDocument;
    if (page?.querySelector("dialog[open], :popover-open:not([data-icon-tip])"))
      return;
    // Trình soạn đánh dấu mọi phím Esc trong vùng viết, kể cả khi không làm gì.
    const inText =
      event.target instanceof Element &&
      event.target.closest('[contenteditable="true"]') !== null;
    globalThis.setTimeout(() => {
      if (inText || !event.defaultPrevented) closeTool();
    });
  }

  function onGripDown(event: PointerEvent): void {
    if (event.button !== 0 || !(event.currentTarget instanceof HTMLElement))
      return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag = { pointer: event.pointerId, x: event.clientX, width };
  }

  function onGripMove(event: PointerEvent): void {
    if (drag?.pointer !== event.pointerId) return;
    memory.width = dragColumn(drag.width, event.clientX - drag.x, side);
  }

  function onGripKey(event: KeyboardEvent): void {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const next = columnByKey(width, event.key, side);
    if (next === undefined) return;
    event.preventDefault();
    memory.width = next;
  }
</script>

<svelte:window
  onkeydown={(event: KeyboardEvent) => {
    onToggleKey(event);
    onOverlayKey(event);
  }}
/>

{#snippet content(tool: FeatureView)}
  <tool.component {params} onback={closeTool} />
{/snippet}

<aside
  bind:this={root}
  class="tools {side}"
  class:tucked
  inert={tucked}
  class:overlay
  data-tool-overlay={(overlay && view !== undefined) || undefined}
  aria-label={t("tool_rail.label")}
  style:--rail-width={`${RAIL_WIDTH}px`}
  style:--column-width={`${width}px`}
  style:--tool-room={overlay ? `${room}px` : undefined}
  style:--cover-top={`${coverTop}px`}
>
  {#if view}
    <section
      class="panel"
      id={`${id}-panel`}
      aria-labelledby={`${id}-title`}
      bind:this={panel}
    >
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (Tay kéo là separator có focus và giá trị theo WAI-ARIA.) -->
      <div
        class="grip"
        class:dragging={drag !== undefined}
        role="separator"
        tabindex="0"
        aria-label={t("tool_rail.resize")}
        aria-orientation="vertical"
        aria-controls={`${id}-panel`}
        aria-valuemin={COLUMN_MIN}
        aria-valuemax={COLUMN_MAX}
        aria-valuenow={width}
        onpointerdown={onGripDown}
        onpointermove={onGripMove}
        onlostpointercapture={() => (drag = undefined)}
        onkeydown={onGripKey}
      ></div>
      <header>
        <h2 id={`${id}-title`}>{t(view.titleKey)}</h2>
        <MenuButton
          label={t("tool_rail.menu", { name: t(view.titleKey) })}
          items={[{ id: "window", label: t("tool_rail.open_window") }]}
          onselect={() => (windowOpen = true)}
        >
          <span aria-hidden="true">⋯</span>
        </MenuButton>
        <button
          type="button"
          class="close"
          aria-label={t("tool_rail.close", { name: t(view.titleKey) })}
          {@attach iconTip(
            t("tool_rail.close_tip", { name: t(view.titleKey) }),
          )}
          aria-keyshortcuts="Control+Shift+L"
          onclick={closeTool}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M6 6l12 12M18 6 6 18" />
          </svg>
        </button>
      </header>
      {#key view.id}
        <div class="body" data-tool-body>{@render content(view)}</div>
      {/key}
    </section>
  {/if}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions (Khung chỉ nghe phím nổi lên từ các nút.) -->
  <nav
    class="rail"
    aria-label={t("tool_rail.rail")}
    bind:this={rail}
    onkeydown={onRailKey}
  >
    <div class="buttons">
      {#each shown as tool (tool.id)}
        <RailButton
          label={t(tool.titleKey)}
          shortLabel={t(tool.shortKey ?? tool.titleKey)}
          iconPath={tool.iconPath}
          tip={tool.id === view?.id
            ? t("tool_rail.open_tip", { name: t(tool.titleKey) })
            : undefined}
          aria-pressed={tool.id === view?.id}
          data-tool-button={tool.id}
          onclick={() => (tool.id === openId ? closeTool() : openTool(tool.id))}
        />
      {/each}
    </div>
    <span class="rule" aria-hidden="true" data-rail-rule></span>
    {#if ontoolset}
      <RailButton
        label={t("tool_rail.toolset")}
        shortLabel={t("tool_rail.toolset.short")}
        iconPath="M14.7 6.3a4 4 0 0 0-5.4 5.2L4 16.8V20h3.2l5.3-5.3a4 4 0 0 0 5.2-5.4L15 12l-3-3 2.7-2.7Z"
        tip={toolsetBlocked}
        aria-disabled={toolsetBlocked !== undefined || undefined}
        aria-describedby={toolsetBlocked === undefined
          ? undefined
          : `${id}-toolset`}
        data-rail-toolset
        onclick={() => {
          if (toolsetBlocked === undefined) ontoolset();
        }}
      />
      {#if toolsetBlocked !== undefined}
        <span id={`${id}-toolset`} hidden>{toolsetBlocked}</span>
      {/if}
    {/if}
    <ArrangeTools
      {tools}
      bind:arrangement={memory.arrangement}
      openId={view?.id}
      onclosetool={closePanel}
    />
  </nav>
</aside>

{#key windowRun}
  <Dialog
    bind:open={windowOpen}
    title={view ? t(view.titleKey) : ""}
    size="impact"
  >
    {#if windowOpen && view}{@render content(view)}{/if}
    {#snippet footer()}
      <Button
        label={t("tool_rail.back_to_panel")}
        onclick={() => (windowOpen = false)}
      />
    {/snippet}
  </Dialog>
{/key}

<style>
  .tools {
    display: flex;
    flex: none;
    min-block-size: 0;
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    color: var(--color-text);
  }

  /* Cột bên trái: đứng trước vùng viết và ray ra mép ngoài, như `.wbody[data-side=left]` của A0. */
  .tools.left {
    flex-direction: row-reverse;
    order: -1;
  }

  .overlay {
    position: relative;
    /* Trên vùng viết, dưới thẻ việc nền của trang; menu và hộp nằm ở lớp trên cùng. */
    z-index: 1;
  }

  .overlay .panel {
    position: absolute;
    inset-block: var(--cover-top) 0;
    inline-size: min(
      var(--column-width),
      calc(var(--tool-room) - var(--rail-width))
    );
    box-shadow: var(--shadow-overlay);
  }

  .overlay.right .panel {
    inset-inline-end: var(--rail-width);
  }

  .overlay.left .panel {
    inset-inline-start: var(--rail-width);
  }

  .panel {
    position: relative;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    inline-size: var(--column-width);
    min-block-size: 0;
    background: var(--color-bg);
  }

  .right .panel,
  .right .rail {
    border-inline-start: var(--border-width) solid var(--color-line);
  }

  .left .panel,
  .left .rail {
    border-inline-end: var(--border-width) solid var(--color-line);
  }

  /* Nằm trong cột để không che thanh cuộn của vùng viết. */
  .grip {
    position: absolute;
    inset-block: 0;
    z-index: 1;
    inline-size: var(--space-2);
    cursor: col-resize;
    touch-action: none;
    /* Bấm tay kéo không được dời vùng chọn khỏi vùng viết. */
    user-select: none;
  }

  .right .grip {
    inset-inline-start: 0;
  }

  .left .grip {
    inset-inline-end: 0;
  }

  .grip:hover,
  .grip.dragging {
    background: var(--color-line);
  }

  .grip:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  header {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-4) var(--space-4) var(--space-3);
  }

  h2 {
    flex: 1;
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  .close {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: var(--control-height);
    block-size: var(--control-height);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .close:hover {
    background: var(--color-selected);
  }

  .close:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .close svg {
    inline-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
  }

  .body {
    flex: 1;
    min-block-size: 0;
    overflow: auto;
    padding: 0 var(--space-4) var(--space-5);
  }

  .tools.tucked {
    position: absolute;
    inset-block: 0;
    inset-inline-end: 0;
    visibility: hidden;
  }

  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    box-sizing: border-box;
    inline-size: var(--rail-width);
    min-block-size: 0;
    padding-block: var(--space-2);
    /* `--bg2` của A0: sẫm hơn bảng một chút để ray tách khỏi trang viết; chưa có token riêng. */
    background: color-mix(in srgb, var(--color-bg) 95%, rgb(var(--shadow-rgb)));
  }

  /* A0 `.rsep`: tách các công cụ khỏi nút cố định. */
  .rule {
    flex: none;
    inline-size: var(--space-6);
    block-size: var(--border-width);
    margin-block: var(--space-1);
    background: var(--color-line);
  }

  /* Cửa sổ thấp thì phần nút cuộn, nút «Sắp xếp và ẩn» luôn còn thấy. */
  .buttons {
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    inline-size: 100%;
    min-block-size: 0;
    padding-block: calc(var(--space-1) / 2);
    overflow-y: auto;
    scrollbar-width: none;
  }
</style>

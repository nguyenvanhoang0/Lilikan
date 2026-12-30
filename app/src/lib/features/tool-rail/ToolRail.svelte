<!--
  Ray và cột công cụ của Soạn thảo (phiếu P-B64; A0 `.tcol`, `.tpanel`, `.tray`). Nơi dùng đưa vào các màn
  `place: "tool"` của sổ đăng ký, nên bảng mới chỉ cần đăng ký là có nút. Mỗi lúc một bảng mở.
  Đặt trong một khung `display: flex` cùng vùng viết; cột tự đứng ở phía đối diện thanh điều hướng.
-->
<script lang="ts">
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
    COLUMN_DEFAULT,
    COLUMN_MAX,
    COLUMN_MIN,
    columnByKey,
    columnSide,
    DEFAULT_ARRANGEMENT,
    dragColumn,
    footprint,
    RAIL_WIDTH,
    visibleTools,
    type Side,
  } from "./rail";
  import RailButton from "./RailButton.svelte";

  interface Props {
    tools: readonly FeatureView[];
    // Phía của thanh điều hướng dọc; cột nằm phía đối diện.
    navSide?: Side;
    // Chuyển nguyên cho bảng đang mở.
    params: URLSearchParams;
    // Bề rộng ray và cột đang chiếm của bố cục.
    onfootprint?: (width: number) => void;
    // Esc trên ray: trả focus về vùng viết.
    onleave?: () => void;
  }

  let {
    tools,
    navSide = "left",
    params,
    onfootprint,
    onleave,
  }: Props = $props();

  const id = $props.id();
  let arrangement = $state.raw(DEFAULT_ARRANGEMENT);
  let openId = $state<string>();
  // Công cụ mở gần nhất, để phím thu / giãn mở lại đúng bảng.
  let lastId: string | undefined;
  let width = $state(COLUMN_DEFAULT);
  let rail = $state<HTMLElement>();
  let panel = $state<HTMLElement>();
  let drag = $state.raw<{ pointer: number; x: number; width: number }>();
  let windowOpen = $state(false);
  // Đổi số thì hộp thoại cũ bị gỡ hẳn, không còn đường trả focus về nút đã mở.
  let windowRun = $state(0);

  const side = $derived(columnSide(navSide));
  const shown = $derived(visibleTools(tools, arrangement));
  const view = $derived(shown.find((tool) => tool.id === openId));

  $effect(() => {
    onfootprint?.(footprint(view !== undefined, width));
  });

  function leaveWindow(then: () => void): void {
    if (!windowOpen) return then();
    windowOpen = false;
    windowRun += 1;
    void tick().then(then);
  }

  provideToolHost({ leaveWindow });

  function openTool(toolId: string): void {
    openId = toolId;
    lastId = toolId;
  }

  // Mở một bảng từ nơi khác, như thanh trạng thái (P-E25). Bảng tác giả đã ẩn thì thôi.
  export function show(toolId: string): void {
    if (shown.some(({ id }) => id === toolId)) openTool(toolId);
  }

  // Thu cột để nhường chỗ, như lúc So sánh thiếu chỗ (P-F69). Trả mã bảng vừa thu, để `unfold` mở lại.
  export function fold(): string | null {
    if (!view || windowOpen) return null;
    const { id: toolId } = view;
    closePanel();
    return toolId;
  }

  // Tác giả đã tự mở một bảng thì để nguyên bảng đó.
  export function unfold(toolId: string): void {
    if (!view) show(toolId);
  }

  function closePanel(): void {
    openId = undefined;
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
    const next = shown.find((tool) => tool.id === lastId) ?? shown[0];
    if (next) openTool(next.id);
  }

  // ↑ ↓ Home End đi giữa các nút của ray, kể cả «Sắp xếp và ẩn» (T4 §4). Lớp «Sắp xếp và ẩn» đang mở tự nhận Esc trước.
  function onRailKey(event: KeyboardEvent): void {
    if (event.ctrlKey || event.altKey || event.metaKey || isComposing(event))
      return;
    const buttons = Array.from(
      rail?.querySelectorAll<HTMLElement>(
        '[data-tool-button], button[aria-haspopup="dialog"]',
      ) ?? [],
    );
    const at = buttons.findIndex((button) => button === event.target);
    if (at < 0) return;
    if (event.key === "Escape") {
      if (!onleave) return;
      event.preventDefault();
      onleave();
      return;
    }
    const next = nextIndex(event.key, at, buttons.length, "vertical");
    if (next === null) return;
    event.preventDefault();
    buttons[next].focus();
  }

  function onGripDown(event: PointerEvent): void {
    if (event.button !== 0 || !(event.currentTarget instanceof HTMLElement))
      return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag = { pointer: event.pointerId, x: event.clientX, width };
  }

  function onGripMove(event: PointerEvent): void {
    if (drag?.pointer !== event.pointerId) return;
    width = dragColumn(drag.width, event.clientX - drag.x, side);
  }

  function onGripKey(event: KeyboardEvent): void {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const next = columnByKey(width, event.key, side);
    if (next === undefined) return;
    event.preventDefault();
    width = next;
  }
</script>

<svelte:window onkeydown={onToggleKey} />

{#snippet content(tool: FeatureView)}
  <tool.component {params} onback={closeTool} />
{/snippet}

<aside
  class="tools {side}"
  aria-label={t("tool_rail.label")}
  style:--rail-width={`${RAIL_WIDTH}px`}
  style:--column-width={`${width}px`}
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
          title={t("tool_rail.close_tip", { name: t(view.titleKey) })}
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
    <ArrangeTools
      {tools}
      bind:arrangement
      openId={view?.id}
      onclosetool={() => (openId = undefined)}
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

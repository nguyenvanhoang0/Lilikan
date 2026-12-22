<!--
  Thanh định dạng của một Doc (phiếu P-B75; A0, khối «Thanh định dạng»). Chỉ có lệnh mà lược đồ lưu được.
  Tab vào một lần, ←→ Home End đi giữa các nút, Esc về vùng viết. Bấm bằng chuột thì focus ở lại vùng viết; bấm bằng
  bàn phím thì focus ở lại nút, trừ lệnh chèn. Chỗ chứa hẹp thì các nút cuối dồn vào ⋯.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../i18n/translate";
  import { nextIndex } from "../ui/basic/roving";
  import { isComposing } from "../ui/overlay/keyboard";
  import type { MenuStart } from "../ui/overlay/menu";
  import Floating from "../ui/overlay/Floating.svelte";
  import type { DocEditor } from "./create-editor";
  import { LOCKED_FORMAT, type FormatSnapshot } from "./format";
  import {
    fitCount,
    groupsOf,
    isToolDisabled,
    styleName,
    TOOLS,
    type FormatEntry,
    type Tool,
  } from "./format-items";
  import FormatMenu from "./FormatMenu.svelte";

  interface Props {
    docEditor: () => DocEditor | null;
    // Mở thanh tìm như Ctrl+F.
    onsearch: () => void;
  }

  let { docEditor, onsearch }: Props = $props();

  type Slot = Tool | "more";
  // Nét vẽ của A0 (`EP`).
  const ICONS: Partial<Record<Slot, string>> = {
    undo: "M8 8H4V4M4 8c4-5 12-4 15 1 3 5-.5 11-6.5 11H10",
    redo: "M16 8h4V4M20 8C16 3 8 4 5 9c-3 5 .5 11 6.5 11H14",
    bold: "M6 4h7a4 4 0 0 1 0 8H6Zm0 8h8a4 4 0 0 1 0 8H6Z",
    italic: "M11 4h8M5 20h8M15 4 9 20",
    insert: "M12 5v14M5 12h14",
    search:
      "M15.6 15.6 21 21M17.6 10.8a6.8 6.8 0 1 1-13.6 0 6.8 6.8 0 0 1 13.6 0Z",
    more: "M5 12h.01M12 12h.01M19 12h.01",
  };
  // Vạch ngăn đứng trước các nút này.
  const SEPARATED: readonly Tool[] = ["style", "insert"];

  const id = $props.id();
  let bar = $state<HTMLDivElement>();
  let snapshot = $state.raw<FormatSnapshot>(LOCKED_FORMAT);
  let shown = $state<number>(TOOLS.length);
  let active = $state<Slot>("undo");
  let menu = $state<{ slot: Slot; start: MenuStart | null } | null>(null);

  const visible = $derived<Slot[]>(
    shown < TOOLS.length ? [...TOOLS.slice(0, shown), "more"] : [...TOOLS],
  );
  // Nút đang là điểm Tab vừa bị dồn vào ⋯ thì ⋯ thay nó.
  const tabStop = $derived(visible.includes(active) ? active : "more");
  const menuGroups = $derived(
    menu === null
      ? []
      : menu.slot === "more"
        ? TOOLS.slice(shown).flatMap((tool) => groupsOf(tool, snapshot))
        : groupsOf(menu.slot, snapshot),
  );

  $effect(() => {
    const format = docEditor()?.format;
    if (format === undefined) {
      snapshot = LOCKED_FORMAT;
      return;
    }
    const refresh = () => {
      const next = format.snapshot();
      const keys = Object.keys(next) as (keyof FormatSnapshot)[];
      // Gõ chữ thường không đổi trạng thái nút nào: khỏi dựng lại thanh.
      if (keys.some((key) => next[key] !== snapshot[key])) snapshot = next;
    };
    // Chỉ đăng ký lại khi đổi trình soạn, không phải mỗi lần trạng thái đổi.
    untrack(refresh);
    return format.subscribe(refresh);
  });

  const slotButton = (slot: Slot) =>
    bar?.querySelector<HTMLButtonElement>(`[data-slot="${slot}"]`) ?? undefined;

  // Nút bị dồn không còn trong bố cục: dùng bề rộng đo được lúc nó còn hiện.
  const widths: Partial<Record<Slot, number>> = {};
  function fit(): void {
    const view = bar?.ownerDocument.defaultView;
    if (!bar || !view) return;
    for (const slot of [...TOOLS, "more"] as const) {
      const part = slotButton(slot)?.parentElement;
      if (part && part.offsetWidth > 0) widths[slot] = part.offsetWidth;
    }
    const style = view.getComputedStyle(bar);
    const px = (value: string) => Number.parseFloat(value) || 0;
    const known = TOOLS.map((tool) => widths[tool] ?? 0);
    shown = fitCount(
      known,
      px(style.columnGap),
      // ⋯ chưa hiện lần nào thì cùng cỡ với nút chỉ có biểu tượng.
      widths.more ?? widths.undo ?? 0,
      bar.clientWidth - px(style.paddingLeft) - px(style.paddingRight),
    );
  }

  onMount(() => {
    if (!bar) return;
    const node = bar;
    let width = -1;
    const observer = new ResizeObserver(() => {
      // Chỉ bề rộng quyết định nút nào vừa chỗ; đổi chiều cao thì không đóng menu đang mở.
      if (node.clientWidth === width) return;
      width = node.clientWidth;
      const focused = node.contains(node.ownerDocument.activeElement);
      menu = null;
      fit();
      // Nút đang có focus vừa bị dồn: đưa focus sang ⋯ thay vì để rơi về trang.
      void tick().then(() => {
        if (focused && !node.contains(node.ownerDocument.activeElement))
          slotButton(tabStop)?.focus();
      });
    });
    observer.observe(node);
    return () => observer.disconnect();
  });

  // Vùng viết chừa chỗ cho thanh dính khi cuộn tới chỗ khớp (DocEditor.svelte).
  let height = $state(0);
  $effect(() => {
    docEditor()?.editor.view.dom.parentElement?.style.setProperty(
      "--format-bar-height",
      `${height}px`,
    );
  });

  const isMenu = (slot: Slot) =>
    slot === "style" || slot === "insert" || slot === "more";
  const isDisabled = (slot: Slot) =>
    slot !== "more" && isToolDisabled(slot, snapshot);

  function labelOf(slot: Slot): string {
    if (slot === "style")
      return t("studio.format.style_current", {
        style: styleName(snapshot.level),
      });
    if (slot === "search") return t("studio.format.search_label");
    return t(`studio.format.${slot}`);
  }

  function tipOf(slot: Slot): string {
    if (slot === "insert") return t("studio.format.insert_tip");
    if (isMenu(slot)) return labelOf(slot);
    return t("studio.format.tip", {
      label: labelOf(slot),
      key: t(`studio.format.${slot}_key`),
    });
  }

  function textOf(slot: Slot): string | null {
    if (slot === "style") return styleName(snapshot.level);
    if (slot === "insert") return t("studio.format.insert");
    if (slot === "search") return t("studio.format.search");
    return null;
  }

  function choose(entry: FormatEntry, keyboard: boolean): void {
    const from = menu?.slot;
    menu = null;
    const { command } = entry;
    if (command === undefined) {
      onsearch();
      return;
    }
    const inserting =
      command.type === "symbol" || command.type === "sceneBreak";
    // Menu đóng làm mất mục đang có focus: trả về nút mở trước khi lệnh chạy.
    if (keyboard && !inserting && from) slotButton(from)?.focus();
    docEditor()?.format.run(command, !keyboard || inserting);
  }

  function press(slot: Slot, event: MouseEvent): void {
    active = slot;
    if (isDisabled(slot)) return;
    // `detail` bằng 0 khi nút được bấm bằng bàn phím hoặc trình đọc màn hình.
    const keyboard = event.detail === 0;
    if (isMenu(slot)) {
      if (menu?.slot === slot) menu = null;
      else menu = { slot, start: keyboard ? "first" : null };
      return;
    }
    const [entry] = groupsOf(slot, snapshot)[0].entries;
    choose(entry, keyboard);
  }

  function barKeys(event: KeyboardEvent): void {
    if (isComposing(event) || event.ctrlKey || event.altKey || event.metaKey)
      return;
    const slot = (event.target as Element).closest<HTMLElement>("[data-slot]")
      ?.dataset.slot as Slot | undefined;
    if (slot === undefined) return;
    if (event.key === "Escape") docEditor()?.editor.view.focus();
    else if (
      isMenu(slot) &&
      !isDisabled(slot) &&
      (event.key === "ArrowDown" || event.key === "ArrowUp")
    )
      menu = { slot, start: event.key === "ArrowDown" ? "first" : "last" };
    else {
      const next = nextIndex(
        event.key,
        visible.indexOf(slot),
        visible.length,
        "horizontal",
      );
      if (next === null) return;
      active = visible[next];
      slotButton(active)?.focus();
    }
    event.preventDefault();
  }
</script>

<div
  bind:this={bar}
  bind:offsetHeight={height}
  class="format-bar"
  role="toolbar"
  tabindex="-1"
  aria-label={t("studio.format.toolbar")}
  onkeydown={barKeys}
  onmousedown={(event) => event.preventDefault()}
>
  {#each [...TOOLS, "more"] as const as slot (slot)}
    {@const disabled = isDisabled(slot)}
    {@const text = textOf(slot)}
    <span
      class="part"
      class:last={slot === "search"}
      hidden={!visible.includes(slot)}
    >
      {#if SEPARATED.some((tool) => tool === slot)}
        <span class="separator" aria-hidden="true"></span>
      {/if}
      <button
        type="button"
        data-slot={slot}
        class={slot}
        aria-label={labelOf(slot)}
        title={tipOf(slot)}
        aria-pressed={slot === "bold" || slot === "italic"
          ? snapshot[slot]
          : undefined}
        aria-disabled={disabled ? "true" : undefined}
        aria-haspopup={isMenu(slot) ? "menu" : undefined}
        aria-expanded={isMenu(slot) ? menu?.slot === slot : undefined}
        aria-controls={menu?.slot === slot ? `${id}-menu` : undefined}
        tabindex={slot === tabStop ? 0 : -1}
        onfocus={() => (active = slot)}
        onclick={(event) => press(slot, event)}
      >
        {#if ICONS[slot]}
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d={ICONS[slot]} />
          </svg>
        {/if}
        {#if text !== null}<span>{text}</span>{/if}
        {#if slot === "style" || slot === "insert"}
          <span class="caret" aria-hidden="true">▾</span>
        {/if}
      </button>
    </span>
  {/each}
</div>

{#if menu !== null}
  {@const slot = menu.slot}
  <Floating
    open
    id={`${id}-menu`}
    anchor={slotButton(slot)}
    returnFocus={slotButton(slot)}
    onDismiss={() => (menu = null)}
  >
    <FormatMenu
      groups={menuGroups}
      label={slot === "style" ? t("studio.format.style") : labelOf(slot)}
      start={menu.start}
      onselect={choose}
      onclose={(returnFocus) => {
        // `slot` đọc từ `menu`: lấy nút trước khi đóng.
        const trigger = slotButton(slot);
        menu = null;
        if (returnFocus) trigger?.focus();
      }}
    />
  </Floating>
{/if}

<style>
  .format-bar {
    /* Bề rộng chỉ theo chỗ chứa, không theo nút bên trong, để đo được lúc thiếu chỗ. */
    contain: inline-size;
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
    background: var(--color-bg);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .part {
    display: flex;
    flex: none;
    align-items: center;
  }

  .part[hidden] {
    display: none;
  }

  .last {
    margin-inline-start: auto;
  }

  .separator {
    inline-size: var(--border-width);
    block-size: var(--space-5);
    margin-inline: var(--space-1) var(--space-2);
    background: var(--color-line);
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    box-sizing: border-box;
    min-inline-size: calc(var(--space-6) + var(--space-2));
    block-size: calc(var(--space-6) + var(--space-2));
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    white-space: nowrap;
    cursor: pointer;
  }

  button:hover {
    background: var(--color-selected);
  }

  button[aria-expanded="true"] {
    background: var(--color-selected);
  }

  button[aria-pressed="true"] {
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  button[aria-disabled="true"] {
    opacity: 0.42;
    cursor: default;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  button[aria-pressed="true"]:focus-visible {
    outline-color: var(--color-on-accent);
    outline-offset: calc(-2 * var(--focus-ring-width));
  }

  /* Bề rộng cố định để đổi tên kiểu không làm các nút sau nhảy chỗ. */
  .style {
    inline-size: calc(2 * var(--space-8));
    justify-content: space-between;
    border: var(--border-width) solid var(--color-line);
    background: var(--color-paper);
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .caret {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }
</style>

<!--
  Menu của thanh định dạng (phiếu P-B75; A0, `.pop.wide`): các nhóm lệnh và lưới Ký hiệu.
  Mở bằng chuột thì focus ở lại vùng viết: Esc đóng, ↑↓ đưa focus vào menu, phím khác đóng menu rồi tới vùng viết.
  Mở bằng bàn phím thì focus vào mục đầu hoặc mục cuối. Trong lưới, ←→ đi từng ô, ↑↓ đi từng hàng.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { isComposing, stepIndex } from "../ui/overlay/keyboard";
  import type { MenuStart } from "../ui/overlay/menu";
  import type { FormatEntry, FormatGroup } from "./format-items";

  interface Props {
    groups: readonly FormatGroup[];
    label: string;
    // Mục nhận focus lúc mở; `null` khi mở bằng chuột.
    start: MenuStart | null;
    // `keyboard`: chọn bằng bàn phím.
    onselect: (entry: FormatEntry, keyboard: boolean) => void;
    // Đóng không chọn; `returnFocus` khi focus đang ở trong menu.
    onclose: (returnFocus: boolean) => void;
  }

  let { groups, label, start, onselect, onclose }: Props = $props();

  const SYMBOL_COLUMNS = 5;

  let menu = $state<HTMLDivElement>();
  let active = $state(-1);

  const entries = $derived(groups.flatMap((group) => group.entries));
  const isDisabled = (index: number) => entries[index]?.disabled === true;
  // Vị trí mục đầu của lưới; -1 khi menu không có lưới.
  const gridStart = $derived(
    entries.findIndex((entry) =>
      groups.some(
        (group) => group.id === "symbols" && group.entries[0] === entry,
      ),
    ),
  );
  const gridEnd = $derived(
    gridStart +
      (groups.find((group) => group.id === "symbols")?.entries.length ?? 0),
  );

  function focusItem(index: number): void {
    active = index;
    void tick().then(() => {
      menu?.querySelectorAll<HTMLElement>('[role^="menuitem"]')[index]?.focus();
    });
  }

  const focusEdge = (from: MenuStart) =>
    focusItem(
      stepIndex(
        entries.length,
        -1,
        from === "first" ? "Home" : "End",
        isDisabled,
      ),
    );

  // Bước dọc: trong lưới đi cả hàng; ra khỏi lưới thì tới mục liền trước hoặc liền sau lưới.
  function vertical(index: number, key: string): number {
    if (gridStart < 0 || index < gridStart || index >= gridEnd)
      return stepIndex(entries.length, index, key, isDisabled);
    const down = key === "ArrowDown";
    const next = index + (down ? SYMBOL_COLUMNS : -SYMBOL_COLUMNS);
    if (next >= gridStart && next < gridEnd) return next;
    const edge = down ? gridEnd - 1 : gridStart;
    const outside = stepIndex(entries.length, edge, key, isDisabled);
    return outside === edge ? index : outside;
  }

  onMount(() => {
    if (start !== null) focusEdge(start);
  });

  // Bộ gõ bắt đầu ghép chữ, hoặc đang ghép khi menu mở: đóng menu như khi gõ chữ thường, không chặn sự kiện.
  function closeForIme(event: Event): void {
    if (!menu?.contains(event.target as Node)) onclose(false);
  }

  function onKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) {
      closeForIme(event);
      return;
    }
    const { key } = event;
    if (menu?.contains(event.target as Node)) {
      const index = active;
      if (key === "Escape") onclose(true);
      else if (key === "Tab") {
        // Để trình duyệt dời focus tiếp từ nút mở menu.
        onclose(true);
        return;
      } else if (key === "ArrowDown" || key === "ArrowUp")
        focusItem(vertical(index, key));
      else if (key === "Home" || key === "End")
        focusItem(stepIndex(entries.length, index, key, isDisabled));
      else if (
        (key === "ArrowLeft" || key === "ArrowRight") &&
        index >= gridStart &&
        index < gridEnd
      ) {
        const next = index + (key === "ArrowRight" ? 1 : -1);
        if (next >= gridStart && next < gridEnd) focusItem(next);
      } else if (key !== "ArrowLeft" && key !== "ArrowRight") return;
    } else if (key === "Escape") onclose(false);
    else if (key === "ArrowDown") focusEdge("first");
    else if (key === "ArrowUp") focusEdge("last");
    else {
      if (!["Shift", "Control", "Alt", "Meta"].includes(key)) onclose(false);
      return;
    }
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<!-- Bắt ở pha đi xuống để Esc và mũi tên không tới vùng viết khi menu mở bằng chuột. -->
<svelte:window
  onkeydowncapture={onKeydown}
  oncompositionstartcapture={closeForIme}
/>

<!-- Giữ focus và vùng chọn ở vùng viết khi bấm chuột. -->
<div
  bind:this={menu}
  class="menu"
  role="menu"
  aria-label={label}
  tabindex="-1"
  style:--symbol-columns={SYMBOL_COLUMNS}
  onmousedown={(event) => event.preventDefault()}
>
  {#each groups as group (group.id)}
    <div
      class="group"
      class:symbols={group.id === "symbols"}
      role="group"
      aria-label={group.heading}
    >
      {#if group.heading}
        <p class="heading" aria-hidden="true">{group.heading}</p>
      {/if}
      <div class="entries">
        {#each group.entries as entry (entry.id)}
          {@const index = entries.indexOf(entry)}
          {@const symbolOnly = group.id === "symbols"}
          <button
            type="button"
            role={entry.role}
            aria-checked={entry.checked}
            aria-disabled={entry.disabled ? "true" : undefined}
            aria-label={symbolOnly ? entry.label : undefined}
            title={symbolOnly ? entry.label : undefined}
            tabindex={index === active ? 0 : -1}
            onfocus={() => (active = index)}
            onclick={(event) => {
              if (!entry.disabled) onselect(entry, event.detail === 0);
            }}
          >
            {#if entry.checked !== undefined}
              <span class="check" aria-hidden="true">
                {entry.checked ? "✓" : ""}
              </span>
            {/if}
            {#if entry.glyph}
              <span class="glyph" aria-hidden="true">{entry.glyph}</span>
            {/if}
            {#if !symbolOnly}
              <span class="label" data-entry={entry.id}>{entry.label}</span>
            {/if}
            {#if entry.key}<kbd>{entry.key}</kbd>{/if}
          </button>
        {/each}
      </div>
    </div>
  {/each}
</div>

<style>
  .menu {
    min-inline-size: calc(4 * var(--space-8));
    outline: none;
  }

  .group + .symbols {
    margin-block-start: var(--space-1);
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .heading {
    margin: var(--space-2) var(--space-3) var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    inline-size: 100%;
    min-block-size: calc(var(--space-6) + var(--space-2));
    padding: var(--space-1) var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  button:hover,
  button:focus {
    background: var(--color-selected);
  }

  button:focus {
    outline: none;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  button[aria-disabled="true"] {
    background: transparent;
    color: var(--color-text-muted);
    cursor: default;
  }

  .check {
    inline-size: var(--space-4);
    color: var(--color-accent);
  }

  .label {
    flex: 1;
  }

  .label[data-entry="studio.format.style_heading_1"],
  .label[data-entry="studio.format.style_heading_2"] {
    font-family: var(--font-writing);
  }

  .label[data-entry="studio.format.style_heading_1"] {
    font-size: var(--font-size-writing);
  }

  kbd {
    color: var(--color-text-muted);
    font-family: inherit;
    font-size: var(--font-size-label);
  }

  .glyph {
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
  }

  .symbols .entries {
    display: grid;
    grid-template-columns: repeat(var(--symbol-columns), 1fr);
    gap: var(--space-1);
    padding: var(--space-1) var(--space-3) var(--space-2);
  }

  .symbols button {
    justify-content: center;
    padding: 0;
    border: var(--border-width) solid var(--color-line);
  }
</style>

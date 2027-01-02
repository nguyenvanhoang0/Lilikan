<!--
  Danh sách mục của menu nút và menu ngữ cảnh (phiếu P-B07). Focus đi vào từng mục (roving tabindex).
  Bàn phím: ↑↓ Home End di chuyển, chữ cái đầu nhảy tới mục, Enter/Space chọn, Esc đóng, Tab đóng.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { foldVi } from "../../text/fold-vi";
  import type { MenuItem, MenuStart } from "./menu";
  import {
    isComposing,
    isTypeaheadKey,
    nextByInitial,
    stepIndex,
  } from "./keyboard";

  interface Props {
    items: readonly MenuItem[];
    label: string;
    start: MenuStart;
    onselect: (id: string) => void;
    // Đóng không chọn (Esc, Tab).
    onclose: () => void;
  }

  let { items, label, start, onselect, onclose }: Props = $props();

  const uid = $props.id();
  let list = $state<HTMLUListElement>();
  let active = $state(-1);

  // Có mục bật tắt thì mọi mục chừa cột dấu ✓ để chữ thẳng hàng.
  const checkable = $derived(items.some((item) => item.checked !== undefined));

  // Mọi mục đều mờ thì vẫn cho focus đi qua để Esc, Tab đóng được; kích hoạt vẫn bị chặn ở `activate`.
  const allDisabled = $derived(items.every((item) => item.disabled === true));
  const skip = (index: number) =>
    !allDisabled && items[index]?.disabled === true;

  function focusItem(index: number): void {
    active = index;
    void tick().then(() => {
      list?.querySelectorAll<HTMLElement>('[role^="menuitem"]')[index]?.focus();
    });
  }

  $effect(() => {
    // Mở menu là focus vào mục đầu hoặc mục cuối không bị bỏ qua.
    const from = start === "first" ? -1 : items.length;
    focusItem(
      stepIndex(
        items.length,
        from,
        start === "first" ? "ArrowDown" : "ArrowUp",
        skip,
      ),
    );
  });

  function activate(item: MenuItem): void {
    if (item.disabled) return;
    onselect(item.id);
  }

  // `index` là mục nhận sự kiện, tức mục đang có focus thật; không dùng `active`
  // vì chuột có thể đưa focus tới mục khác (kể cả mục bị tắt) mà không qua focusItem (hồi quy B07-1).
  function onKeydown(event: KeyboardEvent, index: number): void {
    if (isComposing(event)) return;
    active = index;
    const key = event.key;
    if (key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      onclose();
    } else if (key === "Tab") {
      onclose();
    } else if (["ArrowDown", "ArrowUp", "Home", "End"].includes(key)) {
      event.preventDefault();
      focusItem(stepIndex(items.length, active, key, skip));
    } else if (key === "Enter" || key === " ") {
      event.preventDefault();
      const item = items[index];
      if (item) activate(item);
    } else if (isTypeaheadKey(event)) {
      event.preventDefault();
      focusItem(
        nextByInitial(
          items.map((item) => foldVi(item.label)),
          active,
          foldVi(event.key),
          skip,
        ),
      );
    }
  }
</script>

<ul bind:this={list} role="menu" aria-label={label} tabindex="-1">
  {#each items as item, index (item.id)}
    {#if item.separatorBefore && index > 0}
      <li role="separator" class="separator"></li>
    {/if}
    {#if item.heading}
      <li role="presentation" class="heading">{item.heading}</li>
    {/if}
    <!-- Mọi vai đều là mục menu nhận focus (roving tabindex). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <li
      role={item.checked === undefined
        ? "menuitem"
        : item.radio
          ? "menuitemradio"
          : "menuitemcheckbox"}
      aria-checked={item.checked}
      tabindex={index === active ? 0 : -1}
      data-overlay-active={index === active ? "" : undefined}
      aria-disabled={item.disabled ? "true" : undefined}
      aria-describedby={item.detail ? `${uid}-detail-${index}` : undefined}
      class:danger={item.danger}
      onclick={() => activate(item)}
      onkeydown={(event) => onKeydown(event, index)}
      onfocus={() => (active = index)}
      onpointermove={() => {
        if (!item.disabled && index !== active) focusItem(index);
      }}
    >
      {#if checkable}
        <span class="check" aria-hidden="true">{item.checked ? "✓" : ""}</span>
      {/if}
      <span class="label">
        {item.label}
        {#if item.detail}
          <!-- Ẩn khỏi tên mục; `aria-describedby` vẫn đọc được phần tử ẩn. -->
          <span id={`${uid}-detail-${index}`} class="detail" aria-hidden="true">
            {item.detail}
          </span>
        {/if}
      </span>
      {#if item.shortcut}
        <kbd>{item.shortcut}</kbd>
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    outline: none;
  }

  li[role^="menuitem"] {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-control);
    cursor: pointer;
    white-space: nowrap;
  }

  li[role^="menuitem"]:focus {
    outline: none;
    background: var(--color-selected);
  }

  li[role^="menuitem"]:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  li[aria-disabled="true"] {
    color: var(--color-text-muted);
    cursor: default;
  }

  .danger {
    color: var(--color-error);
  }

  .check {
    inline-size: var(--space-4);
    color: var(--color-accent);
  }

  .heading {
    margin-top: var(--space-1);
    padding: var(--space-2) var(--space-2) var(--space-1);
    border-top: var(--border-width) solid var(--color-line);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  .heading:first-child {
    margin-top: 0;
    border-top: 0;
  }

  .label {
    flex: 1;
  }

  .detail {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  kbd {
    color: var(--color-text-muted);
    font-family: inherit;
    font-size: var(--font-size-label);
  }

  .separator {
    height: var(--border-width);
    margin: var(--space-1) 0;
    background: var(--color-line);
  }
</style>

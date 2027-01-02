<!--
  Dropdown chọn một, mẫu P6 "Nhãn: giá trị ▾" của A12 (phiếu P-B07).
  Dùng cho mọi nhóm chọn một từ 4 lựa chọn trở lên (quy tắc 01/12). Trên 7 lựa chọn có ô lọc ở đầu (A11 §3).
  Bàn phím: ↑↓ Home End di chuyển, Enter/Space chọn và đóng, chữ cái đầu nhảy tới mục, Esc đóng không đổi giá trị.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Floating from "./Floating.svelte";
  import { FILTER_MIN_OPTIONS, type ChoiceOption } from "./choice";
  import {
    isComposing,
    isTypeaheadKey,
    nextByInitial,
    stepIndex,
  } from "./keyboard";

  interface Props {
    // Nhãn của lựa chọn, đã qua t(), ví dụ "Chủ đề".
    label: string;
    options: readonly ChoiceOption[];
    value: string;
    onchange?: (value: string) => void;
    disabled?: boolean;
    // `field`: nhãn nằm ngoài nút, nút chỉ hiện giá trị và mang viền điều khiển (B5 «Trong», phiếu P-E13).
    variant?: "labelled" | "field";
    // Nơi gọi giữ giá trị: chọn xong chỉ báo ra ngoài, nút vẫn hiện `value` nhận vào. Dùng khi lượt ghi có thể bị
    // từ chối và ô phải trở lại giá trị cũ (phiếu P-F45).
    controlled?: boolean;
  }

  let {
    label,
    options,
    value = $bindable(),
    onchange,
    disabled = false,
    variant = "labelled",
    controlled = false,
  }: Props = $props();

  const id = $props.id();
  const listId = `${id}-list`;

  let trigger = $state<HTMLButtonElement>();
  let filterInput = $state<HTMLInputElement>();
  let open = $state(false);
  let query = $state("");
  let active = $state(-1);

  const filterable = $derived(options.length >= FILTER_MIN_OPTIONS);
  const selected = $derived(options.find((option) => option.value === value));
  // Lọc và nhảy chữ đầu không phân biệt hoa thường, không phân biệt dấu: so trên chữ đã qua `foldVi`
  // (bo_dau.py v1; phiếu P-B09). Gõ `chuong` khớp `Chương`, `d` khớp `Đoạn`.
  const foldedLabels = $derived(options.map((option) => foldVi(option.label)));
  const visible = $derived.by(() => {
    const needle = foldVi(query.trim());
    if (!needle) return options;
    return options.filter((_, index) =>
      (foldedLabels[index] ?? "").includes(needle),
    );
  });
  const activeOption = $derived(visible[active]);

  function optionId(index: number): string {
    return `${id}-option-${index}`;
  }

  async function show(): Promise<void> {
    if (disabled || open) return;
    query = "";
    active = Math.max(
      0,
      options.findIndex((option) => option.value === value),
    );
    open = true;
    await tick();
    filterInput?.focus();
    scrollActive();
  }

  // Đóng và trả focus về nút mở; giá trị chỉ đổi qua `choose`.
  function close(): void {
    if (!open) return;
    open = false;
    trigger?.focus();
  }

  function choose(option: ChoiceOption | undefined): void {
    if (!option) return;
    if (option.value !== value) {
      if (!controlled) value = option.value;
      onchange?.(option.value);
    }
    close();
  }

  function scrollActive(): void {
    void tick().then(() => {
      trigger?.ownerDocument
        .getElementById(optionId(active))
        ?.scrollIntoView({ block: "nearest" });
    });
  }

  function moveTo(index: number): void {
    active = index;
    scrollActive();
  }

  function onListKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    const key = event.key;
    if (key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
    } else if (["ArrowDown", "ArrowUp", "Home", "End"].includes(key)) {
      // Trong ô lọc, Home/End giữ nghĩa di chuyển con trỏ chữ.
      if (filterable && (key === "Home" || key === "End")) return;
      event.preventDefault();
      moveTo(stepIndex(visible.length, active, key));
    } else if (key === "Enter" || (key === " " && !filterable)) {
      event.preventDefault();
      choose(activeOption);
    } else if (key === "Tab") {
      close();
    } else if (!filterable && isTypeaheadKey(event)) {
      event.preventDefault();
      moveTo(
        nextByInitial(
          visible.map((option) => foldVi(option.label)),
          active,
          foldVi(event.key),
        ),
      );
    }
  }

  function onTriggerKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (open) {
      onListKeydown(event);
      return;
    }
    const key = event.key;
    if (["ArrowDown", "ArrowUp", "Enter", " "].includes(key)) {
      event.preventDefault();
      void show();
    } else if (isTypeaheadKey(event) && !filterable) {
      // Gõ chữ khi đang đóng: mở và nhảy tới mục đầu khớp.
      event.preventDefault();
      void show().then(() =>
        moveTo(nextByInitial(foldedLabels, active, foldVi(event.key))),
      );
    }
  }

  // Lọc đổi danh sách: mục đang trỏ về mục đầu và được cuộn vào vùng nhìn thấy (bất biến 2 của lớp nổi).
  function onQueryInput(): void {
    active = visible.length > 0 ? 0 : -1;
    scrollActive();
  }
</script>

<button
  bind:this={trigger}
  type="button"
  class="trigger"
  class:field={variant === "field"}
  role="combobox"
  aria-label={label}
  aria-haspopup="listbox"
  aria-expanded={open}
  aria-controls={listId}
  aria-activedescendant={open && !filterable && activeOption
    ? optionId(active)
    : undefined}
  {disabled}
  onclick={() => (open ? close() : void show())}
  onkeydown={onTriggerKeydown}
>
  {#if variant === "labelled"}
    <span class="label">{t("ui.overlay.dropdown.label", { label })}</span>
  {/if}
  <span class="value">
    {selected ? selected.label : t("ui.overlay.dropdown.none")}
  </span>
  <span class="chevron" aria-hidden="true"></span>
</button>

<Floating
  {open}
  anchor={trigger}
  matchAnchorWidth
  capped
  returnFocus={trigger}
  onDismiss={() => (open = false)}
>
  {#if filterable}
    <input
      bind:this={filterInput}
      bind:value={query}
      class="filter"
      type="text"
      role="combobox"
      aria-label={t("ui.overlay.dropdown.filter", { label })}
      placeholder={t("ui.overlay.dropdown.filter_placeholder")}
      aria-expanded="true"
      aria-controls={listId}
      aria-autocomplete="list"
      aria-activedescendant={activeOption ? optionId(active) : undefined}
      oninput={onQueryInput}
      onkeydown={onListKeydown}
    />
  {/if}
  <ul id={listId} role="listbox" aria-label={label} tabindex="-1">
    {#each visible as option, index (option.value)}
      <!-- Focus ở nút mở hoặc ô lọc (aria-activedescendant); mục chỉ nhận chuột. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li
        id={optionId(index)}
        role="option"
        aria-selected={option.value === value}
        class:active={index === active}
        class:indented={option.indented}
        data-overlay-active={index === active ? "" : undefined}
        onclick={() => choose(option)}
        onpointermove={() => (active = index)}
      >
        <span class="check" aria-hidden="true"></span>
        <span class="text">
          <span title={option.label}>{option.label}</span>
          {#if option.description}
            <span class="description">{option.description}</span>
          {/if}
        </span>
      </li>
    {:else}
      <li class="empty" role="presentation">
        {t("ui.overlay.dropdown.no_match")}
      </li>
    {/each}
  </ul>
</Floating>

<style>
  .trigger {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    max-width: 100%;
    height: var(--control-height);
    padding: 0 var(--space-3);
    background: var(--color-paper);
    color: var(--color-text);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  .label + .value {
    min-width: min(50%, max-content);
    flex-shrink: 0;
    max-width: 70%;
  }

  .field {
    border-color: var(--color-control-line);
  }

  .field .value {
    font-weight: var(--font-weight-regular);
  }

  .trigger:hover:not(:disabled) {
    background: var(--color-selected);
  }

  .trigger[aria-expanded="true"] {
    border-color: var(--color-accent);
  }

  .trigger:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .trigger:disabled {
    color: var(--color-text-muted);
    border-color: var(--color-line);
    cursor: default;
  }

  .label {
    min-width: 0;
    flex: 0 1 auto;
    overflow: hidden;
    color: var(--color-text-muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Giá trị đang chọn luôn thấy: nhãn dài co trước, giá trị giữ ít nhất nửa ô. */
  .value {
    flex: 0 1 auto;
    max-width: 100%;
    overflow: hidden;
    font-weight: var(--font-weight-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Mũi tên ▾ vẽ bằng viền để không thành chữ hiện cho tác giả. */
  .chevron {
    flex: none;
    width: var(--space-1);
    height: var(--space-1);
    margin: 0 var(--space-1) var(--space-1);
    border-right: var(--focus-ring-width) solid currentColor;
    border-bottom: var(--focus-ring-width) solid currentColor;
    transform: rotate(45deg);
  }

  .filter {
    box-sizing: border-box;
    width: 100%;
    height: var(--control-height);
    margin-bottom: var(--space-1);
    padding: 0 var(--space-2);
    background: var(--color-bg);
    color: var(--color-text);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    font: inherit;
  }

  .filter::placeholder {
    color: var(--color-text-muted);
    opacity: 1;
  }

  .filter:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    outline: none;
  }

  li[role="option"] {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  li.active {
    background: var(--color-selected);
  }

  .check {
    flex: none;
    width: var(--space-1);
    height: var(--space-2);
    margin: var(--space-1) var(--space-1) 0;
    border-right: var(--focus-ring-width) solid transparent;
    border-bottom: var(--focus-ring-width) solid transparent;
    transform: rotate(45deg);
  }

  li[aria-selected="true"] {
    font-weight: var(--font-weight-strong);
  }

  li[aria-selected="true"] .check {
    border-color: var(--color-accent);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .text > span:first-child {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .indented .text {
    padding-inline-start: var(--space-4);
  }

  .description {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    font-weight: var(--font-weight-regular);
  }

  .empty {
    padding: var(--space-2);
    color: var(--color-text-muted);
  }

  @media (forced-colors: active) {
    li[role="option"]:not([aria-selected="true"]) .check {
      visibility: hidden;
    }

    li.active {
      outline: var(--focus-ring-width) solid Highlight;
      outline-offset: calc(-1 * var(--focus-ring-width));
    }
  }
</style>

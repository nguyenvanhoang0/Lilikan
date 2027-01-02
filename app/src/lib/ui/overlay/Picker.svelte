<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Floating from "./Floating.svelte";
  import type { PickerGroup, PickerOption } from "./choice";
  import { isComposing, stepIndex } from "./keyboard";

  interface SharedProps {
    label: string;
    unit: string;
    groups: readonly PickerGroup[];
    disabled?: boolean;
    open?: boolean;
    compact?: boolean;
    searchable?: boolean;
    // Chữ thay cho danh sách tên khi mọi lựa chọn đang được chọn, đã qua t() (phiếu P-E13).
    allLabel?: string;
    // `mark`: mục đang chọn chỉ có dấu ✓, không có dải nền (B5, phiếu P-E13).
    selectedStyle?: "fill" | "mark";
  }

  type Props = SharedProps &
    (
      | { multiple?: false; value: string; onchange?: (value: string) => void }
      | {
          multiple: true;
          value: string[];
          onchange?: (value: string[]) => void;
        }
    );

  let {
    label,
    unit,
    groups,
    disabled = false,
    open = $bindable(false),
    compact = false,
    searchable = true,
    allLabel,
    selectedStyle = "fill",
    value = $bindable(),
    ...mode
  }: Props = $props();

  const id = $props.id();
  const panelId = `${id}-panel`;
  const collator = new Intl.Collator("vi");

  let trigger = $state<HTMLButtonElement>();
  let search = $state<HTMLInputElement>();
  let query = $state("");
  let active = $state<string>();

  $effect(() => {
    if (disabled) {
      open = false;
    } else if (open) {
      query = "";
      active = undefined;
      void tick().then(() => {
        if (open) focusEntry();
      });
    }
  });

  // Số đếm hiển thị bắt đầu bằng số nguyên, có thể có dấu phân nhóm hàng nghìn tiếng Việt.
  function numericCount(count: string | undefined): number {
    const prefix = count
      ?.trimStart()
      .match(/^(?:\d{1,3}(?:\.\d{3})+|\d+)/)?.[0];
    return prefix ? Number(prefix.replaceAll(".", "")) : 0;
  }

  const indexed = $derived(
    groups.map(({ title, options }, index) => ({
      index,
      title,
      options: options
        .map((option) => ({
          option,
          count: numericCount(option.count),
          foldedLabel: foldVi(option.label),
        }))
        .sort(
          (a, b) =>
            b.count - a.count ||
            collator.compare(a.option.label, b.option.label),
        ),
    })),
  );

  const visible = $derived.by(() => {
    const needle = foldVi(query.trim());
    return indexed
      .map(({ index, title, options }) => ({
        index,
        title,
        options: options.filter(({ foldedLabel }) =>
          foldedLabel.includes(needle),
        ),
      }))
      .filter(({ options }) => options.length > 0);
  });

  const optionLabels = $derived(
    new Map(
      groups.flatMap(({ options }) =>
        options.map((option) => [option.value, option.label]),
      ),
    ),
  );
  const selected = $derived(
    new Set(typeof value === "string" ? (value ? [value] : []) : value),
  );
  const summary = $derived.by(() => {
    const names = Array.from(selected, (key) => optionLabels.get(key)).filter(
      (name) => name !== undefined,
    );
    if (!names.length && compact) return t("ui.overlay.picker.none");
    if (allLabel && names.length && names.length === optionLabels.size)
      return allLabel;
    if (!names.length)
      return t(
        mode.multiple
          ? "ui.overlay.picker.empty_multiple"
          : "ui.overlay.picker.empty_single",
        { unit },
      );

    const firstNames = names.slice(0, 2).join(", ");
    return names.length > 2
      ? t("ui.overlay.picker.more", {
          names: firstNames,
          count: names.length - 2,
        })
      : firstNames;
  });

  function focusEntry(): void {
    const first = trigger?.ownerDocument
      .getElementById(panelId)
      ?.querySelector<HTMLButtonElement>("[data-picker-option]");
    (search ?? first)?.focus();
  }

  function show(): void {
    if (!disabled) open = true;
  }

  function close(): void {
    open = false;
    trigger?.focus();
  }

  function changeMultiple(next: string[]): void {
    if (!mode.multiple) return;
    value = next;
    mode.onchange?.(next);
  }

  function choose(option: PickerOption): void {
    if (mode.multiple) {
      const next = Array.from(selected);
      const index = next.indexOf(option.value);
      if (index >= 0) next.splice(index, 1);
      else next.push(option.value);
      changeMultiple(next);
    } else {
      if (value !== option.value) {
        value = option.value;
        mode.onchange?.(option.value);
      }
      close();
    }
  }

  function onTriggerKeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (open && event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
    } else if (["ArrowUp", "ArrowDown"].includes(event.key)) {
      event.preventDefault();
      if (open) focusEntry();
      else show();
    }
  }

  function onPanelKeydown(
    event: KeyboardEvent & { currentTarget: HTMLDivElement },
  ): void {
    const { key, target, currentTarget } = event;
    if (isComposing(event)) return;

    if (key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
      return;
    }

    const rows = Array.from(
      currentTarget.querySelectorAll<HTMLButtonElement>("[data-picker-option]"),
    );
    const index = rows.findIndex((row) => row === target);
    if (target === search) {
      if (key === "ArrowDown") {
        event.preventDefault();
        rows[0]?.focus();
      } else if (key === "Enter") {
        event.preventDefault();
        rows[0]?.click();
      }
      return;
    }

    if (index < 0 || !["ArrowUp", "ArrowDown", "Home", "End"].includes(key))
      return;
    event.preventDefault();
    if (key === "ArrowUp" && index === 0 && search) search.focus();
    else rows[stepIndex(rows.length, index, key)]?.focus();
  }

  function onFocusOut(
    event: FocusEvent & { currentTarget: HTMLDivElement },
  ): void {
    const next = event.relatedTarget;
    // Nút mở và menu cùng giữ tiêu điểm, kể cả khi nút nhận focus trước click.
    if (!(next instanceof Node) || !event.currentTarget.contains(next))
      open = false;
  }
</script>

<div class="picker" class:compact onfocusout={onFocusOut}>
  <button
    bind:this={trigger}
    class="trigger"
    type="button"
    aria-label={t("ui.overlay.picker.trigger", { label, summary })}
    aria-haspopup="dialog"
    aria-expanded={open}
    aria-controls={panelId}
    {disabled}
    onclick={() => (open ? close() : show())}
    onkeydown={onTriggerKeydown}
  >
    <span class="label">
      {compact ? label : t("ui.overlay.dropdown.label", { label })}
    </span>
    <span class="value">{summary}</span>
    {#if !compact}<span class="chevron" aria-hidden="true"></span>{/if}
  </button>

  <Floating
    {open}
    anchor={trigger}
    returnFocus={trigger}
    trackSize
    onDismiss={() => (open = false)}
    id={panelId}
    data-picker-panel
    role="dialog"
    aria-label={label}
    onkeydown={onPanelKeydown}
  >
    {#if searchable}
      <input
        bind:this={search}
        bind:value={query}
        class="filter"
        type="search"
        aria-label={t("ui.overlay.picker.filter")}
        placeholder={t("ui.overlay.picker.filter_placeholder")}
        onfocus={() => (active = undefined)}
      />
    {/if}

    {#each visible as group (group.index)}
      {#if !compact}<p class="group-title">
          {t("ui.overlay.picker.group", {
            title: group.title,
            count: group.options.length,
          })}
        </p>{/if}
      <div
        class="options"
        role={compact ? "group" : "listbox"}
        aria-label={group.title}
        aria-multiselectable={compact ? undefined : !!mode.multiple}
      >
        {#each group.options as { option } (option.value)}
          {@const checked = selected.has(option.value)}
          <button
            class="row"
            class:plain={selectedStyle === "mark"}
            type="button"
            role={compact ? "checkbox" : "option"}
            aria-selected={compact ? undefined : checked}
            aria-checked={compact ? checked : undefined}
            tabindex={compact ? 0 : -1}
            data-picker-option
            data-overlay-active={active === option.value ? "" : undefined}
            onfocus={() => (active = option.value)}
            onclick={() => choose(option)}
          >
            <span class="mark" class:radio={!mode.multiple} aria-hidden="true">
              {checked ? "✓" : ""}
            </span>
            {#if option.swatch}
              <span
                class="swatch"
                style:background-color={`var(${option.swatch})`}
                aria-hidden="true"
              ></span>
            {/if}
            <span class="text">
              <span class="name">{option.label}</span>
              {#if option.description}
                <span class="description">{option.description}</span>
              {/if}
            </span>
            {#if option.count}
              <span class="count">{option.count}</span>
            {/if}
          </button>
        {/each}
      </div>
    {:else}
      <p class="empty" role="status">
        {t("ui.overlay.picker.no_match", { query })}
      </p>
    {/each}

    {#if mode.multiple && !compact}
      <div class="footer">
        <span role="status">
          {selected.size
            ? t("ui.overlay.picker.selected", { count: selected.size })
            : t("ui.overlay.picker.none")}
        </span>
        <span class="spacer" aria-hidden="true"></span>
        <!-- tabindex báo cho lớp nổi giữ hành vi focus của nút khi bấm chuột. -->
        <button
          class="clear"
          type="button"
          tabindex="0"
          onclick={() => selected.size && changeMultiple([])}
        >
          {t("ui.overlay.picker.clear")}
        </button>
      </div>
    {/if}
  </Floating>
</div>

<style>
  .picker {
    /* A8 N12: 320, 340 và 380 px theo thang khoảng cách. */
    --picker-trigger-max-width: calc(10 * var(--space-6));
    --picker-menu-width: calc(
      4 * var(--space-8) + var(--space-7) + var(--space-1)
    );
    --floating-height-limit: calc(
      5 * var(--space-8) + var(--space-4) + var(--space-1)
    );
    --picker-menu-padding: calc(var(--space-1) + var(--focus-ring-width));
    display: inline-flex;
    max-width: 100%;
  }

  .trigger {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    max-width: min(100%, var(--picker-trigger-max-width));
    height: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  .compact {
    min-inline-size: 0;
  }

  .compact .trigger {
    min-inline-size: 0;
    block-size: calc(var(--control-height) - var(--border-width) * 2);
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
  }

  .compact .label {
    max-width: none;
    color: var(--color-text);
    font-weight: var(--font-weight-strong);
  }

  .compact .value {
    color: var(--color-text-muted);
    font-weight: var(--font-weight-regular);
  }

  .trigger:hover:not(:disabled) {
    background: var(--color-selected);
  }

  .trigger[aria-expanded="true"] {
    border-color: var(--color-accent);
  }

  .trigger:disabled {
    border-color: var(--color-line);
    color: var(--color-text-muted);
    cursor: default;
  }

  .trigger:focus-visible,
  .filter:focus-visible,
  .row:focus-visible,
  .clear:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .label,
  .value {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .label {
    flex-shrink: 0;
    max-width: 100%;
    color: var(--color-text-muted);
  }

  .value {
    min-width: 0;
    font-weight: var(--font-weight-strong);
  }

  .chevron {
    flex: none;
    width: var(--space-1);
    height: var(--space-1);
    margin-bottom: var(--space-1);
    border-right: var(--focus-ring-width) solid currentColor;
    border-bottom: var(--focus-ring-width) solid currentColor;
    transform: rotate(45deg);
  }

  .picker :global([data-picker-panel]:popover-open) {
    display: flex;
    flex-direction: column;
    gap: var(--border-width);
    min-width: 0;
    width: var(--picker-menu-width);
    padding: var(--picker-menu-padding);
    /* Chỉ menu của Picker mang viền điều khiển; `Floating` giữ viền chung cho các menu khác. */
    border-color: var(--color-control-line);
  }

  .filter {
    flex: none;
    min-width: 0;
    height: calc(var(--control-height) - var(--focus-ring-width));
    margin: var(--focus-ring-width) var(--focus-ring-width)
      var(--picker-menu-padding);
    padding: 0 calc(var(--space-2) + var(--focus-ring-width));
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
  }

  .filter::placeholder {
    color: var(--color-text-muted);
  }

  .group-title {
    margin: var(--picker-menu-padding) var(--picker-menu-padding)
      var(--focus-ring-width);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
    text-transform: uppercase;
    overflow-wrap: anywhere;
  }

  .options {
    display: flex;
    flex-direction: column;
    gap: var(--border-width);
  }

  .row {
    display: flex;
    align-items: center;
    gap: calc(var(--space-2) + var(--focus-ring-width));
    width: 100%;
    min-height: calc(var(--control-height) + var(--space-1));
    padding: calc(var(--space-1) + var(--border-width)) var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .row:hover,
  .row:not(.plain)[aria-selected="true"],
  .row:not(.plain)[aria-checked="true"] {
    background: var(--color-selected);
  }

  .mark {
    box-sizing: border-box;
    display: grid;
    flex: none;
    place-items: center;
    width: calc(var(--space-4) + var(--focus-ring-width));
    height: calc(var(--space-4) + var(--focus-ring-width));
    border: var(--selected-ring-width) solid var(--color-control-line);
    border-radius: calc(var(--space-1) + var(--border-width));
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: 1;
  }

  .mark.radio {
    border-radius: 50%;
  }

  .row[aria-selected="true"] .mark,
  .row[aria-checked="true"] .mark {
    border-color: var(--color-accent);
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .swatch {
    flex: none;
    width: calc(var(--space-2) + var(--border-width));
    height: calc(var(--space-2) + var(--border-width));
    border-radius: 50%;
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .name {
    font-weight: var(--font-weight-strong);
  }

  .description,
  .count,
  .empty,
  .footer {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .count {
    max-width: 45%;
    overflow-wrap: anywhere;
    text-align: end;
  }

  .empty {
    margin: var(--picker-menu-padding)
      calc(var(--space-2) + var(--focus-ring-width));
    overflow-wrap: anywhere;
  }

  .footer {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-1);
    padding: var(--picker-menu-padding) var(--space-1) var(--focus-ring-width);
    border-top: var(--border-width) solid var(--color-line);
  }

  .spacer {
    flex: 1;
  }

  .clear {
    padding: var(--space-1) var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    cursor: pointer;
  }

  .clear:hover {
    background: var(--color-selected);
  }

  @media (forced-colors: active) {
    .swatch {
      border: var(--border-width) solid currentColor;
    }
  }
</style>

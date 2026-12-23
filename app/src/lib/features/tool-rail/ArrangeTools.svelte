<!--
  «Sắp xếp và ẩn»: nút cố định ở cuối ray, mở lớp nổi trên bảng đang mở (phiếu P-B64; hàng theo A0
  «Thứ tự trên ray»). Lớp nổi không chặn trang: Esc, bấm ra ngoài hoặc Tab ra khỏi lớp thì đóng.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureView } from "../../shell/registry";
  import Button from "../../ui/basic/Button.svelte";
  import Floating from "../../ui/overlay/Floating.svelte";
  import { isComposing, tabbables } from "../../ui/overlay/keyboard";
  import {
    arrangeTools,
    DEFAULT_ARRANGEMENT,
    moveTool,
    setToolHidden,
    type Arrangement,
  } from "./rail";
  import RailButton from "./RailButton.svelte";
  import ToolIcon from "./ToolIcon.svelte";

  interface Props {
    tools: readonly FeatureView[];
    arrangement: Arrangement;
    openId: string | undefined;
    // Đóng bảng đang mở vì nút của nó vừa bị ẩn.
    onclosetool: () => void;
  }

  let {
    tools,
    arrangement = $bindable(),
    openId,
    onclosetool,
  }: Props = $props();

  const id = $props.id();
  let trigger = $state<HTMLButtonElement>();
  let layer = $state<HTMLElement>();
  let open = $state(false);
  const rows = $derived(arrangeTools(tools, arrangement));

  async function show(): Promise<void> {
    open = true;
    await tick();
    if (layer) tabbables(layer)[0]?.focus();
  }

  function close(): void {
    open = false;
    trigger?.focus();
  }

  // Hàng đổi chỗ làm nút vừa bấm rời cây rồi vào lại, nên phải đặt lại focus.
  async function move(
    event: MouseEvent,
    toolId: string,
    step: -1 | 1,
  ): Promise<void> {
    const button = event.currentTarget;
    arrangement = moveTool(tools, arrangement, toolId, step);
    await tick();
    if (button instanceof HTMLElement) button.focus();
  }

  function setHidden(toolId: string, hidden: boolean): void {
    // Đọc trước khi đổi thứ tự: nút vừa ẩn thì `openId` hết giá trị ngay.
    const closes = hidden && toolId === openId;
    arrangement = setToolHidden(arrangement, toolId, hidden);
    if (closes) {
      onclosetool();
      close();
    }
  }

  // Nút cuối của lớp có thể là chỗ cuối của trang: Tab khi đó rời trang, `focusout` không có đích để nhận ra.
  // Trả focus về nút mở trước, để Tab đi tiếp từ đó như khi lớp không có mặt.
  function closeOnTabOut(event: KeyboardEvent): void {
    if (event.shiftKey) {
      if (event.target === trigger) open = false;
    } else if (layer && event.target === tabbables(layer).at(-1)) close();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (!open || isComposing(event)) return;
    if (event.key === "Tab") return closeOnTabOut(event);
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    close();
  }

  function onFocusOut(event: FocusEvent): void {
    const target = event.relatedTarget;
    if (!(target instanceof Node)) return;
    if (!layer?.contains(target) && target !== trigger) open = false;
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (Khung chỉ nghe Esc và focus của nút, lớp nổi bên trong.) -->
<div class="arrange" onkeydown={onKeydown} onfocusout={onFocusOut}>
  <RailButton
    bind:element={trigger}
    label={t("tool_rail.arrange.title")}
    shortLabel={t("tool_rail.arrange.short")}
    iconPath="M8 4v16M8 4 5 7M8 4l3 3M16 20V4M16 20l-3-3M16 20l3-3"
    aria-haspopup="dialog"
    aria-expanded={open}
    aria-controls={`${id}-layer`}
    onclick={() => (open ? close() : void show())}
  />
  <Floating
    {open}
    anchor={trigger}
    returnFocus={trigger}
    id={`${id}-layer`}
    role="dialog"
    aria-labelledby={`${id}-title`}
    onDismiss={() => (open = false)}
  >
    {#if open}
      <div class="layer" bind:this={layer}>
        <h3 id={`${id}-title`}>{t("tool_rail.arrange.title")}</h3>
        <ul>
          {#each rows as tool, index (tool.id)}
            {@const name = t(tool.titleKey)}
            {@const shown = !arrangement.hidden.includes(tool.id)}
            <li data-tool={tool.id}>
              <span class="name">
                <ToolIcon path={tool.iconPath} />
                <span>{name}</span>
              </span>
              <!-- `aria-disabled` thay `disabled`: hàng lên tới đầu thì focus vẫn ở nút vừa bấm. -->
              <button
                type="button"
                class="step"
                aria-label={t("tool_rail.arrange.up", { name })}
                aria-disabled={index === 0}
                onclick={(event) => move(event, tool.id, -1)}
              >
                ↑
              </button>
              <button
                type="button"
                class="step"
                aria-label={t("tool_rail.arrange.down", { name })}
                aria-disabled={index === rows.length - 1}
                onclick={(event) => move(event, tool.id, 1)}
              >
                ↓
              </button>
              <input
                type="checkbox"
                aria-label={t("tool_rail.arrange.show", { name })}
                title={t("tool_rail.arrange.show", { name })}
                checked={shown}
                onchange={() => setHidden(tool.id, shown)}
              />
            </li>
          {/each}
        </ul>
        <Button
          label={t("tool_rail.arrange.reset")}
          onclick={() => (arrangement = DEFAULT_ARRANGEMENT)}
        />
      </div>
    {/if}
  </Floating>
</div>

<style>
  .arrange {
    flex: none;
  }

  .layer {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3) var(--space-3);
  }

  h3 {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  ul {
    align-self: stretch;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-block-size: calc(var(--control-height) + var(--space-2));
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .name {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-2);
    padding-inline-end: var(--space-4);
    white-space: nowrap;
  }

  .step {
    inline-size: var(--control-height);
    block-size: var(--control-height);
    padding: 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  .step[aria-disabled="true"] {
    color: var(--color-text-muted);
    cursor: default;
  }

  input {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    margin: 0 var(--space-2);
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .step:focus-visible,
  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--border-width));
  }
</style>

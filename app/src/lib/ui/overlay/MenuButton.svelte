<!--
  Menu nút: nút mở danh sách lệnh neo dưới nút (phiếu P-B07).
  Click, Enter, Space, ↓ mở và focus mục đầu; ↑ mở và focus mục cuối. Chọn, Esc, Tab đều đóng và trả focus về nút.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Floating from "./Floating.svelte";
  import MenuList from "./MenuList.svelte";
  import { iconTip } from "./icon-tip.svelte";
  import type { MenuItem, MenuStart } from "./menu";

  interface Props {
    items: readonly MenuItem[];
    // Tên truy cập của nút và menu, đã qua t(). Nút chỉ có icon thì đây cũng là chú giải khi rê.
    label: string;
    // Chú giải khi nó nói nhiều hơn tên, ví dụ kèm phím tắt; bỏ trống thì là `label`.
    hint?: string;
    onselect: (id: string) => void;
    // `ghost`: nút chữ không viền, không nền (B5 «＋ Thêm điều kiện», phiếu P-E13).
    // `quiet`: nút biểu tượng không viền 34 × 30 px (A0 `.ibtn`, phiếu P-E17).
    variant?: "outlined" | "ghost" | "quiet";
    // Nội dung nút; bỏ trống thì hiện `label`.
    children?: Snippet;
  }

  let {
    items,
    label,
    hint = label,
    onselect,
    variant = "outlined",
    children,
  }: Props = $props();

  const id = $props.id();
  let trigger = $state<HTMLButtonElement>();
  let open = $state(false);
  let start = $state<MenuStart>("first");

  function show(from: MenuStart): void {
    start = from;
    open = true;
  }

  function close(): void {
    open = false;
    trigger?.focus();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (open) return;
    if (["ArrowDown", "Enter", " "].includes(event.key)) {
      event.preventDefault();
      show("first");
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      show("last");
    }
  }
</script>

<button
  bind:this={trigger}
  type="button"
  class="trigger"
  class:ghost={variant === "ghost"}
  class:quiet={variant === "quiet"}
  aria-haspopup="menu"
  aria-expanded={open}
  aria-controls={`${id}-menu`}
  aria-label={children ? label : undefined}
  {@attach children ? iconTip(hint) : undefined}
  onclick={() => (open ? close() : show("first"))}
  onkeydown={onKeydown}
>
  {#if children}{@render children()}{:else}{label}{/if}
</button>

<Floating
  {open}
  anchor={trigger}
  returnFocus={trigger}
  id={`${id}-menu`}
  onDismiss={() => (open = false)}
>
  {#if open}
    <MenuList
      {items}
      {label}
      {start}
      onclose={close}
      onselect={(itemId: string) => {
        close();
        onselect(itemId);
      }}
    />
  {/if}
</Floating>

<style>
  .trigger {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-width: var(--control-height);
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

  .ghost {
    border-color: transparent;
    background: transparent;
  }

  .ghost:hover {
    background: var(--color-selected);
  }

  .quiet {
    position: relative;
    width: calc(var(--control-height) + var(--focus-ring-width));
    height: calc(var(--control-height) - var(--focus-ring-width));
    padding: 0;
    border: 0;
    background: transparent;
  }

  /* Vùng bấm vẫn cao bằng điều khiển thường: nới đều mỗi phía một nửa phần đã bớt. */
  .quiet::after {
    content: "";
    position: absolute;
    inset: calc(var(--focus-ring-width) / -2) 0;
  }

  .trigger:hover:not(:disabled) {
    background: var(--color-selected);
  }

  .trigger[aria-expanded="true"] {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  .trigger:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>

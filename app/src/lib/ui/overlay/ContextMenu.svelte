<!--
  Menu ngữ cảnh của một vùng (phiếu P-B07). He-thiet-ke: lệnh phụ của hàng danh sách nằm trong menu chuột phải.
  Mở bằng chuột phải tại con trỏ, hoặc Shift+F10 / phím Menu tại phần tử đang focus trong vùng.
  Chọn, Esc, Tab đóng và trả focus về phần tử đã có focus trước khi mở.
-->
<script lang="ts">
  import Floating from "./Floating.svelte";
  import MenuList from "./MenuList.svelte";
  import type { MenuItem } from "./menu";
  import { pointBox, type Box } from "./placement";

  interface Props {
    // Vùng nhận chuột phải, ví dụ danh sách Chương.
    target: HTMLElement | undefined;
    items: readonly MenuItem[];
    // Tên truy cập của menu, đã qua t().
    label: string;
    // `origin` là phần tử trong vùng nơi menu được mở (hàng được bấm chuột phải).
    onselect: (id: string, origin: Element) => void;
  }

  let { target, items, label, onselect }: Props = $props();

  let open = $state(false);
  let anchor = $state<Box>();
  let origin: Element | undefined;
  let returnFocus = $state<HTMLElement>();

  function show(at: Box, from: Element): void {
    origin = from;
    const focused = from.ownerDocument.activeElement;
    returnFocus = focused instanceof HTMLElement ? focused : undefined;
    anchor = at;
    open = true;
  }

  function close(): void {
    open = false;
    if (returnFocus?.isConnected) returnFocus.focus();
  }

  $effect(() => {
    const region = target;
    if (!region) return;
    const onContextMenu = (event: MouseEvent) => {
      if (!(event.target instanceof Element)) return;
      event.preventDefault();
      // Bấm chuột phải lên hàng thì hàng đó nhận focus, để đóng menu trả focus về đúng chỗ.
      const focusable = event.target.closest<HTMLElement>(
        "[tabindex], a, button",
      );
      if (focusable && region.contains(focusable)) focusable.focus();
      show(pointBox(event.clientX, event.clientY), event.target);
    };
    const onKeydown = (event: KeyboardEvent) => {
      const keyboardMenu =
        event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey);
      if (!keyboardMenu || !(event.target instanceof HTMLElement)) return;
      event.preventDefault();
      const rect = event.target.getBoundingClientRect();
      show(pointBox(rect.left, rect.top + rect.height), event.target);
    };
    region.addEventListener("contextmenu", onContextMenu);
    region.addEventListener("keydown", onKeydown);
    return () => {
      region.removeEventListener("contextmenu", onContextMenu);
      region.removeEventListener("keydown", onKeydown);
    };
  });
</script>

<Floating {open} {anchor} {returnFocus} onDismiss={() => (open = false)}>
  {#if open}
    <MenuList
      {items}
      {label}
      start="first"
      onclose={close}
      onselect={(id: string) => {
        const from = origin;
        close();
        if (from) onselect(id, from);
      }}
    />
  {/if}
</Floating>

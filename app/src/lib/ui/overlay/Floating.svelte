<!--
  Lớp nổi dùng chung của dropdown và menu (phiếu P-B07).
  Dùng thuộc tính `popover` để nằm ở lớp trên cùng, không bị khung cha cắt hay đè z-index;
  vị trí tính bằng `placeFloating`, tính lại khi cửa sổ đổi cỡ hoặc cuộn.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { placeFloating, type Box, type Placement } from "./placement";

  interface Props extends HTMLAttributes<HTMLDivElement> {
    open: boolean;
    // Phần tử neo, hoặc một khung cố định (menu ngữ cảnh neo tại con trỏ).
    anchor: HTMLElement | Box | undefined;
    // Bấm chuột ngoài lớp nổi và ngoài phần tử neo.
    onDismiss: () => void;
    // Nơi trả focus khi đóng do bấm ra ngoài mà đích bấm không nhận focus (A11 §4; hồi quy B07-4).
    returnFocus: HTMLElement | undefined;
    // Rộng ít nhất bằng phần tử neo (dropdown).
    matchAnchorWidth?: boolean;
    children: Snippet;
  }

  let {
    open,
    anchor,
    onDismiss,
    returnFocus,
    matchAnchorWidth = false,
    children,
    ...rest
  }: Props = $props();

  let element = $state<HTMLDivElement>();
  let side = $state<Placement["side"]>();

  // Khe và lề lấy từ thang khoảng cách của token, không đặt số riêng.
  // Đi qua `ownerDocument` thay vì biến toàn cục `window`, `document` (cấu hình ESLint chưa khai báo chúng).
  function spacing(view: Window, name: string): number {
    const value = view
      .getComputedStyle(view.document.documentElement)
      .getPropertyValue(name)
      .trim();
    return Number.parseFloat(value) || 0;
  }

  function anchorBox(): Box | undefined {
    if (anchor instanceof HTMLElement) return anchor.getBoundingClientRect();
    return anchor;
  }

  // Cuộn của chính lớp nổi (danh sách dài) không đổi vị trí neo. Tính lại lúc đó sẽ bỏ giới hạn
  // chiều cao để đo, làm trình duyệt đặt `scrollTop` về 0 (hồi quy B07-5). Chỉ cuộn khung khác mới tính lại.
  function onScroll(event: Event): void {
    const target = event.target;
    if (target instanceof Node && element?.contains(target)) return;
    update();
  }

  function update(): void {
    const box = anchorBox();
    const view = element?.ownerDocument.defaultView;
    if (!element || !box || !view) return;
    // Đặt kiểu trực tiếp để đo được cỡ tự nhiên ngay, trước khi áp giới hạn của lần đặt mới.
    const style = element.style;
    style.maxHeight = "";
    style.maxWidth = "";
    style.minWidth = matchAnchorWidth
      ? `max(calc(3 * var(--space-8)), ${box.width}px)`
      : "";
    const size = { width: element.offsetWidth, height: element.offsetHeight };
    const placement = placeFloating(
      box,
      size,
      { width: view.innerWidth, height: view.innerHeight },
      { gap: spacing(view, "--space-1"), margin: spacing(view, "--space-2") },
    );
    style.top = `${placement.top}px`;
    style.left = `${placement.left}px`;
    style.maxHeight = `${placement.maxHeight}px`;
    style.maxWidth = `${placement.maxWidth}px`;
    side = placement.side;
  }

  function onPointerDown(event: PointerEvent): void {
    const target = event.target;
    if (!(target instanceof Node)) return;
    if (element?.contains(target)) return;
    if (anchor instanceof HTMLElement && anchor.contains(target)) return;
    onDismiss();
    // Chờ hết lượt bấm: đích nhận focus được thì giữ focus ở đích, còn lại (focus rơi về body
    // vì lớp nổi đã ẩn) thì trả về nơi mở.
    const doc = target.ownerDocument;
    doc?.defaultView?.setTimeout(() => {
      const focused = doc.activeElement;
      if (!focused || focused === doc.body) returnFocus?.focus();
    }, 0);
  }

  // Bấm vào chỗ không nhận focus của lớp nổi (khoảng đệm, mục dropdown) không được lấy focus khỏi
  // nút mở, ô lọc hay mục menu, để Esc và phím mũi tên vẫn tới đúng chỗ (hồi quy B07-4).
  // Phần tử nhận focus được (ô nhập, mục menu có tabindex) vẫn nhận focus như thường.
  function keepFocus(event: MouseEvent): void {
    const target = event.target;
    if (
      target instanceof Element &&
      target.closest(
        "input, textarea, select, [contenteditable='true'], [tabindex]",
      )
    )
      return;
    event.preventDefault();
  }

  $effect(() => {
    const node = element;
    const view = node?.ownerDocument.defaultView;
    if (!open || !node || !view) return;
    node.showPopover();
    update();
    view.addEventListener("resize", update);
    // Cuộn ở bất kỳ khung cha nào cũng làm neo dời chỗ.
    view.addEventListener("scroll", onScroll, true);
    view.addEventListener("pointerdown", onPointerDown, true);
    node.addEventListener("mousedown", keepFocus);
    return () => {
      node.removeEventListener("mousedown", keepFocus);
      view.removeEventListener("resize", update);
      view.removeEventListener("scroll", onScroll, true);
      view.removeEventListener("pointerdown", onPointerDown, true);
      if (node.matches(":popover-open")) node.hidePopover();
    };
  });
</script>

<div
  {...rest}
  bind:this={element}
  popover="manual"
  class="floating"
  data-side={side}
>
  {@render children()}
</div>

<style>
  .floating {
    position: fixed;
    inset: auto;
    box-sizing: border-box;
    margin: 0;
    /* A11 §1: menu đổ xuống rộng 220–280 px; lấy mức dưới theo thang khoảng cách (3 × 72 px). */
    min-width: calc(3 * var(--space-8));
    padding: var(--space-1);
    overflow: auto;
    background: var(--color-paper);
    color: var(--color-text);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    box-shadow: var(--shadow-overlay);
    font-family: var(--font-ui);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }
</style>

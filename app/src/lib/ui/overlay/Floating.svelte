<!--
  Lớp nổi dùng chung của dropdown và menu (phiếu P-B07).
  Dùng thuộc tính `popover` để nằm ở lớp trên cùng, không bị khung cha cắt hay đè z-index;
  vị trí tính bằng `placeFloating`, tính lại khi cửa sổ đổi cỡ hoặc cuộn.
-->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import {
    placeFloating,
    type Box,
    type Placement,
    type PlacementOptions,
  } from "./placement";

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
    // Rộng tối đa 420 px và không quá hộp đang chứa neo, tên dài hơn thì nơi dùng tự cắt; cao tối đa 340 px, phần dư
    // cuộn bên trong (phiếu P-F42).
    capped?: boolean;
    // Rộng vừa đủ nội dung, bỏ bề rộng tối thiểu của menu (thanh nổi chỉ có vài nút).
    autoWidth?: boolean;
    // Bộ chọn thay đổi chiều cao khi lọc, cần đặt lại vị trí cạnh neo.
    trackSize?: boolean;
    // Có thì ưu tiên đặt trên neo, không vượt lên khỏi mép nó trả về (px trong cửa sổ).
    aboveFrom?: () => number;
    // Neo dời chỗ mà không cuộn hay đổi cỡ: đổi giá trị này để đặt lại vị trí.
    anchorRun?: number;
    children: Snippet;
  }

  let {
    open,
    anchor,
    onDismiss,
    returnFocus,
    matchAnchorWidth = false,
    capped = false,
    autoWidth = false,
    trackSize = false,
    aboveFrom,
    anchorRun = 0,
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

  // Neo nằm trong hộp thì danh sách canh theo nội dung của hộp, không thò ra ngoài (phiếu P-F42, hàng 6c).
  function dialogEdges(
    view: Window,
    box: Box,
  ): PlacementOptions["within"] | undefined {
    const dialog =
      anchor instanceof HTMLElement ? anchor.closest("dialog") : null;
    if (!dialog) return undefined;
    const edges = dialog.getBoundingClientRect();
    // Lề của `Dialog`. Hộp có lề hẹp hơn thì lấy theo chính neo.
    const padding = spacing(view, "--space-5") + dialog.clientLeft;
    return {
      left: Math.min(edges.left + padding, box.left),
      right: Math.max(edges.right - padding, box.left + box.width),
    };
  }

  // Cuộn của chính lớp nổi (danh sách dài) do người dùng làm và không dời neo, nên không đặt lại vị trí.
  // Chỉ cuộn khung khác mới tính lại.
  function onScroll(event: Event): void {
    const target = event.target;
    if (target instanceof Node && element?.contains(target)) return;
    update();
  }

  function update(): void {
    const box = anchorBox();
    const view = element?.ownerDocument.defaultView;
    if (!element || !box || !view) return;
    // Bất biến lớp nổi (chủ dự án chốt 06/12 sau duyệt vòng 3, Tổng hợp quyết định XII):
    // 1. Không tháo giới hạn chiều cao của phần tử đang cuộn: chiều cao nội dung đọc bằng `scrollHeight`
    //    (cộng viền), nên trình duyệt không phải đặt lại `scrollTop`.
    // 2. Sau mỗi lần đặt lại vị trí, mục đang trỏ (`data-overlay-active`) được cuộn vào vùng nhìn thấy.
    // 3. Ngoài bước 2, `scrollTop` chỉ đổi do người dùng.
    const style = element.style;
    const margin = spacing(view, "--space-2");
    const viewport = { width: view.innerWidth, height: view.innerHeight };
    // Bề rộng không giữ vị trí cuộn dọc: áp giới hạn trước rồi đo bề rộng thật.
    style.minWidth = matchAnchorWidth
      ? `max(calc(3 * var(--space-8)), ${box.width}px)`
      : autoWidth
        ? "0"
        : "";
    const within = capped ? dialogEdges(view, box) : undefined;
    const widest = `${Math.max(
      0,
      within ? within.right - within.left : viewport.width - 2 * margin,
    )}px`;
    // 5 × 72 + 48 + 12 = 420 px.
    style.maxWidth = capped
      ? `min(calc(5 * var(--space-8) + var(--space-7) + var(--space-3)), ${widest})`
      : widest;
    // 4 × 72 + 48 + 4 = 340 px (A21 `.dd-menu`).
    const tallest = capped
      ? 4 * spacing(view, "--space-8") +
        spacing(view, "--space-7") +
        spacing(view, "--space-1")
      : Infinity;
    const size = {
      width: element.offsetWidth,
      height: Math.min(
        tallest,
        element.scrollHeight + element.offsetHeight - element.clientHeight,
      ),
    };
    const options = {
      gap: spacing(view, "--space-1"),
      margin,
      // Chừa dải khung 36 px ở đỉnh cửa sổ (32 + 4 px, như `--frame-height` của vỏ).
      topEdge: spacing(view, "--space-6") + spacing(view, "--space-1") + margin,
      within,
      aboveFrom: aboveFrom?.(),
    };
    const natural = placeFloating(box, size, viewport, options);
    const availableHeight = `${Math.min(tallest, natural.maxHeight)}px`;
    style.maxHeight = `min(${availableHeight}, var(--floating-height-limit, ${availableHeight}))`;
    // Khi có trần riêng, dùng chiều cao đã kẹp để menu mở lên vẫn nằm sát neo.
    const placement = trackSize
      ? placeFloating(
          box,
          { ...size, height: element.offsetHeight },
          viewport,
          options,
        )
      : natural;
    style.top = `${placement.top}px`;
    style.left = `${placement.left}px`;
    side = placement.side;
    element
      .querySelector<HTMLElement>("[data-overlay-active]")
      ?.scrollIntoView({ block: "nearest" });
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
    let frame = 0;
    const observer = trackSize
      ? new ResizeObserver(() => {
          // Đổi vị trí và cỡ ở khung kế tiếp để không ghi khi trình duyệt đang giao thông báo đổi cỡ.
          view.cancelAnimationFrame(frame);
          frame = view.requestAnimationFrame(update);
        })
      : undefined;
    observer?.observe(node);
    return () => {
      observer?.disconnect();
      view.cancelAnimationFrame(frame);
      node.removeEventListener("mousedown", keepFocus);
      view.removeEventListener("resize", update);
      view.removeEventListener("scroll", onScroll, true);
      view.removeEventListener("pointerdown", onPointerDown, true);
      if (node.matches(":popover-open")) node.hidePopover();
    };
  });

  $effect(() => {
    if (anchorRun > 0) untrack(update);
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

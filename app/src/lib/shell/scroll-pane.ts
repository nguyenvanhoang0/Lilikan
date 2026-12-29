// Vùng trang cuộn dưới dải khung, `body` không cuộn (phiếu P-E18). Mọi chỗ cần đọc hay đặt vị trí cuộn của trang
// đi qua đây thay cho cửa sổ.
const PANE = "[data-scroll-pane]";

// Trang chạy ngoài vỏ, như danh mục thành phần, vẫn cuộn bằng cửa sổ.
export function pageScroller(node: Element): Element {
  return node.closest(PANE) ?? node.ownerDocument.documentElement;
}

// Không điều khiển nào giữ focus: ở `body`, hoặc ở vùng cuộn đang nhận phím cuộn thay cho `body`.
export function isFocusIdle({ activeElement, body }: Document): boolean {
  return (
    activeElement === null ||
    activeElement === body ||
    activeElement.matches(PANE)
  );
}

// Vừa đổi trang: vùng cuộn nhận focus để PageDown, phím cách… cuộn được ngay. Trang đã tự đặt focus thì thôi, và
// không giành của ô nhập, vùng viết, hộp thoại.
// Chỉ nhận focus được trong lúc đang giữ: `tabindex` để sẵn thì bấm chỗ trống trong trang cũng đưa focus về đây, khác
// với `body`, và các màn dựa vào ô vừa mất focus sẽ tưởng tác giả đã rời trang.
export function focusPane(pane: HTMLElement): void {
  const active = pane.ownerDocument.activeElement;
  if (active !== null && pane.contains(active)) return;
  if (active?.closest("dialog, input, textarea, select, [contenteditable]"))
    return;
  pane.tabIndex = -1;
  pane.focus({ preventScroll: true });
}

// Đổi sang cửa sổ khác cũng phát `blur` nhưng vùng cuộn vẫn là phần tử đang chọn của trang.
export function releasePane(event: FocusEvent): void {
  const pane = event.currentTarget;
  if (pane instanceof HTMLElement && pane.ownerDocument.activeElement !== pane)
    pane.removeAttribute("tabindex");
}

// Vùng trang cuộn dưới dải khung, `body` không cuộn (phiếu P-E18). Mọi chỗ cần đọc hay đặt vị trí cuộn của trang
// đi qua đây thay cho cửa sổ.
const PANE = "[data-scroll-pane]";
const RAIL = "nav[data-position]";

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

// Một trang màn hình trừ phần gối đầu, theo cách trình duyệt cuộn khi bấm Page Down.
const PAGE_STEP = 0.875;

function scrollTarget(event: KeyboardEvent, pane: HTMLElement): number | null {
  // Tròn điểm ảnh để lên rồi xuống về đúng chỗ cũ.
  const step = Math.round(pane.clientHeight * PAGE_STEP);
  if (event.key === " ")
    return pane.scrollTop + (event.shiftKey ? -step : step);
  if (event.shiftKey) return null;
  if (event.key === "PageDown") return pane.scrollTop + step;
  if (event.key === "PageUp") return pane.scrollTop - step;
  if (event.key === "Home") return 0;
  return event.key === "End" ? pane.scrollHeight : null;
}

// Phím cuộn khi không điều khiển nào giữ focus, hoặc focus ở thanh điều hướng (P-E70). Ở `body` và thanh điều hướng thì
// trình duyệt không biết phải cuộn vùng nào. Ở chính vùng cuộn thì trình duyệt cuộn được, nhưng nó bỏ phím bấm tới khi
// hiệu ứng cuộn của phím trước còn chạy, nên cũng đặt thẳng vị trí.
export function scrollByKey(event: KeyboardEvent, pane: HTMLElement): void {
  if (event.defaultPrevented || event.isComposing) return;
  if (event.ctrlKey || event.altKey || event.metaKey) return;
  const { activeElement } = pane.ownerDocument;
  if (!isFocusIdle(pane.ownerDocument) && !activeElement?.closest(RAIL)) return;
  // Phím cách trên nút là bấm nút.
  if (event.key === " " && activeElement?.closest("button, [role='button']"))
    return;
  if (pane.ownerDocument.querySelector("dialog[open]")) return;
  const top = scrollTarget(event, pane);
  if (top === null) return;
  event.preventDefault();
  pane.scrollTo({ top });
}

// Đổi sang cửa sổ khác cũng phát `blur` nhưng vùng cuộn vẫn là phần tử đang chọn của trang.
export function releasePane(event: FocusEvent): void {
  const pane = event.currentTarget;
  if (pane instanceof HTMLElement && pane.ownerDocument.activeElement !== pane)
    pane.removeAttribute("tabindex");
}

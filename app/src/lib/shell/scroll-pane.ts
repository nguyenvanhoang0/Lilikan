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
// `scrollHeight`, `clientHeight` làm tròn nên có thể lệch một điểm ảnh dù không tràn.
const ROUNDING = 1;

const overflowOf = (area: Element) => area.scrollHeight - area.clientHeight;

function canScroll(area: Element): boolean {
  if (overflowOf(area) <= ROUNDING || area.clientHeight === 0) return false;
  return ["auto", "scroll"].includes(getComputedStyle(area).overflowY);
}

// Quãng cuộn của phím: âm là lên, dương là xuống, `null` là không phải phím cuộn.
function scrollStep(event: KeyboardEvent): ((area: Element) => number) | null {
  // Tròn điểm ảnh để lên rồi xuống về đúng chỗ cũ.
  const page = (area: Element) => Math.round(area.clientHeight * PAGE_STEP);
  if (event.key === " ") return event.shiftKey ? (area) => -page(area) : page;
  if (event.shiftKey) return null;
  if (event.key === "PageDown") return page;
  if (event.key === "PageUp") return (area) => -page(area);
  if (event.key === "Home") return (area) => -area.scrollHeight;
  return event.key === "End" ? (area) => area.scrollHeight : null;
}

// Chỗ bấm chuột gần nhất. Không điều khiển nào giữ focus thì trình duyệt cuộn vùng chứa chỗ này.
let pressed: Element | null = null;

export function rememberPress({ target }: Event): void {
  pressed = target instanceof Element ? target : null;
}

function areasAround(start: Element, pane: Element): Element[] {
  const areas = [];
  for (
    let node: Element | null = start;
    node && node !== pane;
    node = node.parentElement
  )
    if (canScroll(node)) areas.push(node);
  return areas;
}

// Cài đặt, Tìm kiếm không tràn vùng trang mà cuộn trong một vùng con: lấy vùng đầu tiên theo thứ tự đọc, nên ở Tìm kiếm
// là danh sách kết quả chứ không phải khung Xem nhanh.
function mainArea(pane: Element): Element | null {
  if (canScroll(pane)) return pane;
  return [...pane.querySelectorAll("*")].find(canScroll) ?? null;
}

// Vùng phải cuộn: từ chỗ vừa bấm trở ra, vùng đầu tiên còn đường đi; chưa bấm vào vùng nào thì vùng chính của trang.
function areaFor(pane: HTMLElement, down: boolean): Element | null {
  const { activeElement, body } = pane.ownerDocument;
  const idle = activeElement === null || activeElement === body;
  const around =
    idle && pressed && pane.contains(pressed) ? areasAround(pressed, pane) : [];
  if (around.length === 0) return mainArea(pane);
  const open = around.find((area) =>
    down ? overflowOf(area) - area.scrollTop > ROUNDING : area.scrollTop > 0,
  );
  return open ?? (canScroll(pane) ? pane : null);
}

// Phím cuộn khi không điều khiển nào giữ focus, hoặc focus ở thanh điều hướng (P-E70). Ở thanh điều hướng, hay ở `body`
// mà chưa bấm vào trang, trình duyệt không biết phải cuộn vùng nào. Chỗ khác thì trình duyệt cuộn được, nhưng nó bỏ phím
// bấm tới khi hiệu ứng cuộn của phím trước còn chạy, nên cũng đặt thẳng vị trí.
export function scrollByKey(event: KeyboardEvent, pane: HTMLElement): void {
  if (event.defaultPrevented || event.isComposing) return;
  if (event.ctrlKey || event.altKey || event.metaKey) return;
  const { activeElement } = pane.ownerDocument;
  if (!isFocusIdle(pane.ownerDocument) && !activeElement?.closest(RAIL)) return;
  // Phím cách trên nút là bấm nút.
  if (event.key === " " && activeElement?.closest("button, [role='button']"))
    return;
  if (pane.ownerDocument.querySelector("dialog[open]")) return;
  const step = scrollStep(event);
  if (step === null) return;
  const area = areaFor(pane, step(pane) > 0);
  if (area === null) return;
  event.preventDefault();
  area.scrollTop += step(area);
}

// Đổi sang cửa sổ khác cũng phát `blur` nhưng vùng cuộn vẫn là phần tử đang chọn của trang.
export function releasePane(event: FocusEvent): void {
  const pane = event.currentTarget;
  if (pane instanceof HTMLElement && pane.ownerDocument.activeElement !== pane)
    pane.removeAttribute("tabindex");
}

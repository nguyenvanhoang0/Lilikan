// Phím dùng chung của dropdown, menu và dialog (phiếu P-B07, A11 §3).

// Phím đang được bộ gõ xử lý (chốt hoặc hủy tổ hợp): lớp phủ bỏ qua, không chọn, không đóng
// (Hệ thiết kế, Phím tắt Windows; hồi quy B07-2). keyCode 229 là dạng Chromium báo phím của IME.
export function isComposing(event: KeyboardEvent): boolean {
  return event.isComposing || event.keyCode === 229;
}

// Một phím chữ in được (không kèm Ctrl, Alt, Meta), dùng để nhảy tới mục theo chữ cái đầu.
export function isTypeaheadKey(event: KeyboardEvent): boolean {
  return (
    event.key.length === 1 &&
    event.key !== " " &&
    !event.ctrlKey &&
    !event.altKey &&
    !event.metaKey
  );
}

function initial(label: string): string {
  return label.trimStart().charAt(0).toLocaleLowerCase("vi");
}

// Mục kế tiếp sau `current` có chữ cái đầu trùng `key`, quay vòng; bấm lại cùng chữ đi tiếp mục sau.
// So khớp không phân biệt hoa thường, có phân biệt dấu ("ô" khác "o"). Không có mục khớp thì trả `current`.
export function nextByInitial(
  labels: readonly string[],
  current: number,
  key: string,
  skip: (index: number) => boolean = () => false,
): number {
  const wanted = key.toLocaleLowerCase("vi");
  const count = labels.length;
  for (let step = 1; step <= count; step += 1) {
    const index = (current + step + count) % count;
    const label = labels[index];
    if (label !== undefined && !skip(index) && initial(label) === wanted) {
      return index;
    }
  }
  return current;
}

// Bước ↑↓ Home End trên danh sách, bỏ qua mục bị tắt, không quay vòng (dừng ở đầu, cuối).
export function stepIndex(
  count: number,
  current: number,
  key: string,
  skip: (index: number) => boolean = () => false,
): number {
  const order: number[] = [];
  if (key === "ArrowDown")
    for (let i = current + 1; i < count; i += 1) order.push(i);
  else if (key === "ArrowUp")
    for (let i = current - 1; i >= 0; i -= 1) order.push(i);
  else if (key === "Home") for (let i = 0; i < count; i += 1) order.push(i);
  else if (key === "End") for (let i = count - 1; i >= 0; i -= 1) order.push(i);
  return order.find((index) => !skip(index)) ?? current;
}

const FOCUSABLE = [
  "a[href]",
  "button:not([disabled])",
  "input:not([disabled]):not([type='hidden'])",
  "select:not([disabled])",
  "textarea:not([disabled])",
  "[tabindex]:not([tabindex='-1'])",
  "[contenteditable='true']",
].join(",");

// Các phần tử Tab tới được trong `container`, theo thứ tự tài liệu; bỏ phần tử đang ẩn.
export function tabbables(container: HTMLElement): HTMLElement[] {
  return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
    (element) => element.getClientRects().length > 0,
  );
}

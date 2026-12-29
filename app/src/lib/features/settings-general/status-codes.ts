// Mã của `ui.status_items` (phiếu P-B77, P-E26); tách riêng để bộ thử Node đọc được.
// Thứ tự của bảng A0, hàng «Mục trên thanh trạng thái».
export const STATUS_ITEMS = [
  "words",
  "chars",
  "paragraph",
  "version",
  "language",
  "review_queue",
  "chapter_goal",
  "today_goal",
  "ideas",
  "session_time",
  "edit_right",
  "main_version",
  "last_backup",
] as const;
export type StatusItem = (typeof STATUS_ITEMS)[number];

// Giá trị của `ui.status_items`: mã cách nhau bằng dấu phẩy, rỗng là ẩn hết, mã lạ bỏ qua khi đọc.
export function readStatusItems(
  value: unknown,
): Readonly<Record<StatusItem, boolean>> | null {
  if (typeof value !== "string") return null;
  const codes = new Set(value.split(","));
  return Object.fromEntries(
    STATUS_ITEMS.map((item) => [item, codes.has(item)]),
  ) as Record<StatusItem, boolean>;
}

export const writeStatusItems = (
  items: Readonly<Record<StatusItem, boolean>>,
): string => STATUS_ITEMS.filter((item) => items[item]).join(",");

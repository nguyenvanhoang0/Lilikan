// Phần tính của khung «danh sách và trang đọc» (phiếu P-F73): chỗ đứng của từng nhóm, từng dòng và đường đi của phím.
// Để riêng khỏi thành phần vì khung chỉ vẽ các dòng đang nhìn thấy, mọi vị trí phải tính được mà không cần đo trang.

export interface ListEntry {
  readonly id: string;
}

export interface ListGroup<T extends ListEntry> {
  readonly id: string;
  // Tên nhóm đã dịch, hoặc tên do tác giả đặt.
  readonly label: string;
  readonly items: readonly T[];
}

// Dòng chỉ có số, tên, một dữ kiện và chấm (A1.1, Danh sách); nút và ⋯ nằm ở trang đọc.
export interface ListRow {
  readonly number?: string;
  readonly name: string;
  readonly fact?: string;
  readonly dot?: {
    readonly kind: "done" | "active" | "planned" | "none";
    // Chữ của chấm cho trình đọc màn hình và khi rê chuột.
    readonly label: string;
  };
}

// Đầu nhóm cao 44 px: 10 px cách nhóm trên, 32 px nút, 2 px cách dòng đầu.
export const HEAD_HEIGHT = 44;

// Số dòng vẽ thêm ở hai đầu vùng nhìn, để cuộn nhanh không thấy khoảng trắng.
const OVERSCAN = 8;

export interface GroupLayout<T extends ListEntry> {
  readonly id: string;
  readonly label: string;
  readonly items: readonly T[];
  readonly open: boolean;
  readonly top: number;
  readonly height: number;
  // Số mục đang hiện đứng trước nhóm này, để đọc «mục 5 trên 3.000» trên cả danh sách.
  readonly before: number;
}

// Chỗ phím dừng: mọi mục đang hiện, và đầu của nhóm đang gập vì nhóm đó không còn mục nào để dừng.
export interface Stop {
  readonly key: string;
  readonly groupId: string;
  // null là đầu nhóm.
  readonly itemId: string | null;
  readonly top: number;
}

export interface ListLayout<T extends ListEntry> {
  readonly groups: readonly GroupLayout<T>[];
  readonly stops: readonly Stop[];
  readonly shown: number;
  readonly height: number;
}

export const itemKey = (id: string) => `item:${id}`;
export const headKey = (id: string) => `group:${id}`;

export function layoutOf<T extends ListEntry>(
  groups: readonly ListGroup<T>[],
  rowHeight: number,
  isOpen: (groupId: string) => boolean,
): ListLayout<T> {
  const laid: GroupLayout<T>[] = [];
  const stops: Stop[] = [];
  let top = 0;
  let shown = 0;
  for (const { id, label, items } of groups) {
    if (items.length === 0) continue;
    const open = isOpen(id);
    const height = HEAD_HEIGHT + (open ? items.length * rowHeight : 0);
    laid.push({ id, label, items, open, top, height, before: shown });
    if (open) {
      const firstRow = top + HEAD_HEIGHT;
      items.forEach((item, index) =>
        stops.push({
          key: itemKey(item.id),
          groupId: id,
          itemId: item.id,
          top: firstRow + index * rowHeight,
        }),
      );
      shown += items.length;
    } else {
      stops.push({ key: headKey(id), groupId: id, itemId: null, top });
    }
    top += height;
  }
  return { groups: laid, stops, shown, height: top };
}

// Chỉ số các dòng của một nhóm cần vẽ. `pinned` luôn được vẽ dù đã cuộn khỏi vùng nhìn: đó là dòng giữ focus,
// gỡ nó đi thì focus rơi về `body`.
export function visibleRows<T extends ListEntry>(
  group: GroupLayout<T>,
  rowHeight: number,
  scrollTop: number,
  viewport: number,
  pinned: number,
): number[] {
  if (!group.open) return [];
  const count = group.items.length;
  const start = scrollTop - group.top - HEAD_HEIGHT;
  const from = Math.max(0, Math.floor(start / rowHeight) - OVERSCAN);
  const to = Math.min(
    count,
    Math.ceil((start + viewport) / rowHeight) + OVERSCAN,
  );
  const rows: number[] = [];
  if (pinned >= 0 && pinned < Math.min(from, count)) rows.push(pinned);
  for (let index = from; index < to; index += 1) rows.push(index);
  if (pinned >= Math.max(to, from) && pinned < count) rows.push(pinned);
  return rows;
}

// Mục thay cho mục vừa biến mất: mục kế còn lại, hết phía sau thì mục trước gần nhất.
export function neighbour(
  order: readonly string[],
  gone: string,
  isAlive: (id: string) => boolean,
): string | null {
  const at = order.indexOf(gone);
  if (at < 0) return null;
  return (
    order.slice(at + 1).find(isAlive) ??
    order.slice(0, at).reverse().find(isAlive) ??
    null
  );
}

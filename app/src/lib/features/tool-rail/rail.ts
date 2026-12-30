// Mô hình của ray và cột công cụ (phiếu P-B64): thứ tự, ẩn hiện, bề rộng. Không chạm DOM.

export const RAIL_WIDTH = 64;
export const COLUMN_MIN = 240;
export const COLUMN_MAX = 420;
export const COLUMN_DEFAULT = 280;
// Mỗi lần bấm mũi tên trên tay kéo.
export const COLUMN_STEP = 10;

// Cột nằm phía đối diện thanh điều hướng dọc.
export type Side = "left" | "right";

export function columnSide(navSide: Side): Side {
  return navSide === "left" ? "right" : "left";
}

// Màn mẫu của vỏ chỉ để xem ở danh mục `#/p`, không phải công cụ của Soạn thảo.
const SHELL_DEMO_ID = "demo-tool";

interface Identified {
  readonly id: string;
}

export function railTools<T extends Identified>(views: readonly T[]): T[] {
  return views.filter(({ id }) => id !== SHELL_DEMO_ID);
}

// `order` rỗng là thứ tự mặc định của sổ đăng ký.
export interface Arrangement {
  readonly order: readonly string[];
  readonly hidden: readonly string[];
}

export const DEFAULT_ARRANGEMENT: Arrangement = { order: [], hidden: [] };

// Công cụ chưa có trong thứ tự đã đặt thì nối cuối, để màn mới đăng ký không bị mất.
export function arrangeTools<T extends Identified>(
  tools: readonly T[],
  { order }: Arrangement,
): T[] {
  const placed = order.flatMap((id) => tools.filter((tool) => tool.id === id));
  return [...placed, ...tools.filter((tool) => !order.includes(tool.id))];
}

export function visibleTools<T extends Identified>(
  tools: readonly T[],
  arrangement: Arrangement,
): T[] {
  return arrangeTools(tools, arrangement).filter(
    ({ id }) => !arrangement.hidden.includes(id),
  );
}

// Đổi chỗ với công cụ liền kề; đang ở đầu hay cuối thì giữ nguyên.
export function moveTool(
  tools: readonly Identified[],
  arrangement: Arrangement,
  id: string,
  step: -1 | 1,
): Arrangement {
  const order = arrangeTools(tools, arrangement).map((tool) => tool.id);
  const from = order.indexOf(id);
  const to = from + step;
  const other = order[to];
  if (from < 0 || other === undefined) return arrangement;
  order[to] = id;
  order[from] = other;
  return { ...arrangement, order };
}

export function setToolHidden(
  arrangement: Arrangement,
  id: string,
  hidden: boolean,
): Arrangement {
  const rest = arrangement.hidden.filter((other) => other !== id);
  return { ...arrangement, hidden: hidden ? [...rest, id] : rest };
}

export function clampColumn(width: number): number {
  return Math.round(Math.min(COLUMN_MAX, Math.max(COLUMN_MIN, width)));
}

// Kéo ra xa ray là rộng thêm: cột bên phải thì kéo sang trái, cột bên trái thì ngược lại.
export function dragColumn(start: number, moved: number, side: Side): number {
  return clampColumn(side === "right" ? start - moved : start + moved);
}

// Bề rộng mới khi bấm phím trên tay kéo; phím khác trả `undefined`.
export function columnByKey(
  width: number,
  key: string,
  side: Side,
): number | undefined {
  if (key === "Home") return COLUMN_MIN;
  if (key === "End") return COLUMN_MAX;
  if (key === "ArrowLeft") return dragColumn(width, -COLUMN_STEP, side);
  if (key === "ArrowRight") return dragColumn(width, COLUMN_STEP, side);
  return undefined;
}

// Mở cột cạnh vùng viết mà vùng viết còn dưới `least` thì cột phải nằm đè lên (T4 §1).
export function mustOverlay(
  room: number,
  columnWidth: number,
  least: number,
): boolean {
  return room - footprint(true, columnWidth) < least;
}

// Bề rộng cột công cụ chiếm của bố cục, gồm cả ray.
export function footprint(open: boolean, columnWidth: number): number {
  return open ? RAIL_WIDTH + columnWidth : RAIL_WIDTH;
}

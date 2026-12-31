// Hình học của năm bố cục trong tab (phiếu P-B63; L3 mục 7). Mọi số đo là px của vùng khung,
// tức phần còn lại sau thanh điều hướng và cột công cụ, không phải cửa sổ.

export const LAYOUT_IDS = ["one", "col2", "col3", "main2", "top2"] as const;
export type LayoutId = (typeof LAYOUT_IDS)[number];

// Có khe hoặc Liền khung (A1.2 #98); P-B77 dùng cùng hai giá trị.
export type FrameGap = "gap" | "line";

// Phần của từng cột và từng hàng; chỉ tỷ lệ giữa các số có nghĩa.
export interface LayoutRatios {
  readonly columns: readonly number[];
  readonly rows: readonly number[];
}

export interface Rect {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

export interface Size {
  readonly width: number;
  readonly height: number;
}

export type GripAxis = "columns" | "rows";

export interface Grip {
  readonly axis: GripAxis;
  // Khe nằm giữa phần `index` và `index + 1` của trục.
  readonly index: number;
  readonly rect: Rect;
  // Phần trăm của phần đứng trước khe trên cả trục, cho trình đọc màn hình.
  readonly value: number;
  readonly min: number;
  readonly max: number;
}

export interface Placement {
  // Bố cục hiện được ở vùng khung này; hẹp hoặc thấp quá thì khác bố cục đã chọn.
  readonly layout: LayoutId;
  readonly cells: readonly Rect[];
  readonly grips: readonly Grip[];
}

// L3 mục 7: ô lớn nhất giữ ít nhất 560 px, mọi ô còn lại 320 px.
export const LARGE_MIN = 560;
export const SMALL_MIN = 320;
// P-F69: mỗi bản ở So sánh giữ ít nhất 320 px chữ. Khác `SMALL_MIN`, vốn là của cả ô khung.
export const COMPARE_PANE_TEXT_MIN = 320;
// Phần không phải chữ, theo token của `DocFrame` và `VersionPane`. Cả khung: viền, lề 2 × `--space-4`, khe `--space-4`.
// Mỗi bản: viền, lề 2 × `--space-2`, lề đoạn 2 × `--space-2`, vạch dấu. Mỗi vùng cuộn thêm một thanh cuộn.
const SCROLLBAR = 17;
const COMPARE_FRAME_EDGE = 2 + 32 + 16 + SCROLLBAR;
const COMPARE_PANE_EDGE = 2 + 16 + 16 + 2 + SCROLLBAR;

// Ô rộng `width` có đủ chữ cho cả hai bản không.
export const compareFits = (width: number): boolean =>
  Math.floor((width - COMPARE_FRAME_EDGE) / 2) - COMPARE_PANE_EDGE >=
  COMPARE_PANE_TEXT_MIN;

// A1.2 #116: khung xếp chồng cao ít nhất 240 px.
export const STACK_MIN = 240;
// Mũi tên trên khe đổi 5 %.
export const GRIP_STEP = 0.05;
// Quyết định TL ở PR #570: mỗi hàng giữ ít nhất 20 % phần cao còn lại sau lề và khe, khi mức này cao hơn `STACK_MIN`.
const ROW_MIN_SHARE = 0.2;

// `gap` bằng `--space-4`; bản sao là 18 px (ghi ở nợ hình).
const SPACING: Readonly<
  Record<FrameGap, { readonly gap: number; readonly pad: number }>
> = {
  gap: { gap: 16, pad: 16 },
  line: { gap: 1, pad: 0 },
};

export const INITIAL_RATIOS: Readonly<Record<LayoutId, LayoutRatios>> = {
  one: { columns: [1], rows: [1] },
  col2: { columns: [3, 2], rows: [1] },
  col3: { columns: [2, 1, 1], rows: [1] },
  main2: { columns: [3, 2], rows: [1, 1] },
  top2: { columns: [1, 1], rows: [3, 2] },
};

export const CELL_COUNT: Readonly<Record<LayoutId, number>> = {
  one: 1,
  col2: 2,
  col3: 3,
  main2: 3,
  top2: 3,
};

const sum = (values: readonly number[]) =>
  values.reduce((total, value) => total + value, 0);

// Ô lớn nhất, bằng nhau thì ô đầu.
const largest = (values: readonly number[]) =>
  values.indexOf(Math.max(...values));

function columnMinimums(ratio: readonly number[]): number[] {
  const large = largest(ratio);
  return ratio.map((_, index) => (index === large ? LARGE_MIN : SMALL_MIN));
}

// Chia `available` theo tỷ lệ. Phần nào hụt mức tối thiểu thì giữ đúng mức đó, chỗ thiếu lấy từ các phần
// còn dư theo tỷ lệ của chúng. Nơi gọi bảo đảm `available` đủ cho mọi mức tối thiểu.
function divide(
  ratio: readonly number[],
  available: number,
  minimums: readonly number[],
): number[] {
  const pinned = new Set<number>();
  let sizes: number[];
  for (;;) {
    const free = ratio.filter((_, index) => !pinned.has(index));
    const room =
      available - sum(minimums.filter((_, index) => pinned.has(index)));
    sizes = ratio.map((part, index) =>
      pinned.has(index) ? (minimums[index] ?? 0) : (room * part) / sum(free),
    );
    const short = sizes.flatMap((size, index) =>
      !pinned.has(index) && size < (minimums[index] ?? 0) ? [index] : [],
    );
    if (short.length === 0 || short.length === free.length) break;
    for (const index of short) pinned.add(index);
  }
  // Cạnh ô ở px nguyên để đường kẻ 1 px không bị nhòe; phần cuối nhận phần lẻ.
  const whole = sizes.map((size) => Math.floor(size + 1e-6));
  const last = whole.length - 1;
  whole[last] = available - sum(whole.slice(0, last));
  return whole;
}

function availableOf(
  length: number,
  count: number,
  frameGap: FrameGap,
): number {
  const { gap, pad } = SPACING[frameGap];
  return Math.max(0, length - 2 * pad - gap * (count - 1));
}

function columnsFit(layout: LayoutId, width: number, gap: FrameGap): boolean {
  const count = INITIAL_RATIOS[layout].columns.length;
  if (count === 1) return true;
  return availableOf(width, count, gap) >= LARGE_MIN + SMALL_MIN * (count - 1);
}

function rowsFit(layout: LayoutId, height: number, gap: FrameGap): boolean {
  const count = INITIAL_RATIOS[layout].rows.length;
  // Chỉ khung xếp chồng có mức cao tối thiểu.
  if (count === 1) return true;
  return availableOf(height, count, gap) >= STACK_MIN * count;
}

// Chiều mà vùng khung còn thiếu để hiện được bố cục.
export type Shortage = "width" | "height" | "both";

export function layoutShortage(
  layout: LayoutId,
  size: Size,
  frameGap: FrameGap,
): Shortage | null {
  const wide = columnsFit(layout, size.width, frameGap);
  const tall = rowsFit(layout, size.height, frameGap);
  if (wide) return tall ? null : "height";
  return tall ? "width" : "both";
}

// Mọi khung của bố cục đều đạt mức tối thiểu trong vùng khung này (A1.2 #116).
export const layoutFits = (
  layout: LayoutId,
  size: Size,
  frameGap: FrameGap,
): boolean => layoutShortage(layout, size, frameGap) === null;

// Thử bố cục đã chọn, rồi Hai cột, rồi Một khung.
export function effectiveLayout(
  chosen: LayoutId,
  size: Size,
  frameGap: FrameGap,
): LayoutId {
  return (
    ([chosen, "col2"] as const).find((layout) =>
      layoutFits(layout, size, frameGap),
    ) ?? "one"
  );
}

// Mức thấp nhất của một hàng xếp chồng khi hai hàng chia nhau `height` px.
const rowMinimum = (height: number) =>
  Math.max(STACK_MIN, Math.ceil(height * ROW_MIN_SHARE));

type RatiosByLayout = Readonly<Partial<Record<LayoutId, LayoutRatios>>>;

interface Tracks {
  readonly columns: readonly number[];
  readonly rows: readonly number[];
}

function measure(
  layout: LayoutId,
  size: Size,
  frameGap: FrameGap,
  ratios: LayoutRatios,
): Tracks {
  const { columns, rows } = ratios;
  if (layout === "one") return { columns: [size.width], rows: [size.height] };
  const height = Math.floor(availableOf(size.height, rows.length, frameGap));
  return {
    columns: divide(
      columns,
      Math.floor(availableOf(size.width, columns.length, frameGap)),
      columnMinimums(columns),
    ),
    rows: divide(
      rows,
      height,
      rows.map(() => (rows.length > 1 ? rowMinimum(height) : 0)),
    ),
  };
}

// Khoảng cho phép của phần đứng trước khe, giữ nguyên các phần không kề khe.
function gripRange(
  axis: GripAxis,
  sizes: readonly number[],
  index: number,
): [number, number] {
  const before = sizes[index] ?? 0;
  const pair = before + (sizes[index + 1] ?? 0);
  if (axis === "rows") {
    const least = rowMinimum(sum(sizes));
    return [least, pair - least];
  }
  const others = sizes.filter((_, at) => at !== index && at !== index + 1);
  // Ô lớn đã ở ngoài cặp này, hoặc cặp đủ rộng để chỗ nào cũng còn một ô ≥ 560 px.
  if (Math.max(0, ...others) >= LARGE_MIN || pair >= 2 * LARGE_MIN) {
    return [SMALL_MIN, pair - SMALL_MIN];
  }
  return before >= pair - before
    ? [LARGE_MIN, pair - SMALL_MIN]
    : [SMALL_MIN, pair - LARGE_MIN];
}

export function placeFrames(
  chosen: LayoutId,
  ratiosByLayout: RatiosByLayout,
  size: Size,
  frameGap: FrameGap,
): Placement {
  const layout = effectiveLayout(chosen, size, frameGap);
  const ratios = ratiosByLayout[layout] ?? INITIAL_RATIOS[layout];
  const { columns, rows } = measure(layout, size, frameGap, ratios);
  // Một khung chiếm cả vùng, không lề ở cả hai kiểu khoảng cách.
  const { gap, pad } = layout === "one" ? SPACING.line : SPACING[frameGap];
  const inner = {
    width: sum(columns) + gap * (columns.length - 1),
    height: sum(rows) + gap * (rows.length - 1),
  };
  const start = (sizes: readonly number[], index: number) =>
    pad + sum(sizes.slice(0, index)) + gap * index;
  const column = (index: number, top: number, height: number): Rect => ({
    left: start(columns, index),
    top,
    width: columns[index] ?? 0,
    height,
  });

  const grip = (axis: GripAxis, index: number, rect: Rect): Grip => {
    const sizes = axis === "columns" ? columns : rows;
    const [min, max] = gripRange(axis, sizes, index);
    const percent = (value: number) => Math.round((100 * value) / sum(sizes));
    return {
      axis,
      index,
      rect,
      value: percent(sizes[index] ?? 0),
      min: percent(min),
      max: percent(max),
    };
  };
  const columnGrip = (index: number, height: number) =>
    grip("columns", index, {
      left: start(columns, index + 1) - gap,
      top: pad,
      width: gap,
      height,
    });
  const rowGrip = (left: number, width: number) =>
    grip("rows", 0, { left, top: start(rows, 1) - gap, width, height: gap });

  if (layout === "main2") {
    const [upper = 0, lower = 0] = rows;
    const side = start(columns, 1);
    return {
      layout,
      cells: [
        column(0, pad, inner.height),
        column(1, pad, upper),
        column(1, start(rows, 1), lower),
      ],
      grips: [columnGrip(0, inner.height), rowGrip(side, columns[1] ?? 0)],
    };
  }
  if (layout === "top2") {
    const [upper = 0, lower = 0] = rows;
    return {
      layout,
      cells: [
        column(0, pad, upper),
        column(1, pad, upper),
        { left: pad, top: start(rows, 1), width: inner.width, height: lower },
      ],
      grips: [columnGrip(0, upper), rowGrip(pad, inner.width)],
    };
  }
  return {
    layout,
    cells: columns.map((_, index) => column(index, pad, inner.height)),
    grips: columns.slice(1).map((_, index) => columnGrip(index, inner.height)),
  };
}

// Dời khe `delta` px, hoặc `share` phần của cả trục. Dừng ở mức tối thiểu; khe không dời được thì trả null
// để tỷ lệ đã chọn không bị ghi đè chỉ vì cửa sổ đang hẹp.
export function moveGrip(
  layout: LayoutId,
  ratiosByLayout: RatiosByLayout,
  size: Size,
  frameGap: FrameGap,
  grip: Pick<Grip, "axis" | "index">,
  move: { readonly delta: number } | { readonly share: number },
): LayoutRatios | null {
  const ratios = ratiosByLayout[layout] ?? INITIAL_RATIOS[layout];
  const tracks = measure(layout, size, frameGap, ratios);
  const sizes = [...tracks[grip.axis]];
  const before = sizes[grip.index] ?? 0;
  const pair = before + (sizes[grip.index + 1] ?? 0);
  const delta = "delta" in move ? move.delta : move.share * sum(sizes);
  const [min, max] = gripRange(grip.axis, sizes, grip.index);
  const next = Math.round(Math.min(max, Math.max(min, before + delta)));
  if (next === before) return null;
  sizes[grip.index] = next;
  sizes[grip.index + 1] = pair - next;
  return { ...ratios, [grip.axis]: sizes };
}

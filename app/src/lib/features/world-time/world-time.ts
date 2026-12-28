// Giờ của cảnh và trục thời gian thế giới (phiếu P-E23): kiểu của màn và hàm thuần. Phút thế giới là gốc (P-M89 Bất
// biến 1); ngày đếm từ 1 như lịch, nên phút 0 là ngày 1, 0 giờ.

export const DAY = 1440;
const HOUR = 60;
// Giới hạn vị trí của MHT-14.
const MAX_POSITION = 1e12;

// Cách ghi mặc định; cách ghi còn lại là ID của một lịch.
export const WORLD = "world";

export interface SceneMark {
  readonly minute: number;
  // null: tác giả ghi bằng thời gian thế giới (mốc `w`); có ID: ghi theo lịch đó (mốc `at`).
  readonly calendar_id: string | null;
}

// Như `end_reason` của P-M89, thêm hai trường hợp không suy cuối: cảnh dự kiến và Timeline tắt.
export type EndReason =
  | "set"
  | "inferred"
  | "next_missing"
  | "next_earlier"
  | "next_too_far"
  | "no_next"
  | "planned"
  | "timeline_off";

export interface EndResult {
  readonly reason: EndReason;
  readonly minute: number | null;
  readonly next: {
    readonly title: string;
    readonly minute: number | null;
  } | null;
  // Chỉ có khi `next_too_far`: ngưỡng của Truyện, tính bằng phút.
  readonly threshold: number | null;
}

export interface TimedScene {
  readonly scene_id: string;
  readonly title: string;
  readonly planned: boolean;
  readonly start: SceneMark | null;
  readonly end: SceneMark | null;
}

export interface WorldScene extends TimedScene {
  // Đường dẫn tới cảnh, ví dụ «Mùa gió chướng › Cầu Bến Gió».
  readonly place: string;
  // Thứ tự kể; cảnh dự kiến chưa có.
  readonly narrative_no: number | null;
  // null khi cảnh chưa có giờ đầu.
  readonly result: EndResult | null;
}

export type Position = Readonly<Record<string, number>>;

// Lỗi của một ô: khóa chữ không kèm tiền tố `world_time.error.`.
export interface MarkError {
  readonly field: string;
  readonly key: string;
  readonly params?: Readonly<Record<string, string | number>>;
}

// Một lịch của Truyện. Quy đổi do nơi cấp dữ liệu lo; màn không tự tính lịch.
export interface CalendarView {
  readonly calendar_id: string;
  readonly name: string;
  // Từ bậc lớn tới bậc nhỏ; bậc `optional` để trống là 0.
  readonly levels: readonly {
    readonly level_id: string;
    readonly name: string;
    readonly optional: boolean;
  }[];
  read(position: Position): number | MarkError;
  // null khi lịch không ghi được phút này.
  write(minute: number): Position | null;
  // Chữ theo mẫu hiển thị của lịch; null như `write`.
  format(
    minute: number,
  ): { readonly day: string; readonly time: string } | null;
}

// --- Thời gian thế giới ---

export interface WorldParts {
  readonly before: boolean;
  // Sau mốc 0 là số của ngày, đếm từ 1; trước mốc 0 là số ngày đã trôi.
  readonly day: number;
  readonly hour: number;
  readonly min: number;
}

export function worldParts(minute: number): WorldParts {
  const before = minute < 0;
  const size = Math.abs(minute);
  return {
    before,
    day: Math.floor(size / DAY) + (before ? 0 : 1),
    hour: Math.floor((size % DAY) / HOUR),
    min: size % HOUR,
  };
}

// --- Ô nhập một mốc ---

export interface MarkDraft {
  readonly method: string;
  readonly before: boolean;
  // Chữ trong từng ô: `day`, `hour`, `minute`, hoặc ID bậc của lịch.
  readonly values: Readonly<Record<string, string>>;
  // Phút đang có mà cách ghi đang chọn không viết ra được; đổi lại cách ghi thì còn nguyên.
  readonly held: number | null;
}

export type MarkReading =
  | { readonly kind: "empty" }
  | { readonly kind: "ok"; readonly minute: number }
  | { readonly kind: "error"; readonly error: MarkError };

export function draftFrom(
  minute: number | null,
  method: string,
  calendars: readonly CalendarView[],
): MarkDraft {
  const draft = { method, before: false, values: {}, held: null };
  if (minute === null) return draft;
  if (method === WORLD) {
    const { before, day, hour, min } = worldParts(minute);
    const values = {
      day: String(day),
      hour: String(hour),
      minute: String(min),
    };
    return { ...draft, before, values };
  }
  const position = calendars
    .find((calendar) => calendar.calendar_id === method)
    ?.write(minute);
  if (!position) return { ...draft, held: minute };
  const values = Object.fromEntries(
    Object.entries(position).map(([level, value]) => [level, String(value)]),
  );
  return { ...draft, values };
}

function failed(
  field: string,
  key: string,
  params?: MarkError["params"],
): MarkReading {
  return { kind: "error", error: { field, key, params } };
}

// Đọc các ô thành số nguyên không âm; ô `optional` để trống là 0.
function readNumbers(
  draft: MarkDraft,
  fields: readonly { readonly id: string; readonly optional: boolean }[],
): Position | MarkReading {
  const numbers: Record<string, number> = {};
  for (const { id, optional } of fields) {
    const text = (draft.values[id] ?? "").trim();
    if (text === "" && !optional) return failed(id, "required");
    if (!/^\d*$/.test(text)) return failed(id, "number");
    const value = Number(text);
    if (value > MAX_POSITION) return failed(id, "too_large");
    numbers[id] = value;
  }
  return numbers;
}

function isReading(value: Position | MarkReading): value is MarkReading {
  return typeof value.kind === "string";
}

const WORLD_FIELDS = [
  { id: "day", optional: false },
  { id: "hour", optional: true },
  { id: "minute", optional: true },
] as const;

function readWorld(draft: MarkDraft): MarkReading {
  const numbers = readNumbers(draft, WORLD_FIELDS);
  if (isReading(numbers)) return numbers;
  const { day = 0, hour = 0, minute = 0 } = numbers;
  if (!draft.before && day < 1) return failed("day", "day_from_one");
  if (hour > 23) return failed("hour", "hour");
  if (minute > 59) return failed("minute", "minute");
  const size = (draft.before ? day : day - 1) * DAY + hour * HOUR + minute;
  if (size > MAX_POSITION) return failed("day", "too_large");
  // Trừ từ 0 để mốc 0 nhập từ phía trước không thành -0 (MHT-01).
  return { kind: "ok", minute: draft.before ? 0 - size : size };
}

export function readDraft(
  draft: MarkDraft,
  calendars: readonly CalendarView[],
): MarkReading {
  const blank = Object.values(draft.values).every((text) => !text.trim());
  if (blank && draft.held === null) return { kind: "empty" };
  if (draft.method === WORLD) return readWorld(draft);
  const calendar = calendars.find((item) => item.calendar_id === draft.method);
  const first = calendar?.levels[0];
  if (!calendar || !first) return { kind: "empty" };
  if (blank) return failed(first.level_id, "outside");
  const numbers = readNumbers(
    draft,
    calendar.levels.map(({ level_id, optional }) => ({
      id: level_id,
      optional,
    })),
  );
  if (isReading(numbers)) return numbers;
  const result = calendar.read(numbers);
  return typeof result === "number"
    ? { kind: "ok", minute: result }
    : { kind: "error", error: result };
}

export function minuteAt(
  calendar: CalendarView,
  position: Position,
): number | null {
  const result = calendar.read(position);
  return typeof result === "number" ? result : null;
}

export interface TimeChange {
  readonly start: SceneMark;
  readonly end: SceneMark | null;
}

// Mốc sẽ lưu. Phút không đổi mà lịch của mốc cũ đang tắt thì giữ nguyên mốc cũ, để sửa riêng giờ cuối không làm mất
// cách ghi của giờ đầu (P-M89 Bất biến 11).
export function markFrom(
  minute: number,
  method: string,
  old: SceneMark | null,
  calendars: readonly CalendarView[],
): SceneMark {
  const hidden =
    old?.calendar_id != null &&
    !calendars.some((calendar) => calendar.calendar_id === old.calendar_id);
  if (old && hidden && old.minute === minute) return old;
  return { minute, calendar_id: method === WORLD ? null : method };
}

// --- Trục ---

export interface AxisPoint<Scene extends TimedScene = TimedScene> {
  readonly minute: number;
  // Tọa độ trước khi phóng: thứ hạng khi khoảng cách đều, số phút tính từ mốc đầu khi theo tỉ lệ.
  readonly unit: number;
  readonly scenes: readonly Scene[];
}

// `scenes` theo thứ tự kể; cảnh cùng phút giữ thứ tự đó trong chồng.
export function axisPoints<Scene extends TimedScene>(
  scenes: readonly Scene[],
  scaled: boolean,
): AxisPoint<Scene>[] {
  const groups = new Map<number, Scene[]>();
  for (const scene of scenes) {
    if (!scene.start) continue;
    const group = groups.get(scene.start.minute);
    if (group) group.push(scene);
    else groups.set(scene.start.minute, [scene]);
  }
  const sorted = [...groups].sort(([a], [b]) => a - b);
  const origin = sorted[0]?.[0] ?? 0;
  return sorted.map(([minute, list], index) => ({
    minute,
    unit: scaled ? minute - origin : index,
    scenes: list,
  }));
}

// Vị trí của một phút bất kỳ; ở khoảng cách đều thì chia theo tỉ lệ giữa hai điểm kề, quá điểm cuối là nửa bước.
export function unitAt(
  points: readonly AxisPoint[],
  minute: number,
  scaled: boolean,
): number {
  const first = points[0];
  if (!first) return 0;
  if (scaled) return minute - first.minute;
  let low = 0;
  let high = points.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    if ((points[middle]?.minute ?? 0) <= minute) low = middle + 1;
    else high = middle;
  }
  const before = points[low - 1];
  const after = points[low];
  if (!before) return -0.5;
  if (minute === before.minute) return before.unit;
  if (!after) return before.unit + 0.5;
  return (
    before.unit + (minute - before.minute) / (after.minute - before.minute)
  );
}

// Bề dài của trục, tính cả thanh kéo quá chấm cuối.
export function spanOf<Scene extends TimedScene>(
  scenes: readonly Scene[],
  points: readonly AxisPoint<Scene>[],
  scaled: boolean,
  endOf: (scene: Scene) => number | null,
): number {
  let span = points.at(-1)?.unit ?? 0;
  for (const scene of scenes) {
    const end = scene.start && endOf(scene);
    if (typeof end === "number")
      span = Math.max(span, unitAt(points, end, scaled));
  }
  return span;
}

// Cỡ chấm lớn cộng khe; hai chấm gần hơn thì chạm nhau.
export const DOT_SLOT = 36;

export interface AxisStop<Scene extends TimedScene = TimedScene> {
  readonly unit: number;
  readonly from: number;
  readonly to: number;
  readonly lastUnit: number;
  readonly scenes: readonly Scene[];
  // Gộp vì chạm nhau, phóng to thì tách; chồng cảnh cùng phút không tính.
  readonly merged: boolean;
}

// So với chấm đầu của nhóm, không so nối tiếp: nhóm không kéo dài mãi và hai nhóm kề không bao giờ chồng nhau.
export function axisStops<Scene extends TimedScene>(
  points: readonly AxisPoint<Scene>[],
  scale: number,
): AxisStop<Scene>[] {
  const stops: AxisStop<Scene>[] = [];
  let index = 0;
  while (index < points.length) {
    const first = points[index];
    if (!first) break;
    let end = index + 1;
    while (
      (points[end]?.unit ?? Infinity) * scale - first.unit * scale <
      DOT_SLOT
    )
      end += 1;
    const group = points.slice(index, end);
    const last = group.at(-1) ?? first;
    stops.push({
      unit: first.unit,
      from: first.minute,
      to: last.minute,
      lastUnit: last.unit,
      scenes: group.flatMap((point) => point.scenes),
      merged: group.length > 1,
    });
    index = end;
  }
  return stops;
}

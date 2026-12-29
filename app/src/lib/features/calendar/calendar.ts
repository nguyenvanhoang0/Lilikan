// Lịch của Truyện ở mức Cơ bản (phiếu P-E22): kiểu của màn, việc sửa áp được cho từng bậc và phép kiểm số nhập.
// Quy đổi giữa thời gian thế giới và lịch là việc của lõi, không viết lại ở đây.
import type { ViewState } from "../../shell/view-state";
import type { FieldError } from "../../types/gen/FieldError";

export type TemplateCode = "greg" | "amduong" | "ngay" | "chuky";
export type LeapRule = readonly [every: number, offset: number, add: number];

// Bốn dạng bậc của `cal_levels.spec`.
export type LevelSpec =
  | { readonly kind: "one" }
  | {
      readonly kind: "even";
      readonly from: string;
      readonly n: number;
      readonly leap: readonly LeapRule[];
    }
  | {
      readonly kind: "table";
      readonly from: string;
      readonly within: string;
      readonly lengths: readonly number[];
      readonly remainder: number | null;
    }
  | { readonly kind: "sub"; readonly divide: number };

export interface CalendarLevel {
  readonly level_id: string;
  readonly name: string;
  readonly parent: string | null;
  // Độ dài thật của bậc, chỉ bậc có nó mới bàn chuyện nhuận.
  readonly astro: number | null;
  readonly spec: LevelSpec;
}

export interface CalendarItem {
  readonly calendar_id: string;
  readonly name: string;
  readonly template_code: TemplateCode;
  // Phút thế giới của ngày đầu tiên trên lịch.
  readonly anchor: number;
  readonly levels: readonly CalendarLevel[];
}

// Vị trí trên lịch: số của từng bậc, như `Position` của lõi.
export type Position = Readonly<Record<string, number>>;

export interface CursorPoint {
  readonly scene_id: string;
  readonly title: string;
  readonly world_min: number;
}

export type LeapChoice = "none" | "four" | "gregorian";

// Bảy việc sửa của lõi là sáu mục dưới đây và dựng lại từ mẫu.
export type BasicEdit =
  | { readonly kind: "rename"; readonly name: string }
  | {
      readonly kind: "rename_level";
      readonly level_id: string;
      readonly name: string;
    }
  | { readonly kind: "set_even"; readonly level_id: string; readonly n: number }
  | {
      readonly kind: "set_table";
      readonly level_id: string;
      readonly lengths: readonly number[];
      readonly remainder: number | null;
    }
  | {
      readonly kind: "set_leap";
      readonly level_id: string;
      readonly leap: LeapChoice;
    }
  | { readonly kind: "set_anchor"; readonly anchor: number };

export const LEAP_RULES: Readonly<Record<LeapChoice, readonly LeapRule[]>> = {
  none: [],
  four: [[4, 0, 1]],
  gregorian: [
    [4, 0, 1],
    [100, 0, -1],
    [400, 0, 1],
  ],
};

export const MINUTES_PER_HOUR = 60;
export const MINUTES_PER_DAY = 1_440;

// Miền số của lõi (P-M46 Bất biến 6).
export const LIMITS = {
  even: 1_000_000,
  length: 1_000_000_000,
  anchor: 10_000_000_000,
} as const;
const SCALE = 1_000_000;
const PRECISION_SLACK = 0.001;

export function canWrite(state: ViewState): boolean {
  return state !== "read_only" && state !== "locked" && state !== "busy";
}

export function findLevel(
  calendar: CalendarItem,
  levelId: string,
): CalendarLevel | undefined {
  return calendar.levels.find((level) => level.level_id === levelId);
}

export function leapChoice(rules: readonly LeapRule[]): LeapChoice {
  const wanted = JSON.stringify(rules);
  const choices = Object.keys(LEAP_RULES) as LeapChoice[];
  return (
    choices.find((key) => JSON.stringify(LEAP_RULES[key]) === wanted) ?? "none"
  );
}

// Nhuận chỉ có nghĩa ở bậc có độ dài thật và gom chẵn; năm Âm dương đã mang phần lẻ trong chính con số.
// Số lẻ mà đang có nhuận thì vẫn hiện, vì quy tắc đó vẫn được tính.
export function allowsLeap({ astro, spec }: CalendarLevel): boolean {
  return (
    astro !== null &&
    spec.kind === "even" &&
    (Number.isInteger(spec.n) || spec.leap.length > 0)
  );
}

export function applyEdit(calendar: CalendarItem, edit: BasicEdit) {
  if (edit.kind === "rename") return { ...calendar, name: edit.name };
  if (edit.kind === "set_anchor") return { ...calendar, anchor: edit.anchor };
  const levels = calendar.levels.map((level): CalendarLevel => {
    if (level.level_id !== edit.level_id) return level;
    const { spec } = level;
    if (edit.kind === "rename_level") return { ...level, name: edit.name };
    if (edit.kind === "set_table" && spec.kind === "table") {
      const { lengths, remainder } = edit;
      return { ...level, spec: { ...spec, lengths, remainder } };
    }
    if (edit.kind === "set_even" && spec.kind === "even")
      return { ...level, spec: { ...spec, n: edit.n } };
    if (edit.kind === "set_leap" && spec.kind === "even")
      return { ...level, spec: { ...spec, leap: LEAP_RULES[edit.leap] } };
    return level;
  });
  return { ...calendar, levels };
}

const within = (value: number, max: number) => value >= 1 && value <= max;

function evenProblem(n: number): string | null {
  if (!Number.isFinite(n) || n <= 0 || n > LIMITS.even) return "out_of_range";
  const units = Math.round(n * SCALE);
  if (Math.abs(n * SCALE - units) > PRECISION_SLACK) return "precision";
  return units === 0 ? "out_of_range" : null;
}

function tableProblem(
  calendar: CalendarItem,
  spec: Extract<LevelSpec, { kind: "table" }>,
): string | null {
  const { lengths, remainder } = spec;
  const parent = findLevel(calendar, spec.within)?.spec;
  if (
    lengths.length === 0 ||
    (remainder !== null && remainder >= lengths.length) ||
    parent?.kind !== "even" ||
    lengths.some((v) => !Number.isInteger(v) || !within(v, LIMITS.length))
  )
    return "out_of_range";
  const mean = parent.leap.reduce(
    (sum, [every, , add]) => sum + (add * SCALE) / every,
    Math.round(parent.n * SCALE),
  );
  const total = lengths.reduce((sum, length) => sum + length, 0);
  return total > mean / SCALE ? "exceeds_parent" : null;
}

// Chép thứ tự kiểm của lõi: neo, rồi bậc gom đều, rồi bậc bảng, mỗi nhóm theo mã bậc; dừng ở lỗi đầu tiên.
export function calendarErrors(calendar: CalendarItem): readonly FieldError[] {
  const fail = (field: string, reason_key: string) => [{ field, reason_key }];
  if (
    !Number.isFinite(calendar.anchor) ||
    Math.abs(calendar.anchor) > LIMITS.anchor
  )
    return fail("anchor.t", "out_of_range");
  const levels = [...calendar.levels].sort((a, b) =>
    a.level_id < b.level_id ? -1 : 1,
  );
  for (const { level_id, spec } of levels) {
    const reason = spec.kind === "even" ? evenProblem(spec.n) : null;
    if (reason) return fail(`levels.${level_id}.n`, reason);
  }
  for (const { level_id, spec } of levels) {
    const reason = spec.kind === "table" ? tableProblem(calendar, spec) : null;
    if (reason) return fail(`levels.${level_id}.lengths`, reason);
  }
  return [];
}

// Số viết kiểu Việt: phẩy là phần lẻ, chấm chỉ để tách hàng nghìn. Không đọc được thì trả `null`, không đoán.
const VIETNAMESE_NUMBER = /^-?(?:\d{1,3}(?:\.\d{3})+|\d+)(?:,\d+)?$/;

export function readNumber(text: string): number | null {
  const compact = text.replace(/\s/g, "");
  if (!VIETNAMESE_NUMBER.test(compact)) return null;
  return Number(compact.replaceAll(".", "").replace(",", "."));
}

// Cộng trừ theo phần triệu để 29,530589 không thành 30,530589000000002.
export function stepNumber(value: number, step: 1 | -1): number {
  return (Math.round(value * SCALE) + step * SCALE) / SCALE;
}

export interface DayTime {
  readonly before: boolean;
  readonly day: number;
  readonly hour: number;
  readonly minute: number;
}

// Từ mốc 0 trở đi ngày đếm từ 1; trước mốc 0 là khoảng cách tới mốc nên đếm từ 0.
export function toDayTime(worldMin: number): DayTime {
  const before = worldMin < 0;
  const total = before ? -Math.ceil(worldMin) : Math.floor(worldMin);
  const rest = total % MINUTES_PER_DAY;
  return {
    before,
    day: (total - rest) / MINUTES_PER_DAY + (before ? 0 : 1),
    hour: Math.floor(rest / MINUTES_PER_HOUR),
    minute: rest % MINUTES_PER_HOUR,
  };
}

export function fromDayTime({ before, day, hour, minute }: DayTime): number {
  const minutes = hour * MINUTES_PER_HOUR + minute;
  return before
    ? 0 - (day * MINUTES_PER_DAY + minutes)
    : (day - 1) * MINUTES_PER_DAY + minutes;
}

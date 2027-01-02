import type { JourGoal } from "../../types/gen/JourGoal";
// Quy tắc của hộp Mục tiêu viết ở mức Cơ bản (phiếu P-B72; A1.2 #118). Tên trường theo bảng `journey_goals`.

export interface JourneyGoal {
  readonly goal_id: string;
  readonly measure: "words" | "minutes" | "sessions" | "chapters";
  readonly scope_kind: "all" | "story" | "volume";
  readonly scope_id: string | null;
  readonly period_kind: "day" | "week" | "month" | "custom";
  readonly state: "active" | "paused" | "done" | "archived";
  readonly target: number;
  // Chỉ tiêu đã hẹn cho kỳ kế tiếp.
  readonly scheduled: {
    readonly target: number;
    readonly start_day: string;
  } | null;
  readonly pinned: boolean;
  readonly created_utc_ms: number;
}

// Hai cách đo và hai kỳ hộp «Mục tiêu viết…» đổi được ở mức Cơ bản (P-F51, ca 7).
export const SIMPLE_MEASURES = ["words", "minutes"] as const;
export const SIMPLE_PERIODS = ["day", "week"] as const;
export type SimpleMeasure = (typeof SIMPLE_MEASURES)[number];
export type SimplePeriod = (typeof SIMPLE_PERIODS)[number];

export interface SimpleGoal extends JourneyGoal {
  readonly measure: SimpleMeasure;
  readonly period_kind: SimplePeriod;
}

// Mục tiêu hộp sửa được: của đúng Truyện này, chưa Lưu trữ, kể cả đang tạm dừng. Có mục tiêu tiếng mỗi ngày thì hộp là
// của nó như trước P-F51; mục tiêu theo phút hay theo tuần đặt thêm ở nơi khác không khóa hộp.
export function simpleGoals(
  goals: readonly JourneyGoal[],
  story_id: string,
): readonly SimpleGoal[] {
  const simple = goals.filter(
    (goal): goal is SimpleGoal =>
      (SIMPLE_MEASURES as readonly string[]).includes(goal.measure) &&
      (SIMPLE_PERIODS as readonly string[]).includes(goal.period_kind) &&
      goal.scope_kind === "story" &&
      goal.scope_id === story_id &&
      goal.state !== "archived",
  );
  const daily = simple.filter(
    ({ measure, period_kind }) => measure === "words" && period_kind === "day",
  );
  return daily.length > 0 ? daily : simple;
}

// Nhận `800` hoặc `1.000`; dấu chấm chỉ để nhóm nghìn. Mọi dạng khác là `null`.
const TARGET = /^(?:[1-9]\d*|[1-9]\d{0,2}(?:\.\d{3})+)$/;

export function parseTarget(text: string): number | null {
  const trimmed = text.trim();
  if (!TARGET.test(trimmed)) return null;
  const value = Number(trimmed.replaceAll(".", ""));
  return Number.isSafeInteger(value) ? value : null;
}

// Điều đang nhập trong hộp; hộp mở lại sau lượt ghi lỗi nhận lại đúng như vậy.
export interface GoalDraft {
  readonly text: string;
  readonly measure: SimpleMeasure;
  readonly period: SimplePeriod;
  // «Áp từ» kỳ này: «hôm nay», «tuần này».
  readonly now: boolean;
}

// `update` với `applied_day` là đổi ngay trong kỳ này, từ ngày đó; `null` là hẹn sang kỳ kế tiếp.
// `replace`: đổi cách đo hay kỳ thì đặt mục tiêu mới rồi bỏ mục tiêu cũ; mục tiêu cũ lấy lại được.
export type GoalChange =
  | {
      readonly kind: "create" | "archive" | "pause" | "resume";
      readonly goal: SimpleGoal;
    }
  | {
      readonly kind: "update";
      readonly goal: SimpleGoal;
      readonly applied_day: string | null;
    }
  | {
      readonly kind: "replace";
      readonly goal: SimpleGoal;
      readonly previous: SimpleGoal;
    };

// Đổi chỉ tiêu áp từ `start_day` (kỳ kế tiếp) và thay lần hẹn đang có. Đặt lại đúng số hôm nay nghĩa là bỏ lần hẹn.
export const scheduleTarget = (
  goal: SimpleGoal,
  target: number,
  start_day: string,
): SimpleGoal => ({
  ...goal,
  scheduled: target === goal.target ? null : { target, start_day },
});

// Số điền sẵn của bản sao khi chưa có mục tiêu.
export const SUGGESTED_TARGET = 800;

export function storyGoals(items: JourGoal[], story: string) {
  const goals: JourneyGoal[] = [];
  for (const item of items) {
    const { scope, waiting } = item;
    if (scope === "all" || !("story" in scope)) continue;
    goals.push({
      ...item,
      scope_kind: "story",
      scope_id: scope.story,
      period_kind: item.period,
      scheduled: waiting?.target === item.target ? null : waiting,
    });
  }
  return simpleGoals(goals, story);
}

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
}

// Mục tiêu ngày: đo tiếng, theo ngày, của đúng Truyện này, chưa Lưu trữ, kể cả đang tạm dừng.
export const dailyGoals = (
  goals: readonly JourneyGoal[],
  story_id: string,
): readonly JourneyGoal[] =>
  goals.filter(
    (goal) =>
      goal.measure === "words" &&
      goal.period_kind === "day" &&
      goal.scope_kind === "story" &&
      goal.scope_id === story_id &&
      goal.state !== "archived",
  );

// Nhận `800` hoặc `1.000`; dấu chấm chỉ để nhóm nghìn. Mọi dạng khác là `null`.
const TARGET = /^(?:[1-9]\d*|[1-9]\d{0,2}(?:\.\d{3})+)$/;

export function parseTarget(text: string): number | null {
  const trimmed = text.trim();
  if (!TARGET.test(trimmed)) return null;
  const value = Number(trimmed.replaceAll(".", ""));
  return Number.isSafeInteger(value) ? value : null;
}

export type GoalChange =
  | { readonly kind: "create"; readonly goal: JourneyGoal }
  | { readonly kind: "update"; readonly goal: JourneyGoal }
  | { readonly kind: "archive"; readonly goal: JourneyGoal };

// Đổi chỉ tiêu áp từ `start_day` (ngày kế tiếp) và thay lần hẹn đang có. Đặt lại đúng số hôm nay nghĩa là bỏ lần hẹn.
export const scheduleTarget = (
  goal: JourneyGoal,
  target: number,
  start_day: string,
): JourneyGoal => ({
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
  return dailyGoals(goals, story);
}

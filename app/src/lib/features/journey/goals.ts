import type { JourGoal } from "../../types/gen/JourGoal";
import type { JourGoalProgressGetRes } from "../../types/gen/JourGoalProgressGetRes";
import { t } from "../../i18n/translate";
import { dayLabel, formatNumber } from "./labels";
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

export function goalMessage({ kind, goal }: GoalChange, today: string): string {
  if (kind === "archive") return t("journey.goal.archived_done");
  if (kind === "create")
    return t("journey.goal.set_done", { count: formatNumber(goal.target) });
  return goal.scheduled
    ? t("journey.goal.scheduled_done", {
        count: formatNumber(goal.scheduled.target),
        day: dayLabel(goal.scheduled.start_day, today),
      })
    : t("journey.goal.kept_done", { count: formatNumber(goal.target) });
}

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

export function progressLabel(progress: JourGoalProgressGetRes, day: string) {
  const row = progress.days.find((d) => d.day === day);
  if (row?.status === "paused") return t("journey.goal.paused");
  if (row?.status !== "measured" || row.value === null)
    return t("journey.goal.unmeasured");
  return t(
    row.value >= progress.target
      ? "journey.goal.reached"
      : "journey.goal.today",
    { a: formatNumber(row.value), b: formatNumber(progress.target) },
  );
}

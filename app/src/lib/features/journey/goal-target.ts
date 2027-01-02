// «Áp từ» khi sửa số của mục tiêu đang có (phiếu P-U13): đổi ngay trong kỳ này hoặc từ kỳ kế tiếp, và câu nói trước kết quả.
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import type { JourGoalDay } from "../../types/gen/JourGoalDay";
import type { OpId } from "../../types/gen/OpId";
import { t } from "../../i18n/translate";
import { answered } from "../../workspace/idea-writes";
import type { SimpleGoal, SimplePeriod } from "./goals";
import { addDays, nextPeriodStart, periodStart } from "./journey";
import { dayLabel, formatNumber } from "./labels";

// Các ngày của kỳ đang chạy, như `jour_goal_progress_get` trả.
export type GoalDays = readonly JourGoalDay[];

// Ngày sớm nhất trong kỳ này mà số mới áp được. Lõi chỉ đổi đoạn đang áp: không lùi qua ngày đặt mục tiêu, ngày tạm dừng
// hay lần đổi số trước trong kỳ.
export function firstApplyDay(
  period: SimplePeriod,
  days: GoalDays,
  today: string,
): string {
  const start = periodStart(period, today);
  const known = days.filter(({ day }) => day >= start && day <= today);
  return known.reduce((from, { day, segment_target }, index) => {
    const before = known[index - 1];
    return before &&
      before.status !== "paused" &&
      before.segment_target === segment_target
      ? from
      : day;
  }, start);
}

// Một lượt đổi số ngay trong kỳ. Mỗi ngày có sẵn `op_id` riêng, nên gửi lại sau khi mất phản hồi là đúng các yêu cầu cũ.
export interface TargetNow {
  readonly goal_id: string;
  readonly today: string;
  readonly target: number;
  readonly steps: readonly { readonly op_id: OpId; readonly day: string }[];
}

export function targetNow(
  goal: SimpleGoal,
  target: number,
  days: GoalDays,
  today: string,
): TargetNow {
  const steps = [];
  // Đang tạm dừng thì số mới chờ tới lúc tiếp tục.
  const from =
    goal.state === "paused"
      ? today
      : firstApplyDay(goal.period_kind, days, today);
  for (let day = from; day <= today; day = addDays(day, 1))
    steps.push({ op_id: newOpId(), day });
  return { goal_id: goal.goal_id, today, target, steps };
}

// Tạm dừng rồi tiếp tục trong cùng ngày mở đoạn mới mà số đo từng ngày không cho thấy; lõi từ chối thì lùi tới ngày sau.
// Trả ngày số mới thật sự áp.
export async function sendTargetNow(
  app: Pick<AppCommands, "jourGoalTargetSet">,
  { goal_id, today, target, steps }: TargetNow,
): Promise<string> {
  for (const { op_id, day } of steps)
    try {
      await answered(
        app.jourGoalTargetSet({
          op_id,
          goal_id,
          today,
          effective_day: day,
          target,
        }),
      );
      return day;
    } catch (e) {
      if (day === today || !isAppError(e) || e.code !== "input.invalid")
        throw e;
    }
  return today;
}

// Chỉ tiêu của kỳ này sau khi đổi từ `from`: chia theo ngày, bỏ ngày tạm dừng và ngày tắt ghi, làm tròn lên như lõi.
function wholeTarget(
  days: GoalDays,
  target: number,
  from: string,
  length: number,
): number {
  const running = days.filter(({ status }) => status !== "paused");
  const recorded = running.filter(({ status }) => status !== "recording_off");
  const sum = (recorded.length ? recorded : running).reduce(
    (total, { day, segment_target }) =>
      total + (day < from ? segment_target : target),
    0,
  );
  return Math.ceil(sum / length);
}

// Nói trước kết quả của lựa chọn đang có.
export function applyText(
  goal: SimpleGoal,
  target: number,
  now: boolean,
  days: GoalDays,
  today: string,
): string {
  const { period_kind: period, measure } = goal;
  const number = formatNumber(target);
  if (!now)
    return t(`journey.goal.apply_next.${period}`, {
      current: formatNumber(goal.target),
      target: number,
      day: dayLabel(nextPeriodStart(period, today), today),
    });
  if (goal.state === "paused")
    return t("journey.goal.apply_paused", { target: number });
  const from = firstApplyDay(period, days, today);
  const start = periodStart(period, today);
  if (from === start)
    return t(`journey.goal.apply_now.${period}`, { target: number });
  const end = nextPeriodStart(period, today);
  const shown = days.filter(({ day }) => day >= start && day < end);
  return t("journey.goal.apply_now.week_part", {
    target: number,
    day: dayLabel(from, today),
    count: formatNumber(wholeTarget(shown, target, from, 7)),
    unit: t(`journey.goal.unit.${measure}`),
  });
}

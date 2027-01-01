// Mục tiêu hôm nay trên thanh trạng thái (phiếu P-E26): mục tiêu ngày hoặc tuần đã ghim của Truyện đang viết, không có thì của
// cả Thư viện. Phạm vi trống của lệnh ghim trả mục tiêu của mọi Truyện, nên lọc ở đây.
import type { WritingCommands } from "../lib/bridge/commands";
import type { ScopeFeatures } from "../lib/bridge/scope-features";
import { localDay } from "../lib/features/journey/journey";
import { formatNumber, progressLabel } from "../lib/features/journey/labels";
import { t } from "../lib/i18n/translate";
import type { StoryId } from "../lib/types/gen/StoryId";
import { periodCount } from "../lib/features/journey/period-count";
import { pickTodayGoal } from "./pick-goal";

// `null` khi tắt Hành trình viết hoặc không có mục tiêu nào hợp.
export async function readTodayGoal(
  commands: Pick<
    WritingCommands,
    "jourGoalPinList" | "jourGoalProgressGet" | "libShelfList"
  >,
  features: Pick<ScopeFeatures, "isEnabled">,
  story: StoryId | null,
  now: Date,
): Promise<string | null> {
  if (!(await goalsEnabled(commands, features))) return null;
  const day = localDay(now.getTime());
  const { pins } = await commands.jourGoalPinList({ today: day });
  const goal = pickTodayGoal(pins, story);
  if (goal === null) return null;
  const progress = await commands.jourGoalProgressGet({
    goal_id: goal.goal_id,
    day,
    tz_offset_min: -now.getTimezoneOffset(),
  });
  const count = periodCount(progress, day);
  if (count === null) return progressLabel(progress, day);
  const text = t(`resume.status.goal.${goal.measure}`, {
    a: formatNumber(Math.floor(count.value)),
    b: formatNumber(progress.target),
  });
  const whole =
    goal.period === "week" ? t("resume.status.goal.this_week", { text }) : text;
  return count.partial
    ? t("resume.status.goal.partial", { text: whole })
    : whole;
}

// Lõi hỏi `jour.goal` ở Thư viện, không ở Truyện (P-F51, ca 8b, 8c): thanh hiện đúng khi lõi còn cho đặt mục tiêu.
async function goalsEnabled(
  commands: Pick<WritingCommands, "libShelfList">,
  features: Pick<ScopeFeatures, "isEnabled">,
): Promise<boolean> {
  const { library_id: id } = await commands.libShelfList({
    title_filter: null,
    sort: null,
    offset: 0,
    limit: 1,
  });
  return (
    id !== null && features.isEnabled({ kind: "library", id }, "jour.goal")
  );
}

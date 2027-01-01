import type { JourGoal } from "../lib/types/gen/JourGoal";
import type { JourGoalPin } from "../lib/types/gen/JourGoalPin";
import type { StoryId } from "../lib/types/gen/StoryId";

// Mục đứng đầu theo thứ tự ghim, theo ngày hoặc theo tuần (P-F51, ca 4). Đo bằng phiên hoặc Chương thì bỏ qua trên thanh.
export function pickTodayGoal(
  pins: readonly JourGoalPin[],
  story: StoryId | null,
): JourGoal | null {
  const shown = pins
    .toSorted((a, b) => a.sort - b.sort)
    .map(({ goal }) => goal)
    .filter(
      ({ period, measure, state }) =>
        (period === "day" || period === "week") &&
        (measure === "words" || measure === "minutes") &&
        state !== "archived",
    );
  const own = shown.find(
    ({ scope }) =>
      story !== null &&
      scope !== "all" &&
      "story" in scope &&
      scope.story === story,
  );
  return own ?? shown.find(({ scope }) => scope === "all") ?? null;
}

import type { JourGoal } from "../lib/types/gen/JourGoal";
import type { JourGoalPin } from "../lib/types/gen/JourGoalPin";
import type { StoryId } from "../lib/types/gen/StoryId";

// Mục đứng đầu theo thứ tự ghim. Đo bằng phiên hoặc Chương thì bỏ qua trên thanh.
export function pickTodayGoal(
  pins: readonly JourGoalPin[],
  story: StoryId | null,
): JourGoal | null {
  const daily = pins
    .toSorted((a, b) => a.sort - b.sort)
    .map(({ goal }) => goal)
    .filter(
      ({ period, measure, state }) =>
        period === "day" &&
        (measure === "words" || measure === "minutes") &&
        state !== "archived",
    );
  const own = daily.find(
    ({ scope }) =>
      story !== null &&
      scope !== "all" &&
      "story" in scope &&
      scope.story === story,
  );
  return own ?? daily.find(({ scope }) => scope === "all") ?? null;
}

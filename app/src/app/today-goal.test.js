import assert from "node:assert/strict";
import { test } from "node:test";
import { periodCount } from "../lib/features/journey/period-count.ts";
import { pickTodayGoal } from "./pick-goal.ts";

const day = (day, status, value) => ({ day, status, value, segment_target: 1 });
const pin = (sort, goal) => ({
  sort,
  goal: {
    measure: "words",
    period: "day",
    state: "active",
    scope: "all",
    ...goal,
  },
});

// Nghiệm thu P-F51 ca 2: tuần cộng các ngày đã đo tới hôm nay, không lấy ngày sau.
test("a weekly count adds the measured days up to today", () => {
  const days = [
    day("2026-12-28", "measured", 700),
    day("2026-12-29", "measured", 500),
    day("2026-12-30", "measured", 0),
  ];
  assert.deepEqual(periodCount({ days }, "2026-12-29"), {
    value: 1200,
    partial: false,
  });
});

// Nghiệm thu P-F51 ca 5b, 5d: ngày tắt ghi có số thì cộng; không có số thì chỉ làm kỳ thiếu, không thành 0.
test("days without recording never read as zero", () => {
  const off = day("2026-12-28", "recording_off", null);
  assert.equal(periodCount({ days: [off] }, off.day), null);
  assert.deepEqual(
    periodCount(
      { days: [off, day("2026-12-29", "partially_unmeasured", 200)] },
      "2026-12-29",
    ),
    { value: 200, partial: true },
  );
});

test("a goal paused today has no count, a past pause does not make it partial", () => {
  const paused = day("2026-12-28", "paused", null);
  const written = day("2026-12-29", "measured", 40);
  assert.equal(periodCount({ days: [paused] }, paused.day), null);
  assert.deepEqual(periodCount({ days: [paused, written] }, written.day), {
    value: 40,
    partial: false,
  });
});

// Nghiệm thu P-F51 ca 4: mục ghim đầu tiên, cả mục tiêu tuần; tháng và Chương không lên thanh.
test("the first pinned goal may be weekly", () => {
  const pins = [
    pin(2, { goal_id: "day" }),
    pin(1, { goal_id: "week", period: "week" }),
    pin(0, { goal_id: "chapters", measure: "chapters", period: "week" }),
  ];
  assert.equal(pickTodayGoal(pins, null).goal_id, "week");
  assert.equal(pickTodayGoal([pin(0, { period: "month" })], null), null);
});

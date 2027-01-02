import assert from "node:assert/strict";
import { test } from "node:test";
import {
  LIVE_STATUS_ITEMS,
  STATUS_ITEMS as BAR,
} from "../lib/features/resume/status.ts";
import {
  readStatusItems,
  STATUS_ITEMS,
  writeStatusItems,
} from "../lib/features/settings-general/status-codes.ts";
import { pickTodayGoal } from "./pick-goal.ts";

// Phiếu P-E26: thanh trạng thái, Cài đặt và `ui.status_items` dùng một bộ mã.

test("the bar and Settings share one set of codes, three without data stay out", () => {
  assert.deepEqual([...BAR].sort(), [...STATUS_ITEMS].sort());
  assert.equal(LIVE_STATUS_ITEMS.length, 10);
  for (const id of ["language", "ideas", "session_time"])
    assert.equal(LIVE_STATUS_ITEMS.includes(id), false);
});

test("a rewrite keeps the codes that have no data yet and drops unknown ones", () => {
  const items = readStatusItems("words,language,unknown_code");
  assert.equal(items.words, true);
  assert.equal(items.paragraph, false);
  assert.equal(
    writeStatusItems({ ...items, today_goal: true }),
    "words,language,today_goal",
  );
  assert.equal(writeStatusItems(readStatusItems("")), "");
  assert.equal(readStatusItems(null), null);
});

const pin = (id, sort, scope, extra = {}) => ({
  sort,
  goal: {
    goal_id: id,
    scope,
    period: "day",
    measure: "words",
    state: "active",
    target: 800,
    ...extra,
  },
});
const picked = (pins, story = "a") =>
  pickTodayGoal(pins, story)?.goal_id ?? null;

test("today's goal is the first pinned daily or weekly goal of this story, else of the library", () => {
  const library = pin("library", 0, "all");
  const own = pin("own", 2, { story: "a" });
  assert.equal(picked([library, own]), "own");
  assert.equal(picked([own, pin("first", 1, { story: "a" })]), "first");
  assert.equal(picked([library, pin("other", 1, { story: "b" })]), "library");
  // Kho chỉ có mục tiêu của Truyện khác: không hiện nhầm.
  assert.equal(picked([pin("other", 0, { story: "b" })]), null);
  assert.equal(picked([own], null), null);
  assert.equal(picked([library], null), "library");
  // P-F51 ca 4: mục tiêu tuần cũng lên thanh.
  assert.equal(
    picked([own, pin("week", 1, { story: "a" }, { period: "week" })]),
    "week",
  );
  for (const extra of [
    { measure: "sessions" },
    { measure: "chapters" },
    { period: "month" },
    { state: "archived" },
  ])
    assert.equal(picked([pin("skip", 0, { story: "a" }, extra)]), null);
  assert.equal(picked([pin("volume", 0, { volume: "v" })]), null);
});

import assert from "node:assert/strict";
import { test } from "node:test";
import { dailyGoals, parseTarget, scheduleTarget } from "./goals.ts";
import {
  addDays,
  applyMilestoneAction,
  gapsIn,
  milestonesIn,
  outputIn,
  periodRange,
  sessionRows,
  sessionsIn,
  stageTotals,
  volumeScope,
} from "./journey.ts";

const session = (id, day, extra = {}) => ({
  session_id: id,
  local_day: day,
  started_utc_ms: Date.parse(`${day}T10:00:00Z`),
  active_ms: 60_000,
  scope_id: "s",
  doc_id: "c1",
  words: [{ day, words: 10 }],
  ...extra,
});

const data = (extra = {}) => ({
  today: "2026-11-23",
  story_id: "s",
  docs: [
    { doc_id: "c1", volume_id: "v1" },
    { doc_id: "c2", volume_id: "v2" },
    { doc_id: "d", volume_id: null },
  ],
  sessions: [],
  gaps: [],
  milestones: [],
  stages: [],
  ...extra,
});
const current = (scope) => ({ scope, period: "current" });

test("a period is seven days, the current one ending today", () => {
  assert.deepEqual(periodRange("2026-11-23", "current"), {
    from_day: "2026-11-17",
    through_day: "2026-11-23",
  });
  assert.deepEqual(periodRange("2026-11-23", "previous"), {
    from_day: "2026-11-10",
    through_day: "2026-11-16",
  });
  assert.equal(addDays("2026-12-31", 1), "2027-01-01");
});

test("sessions are filtered by scope, newest first", () => {
  const view = data({
    sessions: [
      session("a", "2026-11-17"),
      session("b", "2026-11-18", { doc_id: "c2" }),
      session("draft", "2026-11-19", { doc_id: "d", scope_id: null }),
      session("other", "2026-11-20", { scope_id: "x" }),
      session("old", "2026-11-16"),
    ],
  });
  const ids = (scope) =>
    sessionsIn(view, current(scope)).map((item) => item.session_id);
  assert.deepEqual(ids("all"), ["other", "draft", "b", "a"]);
  assert.deepEqual(ids("story"), ["b", "a"]);
  assert.deepEqual(ids(volumeScope("v2")), ["b"]);
  assert.deepEqual(ids("standalone"), ["draft"]);
});

test("a session across midnight is one session with words on two days", () => {
  const night = session("n", "2026-11-16", {
    words: [
      { day: "2026-11-16", words: 120 },
      { day: "2026-11-17", words: 130 },
    ],
  });
  const view = data({ sessions: [night] });
  const before = outputIn(view, { scope: "story", period: "previous" });
  assert.equal(before.words, 120);
  assert.equal(before.active_sessions, 1);
  // Phần sau nửa đêm rơi vào kỳ kế, phiên vẫn thuộc ngày bắt đầu.
  const after = outputIn(view, current("story"));
  assert.equal(after.words, 130);
  assert.equal(after.active_sessions, 0);
});

test("output keeps zero, unmeasured and missing data apart", () => {
  const view = data({
    sessions: [
      session("a", "2026-11-17", { words: [{ day: "2026-11-17", words: 0 }] }),
      session("b", "2026-11-18", { active_ms: null }),
    ],
    gaps: [{ from_day: "2026-11-19", through_day: "2026-11-20" }],
  });
  const output = outputIn(view, current("story"));
  assert.deepEqual(
    output.days.map((item) => item.words),
    [0, 10, null],
  );
  assert.equal(output.words, 10);
  assert.equal(output.active_sessions, 1);
  assert.deepEqual(gapsIn(view, current("standalone")), []);
});

test("a gap is cut to the period", () => {
  const view = data({
    gaps: [{ from_day: "2026-11-15", through_day: "2026-11-18" }],
  });
  assert.deepEqual(gapsIn(view, current("story")), [
    { from_day: "2026-11-17", through_day: "2026-11-18" },
  ]);
});

test("gaps sit between sessions and never appear before their turn", () => {
  const sessions = [
    session("c", "2026-11-21"),
    session("b", "2026-11-18"),
    session("a", "2026-11-17"),
  ];
  const gaps = [{ from_day: "2026-11-19", through_day: "2026-11-20" }];
  const keys = (limit) =>
    sessionRows(sessions, gaps, limit).map((row) => row.key);
  assert.deepEqual(keys(1), ["c"]);
  assert.deepEqual(keys(2), ["c", "gap-2026-11-19", "b"]);
  assert.deepEqual(keys(24), ["c", "gap-2026-11-19", "b", "a"]);
  assert.deepEqual(
    sessionRows([], gaps, 24).map((row) => row.key),
    ["gap-2026-11-19"],
  );
});

test("milestones follow the scope and use the day reached first", () => {
  const item = (id, scope, reached_day, extra = {}) => ({
    milestone_id: id,
    name: id,
    scope,
    reached_day,
    hidden: false,
    pinned: false,
    created_utc_ms: Date.parse("2026-11-20T10:00:00Z"),
    ...extra,
  });
  const view = data({
    milestones: [
      item("reached", { story: "s" }, "2026-11-01"),
      item("mine", "personal", null),
      item("story", { story: "s" }, null),
      item("hidden", { story: "s" }, null, { hidden: true, pinned: true }),
    ],
  });
  const ids = (scope, hidden = false) =>
    milestonesIn(view, scope, hidden).map((row) => row.milestone_id);
  assert.deepEqual(ids("all"), ["mine", "story", "reached"]);
  assert.deepEqual(ids("story"), ["story", "reached"]);
  assert.deepEqual(ids("standalone"), []);
  assert.deepEqual(ids("story", true), ["hidden"]);
  const shown = applyMilestoneAction(view.milestones, {
    kind: "hide",
    milestone_id: "hidden",
    hidden: false,
  });
  assert.equal(shown.at(-1).hidden, false);
  assert.equal(shown.at(-1).pinned, true);
});

test("stage totals add volumes up and are absent for drafts", () => {
  const view = data({
    stages: [
      { volume_id: "v1", stage: "draft_done", count: 7 },
      { volume_id: "v2", stage: "draft_done", count: 5 },
    ],
  });
  assert.equal(stageTotals(view, "story")[0].count, 12);
  assert.equal(stageTotals(view, volumeScope("v2"))[0].count, 5);
  assert.equal(stageTotals(view, "standalone"), null);
});

test("a target is a positive whole number, dots only group thousands", () => {
  assert.equal(parseTarget("800"), 800);
  assert.equal(parseTarget(" 1.000 "), 1000);
  assert.equal(parseTarget("1.000.000"), 1_000_000);
  for (const text of [
    "",
    "0",
    "0.800",
    "-5",
    "−5",
    "12a",
    "1,5",
    "1.00",
    "1 000",
    "1000.000",
    "99999999999999999",
  ])
    assert.equal(parseTarget(text), null, text);
});

test("only word goals per day of this very story count", () => {
  const goal = (extra) => ({
    measure: "words",
    period_kind: "day",
    scope_kind: "story",
    scope_id: "s",
    state: "active",
    ...extra,
  });
  const counted = [goal({}), goal({ state: "paused" })];
  const others = [
    goal({ measure: "minutes" }),
    goal({ period_kind: "week" }),
    goal({ scope_kind: "all", scope_id: null }),
    goal({ scope_id: "x" }),
    goal({ state: "archived" }),
  ];
  assert.deepEqual(dailyGoals([...others, ...counted], "s"), counted);
});

test("a new target replaces the scheduled one", () => {
  const goal = { target: 800, scheduled: null };
  const first = scheduleTarget(goal, 1000, "2026-11-24");
  assert.deepEqual(first.scheduled, {
    target: 1000,
    start_day: "2026-11-24",
  });
  assert.equal(first.target, 800);
  assert.equal(
    scheduleTarget(first, 1200, "2026-11-24").scheduled.target,
    1200,
  );
  assert.equal(scheduleTarget(first, 800, "2026-11-24").scheduled, null);
});

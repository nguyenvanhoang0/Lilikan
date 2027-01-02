import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { simpleGoals, parseTarget, scheduleTarget } from "./goals.ts";
import {
  addDays,
  applyMilestoneAction,
  milestonesIn,
  nextPeriodStart,
  periodRange,
  periodWith,
  sessionDocs,
  sessionRows,
  stageTotals,
  stepPeriod,
  unmeasuredRanges,
  volumeScope,
} from "./journey.ts";

// `sample-rules.ts` import tệp khác không kèm đuôi nên phải qua Vite.
let server;
let gapsIn, outputIn, sessionsIn, writtenAsDraft;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-journey-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ gapsIn, outputIn, sessionsIn, writtenAsDraft } = await server.ssrLoadModule(
    "/src/lib/features/journey/sample-rules.ts",
  ));
});

after(() => server.close());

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
const current = (scope) => ({ scope, through: null });
const request = (scope, through = null) => ({
  scope,
  include_wiki: false,
  ...periodRange("2026-11-23", through),
});

test("a period is seven days, the current one ending today", () => {
  assert.deepEqual(periodRange("2026-11-23", null), {
    from_day: "2026-11-17",
    through_day: "2026-11-23",
  });
  assert.deepEqual(periodRange("2026-11-23", "2026-11-16"), {
    from_day: "2026-11-10",
    through_day: "2026-11-16",
  });
  assert.equal(addDays("2026-12-31", 1), "2027-01-01");
});

// Nghiệm thu P-F49, ca 1, 2: lùi, tiến từng bảy ngày, kỳ sau không vượt quá hôm nay.
test("periods step by seven days and never pass today", () => {
  const today = "2026-12-30";
  const week = stepPeriod(today, null, -1);
  assert.equal(week, "2026-12-23");
  assert.equal(stepPeriod(today, week, 1), null);
  // Kỳ mở từ «Xem 29/11–05/12» không thẳng hàng với hôm nay.
  assert.equal(stepPeriod(today, "2026-12-05", 1), "2026-12-12");
  assert.equal(stepPeriod(today, "2026-12-26", 1), null);
  assert.equal(periodWith(today, "2026-12-05"), "2026-12-05");
  assert.equal(periodWith(today, "2026-12-24"), null);
  assert.equal(periodWith(today, "2026-12-23"), "2026-12-23");
});

// Nghiệm thu P-F49, ca 4: bài đổi nơi giữa phiên chỉ kể tên một lần, giữ thứ tự của lõi.
test("a doc moved during a session is named once", () => {
  const docs = [
    { doc_id: "b", story_id: "s" },
    { doc_id: "a", story_id: "s" },
    { doc_id: "b", story_id: null },
  ];
  assert.deepEqual(sessionDocs({ docs }), docs.slice(0, 2));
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

// Nghiệm thu P-C44 phần 2, ca 4: bài viết lúc còn là bản thảo độc lập, nay thuộc Quyển 2 của Truyện.
test("a session in a draft follows the draft into the story", () => {
  const view = data({
    docs: [
      { doc_id: "moved", story_id: "s", volume_id: "v2" },
      { doc_id: "d", story_id: null, volume_id: null },
    ],
    sessions: [
      session("moved", "2026-11-19", { doc_id: "moved", scope_id: null }),
      session("draft", "2026-11-18", { doc_id: "d", scope_id: null }),
      session("gone", "2026-11-17", { doc_id: "gone", scope_id: null }),
    ],
  });
  const ids = (scope) =>
    sessionsIn(view, current(scope)).map((item) => item.session_id);
  assert.deepEqual(ids("story"), ["moved"]);
  assert.deepEqual(ids(volumeScope("v2")), ["moved"]);
  assert.deepEqual(ids("standalone"), ["draft", "gone"]);
  assert.deepEqual(
    view.sessions.map((item) => writtenAsDraft(view, item)),
    [true, false, false],
  );
});

test("a session across midnight is one session with words on two days", () => {
  const night = session("n", "2026-11-16", {
    words: [
      { day: "2026-11-16", words: 120 },
      { day: "2026-11-17", words: 130 },
    ],
  });
  const view = data({ sessions: [night] });
  const before = outputIn(view, request("story", "2026-11-16"));
  assert.equal(before.total.words, 120);
  assert.equal(before.total.sessions, 1);
  // Phần sau nửa đêm rơi vào kỳ kế, phiên vẫn thuộc ngày bắt đầu.
  const after = outputIn(view, request("story"));
  assert.equal(after.total.words, 130);
  assert.equal(after.total.sessions, 0);
});

test("output keeps zero, unmeasured and missing data apart", () => {
  const view = data({
    sessions: [
      session("a", "2026-11-17", { words: [{ day: "2026-11-17", words: 0 }] }),
      session("b", "2026-11-18", { active_ms: null }),
      session("c", "2026-11-21"),
    ],
    gaps: [
      { from_day: "2026-11-19", through_day: "2026-11-20" },
      { from_day: "2026-11-21", through_day: "2026-11-21" },
    ],
  });
  const output = outputIn(view, request("story"));
  assert.deepEqual(
    output.days.map((item) => [item.amounts.words, item.status]),
    [
      [0, "measured"],
      [10, "measured"],
      [null, "unmeasured"],
      [null, "unmeasured"],
      [10, "partially_measured"],
      [0, "measured"],
      [0, "measured"],
    ],
  );
  assert.deepEqual(output.total, { words: 20, minutes: null, sessions: 2 });
  assert.deepEqual(unmeasuredRanges(output.days), [
    { from_day: "2026-11-19", through_day: "2026-11-20" },
  ]);
  // Phút của Quyển luôn trống, không phải 0.
  assert.equal(outputIn(view, request(volumeScope("v1"))).total.minutes, null);
  assert.deepEqual(gapsIn(view, current("standalone")), []);
});

test("a day filter narrows the list until the period moves past it", () => {
  const view = data({
    sessions: [session("a", "2026-11-17"), session("b", "2026-11-18")],
  });
  const filter = { ...current("story"), day: { day: "2026-11-17" } };
  const ids = (today) =>
    sessionsIn({ ...view, today }, filter).map((item) => item.session_id);
  assert.deepEqual(ids("2026-11-23"), ["a"]);
  // Qua nửa đêm, 17/11 rơi khỏi kỳ nên màn trở lại cả kỳ.
  assert.deepEqual(ids("2026-11-24"), ["b"]);
});

test("the profile part joins the total only in the wiki view", () => {
  const view = data({
    sessions: [session("a", "2026-11-17")],
    gaps: [{ from_day: "2026-11-18", through_day: "2026-11-18" }],
  });
  const wiki = [{ day: "2026-11-18", words: 300, minutes: 15 }];
  const story = outputIn(view, request("story"), wiki);
  assert.deepEqual(story.total, { words: 10, minutes: 1, sessions: 1 });
  assert.equal(story.days[1].status, "unmeasured");
  const both = outputIn(
    view,
    { ...request("story"), include_wiki: true },
    wiki,
  );
  assert.deepEqual(both.total, {
    words: 310,
    minutes: 16,
    sessions: 1,
    wiki_words: 300,
    wiki_minutes: 15,
  });
  assert.equal(both.days[1].status, "partially_measured");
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

test("the dialog edits words or minutes, per day or week, of this very story", () => {
  const goal = (extra) => ({
    measure: "words",
    period_kind: "day",
    scope_kind: "story",
    scope_id: "s",
    state: "active",
    ...extra,
  });
  const daily = [goal({}), goal({ state: "paused" })];
  const simple = [
    goal({ measure: "minutes" }),
    goal({ period_kind: "week", state: "paused" }),
  ];
  const others = [
    goal({ measure: "sessions" }),
    goal({ measure: "chapters" }),
    goal({ period_kind: "month" }),
    goal({ scope_kind: "all", scope_id: null }),
    goal({ scope_id: "x" }),
    goal({ state: "archived" }),
  ];
  assert.deepEqual(simpleGoals([...others, ...simple], "s"), simple);
  // Mục tiêu tiếng mỗi ngày đứng trước: mục tiêu khác đặt thêm không khóa hộp.
  assert.deepEqual(simpleGoals([...others, ...simple, ...daily], "s"), daily);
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

// Nghiệm thu P-F51, ca 2: kỳ kế tiếp của tuần là thứ Hai, như `GoalPeriod::bounds` của lõi.
test("the next week starts on Monday", () => {
  assert.equal(nextPeriodStart("day", "2026-12-31"), "2027-01-01");
  assert.equal(nextPeriodStart("week", "2026-12-28"), "2027-01-04");
  assert.equal(nextPeriodStart("week", "2027-01-01"), "2027-01-04");
  assert.equal(nextPeriodStart("week", "2027-01-03"), "2027-01-04");
});

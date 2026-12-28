import assert from "node:assert/strict";
import { test } from "node:test";
import { LUNAR_CALENDAR, inferEnd } from "./sample-rules.ts";
import {
  axisPoints,
  axisStops,
  draftFrom,
  markFrom,
  minuteAt,
  readDraft,
  spanOf,
  unitAt,
  worldParts,
} from "./world-time.ts";

// Hộp Gắn thời gian và trục thời gian thế giới (phiếu P-E23), phần hàm thuần.

const CALENDARS = [LUNAR_CALENDAR];
const lunar = (...values) => ({
  method: LUNAR_CALENDAR.calendar_id,
  before: false,
  values: Object.fromEntries(
    ["nam", "thang", "ngay", "gio", "phut"].map((id, i) => [
      id,
      values[i] ?? "",
    ]),
  ),
  held: null,
});
const world = (day, hour = "", minute = "", before = false) => ({
  method: "world",
  before,
  values: { day, hour, minute },
  held: null,
});
const minute = (draft) => readDraft(draft, CALENDARS).minute;
const error = (draft) => readDraft(draft, CALENDARS).error;

test("counts world days from 1 and keeps the sign before the origin", () => {
  assert.deepEqual(worldParts(0), { before: false, day: 1, hour: 0, min: 0 });
  assert.deepEqual(worldParts(1440), {
    before: false,
    day: 2,
    hour: 0,
    min: 0,
  });
  assert.deepEqual(worldParts(-1), { before: true, day: 0, hour: 0, min: 1 });
  assert.deepEqual(worldParts(-1440), {
    before: true,
    day: 1,
    hour: 0,
    min: 0,
  });
  assert.deepEqual(worldParts(397320), {
    before: false,
    day: 276,
    hour: 22,
    min: 0,
  });
});

test("reads every world draft back to the same minute", () => {
  for (const value of [-4440, -1440, -1, 0, 1, 1439, 1440, 397320, 400200])
    assert.equal(minute(draftFrom(value, "world", CALENDARS)), value);
  // Mốc 0 nhập từ phía trước không thành -0 (MHT-01).
  assert.ok(Object.is(minute(world("0", "", "", true)), 0));
});

test("rejects bad world numbers at their own field", () => {
  assert.equal(readDraft(world(""), CALENDARS).kind, "empty");
  assert.deepEqual(error(world("0")).field, "day");
  assert.deepEqual(error(world("1", "24")).field, "hour");
  assert.deepEqual(error(world("1", "1", "60")).field, "minute");
  assert.deepEqual(error(world("1.5")).field, "day");
  assert.deepEqual(error(world("", "5")).field, "day");
  assert.deepEqual(error(world("9".repeat(20))).field, "day");
});

test("matches the sample minutes of the lunar calendar", () => {
  assert.equal(minute(lunar("1", "10", "11", "22", "0")), 397320);
  assert.equal(minute(lunar("1", "10", "13", "22")), 400200);
  assert.equal(minute(lunar("1", "1", "1")), 0);
  for (const value of [0, 397320, 398565, 400200, 1092 * 1440 - 1])
    assert.equal(
      minute(draftFrom(value, LUNAR_CALENDAR.calendar_id, CALENDARS)),
      value,
    );
});

test("reports a day missing from its month instead of spilling over", () => {
  // Tháng 1 năm 1 có 29 ngày, tháng 2 có 30 ngày.
  assert.equal(minute(lunar("1", "1", "29")), 28 * 1440);
  assert.equal(minute(lunar("1", "2", "30")), 58 * 1440);
  assert.deepEqual(error(lunar("1", "1", "30")).field, "ngay");
  assert.equal(error(lunar("1", "1", "30")).params.count, 29);
  // Chỉ năm 3 có tháng 13.
  assert.equal(minute(lunar("3", "13", "1")), 1063 * 1440);
  assert.deepEqual(error(lunar("1", "13", "1")).field, "thang");
  assert.deepEqual(error(lunar("4", "1", "1")).field, "nam");
});

test("keeps the minute when the calendar cannot write it", () => {
  const draft = draftFrom(-1, LUNAR_CALENDAR.calendar_id, CALENDARS);
  assert.equal(readDraft(draft, CALENDARS).kind, "error");
  assert.equal(draft.held, -1);
});

test("keeps a calendar mark whose calendar is off while its minute stays", () => {
  const old = { minute: 5, calendar_id: LUNAR_CALENDAR.calendar_id };
  assert.equal(markFrom(5, "world", old, []), old);
  assert.equal(markFrom(6, "world", old, []).calendar_id, null);
  assert.equal(markFrom(5, "world", old, CALENDARS).calendar_id, null);
});

const scene = (scene_id, start, extra = {}) => ({
  scene_id,
  title: scene_id,
  planned: false,
  start: start === null ? null : { minute: start, calendar_id: null },
  end: null,
  ...extra,
});

test("infers the end from the next written scene only", () => {
  const list = [
    scene("a", 100),
    scene("plan", 120, { planned: true }),
    scene("b", 200),
    scene("same", 200),
    scene("early", 150),
    scene("far", 150 + 4321),
    scene("none", null),
    scene("last", 9000),
  ];
  const infer = (id) => {
    const { reason, minute: end } = inferEnd(list, id, 4320);
    return [reason, end];
  };
  assert.deepEqual(infer("a"), ["inferred", 200]);
  assert.deepEqual(infer("plan"), ["planned", null]);
  assert.deepEqual(infer("b"), ["inferred", 200]);
  assert.deepEqual(infer("same"), ["next_earlier", null]);
  assert.deepEqual(infer("early"), ["next_too_far", null]);
  assert.equal(inferEnd(list, "early", 4321).reason, "inferred");
  assert.deepEqual(infer("far"), ["next_missing", null]);
  assert.deepEqual(infer("last"), ["no_next", null]);
});

const stops = (list, scaled, scale) =>
  axisStops(axisPoints(list, scaled), scale);

test("orders the axis by time and stacks scenes of the same minute", () => {
  const points = axisPoints(
    [scene("a", 500), scene("b", 100), scene("c", 500), scene("d", null)],
    false,
  );
  assert.deepEqual(
    points.map((point) => [point.unit, point.scenes.map((s) => s.scene_id)]),
    [
      [0, ["b"]],
      [1, ["a", "c"]],
    ],
  );
});

test("merges touching dots at true scale and splits them when zoomed", () => {
  const list = [scene("a", 0), scene("b", 10), scene("c", 1000)];
  const sizes = (scale) => stops(list, true, scale).map((s) => s.scenes.length);
  assert.deepEqual(sizes(1), [2, 1]);
  assert.deepEqual(sizes(10), [1, 1, 1]);
  assert.equal(stops(list, true, 1)[0].merged, true);
  // Hai cảnh cùng phút không tách được bằng phóng to nên không tính là gộp.
  assert.equal(stops([scene("a", 5), scene("b", 5)], true, 1)[0].merged, false);
});

test("places a minute between two points on the even axis", () => {
  const points = axisPoints([scene("a", 0), scene("b", 100)], false);
  assert.equal(unitAt(points, 50, false), 0.5);
  assert.equal(unitAt(points, 100, false), 1);
  assert.equal(unitAt(points, 101, false), 1.5);
  const timed = [scene("a", 0, { end: { minute: 40, calendar_id: null } })];
  assert.equal(
    spanOf(timed, axisPoints(timed, true), true, () => 40),
    40,
  );
  assert.equal(minuteAt(LUNAR_CALENDAR, { nam: 1, thang: 2, ngay: 1 }), 41760);
});

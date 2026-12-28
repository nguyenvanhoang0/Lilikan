import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import {
  applyEdit,
  calendarErrors,
  fromDayTime,
  readNumber,
  stepNumber,
  toDayTime,
} from "./calendar.ts";
import { TEMPLATES } from "./templates.ts";

const core = JSON.parse(
  readFileSync(
    new URL(
      "../../../../../crates/lilikan-core/src/modules/m05_cal/templates.json",
      import.meta.url,
    ),
    "utf8",
  ),
);

const calendar = (code) => ({
  calendar_id: "c",
  name: "Lịch",
  template_code: code,
  anchor: 0,
  levels: TEMPLATES[code],
});
const setEven = (code, level_id, n) =>
  calendarErrors(applyEdit(calendar(code), { kind: "set_even", level_id, n }));
const setMonths = (change) => {
  const lengths = [
    ...TEMPLATES.greg.find((l) => l.level_id === "thang").spec.lengths,
  ];
  change(lengths);
  return calendarErrors(
    applyEdit(calendar("greg"), {
      kind: "set_table",
      level_id: "thang",
      lengths,
      remainder: 1,
    }),
  );
};

// Bậc mẫu theo dạng của `templates.json`.
function coreLevel({ name, parent, astro, spec }) {
  const shape = {
    one: () => ({ unit: "flow" }),
    even: () => ({ from: spec.from, n: spec.n, leap: spec.leap, phase: 0 }),
    table: () => ({
      from: spec.from,
      within: spec.within,
      lengths: spec.lengths,
      remainder: spec.remainder,
    }),
    sub: () => ({ divide: spec.divide, input: true }),
  };
  return { name, parent, astro, spec: shape[spec.kind]() };
}

test("the four templates equal the ones in the core", () => {
  assert.deepEqual(Object.keys(TEMPLATES).sort(), Object.keys(core).sort());
  for (const [code, levels] of Object.entries(TEMPLATES)) {
    const expected = Object.entries(core[code].levels)
      .sort(([, a], [, b]) => a.sort - b.sort)
      .map(([id, { name, parent, astro, spec }]) => [
        id,
        { name, parent, astro, spec },
      ]);
    assert.deepEqual(
      levels.map((level) => [level.level_id, coreLevel(level)]),
      expected,
      code,
    );
  }
});

test("numbers are read the Vietnamese way and never guessed", () => {
  assert.equal(readNumber("29,530589"), 29.530589);
  assert.equal(readNumber("1.000"), 1000);
  assert.equal(readNumber(" 1.234.567,5 "), 1234567.5);
  assert.equal(readNumber("-3"), -3);
  for (const text of ["", "1.5", "1,2,3", "hai", "1e3", ",5", "10.00"])
    assert.equal(readNumber(text), null, text);
});

test("stepping keeps six decimals exact", () => {
  assert.equal(stepNumber(29.530589, 1), 30.530589);
  assert.equal(stepNumber(12.368267, -1), 11.368267);
});

test("refused numbers name the same field and reason as the core", () => {
  const month = { field: "levels.thang.n", reason_key: "precision" };
  assert.deepEqual(setEven("amduong", "thang", 29.5305891), [month]);
  assert.deepEqual(setEven("amduong", "thang", 29.530588), []);
  for (const n of [0, -1, 1_000_001])
    assert.deepEqual(setEven("amduong", "ngay", n), [
      { field: "levels.ngay.n", reason_key: "out_of_range" },
    ]);
  const lengths = "levels.thang.lengths";
  assert.deepEqual(setEven("greg", "nam", 300), [
    { field: lengths, reason_key: "exceeds_parent" },
  ]);
  assert.deepEqual(
    setMonths((months) => (months[1] = 29)),
    [{ field: lengths, reason_key: "exceeds_parent" }],
  );
  assert.deepEqual(
    setMonths((months) => (months[1] = 27)),
    [],
  );
  assert.deepEqual(
    setMonths((months) => (months[1] = 28.5)),
    [{ field: lengths, reason_key: "out_of_range" }],
  );
  assert.deepEqual(
    calendarErrors({ ...calendar("greg"), anchor: 10_000_000_001 }),
    [{ field: "anchor.t", reason_key: "out_of_range" }],
  );
});

test("world time counts days from one and distances before zero from zero", () => {
  const parts = (before, day, hour, minute) => ({ before, day, hour, minute });
  assert.deepEqual(toDayTime(0), parts(false, 1, 0, 0));
  assert.deepEqual(toDayTime(1_440), parts(false, 2, 0, 0));
  assert.deepEqual(toDayTime(300_730), parts(false, 209, 20, 10));
  assert.deepEqual(toDayTime(-4_440), parts(true, 3, 2, 0));
  for (const world of [0, 1, 1_439, 1_440, 397_320, -1, -1_440, -4_441])
    assert.equal(fromDayTime(toDayTime(world)), world);
});

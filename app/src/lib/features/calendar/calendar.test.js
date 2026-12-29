import assert from "node:assert/strict";
import { test } from "node:test";
import {
  allowsLeap,
  applyEdit,
  calendarErrors,
  fromDayTime,
  LEAP_RULES,
  readNumber,
  stepNumber,
  toDayTime,
} from "./calendar.ts";
import { TEMPLATES } from "./templates.ts";

// Dữ liệu bậc của bốn mẫu, ghi cố định: tệp trong `app/` không đọc `crates/`. Phiếu nối lệnh so với lõi thật.
const count = (from, n, leap = []) => ({ from, n, leap, phase: 0 });
const row = (id, name, parent, spec, astro = null) => [
  id,
  { name, parent, astro, spec },
];
const BASE = { unit: "flow" };
const HOURS = { divide: 24, input: true };
const EXPECTED = {
  greg: [
    row("giay", "giây", "phut", BASE),
    row("phut", "phút", "gio", count("giay", 60)),
    row("gio", "giờ", "ngay", count("phut", 60)),
    row("ngay", "ngày", "thang", count("gio", 24)),
    row("thang", "tháng", "nam", {
      from: "ngay",
      within: "nam",
      lengths: [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31],
      remainder: 1,
    }),
    row(
      "nam",
      "năm",
      null,
      count("ngay", 365, [
        [4, 0, 1],
        [100, 0, -1],
        [400, 0, 1],
      ]),
      365.2422,
    ),
    row("tuan", "tuần", null, count("ngay", 7)),
  ],
  amduong: [
    row("phut", "phút", "gio", BASE),
    row("gio", "giờ", "ngay", count("phut", 60)),
    row("ngay", "ngày", "thang", count("gio", 24)),
    row("thang", "tháng", "nam", count("ngay", 29.530589)),
    row("nam", "năm", null, count("thang", 12.368267), 12.368267),
  ],
  ngay: [row("ngay", "ngày", null, BASE), row("gio", "giờ", null, HOURS)],
  chuky: [
    row("ngay", "ngày", null, BASE),
    row("tuan", "tuần", null, count("ngay", 7)),
    row("mua", "mùa", null, count("ngay", 91.31)),
    row("gio", "giờ", null, HOURS),
  ],
};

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

// Bậc mẫu theo dạng `cal_levels.spec` của lõi.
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

test("the four templates carry the level data of the core", () => {
  assert.deepEqual(Object.keys(TEMPLATES).sort(), Object.keys(EXPECTED).sort());
  for (const [code, levels] of Object.entries(TEMPLATES))
    assert.deepEqual(
      levels.map((level) => [level.level_id, coreLevel(level)]),
      EXPECTED[code],
      code,
    );
});

test("leap years stay open while the count is whole or a rule still applies", () => {
  const year = (code, n, leap) => {
    const level = TEMPLATES[code].find(({ level_id }) => level_id === "nam");
    return allowsLeap({ ...level, spec: { ...level.spec, n, leap } });
  };
  const { none, four } = LEAP_RULES;
  assert.equal(year("greg", 365, none), true);
  assert.equal(year("greg", 365, four), true);
  assert.equal(year("greg", 365.5, four), true);
  assert.equal(year("greg", 365.5, none), false);
  assert.equal(year("amduong", 12.368267, none), false);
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

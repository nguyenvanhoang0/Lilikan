// Nghiệm thu P-G88 ở màn: số lúc ghi chỉ hiện khi khác số nay, và nói đúng là lúc đăng hay lúc ghi.
import assert from "node:assert/strict";
import { test } from "node:test";
import { recordedNumber } from "./recorded-number.ts";

const DAY = 86_400_000;
// 0:00 UTC ngày 01/12/2026.
const DEC_1 = Date.UTC(2026, 11, 1);
const record = (extra) => ({
  publication_id: "p1",
  chapter_id: "c",
  published_utc_ms: DEC_1,
  local_day: DEC_1 / DAY,
  recorded_utc_ms: DEC_1,
  tz_offset_min: 0,
  recorded_series: "main",
  recorded_chapter_no: 12,
  ...extra,
});
const chapter12 = {
  sequence: "chapter",
  name: "",
  number: 12,
  late_day: null,
};

test("case 1: a chapter that moved still says the number it was published under", () => {
  assert.deepEqual(recordedNumber(record(), 14), chapter12);
  assert.equal(recordedNumber(record(), 12), null);
  // Nay không đánh số nữa thì số cũ vẫn đáng nói.
  assert.deepEqual(recordedNumber(record(), null), chapter12);
  // Truyện đánh số từ 0.
  assert.equal(recordedNumber(record({ recorded_chapter_no: 0 }), 1).number, 0);
});

test("case 2: an own sequence uses its name, a deleted kind only its number", () => {
  const side = { recorded_series: "side", recorded_chapter_no: 2 };
  const named = record({ ...side, recorded_series_name: "Ngoại truyện" });
  assert.deepEqual(recordedNumber(named, 3), {
    sequence: "extra",
    name: "Ngoại truyện",
    number: 2,
    late_day: null,
  });
  assert.equal(recordedNumber(record(side), 3).sequence, "bare");
});

test("case 3b: a record written on another day names that day", () => {
  const late = (extra) => recordedNumber(record(extra), 20).late_day;
  assert.equal(late({ recorded_utc_ms: DEC_1 + 4 * DAY }), "05/12");
  // Khác năm thì ngày ngắn dễ hiểu nhầm.
  assert.equal(late({ recorded_utc_ms: DEC_1 + 40 * DAY }), "10/01/2027");
  // Ngày đăng sửa thành sau ngày ghi: số vẫn không phải của lúc đăng.
  assert.equal(late({ recorded_utc_ms: DEC_1 - DAY }), "30/11");
  // 18:00 UTC là 01:00 hôm sau ở +07:00: cùng một ngày địa phương, dù khác ngày UTC.
  assert.equal(
    late({
      tz_offset_min: 420,
      published_utc_ms: DEC_1 - 6 * 3_600_000,
      recorded_utc_ms: DEC_1 + 3_600_000,
    }),
    null,
  );
});

test("case 4: an older record says nothing", () => {
  const older = record({
    recorded_series: undefined,
    recorded_chapter_no: undefined,
  });
  assert.equal(recordedNumber(older, 14), null);
});

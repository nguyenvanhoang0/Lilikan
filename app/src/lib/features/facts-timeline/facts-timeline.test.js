// Khóa kết quả của hàm dựng băng mẫu trên các bản ghi P-D07 và các ca biên (phiếu P-E24).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import {
  changesOf,
  columnStarts,
  OUTSIDE_VOLUMES,
  scopeChapters,
  scopeOf,
  visibleRange,
  WHOLE_STORY,
} from "./facts.ts";
import { buildRows, editFact, recordFrom } from "./sample-bands.ts";

const workspace = JSON.parse(
  readFileSync(
    new URL("../../samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const CHAPTERS = ["a", "b", "c", "d"];
const ongoing = { mode: "ongoing", chapter_id: null };
const unknown = { mode: "unknown", chapter_id: null };
const at = (chapter_id) => ({ mode: "chapter", chapter_id });
const fact = (fact_id, value, start, end) => ({
  fact_id,
  profile_id: "p",
  attribute_code: "nghe",
  value,
  start,
  end,
});
const rowOf = (facts) => buildRows(facts, ["p"], ["nghe"], CHAPTERS)[0];
const read = (facts) =>
  rowOf(facts).states.map(
    ({ status, value, reason }) =>
      value ?? reason ?? (status === "empty" ? "" : status),
  );
const write = (facts, chapter_id, value) =>
  recordFrom(
    facts,
    { profile_id: "p", attribute_code: "nghe", chapter_id, value },
    CHAPTERS,
    "new",
  );

test("the six stored facts keep their bands", () => {
  const facts = workspace.moc_fact_states.map((row) => ({
    fact_id: row.fact_id,
    profile_id: row.profile_id,
    attribute_code: row.attribute_code,
    value: JSON.parse(row.value),
    start: { mode: row.start_mode, chapter_id: row.start_chapter_id },
    end: { mode: row.end_mode, chapter_id: row.end_chapter_id },
  }));
  const chapters = workspace.chapters
    .toSorted((a, b) => a.position_no - b.position_no)
    .map(({ chapter_id }) => chapter_id);
  const names = new Map(
    workspace.wiki_profiles.map(({ profile_id, title }) => [profile_id, title]),
  );
  const rows = buildRows(
    facts,
    [...names.keys()],
    ["nghe", "dang_o", "nguoi_giu"],
    chapters,
  );
  assert.deepEqual(
    rows.map(({ profile_id, spans }) => [
      names.get(profile_id),
      ...spans.map(({ status, reason, values, ongoing: open }) => [
        reason ?? status,
        values,
        open,
      ]),
    ]),
    [
      ["Hạnh", ["value", ["Bến Gió"], false], ["author_undecided", [], true]],
      ["Ông Sáu", ["value", ["chài lưới"], false], ["value", ["lái đò"], true]],
      [
        "Đèn bão",
        ["value", ["Ông Sáu"], false],
        ["conflict", ["Ông Sáu", "Hạnh"], true],
      ],
    ],
  );
});

test("missing and unknown bounds are undetermined only where they matter", () => {
  assert.deepEqual(read([fact("1", "x", at("b"), at("gone"))]), [
    "",
    "boundary_missing",
    "boundary_missing",
    "boundary_missing",
  ]);
  assert.deepEqual(read([fact("1", "x", at("b"), unknown)]), [
    "",
    "x",
    "uncertain_boundary",
    "uncertain_boundary",
  ]);
  assert.deepEqual(read([fact("1", "x", unknown, at("c"))]), [
    "uncertain_boundary",
    "uncertain_boundary",
    "",
    "",
  ]);
});

test("equal neighbours merge into one band and equal values do not conflict", () => {
  const row = rowOf([
    fact("1", "x", at("a"), at("c")),
    fact("2", "x", at("b"), ongoing),
  ]);
  assert.deepEqual(
    row.spans.map(({ from, to, values }) => [from, to, values]),
    [[0, 4, ["x"]]],
  );
  assert.deepEqual(changesOf([row]), []);
});

test("recording cuts the covering fact and stops at the next one", () => {
  const before = [
    fact("1", "x", at("a"), at("d")),
    fact("2", "y", at("d"), ongoing),
  ];
  const { facts } = write(before, "b", "z");
  assert.deepEqual(read(facts), ["x", "z", "z", "y"]);
  assert.deepEqual(facts[0].end, at("b"));
  assert.deepEqual(facts[2].end, at("d"));
});

test("recording at an existing start only changes its value", () => {
  const before = [fact("1", "x", at("b"), at("c"))];
  assert.deepEqual(write(before, "b", null).facts, [
    { ...before[0], value: null },
  ]);
  assert.equal(
    write([...before, fact("2", "y", at("b"), ongoing)], "b", "z"),
    null,
  );
});

test("recording leaves an uncertain fact as it is", () => {
  const before = [fact("1", "x", at("a"), unknown)];
  assert.deepEqual(write(before, "c", "z").facts[0], before[0]);
});

test("editing overlaps instead of cutting, removing leaves a gap", () => {
  const facts = [
    fact("1", "x", at("a"), at("c")),
    fact("2", "y", at("c"), ongoing),
  ];
  const edited = editFact(facts, "2", {
    value: "y",
    start: at("b"),
    end: ongoing,
  });
  assert.deepEqual(read(edited), ["x", "conflict", "y", "y"]);
  assert.deepEqual(edited[0], facts[0]);
  assert.deepEqual(read([facts[0]]), ["x", "x", "", ""]);
});

test("the drawn range stays within one spare screen", () => {
  for (const [offset, size] of [
    [0, 900],
    [5000, 900],
    [42000, 610],
  ]) {
    const { from, to } = visibleRange(offset, size, 144, 300);
    assert.ok(from * 144 <= offset);
    assert.ok(to * 144 >= Math.min(offset + size, 300 * 144));
    assert.ok(to - from <= 2 * Math.ceil(size / 144) + 1);
  }
});

test("chapters outside volumes scattered between them share one scope", () => {
  const group = (volume_id, from, to) => ({
    volume_id,
    title: volume_id,
    from,
    to,
  });
  const groups = [
    group("q1", 0, 2),
    group(null, 2, 3),
    group("q2", 3, 5),
    group(null, 5, 6),
  ];
  assert.deepEqual(scopeChapters(groups, WHOLE_STORY), [0, 1, 2, 3, 4, 5]);
  assert.deepEqual(scopeChapters(groups, "q2"), [3, 4]);
  assert.deepEqual(scopeChapters(groups, OUTSIDE_VOLUMES), [2, 5]);
  assert.equal(scopeOf(groups, 4), "q2");
  assert.equal(scopeOf(groups, 5), OUTSIDE_VOLUMES);

  const place = (scope, from, to) => {
    const starts = columnStarts(scopeChapters(groups, scope), 6);
    return [starts[from], starts[to]];
  };
  // Khoảng phủ cả hai Chương ngoài Quyển thành hai cột liền; khoảng nằm trọn trong Quyển 2 thì không còn cột nào.
  assert.deepEqual(place(OUTSIDE_VOLUMES, 1, 6), [0, 2]);
  assert.deepEqual(place(OUTSIDE_VOLUMES, 3, 5), [1, 1]);
  assert.deepEqual(place("q2", 0, 4), [0, 1]);
  assert.deepEqual(place(WHOLE_STORY, 1, 4), [1, 4]);
});

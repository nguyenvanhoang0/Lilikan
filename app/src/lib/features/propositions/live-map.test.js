// Đổi dữ liệu của lõi sang hình của màn (phiếu P-E42).
import assert from "node:assert/strict";
import test from "node:test";
import {
  closingOf,
  closingPlaceOf,
  detailView,
  listView,
  placeKey,
  placeOf,
  scenesOf,
  tableOf,
} from "./live-map.ts";
import { columnsOf, filterPropositions, historyOf } from "./propositions.ts";

const WORDS = {
  chapter: ({ number, title }) =>
    number === null ? title : `Chương ${number}`,
  wholeChapter: (chapter) => `Cả ${chapter}`,
  before: "Nền",
};
const chapter = (id, number, scenes = [], title = "") => ({
  chapter_id: id,
  kind_id: "main",
  number,
  title,
  volume_id: null,
  scenes: scenes.map((scene_id, index) => ({
    scene_id,
    number: `${number}.${index + 1}`,
    title: `Cảnh ${scene_id}`,
  })),
});
// Chương không số đứng giữa: khoảng Chương phải theo thứ tự kể, không theo số.
const CHAPTERS = [
  chapter("c1", 1, ["s1", "s2"]),
  chapter("cx", null, [], "Mùa nước lớn"),
  chapter("c2", 2),
];
const at = (chapter_id, scene_id = null) => ({
  before_story: false,
  chapter_id,
  scene_id,
});
const LAN = { profile_id: "lan" };
const READER = { profile_id: null };

const turn = (turn_id, kind, place, extra = {}) => ({
  turn_id,
  kind,
  place,
  stored_place: place,
  sort: 1,
  from: [],
  to: [{ subject: LAN, reaction: null }],
  answer: null,
  answer_negated: false,
  implication: null,
  quote: "",
  hidden: false,
  orphan_code: "none",
  orphan_hidden: false,
  ...extra,
});

const item = (id, chapter_ids, extra = {}) => ({
  proposition: {
    proposition_id: id,
    question: id,
    note: "",
    start: at("c1", "s1"),
    closed: false,
    answers: [],
    participants: [
      { profile_id: "lan", role: "witness" },
      { profile_id: "pot", role: "subject" },
    ],
  },
  people: [LAN, READER],
  speakers: [],
  turn_count: chapter_ids.length,
  chapter_ids,
  latest_turn: null,
  marks: [{ subject: LAN, verdict: "doubt_wrong" }],
  ...extra,
});
const ORDER = new Map(
  CHAPTERS.map(({ chapter_id }, index) => [
    chapter_id,
    { no: index + 1, label: chapter_id },
  ]),
);

test("every place on screen goes back to the place the core stored", () => {
  for (const place of [
    at("c1", "s2"),
    at("c1"),
    at("c2"),
    { before_story: true, chapter_id: null, scene_id: null },
  ])
    assert.deepEqual(placeOf(placeKey(place), CHAPTERS), place);
  assert.equal(placeOf("gone", CHAPTERS), null);
});

test("a chapter with scenes has a whole-chapter place only when something stands there", () => {
  const labels = (used, byChapter = false) =>
    scenesOf(CHAPTERS, byChapter, new Set(used), WORDS).map(
      ({ label }) => label,
    );
  assert.deepEqual(labels([]), ["1.1", "1.2", "Mùa nước lớn", "Chương 2"]);
  assert.deepEqual(labels(["before", placeKey(at("c1"))]), [
    "Nền",
    "Cả Chương 1",
    "1.1",
    "1.2",
    "Mùa nước lớn",
    "Chương 2",
  ]);
  assert.deepEqual(labels([], true), ["Chương 1", "Mùa nước lớn", "Chương 2"]);
});

test("the chapter range follows story order, not chapter numbers", () => {
  const board = {
    people: [],
    profiles: [],
    scenes: scenesOf(CHAPTERS, false, new Set(), WORDS),
    propositions: [item("a", ["c1"]), item("b", ["cx"]), item("c", ["c2"])].map(
      (row, index) => listView(row, index, ORDER, CHAPTERS),
    ),
  };
  const found = filterPropositions(board, {
    status: "all",
    person: "",
    role: "any",
    from: "2",
    to: "2",
  });
  assert.deepEqual(
    found.map(({ proposition_id }) => proposition_id),
    ["b"],
  );
});

test("someone who only received a message is found, a tagged thing is not a person", () => {
  const view = listView(
    item("a", ["c1"], { people: [{ profile_id: "dung" }, READER] }),
    0,
    ORDER,
    CHAPTERS,
  );
  assert.deepEqual([...view.summary.people], ["lan", "dung", "reader"]);
  assert.deepEqual(view.participants, ["lan"]);
  assert.deepEqual(view.subjects, ["pot"]);
  assert.deepEqual(view.summary.verdicts.get("lan"), { doubt: false });
});

test("the list knows where a question was closed and why it should be opened again", () => {
  const closed = (closing) => {
    const view = listView(item("a", ["c1"], { closing }), 0, ORDER, CHAPTERS);
    return [view.closing_place, view.reopen];
  };
  assert.deepEqual(
    closed({ chapter_id: "c2", scene_id: null, reopen: ["final_changed"] }),
    [{ chapter_no: 3, scene_id: null }, ["final_changed"]],
  );
  assert.deepEqual(closed({ chapter_id: "c1", scene_id: "s2", reopen: [] }), [
    { chapter_no: 1, scene_id: "s2" },
    [],
  ]);
  assert.deepEqual(closed(null), [null, undefined]);
});

test("a turn without its scene has no column, one switched off keeps it", () => {
  const turns = [
    turn("t1", "witness", at("c1", "s1")),
    turn("t2", "witness", at("c2"), { hidden: true }),
    turn("t3", "witness", at(null), { orphan_code: "scene_lost" }),
  ];
  const view = detailView(
    listView(item("a", []), 0, ORDER, CHAPTERS),
    turns,
    { people: [LAN], steps: [] },
    null,
  );
  assert.deepEqual(
    view.turns.map(({ turn_id, hidden }) => [turn_id, hidden]),
    [
      ["t1", false],
      ["t2", true],
    ],
  );
});

test("what is shown equals what is held unless the core says otherwise", () => {
  const held = { kind: "answer", answer_id: "a1", negated: false };
  const other = { kind: "answer", answer_id: "a2", negated: false };
  const { steps } = tableOf({
    people: [LAN, READER],
    steps: [
      {
        turn_id: "t1",
        statements: [],
        cells: [
          { verdict: "known", held, level: "know", basis: "witness" },
          { verdict: "known", held, shown: other },
        ],
      },
    ],
  });
  const [same, pretending] = steps[0].cells;
  assert.deepEqual(same.shown, same.held);
  assert.deepEqual(pretending.shown, { answer_id: "a2", negated: false });
  assert.equal(pretending.level, null);
});

test("only a pretending turn is explained as pretending", () => {
  const held = { kind: "answer", answer_id: "a1", negated: false };
  const cell = (shown) => ({
    verdict: "known",
    held,
    level: "know",
    basis: "witness",
    ...(shown && {
      shown: { kind: "answer", answer_id: shown, negated: false },
    }),
  });
  const kinds = ["witness", "pretend", "evidence"];
  const view = detailView(
    listView(item("a", []), 0, ORDER, CHAPTERS),
    kinds.map((kind) => turn(kind, kind, at("c2"))),
    {
      people: [LAN],
      steps: [cell(), cell("a2"), cell()].map((value, index) => ({
        turn_id: kinds[index],
        statements: [],
        cells: [value],
      })),
    },
    null,
  );
  const entries = historyOf(
    columnsOf(view, scenesOf(CHAPTERS, false, new Set(), WORDS)),
    0,
  );
  assert.deepEqual(
    entries.map(({ column, onlyShown }) => [column.key, onlyShown]),
    [
      ["witness", false],
      ["pretend", true],
      ["evidence", false],
    ],
  );
});

test("closing at a whole chapter sends no scene", () => {
  assert.deepEqual(
    closingPlaceOf({ chapter_no: 3, scene_id: "chapter:c2" }, CHAPTERS),
    { chapter_id: "c2", scene_id: null },
  );
  assert.deepEqual(
    closingPlaceOf({ chapter_no: 1, scene_id: "s2" }, CHAPTERS),
    {
      chapter_id: "c1",
      scene_id: "s2",
    },
  );
  assert.equal(
    closingPlaceOf({ chapter_no: 0, scene_id: null }, CHAPTERS),
    null,
  );
});

// Chỗ đóng tra trong danh sách Chương: danh sách cảnh không có dòng «cả Chương» khi không mục nào đứng ở đó (phiếu P-U14).
test("a closing names its chapter however the chapter is split now", () => {
  const closing = (chapter_id, scene_id = null) =>
    closingOf(
      {
        record: {
          placed: {
            chapter_id,
            scene_id,
            kind: "left_open",
            final_answer_ids: [],
            closed_utc_ms: 1,
          },
        },
        ignored_turn_ids: [],
        still_wrong: [],
        reopen: [],
      },
      CHAPTERS,
    ).record.place;
  assert.deepEqual(closing("c1"), { chapter_no: 1, scene_id: null });
  assert.deepEqual(closing("cx"), { chapter_no: 2, scene_id: null });
  assert.deepEqual(closing("c2"), { chapter_no: 3, scene_id: null });
  // Cảnh đã sang Chương khác thì theo Chương hiện có cảnh đó.
  assert.deepEqual(closing("c2", "s2"), { chapter_no: 1, scene_id: "s2" });
});

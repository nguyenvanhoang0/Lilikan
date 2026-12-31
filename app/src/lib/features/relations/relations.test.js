// Khóa phép đọc theo mốc, chiều nhập và vị trí sơ đồ của tab Quan hệ (phiếu P-E37).
import assert from "node:assert/strict";
import test from "node:test";
import { layered, NODE_WIDTH } from "./layers.ts";
import { relationMap } from "./map.ts";
import {
  attitudesBetween,
  chapterBound,
  chapterMoment,
  hasEnded,
  isReversed,
  openBound,
  otherEnds,
  presenceAt,
  rowsFor,
  sceneBound,
  sidesWith,
  typeChoices,
  viewsFor,
} from "./relations.ts";

const CHAPTERS = [
  {
    chapter_id: "one",
    title: "Một",
    chapter_no: 1,
    scenes: [
      { scene_id: "1a", title: "A" },
      { scene_id: "1b", title: "B" },
    ],
  },
  { chapter_id: "two", title: "Hai", chapter_no: 2, scenes: [] },
  { chapter_id: "three", title: "Ba", chapter_no: 3, scenes: [] },
];
const chapter = chapterBound;
const scene = sceneBound;
const span = (start, end) => [{ id: "s", start, end }];
const at = (spans, moment) => presenceAt(CHAPTERS, spans, moment);

const type = (type_id, name, inverse_name, from_types, to_types, more = {}) => [
  type_id,
  {
    type_id,
    code: type_id,
    name,
    inverse_name,
    family_no: 5,
    directed: true,
    half_edge: false,
    variants: null,
    from_types,
    to_types,
    ...more,
  },
];
const person = (profile_id) => [
  profile_id,
  { profile_id, title: profile_id, type_code: "character" },
];
const relation = (relation_id, type_id, source_id, target_id, spans = []) => ({
  relation_id,
  type_id,
  source_id,
  target_id,
  variant: null,
  spans,
});
const board = {
  story: "",
  chapters: CHAPTERS,
  profiles: new Map([
    person("hanh"),
    person("sau"),
    ["lamp", { profile_id: "lamp", title: "lamp", type_code: "item" }],
  ]),
  types: new Map([
    type("mentor", "sư phụ của", "đệ tử của", ["character"], ["character"]),
    type("hold", "đang giữ", null, ["character", "organization"], ["item"]),
    type("protect", "bảo hộ", null, ["character"], ["character"]),
    type("loyal", "trung thành với", null, ["character"], ["character"]),
    type("sworn", "kết nghĩa", null, ["character"], ["character"], {
      directed: false,
    }),
    type("respect", "kính trọng", null, ["character"], ["character"], {
      half_edge: true,
    }),
    type("gone", "bạn chèo", null, ["character"], ["character"]),
  ]),
  removed_type_ids: new Set(["gone"]),
  relations: [
    relation("r1", "mentor", "sau", "hanh"),
    relation(
      "r2",
      "respect",
      "hanh",
      "sau",
      span(chapter("two"), openBound("ongoing")),
    ),
    relation("r3", "respect", "sau", "hanh"),
    relation("r4", "loyal", "hanh", "sau"),
    relation("r5", "hold", "sau", "lamp"),
  ],
  removed: [],
};
const labels = (id) =>
  typeChoices(board, board.profiles.get(id)).map(({ label }) => label);

test("the end bound includes its own chapter or scene", () => {
  const spans = span(chapter("one"), chapter("two"));
  assert.equal(at(spans, chapter("two")), "present");
  assert.equal(at(spans, chapter("three")), "absent");
  assert.equal(at(span(scene("1b"), chapter("two")), scene("1a")), "absent");
  assert.equal(at(span(scene("1b"), chapter("two")), scene("1b")), "present");
  // Chương phủ mọi cảnh của nó.
  assert.equal(at(span(scene("1b"), scene("1b")), chapter("one")), "present");
  assert.equal(
    at(span(chapter("one"), chapter("one")), scene("1b")),
    "present",
  );
});

test("no span or no moment always shows the relation", () => {
  assert.equal(at([], chapter("one")), "present");
  assert.equal(at(span(chapter("two"), chapter("two")), null), "present");
});

test("an unknown bound stays uncertain away from the known side", () => {
  const spans = span(openBound("unknown"), chapter("two"));
  assert.equal(at(spans, chapter("one")), "uncertain");
  assert.equal(at(spans, chapter("two")), "present");
  assert.equal(at(spans, chapter("three")), "absent");
  const open = span(chapter("two"), openBound("unknown"));
  assert.equal(at(open, chapter("two")), "present");
  assert.equal(at(open, chapter("three")), "uncertain");
  assert.equal(
    at(span(chapter("lost"), openBound("ongoing")), chapter("one")),
    "uncertain",
  );
});

test("a range may not end before it starts", () => {
  assert.equal(isReversed(CHAPTERS, chapter("two"), chapter("one")), true);
  assert.equal(isReversed(CHAPTERS, chapter("two"), chapter("two")), false);
  assert.equal(isReversed(CHAPTERS, scene("1b"), scene("1a")), true);
  assert.equal(isReversed(CHAPTERS, scene("1b"), chapter("one")), false);
  assert.equal(
    isReversed(CHAPTERS, chapter("two"), openBound("unknown")),
    false,
  );
});

test("the target side reads the inverse name, or the plain name when there is none", () => {
  const rows = rowsFor(board, "hanh", null);
  assert.deepEqual(
    rows.map(({ label, incoming }) => [label, incoming]),
    [
      ["đệ tử của", false],
      ["kính trọng", false],
      ["kính trọng", true],
      // Loại chỉ nhập ở Nâng cao vẫn hiện khi quan hệ đã có.
      ["trung thành với", false],
    ],
  );
  assert.equal(rowsFor(board, "hanh", chapter("one")).length, 3);
});

test("both names are offered while advanced and removed types stay out", () => {
  assert.deepEqual(labels("hanh"), [
    "sư phụ của",
    "đệ tử của",
    "đang giữ",
    "bảo hộ",
    "kết nghĩa",
    "kính trọng",
  ]);
  assert.deepEqual(labels("lamp"), ["đang giữ"]);
});

test("profile types fix the direction, equal types leave it open", () => {
  const lamp = board.profiles.get("lamp");
  const hanh = board.profiles.get("hanh");
  const [hold] = typeChoices(board, lamp);
  assert.deepEqual(sidesWith(hold, hanh), ["in"]);
  assert.deepEqual(
    otherEnds(board, lamp, hold).map(({ profile_id }) => profile_id),
    ["hanh", "sau"],
  );
  const protect = typeChoices(board, hanh).find(
    ({ label }) => label === "bảo hộ",
  );
  assert.deepEqual(sidesWith(protect, board.profiles.get("sau")), [
    "out",
    "in",
  ]);
});

test("removal lists every other attitude of the pair", () => {
  const ids = (item) =>
    attitudesBetween(board, item).map(({ relation_id }) => relation_id);
  assert.deepEqual(ids(board.relations[0]), ["r2", "r3"]);
  assert.deepEqual(ids(board.relations[1]), ["r3"]);
  assert.deepEqual(ids(board.relations[4]), []);
});

test("three hundred profiles never share a place on the map", () => {
  const rows = Array.from({ length: 300 }, (_, index) => ({
    ...rowsFor(board, "hanh", null)[0],
    other: {
      profile_id: `p${index}`,
      title: `p${index}`,
      type_code: "character",
    },
  }));
  const { nodes, size } = relationMap(rows);
  assert.equal(nodes.length, 300);
  for (const [index, a] of nodes.entries()) {
    assert.ok(a.x > 0 && a.x < size && a.y > 0 && a.y < size);
    for (const b of nodes.slice(index + 1))
      assert.ok(Math.hypot(a.x - b.x, a.y - b.y) > 140);
  }
});

test("case 3: an attitude named from both ends stays on its owner's half", () => {
  const admired = {
    ...board,
    types: new Map([
      ...board.types,
      type(
        "admire",
        "mến mộ",
        "được mến mộ bởi",
        ["character"],
        ["character"],
        {
          half_edge: true,
        },
      ),
    ]),
    relations: [relation("r6", "admire", "sau", "hanh")],
  };
  const [node] = relationMap(rowsFor(admired, "hanh", null)).nodes;
  assert.equal(node.edge.mine, null);
  assert.equal(node.edge.theirs.rows[0].label, "được mến mộ bởi");
});

test("an ended span differs from one that has not begun", () => {
  const ended = (spans, moment) => hasEnded(CHAPTERS, spans, moment);
  const first = span(chapter("one"), chapter("one"));
  assert.equal(ended(first, chapter("two")), true);
  assert.equal(ended(first, chapter("one")), false);
  assert.equal(ended(first, null), false);
  const later = span(chapter("three"), openBound("ongoing"));
  assert.equal(ended(later, chapter("two")), false);
  assert.equal(ended([...first, ...later], chapter("two")), true);
});

test("a scene is read at the chapter that holds it", () => {
  assert.deepEqual(chapterMoment(CHAPTERS, "1b"), chapter("one"));
  assert.deepEqual(chapterMoment(CHAPTERS, "two"), chapter("two"));
  assert.equal(chapterMoment(CHAPTERS, "always"), null);
});

test("ranks join the views of any type that a system applies to", () => {
  const board = (...codes) => ({
    ranks: { systems: codes.map((applies_to) => ({ applies_to })) },
  });
  assert.deepEqual(viewsFor(board(), "item"), ["list", "map"]);
  assert.deepEqual(viewsFor(board("item"), "item"), ["list", "map", "ranks"]);
  assert.deepEqual(viewsFor(board(), "creature"), ["list", "map", "skills"]);
  assert.ok(viewsFor(board(), "character").includes("ranks"));
});

test("no two nodes of a wide tree overlap", () => {
  const nodes = Array.from({ length: 80 }, (_, index) => ({
    id: `n${index}`,
    layer: Math.floor(Math.log2(index + 1)),
  }));
  const links = nodes.slice(1).map(({ id }, index) => ({
    id: `l${index}`,
    from: `n${Math.floor(index / 2)}`,
    to: id,
    kind: "down",
  }));
  const { places, width, links: placed } = layered(nodes, links);
  assert.equal(placed.length, 79);
  const spots = [...places.values()];
  for (const [index, a] of spots.entries()) {
    assert.ok(a.x >= NODE_WIDTH / 2 && a.x <= width - NODE_WIDTH / 2);
    for (const b of spots.slice(index + 1))
      assert.ok(a.y !== b.y || Math.abs(a.x - b.x) >= NODE_WIDTH);
  }
});

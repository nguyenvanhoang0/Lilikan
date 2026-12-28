// Phiên bản và so sánh theo đoạn (phiếu P-B82): đúng quy tắc của lõi, và các chỗ khác để đi qua.
import assert from "node:assert/strict";
import { test } from "node:test";
import { blocksOf, buildPlaces, compareContents, runsOf } from "./compare.ts";
import {
  canSetMain,
  createVersion,
  newestFirst,
  recordWrite,
  setMain,
  tipContent,
  workingVersionId,
} from "./version-book.ts";

const p = (id, text, marks) => ({
  type: "paragraph",
  ...(id && { attrs: { id } }),
  content: [{ type: "text", text, ...(marks && { marks }) }],
});
const doc = (...content) => ({ type: "doc", content });
const placesOf = (before, after) =>
  buildPlaces(compareContents(before, after), before, after);
const brief = (before, after) =>
  placesOf(before, after).map((place) => [
    place.before,
    place.after,
    place.kinds.join("+"),
  ]);

const V1 = doc(p("a", "một"));
const book = (main_auto) => ({
  list: {
    main_version_id: "v1",
    main_auto,
    working_revision_id: "r1",
    versions: [
      {
        version_id: "v1",
        version_no: 1,
        label: "v1",
        source_revision_id: null,
        tip_revision_id: "r1",
        created_utc_ms: 1,
      },
    ],
    revisions: [
      {
        revision_id: "r1",
        version_id: "v1",
        parent_revision_id: null,
        save_kind: "manual",
        is_content_write: true,
        saved_utc_ms: 1,
      },
    ],
    checkpoints: [],
  },
  contents: { r1: V1 },
});
const create = (from, number) =>
  createVersion(from, {
    version_id: `v${number}`,
    revision_id: `r${number}`,
    label: null,
    now: number,
  });
const write = (from, content = doc(p("a", "hai"))) =>
  recordWrite(from, { revision_id: "written", content, now: 9 });
const marks = ({ list }) => [
  list.main_version_id,
  list.main_auto,
  workingVersionId(list),
];

test("creating a version moves writing there and leaves the main version alone", () => {
  for (const auto of [true, false]) {
    const next = create(book(auto), 2);
    assert.deepEqual(marks(next), ["v1", auto, "v2"]);
    assert.deepEqual(tipContent(next, "v2"), V1);
  }
});

test("the automatic main version follows only new text, a chosen one never moves", () => {
  assert.deepEqual(marks(write(create(book(true), 2))), ["v2", true, "v2"]);
  const chosen = write(create(book(false), 2));
  assert.deepEqual(marks(chosen), ["v1", false, "v2"]);
  assert.deepEqual(tipContent(chosen, "v1"), V1);
});

test("setting the main version moves writing there, also when it is undone", () => {
  const set = setMain(write(create(book(false), 2)), "v2");
  assert.deepEqual(marks(set), ["v2", false, "v2"]);
  assert.deepEqual(marks(setMain(set, "v1")), ["v1", false, "v1"]);
});

test("back to automatic picks the version with the last written text", () => {
  const copied = setMain(create(book(true), 2), "v2");
  assert.deepEqual(marks(setMain(copied, null)), ["v1", true, "v1"]);
  const written = setMain(write(create(book(true), 2)), "v2");
  assert.deepEqual(marks(setMain(written, null)), ["v2", true, "v2"]);
});

test("an automatic main version can still be pinned", () => {
  assert.equal(canSetMain(book(true).list, "v1"), true);
  assert.equal(canSetMain(book(false).list, "v1"), false);
});

test("versions are ordered by number, not by text", () => {
  let many = book(true);
  for (let number = 2; number <= 10; number += 1) many = create(many, number);
  assert.deepEqual(
    newestFirst(many.list).map((item) => item.version_no),
    [10, 9, 8, 7, 6, 5, 4, 3, 2, 1],
  );
});

test("swapping the two versions swaps added and removed", () => {
  const long = doc(p("a", "một"), p("b", "hai"));
  assert.deepEqual(brief(V1, long), [[null, 1, "added"]]);
  assert.deepEqual(brief(long, V1), [[1, null, "removed"]]);
  assert.deepEqual(brief(long, structuredClone(long)), []);
});

test("a moved paragraph is one place, and one place with two kinds when also edited", () => {
  const before = doc(p("a", "1"), p("b", "2"), p("c", "3"), p("d", "4"));
  assert.deepEqual(
    brief(before, doc(p("d", "4"), p("a", "1"), p("b", "2"), p("c", "3"))),
    [[3, 0, "moved"]],
  );
  assert.deepEqual(
    brief(before, doc(p("d", "4!"), p("a", "1"), p("b", "2"), p("c", "3"))),
    [[3, 0, "moved+changed"]],
  );
});

test("paragraphs without an id, or sharing one, stay separate places", () => {
  assert.deepEqual(
    brief(doc(p(null, "1"), p(null, "2")), doc(p(null, "1!"), p(null, "2!"))),
    [
      [0, 0, "changed"],
      [1, 1, "changed"],
    ],
  );
  assert.deepEqual(brief(doc(p("a", "1")), doc(p("a", "1!"), p("a", "2"))), [
    [0, 0, "changed"],
    [null, 1, "added"],
  ]);
});

test("a new id alone is no place, a new format is not an edit", () => {
  assert.deepEqual(brief(doc(p(null, "1")), doc(p("a", "1"))), []);
  assert.deepEqual(
    brief(doc({ ...p(null, "1"), attrs: { id: null } }), doc(p("a", "1"))),
    [],
  );
  assert.deepEqual(
    brief(doc(p("a", "1")), doc(p("b", "0"), p("a", "1", [{ type: "bold" }]))),
    [
      [null, 0, "added"],
      [0, 1, "format"],
    ],
  );
  const heading = { ...p("a", "1"), type: "heading", attrs: { id: "a" } };
  assert.deepEqual(brief(doc(p("a", "1")), doc(heading)), [[0, 0, "format"]]);
});

test("a pane without the paragraph goes to the nearest one before it, or stays", () => {
  const before = doc(p("a", "1"), p("b", "2"), p("c", "3"));
  const after = doc(p("x", "0"), p("a", "1"), p("y", "5"), p("b", "2"));
  assert.deepEqual(
    placesOf(before, after).map((place) => [
      place.kinds[0],
      place.scrollBefore,
      place.scrollAfter,
    ]),
    [
      ["added", null, 0],
      ["removed", 2, 3],
      ["added", 0, 2],
    ],
  );
});

test("an unchanged paragraph that crossed one without an id keeps its own pair", () => {
  // Lõi khớp đoạn không có ID theo vị trí, nên «n» đứng yên còn «a» đi qua nó mà không bị coi là dời.
  const before = doc(p("a", "1"), p(null, "n"), p("c", "3"));
  const after = doc(p("x", "0"), p(null, "n"), p("a", "1"), p("y", "5"));
  assert.deepEqual(
    placesOf(before, after).map((place) => [
      place.kinds[0],
      place.scrollBefore,
      place.scrollAfter,
    ]),
    [
      ["added", null, 0],
      ["removed", 2, 1],
      ["added", 0, 3],
    ],
  );
});

test("a scene break is drawn but does not count as a position", () => {
  const content = doc(p("a", "1"), { type: "horizontalRule" }, p("b", "2"));
  assert.deepEqual(
    blocksOf(content).map((block) => block.position),
    [0, null, 1],
  );
});

test("text keeps its format when split for drawing", () => {
  const node = p("a", "đậm", [{ type: "bold" }, { type: "italic" }]);
  assert.deepEqual(runsOf(node), [{ text: "đậm", bold: true, italic: true }]);
});

// Nghiệm thu P-A76: chính kết quả so phải phân biệt cấp ID với sửa nội dung.
test("only real edits are changed and unchanged pairs carry positions only", () => {
  const before = doc(
    p(null, "Một"),
    { ...p(null, "Hai"), attrs: {} },
    { ...p(null, "Ba"), attrs: { id: null } },
    p(null, "Bốn"),
  );
  const after = doc(p("a", "Một"), p("b", "Hai"), p("c", "Ba"), p("d", "Bốn!"));
  const result = compareContents(before, after);
  assert.deepEqual(result.changed, [
    {
      paragraph_id: "d",
      before_position: 3,
      after_position: 3,
      before: before.content[3],
      after: after.content[3],
    },
  ]);
  assert.deepEqual(result.unchanged, [
    { before_position: 0, after_position: 0 },
    { before_position: 1, after_position: 1 },
    { before_position: 2, after_position: 2 },
  ]);
});

test("a moved edit is separate from shifted unchanged pairs", () => {
  const before = doc(p("a", "1"), p("b", "2"), p("c", "3"));
  const after = doc(p("c", "3!"), p("a", "1"), p("b", "2"));
  const result = compareContents(before, after);
  assert.equal(result.moved.length, 1);
  assert.deepEqual(result.changed, result.moved);
  assert.deepEqual(result.unchanged, [
    { before_position: 0, after_position: 1 },
    { before_position: 1, after_position: 2 },
  ]);
});

test("scrolling uses the supplied pairs even without the original nodes", () => {
  const before = doc(p(null, "1"));
  const after = doc(p("a", "1"), p("b", "2"));
  const result = {
    ...compareContents(before, after),
    changed: [],
    unchanged: [{ before_position: 0, after_position: 0 }],
  };
  const [added] = buildPlaces(result, doc(), doc());
  assert.equal(added.scrollBefore, 0);
});

test("identical snapshots keep every position even with duplicate ids", () => {
  const content = doc(p("a", "1"), p("a", "2"), p(null, "3"));
  assert.deepEqual(compareContents(content, structuredClone(content)), {
    added: [],
    removed: [],
    changed: [],
    moved: [],
    unchanged: [
      { before_position: 0, after_position: 0 },
      { before_position: 1, after_position: 1 },
      { before_position: 2, after_position: 2 },
    ],
  });
});

// Ghi chú theo đoạn (phiếu P-B64, P-G01).
import assert from "node:assert/strict";
import { test } from "node:test";
import { isTooLong, noteMarks, noteText, placeNotes } from "./notes.ts";

const note = (
  id,
  paragraphId,
  { offset = 0, state = "attached", done } = {},
) => {
  const start = { paragraph_id: paragraphId, offset };
  return {
    id,
    text: id,
    done: done === true,
    anchor: paragraphId
      ? { id, state, start, end: start, excerpt: null }
      : null,
    createdUtcMs: 0,
    updatedUtcMs: 0,
  };
};
const places = (notes, ids) =>
  placeNotes(notes, ids).map(({ note: { id }, paragraph, state }) => [
    id,
    paragraph,
    state,
  ]);

test("blank text cannot be saved, other text loses only its outer blanks", () => {
  assert.equal(noteText(""), undefined);
  assert.equal(noteText(" \n\t\u00a0"), undefined);
  assert.equal(noteText("  một\n\n hai \n"), "một\n\n hai");
});

test("the limit counts characters the way the core does", () => {
  assert.equal(isTooLong("𝐀𝐀", 2), false);
  assert.equal(isTooLong("𝐀𝐀𝐀", 2), true);
});

// Ca 3: ghi chú cho cả bài đứng đầu.
test("notes go whole document first, then by paragraph, place, and age", () => {
  const notes = [
    note("a", "p9"),
    note("b", "p4", { offset: 12 }),
    note("c", "p9"),
    note("d", "p4", { offset: 3 }),
    note("e", null),
  ];
  assert.deepEqual(places(notes, ["p1", "p4", "p9"]), [
    ["e", undefined, "doc"],
    ["d", 2, "attached"],
    ["b", 2, "attached"],
    ["a", 3, "attached"],
    ["c", 3, "attached"],
  ]);
});

test("a paragraph inserted above moves the number, not the anchor", () => {
  const notes = [note("a", "p4")];
  assert.equal(placeNotes(notes, ["p1", "p4"])[0].paragraph, 2);
  assert.equal(placeNotes(notes, ["p1", "new", "p4"])[0].paragraph, 3);
});

test("notes that lost their paragraph go last and stay in the list", () => {
  const notes = [
    note("a", "gone"),
    note("b", "p2", { state: "lost" }),
    note("c", "p2", { state: "changed" }),
  ];
  assert.deepEqual(places(notes, ["p1", "p2"]), [
    ["c", 2, "changed"],
    ["a", undefined, "lost"],
    ["b", undefined, "lost"],
  ]);
});

test("the margin shows one mark for the open notes of a paragraph", () => {
  const notes = [
    note("a", "p2", { offset: 9 }),
    note("b", "p2"),
    note("c", "p1", { done: true }),
    note("d", "gone"),
    note("e", null),
  ];
  assert.deepEqual(noteMarks(notes, ["p1", "p2"]), [
    { paragraphId: "p2", count: 2, noteId: "b" },
  ]);
});

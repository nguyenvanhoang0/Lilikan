// Ghi chú theo đoạn (phiếu P-B64).
import assert from "node:assert/strict";
import { test } from "node:test";
import { editNote, noteText, placeNotes } from "./notes.ts";

const note = (id, paragraphId) => ({ id, paragraphId, text: id });

test("blank text cannot be saved, other text loses only its outer blanks", () => {
  assert.equal(noteText(""), undefined);
  assert.equal(noteText(" \n\t\u00a0"), undefined);
  assert.equal(noteText("  một\n\n hai \n"), "một\n\n hai");
});

test("notes follow the paragraph order, then the order they were added", () => {
  const notes = [note("a", "p9"), note("b", "p4"), note("c", "p9")];
  const placed = placeNotes(notes, ["p1", "p4", "p9"]);
  assert.deepEqual(
    placed.map((item) => [item.note.id, item.paragraph]),
    [
      ["b", 2],
      ["a", 3],
      ["c", 3],
    ],
  );
});

test("a paragraph inserted above moves the number, not the anchor", () => {
  const notes = [note("a", "p4")];
  assert.equal(placeNotes(notes, ["p1", "p4"])[0].paragraph, 2);
  assert.equal(placeNotes(notes, ["p1", "new", "p4"])[0].paragraph, 3);
});

test("notes of removed paragraphs go last and stay in the list", () => {
  const notes = [note("a", "gone"), note("b", "gone too"), note("c", "p1")];
  assert.deepEqual(
    placeNotes(notes, ["p1"]).map((item) => [item.note.id, item.paragraph]),
    [
      ["c", 1],
      ["a", undefined],
      ["b", undefined],
    ],
  );
});

test("editing changes one note and keeps its anchor", () => {
  const notes = [note("a", "p1"), note("b", "p2")];
  assert.deepEqual(editNote(notes, "b", "mới"), [
    notes[0],
    { id: "b", paragraphId: "p2", text: "mới" },
  ]);
});

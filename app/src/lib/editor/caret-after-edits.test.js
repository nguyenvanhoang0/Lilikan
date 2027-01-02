import assert from "node:assert/strict";
import test from "node:test";
import { caretAfterEdits } from "./caret-after-edits.ts";

// «Ông Sáu» ở 4–11 và 16–23 của đoạn; chữ mới dài hơn ba chữ.
const TEXT = "Rồi Ông Sáu gọi Ông Sáu về.";
const edits = [4, 16].map((start) => ({
  paragraph_id: "p",
  start,
  end: start + 7,
  text: "Ông Tám Đò",
}));
const moved = (offset, text = TEXT, list = edits) =>
  caretAfterEdits({ paragraph_id: "p", offset }, text, list).offset;

test("the caret stays on its letter and leaves a replaced name at the end", () => {
  assert.equal(moved(0), 0);
  // Sát trước tên thì đứng yên, trong tên hay sát sau tên thì về cuối tên mới.
  assert.equal(moved(4), 4);
  assert.equal(moved(6), 14);
  assert.equal(moved(11), 14);
  assert.equal(moved(13), 16);
  assert.equal(moved(18), 29);
  assert.equal(moved(TEXT.length), TEXT.length + 6);
});

test("letters outside the basic plane count as the editor counts them", () => {
  // «🎐» là hai đơn vị UTF-16 nhưng một ký tự ở lõi.
  const text = "🎐 Ông Sáu về";
  const edit = [{ paragraph_id: "p", start: 2, end: 9, text: "Út 🎐" }];
  assert.equal(moved(text.length, text, edit), "🎐 Út 🎐 về".length);
  assert.equal(moved(5, text, edit), "🎐 Út 🎐".length);
});

test("other paragraphs do not move the caret", () => {
  const caret = { paragraph_id: "q", offset: 9 };
  assert.deepEqual(caretAfterEdits(caret, TEXT, edits), caret);
});

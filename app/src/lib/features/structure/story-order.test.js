// Bộ thử hàm thuần thứ tự kể của danh sách Chương (phiếu P-F06).
import assert from "node:assert/strict";
import { test } from "node:test";
import { dropSpot, outsideEntries, volumeEntries } from "./story-order.ts";

// "a1" là Chương a của Quyển 1, "b" là ngoài Quyển.
const chapters = (text) =>
  text
    .split(" ")
    .filter(Boolean)
    .map((word) => ({
      chapter_id: word[0],
      volume_id: word[1] ?? null,
    }));
const id = (chapter) => chapter?.chapter_id ?? "-";
const show = (entries) =>
  entries
    .map(({ chapter, between, group, previous, next }) => {
      const start = group ? `[${id(group.after)}]` : "";
      return `${start}${id(previous)}<${id(chapter)}${between ? "~" : ""}>${id(next)}`;
    })
    .join(" ");

test("outside chapters are grouped, with neighbours from the whole story", () => {
  const list = (text) => show(outsideEntries(chapters(text)));
  assert.equal(list("a b c"), "[-]-<a>b a<b>c b<c>-");
  assert.equal(list("a b1 c d e2 f"), "[-]-<a>b [b]b<c>d c<d>e [e]e<f>-");
  assert.equal(list("a1 b2"), "");
});

test("a volume shows only the outside chapters between its first and last", () => {
  const list = (text) => show(volumeEntries(chapters(text), "1"));
  assert.equal(list("a b1 c d1 e"), "-<b>c b<c~>d c<d>-");
  assert.equal(list("a1 b2 c1"), "-<a>c a<c>-");
  assert.equal(list("a b2"), "");
});

test("a drop names the row above, except at the head of a list or group", () => {
  const one = outsideEntries(chapters("a b c"));
  const two = outsideEntries(chapters("a b x1 c d"));
  const spot = (entries, from, at, pastRow = false) => {
    const found = dropSpot(entries, from, at, pastRow);
    return found && `${found.side} ${id(entries[found.index].chapter)}`;
  };
  assert.equal(spot(one, 2, 0), "before a");
  assert.equal(spot(one, 0, 3, true), "after c");
  assert.equal(spot(one, 0, 2, true), "after b");
  for (const at of [1, 2]) assert.equal(spot(one, 1, at, true), null);
  assert.equal(spot(one, 0, 0), null);
  // Ranh giới hai nhóm có hai chỗ khác nhau trong Truyện.
  assert.equal(spot(two, 0, 2), "after b");
  assert.equal(spot(two, 0, 2, true), "before c");
  assert.equal(spot(two, 1, 2), null);
  assert.equal(spot(two, 1, 2, true), "before c");
  assert.equal(spot(two, 2, 2), "after b");
  assert.equal(spot(two, 2, 2, true), null);
});

import assert from "node:assert/strict";
import { test } from "node:test";
import { HEAD_HEIGHT, layoutOf, neighbour, visibleRows } from "./layout.ts";

const ROW = 40;
const items = (prefix, count) =>
  Array.from({ length: count }, (_, i) => ({ id: `${prefix}${i}` }));
const group = (id, count) => ({ id, label: id, items: items(id, count) });

test("positions count every shown item and skip empty groups", () => {
  const layout = layoutOf(
    [group("a", 2), group("b", 0), group("c", 3)],
    ROW,
    () => true,
  );
  assert.deepEqual(
    layout.groups.map(({ id, top, before }) => [id, top, before]),
    [
      ["a", 0, 0],
      ["c", HEAD_HEIGHT + 2 * ROW, 2],
    ],
  );
  assert.equal(layout.shown, 5);
  assert.equal(layout.height, 2 * HEAD_HEIGHT + 5 * ROW);
});

test("a collapsed group keeps one stop on its head", () => {
  const layout = layoutOf(
    [group("a", 2), group("b", 3)],
    ROW,
    (id) => id === "a",
  );
  assert.deepEqual(
    layout.stops.map(({ key }) => key),
    ["item:a0", "item:a1", "group:b"],
  );
  assert.equal(layout.shown, 2);
});

test("only rows near the viewport are drawn, plus the pinned one", () => {
  const [big] = layoutOf([group("a", 3000)], ROW, () => true).groups;
  const middle = visibleRows(big, ROW, 1000 * ROW, 400, 3);
  assert.equal(middle[0], 3);
  assert.ok(middle.length < 40);
  assert.ok(middle.includes(1000));
  const top = visibleRows(big, ROW, 0, 400, 2999);
  assert.equal(top[0], 0);
  assert.equal(top.at(-1), 2999);
  // Dòng ghim nằm trong vùng nhìn thì không vẽ hai lần.
  assert.equal(new Set(top).size, top.length);
  assert.deepEqual(
    visibleRows(big, ROW, 0, 400, 2).filter((row) => row === 2),
    [2],
  );
});

test("a group far from the viewport draws only its pinned row", () => {
  const [, far] = layoutOf(
    [group("a", 500), group("b", 500)],
    ROW,
    () => true,
  ).groups;
  assert.deepEqual(visibleRows(far, ROW, 0, 400, -1), []);
  assert.deepEqual(visibleRows(far, ROW, 0, 400, 7), [7]);
  const [near] = layoutOf([group("a", 20)], ROW, () => true).groups;
  assert.deepEqual(visibleRows(near, ROW, 400 * ROW, 400, -1), []);
  assert.deepEqual(visibleRows(near, ROW, 400 * ROW, 400, 19), [19]);
});

test("a vanished item is replaced by the next one, then the previous", () => {
  const order = ["a", "b", "c", "d"];
  const alive = (...ids) => ids.includes.bind(ids);
  assert.equal(neighbour(order, "b", alive("a", "c", "d")), "c");
  assert.equal(neighbour(order, "b", alive("a", "d")), "d");
  assert.equal(neighbour(order, "d", alive("a", "b")), "b");
  assert.equal(neighbour(order, "a", alive()), null);
  assert.equal(neighbour(order, "x", alive("a")), null);
});

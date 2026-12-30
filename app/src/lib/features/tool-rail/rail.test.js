// Thứ tự, ẩn hiện và bề rộng của ray công cụ (phiếu P-B64).
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  arrangeTools,
  clampColumn,
  columnByKey,
  columnSide,
  DEFAULT_ARRANGEMENT,
  dragColumn,
  footprint,
  moveTool,
  mustOverlay,
  railTools,
  setToolHidden,
  visibleTools,
} from "./rail.ts";

const tools = ["docs", "notes", "versions"].map((id) => ({ id }));
const ids = (list) => list.map(({ id }) => id);

test("the shell demo tool never reaches the rail", () => {
  assert.deepEqual(ids(railTools([...tools, { id: "demo-tool" }])), ids(tools));
});

test("moving swaps neighbours and stops at both ends", () => {
  const up = moveTool(tools, DEFAULT_ARRANGEMENT, "versions", -1);
  assert.deepEqual(ids(arrangeTools(tools, up)), ["docs", "versions", "notes"]);
  const top = moveTool(tools, up, "versions", -1);
  assert.deepEqual(ids(arrangeTools(tools, top)), [
    "versions",
    "docs",
    "notes",
  ]);
  assert.equal(moveTool(tools, top, "versions", -1), top);
  assert.equal(moveTool(tools, top, "notes", 1), top);
  assert.equal(moveTool(tools, top, "missing", 1), top);
});

test("a tool registered after the order was set is appended, a removed one is dropped", () => {
  const arrangement = { order: ["versions", "gone", "docs"], hidden: [] };
  assert.deepEqual(ids(arrangeTools(tools, arrangement)), [
    "versions",
    "docs",
    "notes",
  ]);
});

test("hiding keeps the place in the order", () => {
  const moved = moveTool(tools, DEFAULT_ARRANGEMENT, "versions", -1);
  const hidden = setToolHidden(moved, "versions", true);
  assert.deepEqual(ids(visibleTools(tools, hidden)), ["docs", "notes"]);
  assert.deepEqual(setToolHidden(hidden, "versions", true), hidden);
  const shown = setToolHidden(hidden, "versions", false);
  assert.deepEqual(ids(visibleTools(tools, shown)), [
    "docs",
    "versions",
    "notes",
  ]);
});

test("the column stays within 240 and 420", () => {
  assert.deepEqual(
    [239, 240, 279.6, 420, 421].map(clampColumn),
    [240, 240, 280, 420, 420],
  );
});

test("dragging and arrows follow the side the column is on", () => {
  assert.equal(columnSide("left"), "right");
  assert.equal(columnSide("right"), "left");
  assert.equal(dragColumn(280, -80, "right"), 360);
  assert.equal(dragColumn(280, -80, "left"), 240);
  assert.equal(columnByKey(280, "ArrowLeft", "right"), 290);
  assert.equal(columnByKey(280, "ArrowLeft", "left"), 270);
  assert.equal(columnByKey(280, "ArrowRight", "left"), 290);
  assert.equal(columnByKey(415, "ArrowLeft", "right"), 420);
  assert.equal(columnByKey(280, "Home", "left"), 240);
  assert.equal(columnByKey(280, "End", "left"), 420);
  assert.equal(columnByKey(280, "a", "left"), undefined);
});

test("the footprint is the rail alone when closed", () => {
  assert.equal(footprint(false, 360), 64);
  assert.equal(footprint(true, 360), 424);
});

test("the column covers the page once the page would drop under its minimum", () => {
  // P-F14 hàng 2: cửa sổ 1.100 px có 883 px cho vùng viết và cột.
  assert.equal(mustOverlay(883, 280, 560), true);
  assert.equal(mustOverlay(904, 280, 560), false);
  assert.equal(mustOverlay(903, 280, 560), true);
  assert.equal(mustOverlay(1000, 420, 560), true);
});

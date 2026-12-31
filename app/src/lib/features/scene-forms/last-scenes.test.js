import assert from "node:assert/strict";
import { test } from "node:test";
import { lastEvents, lastStoryScenes } from "./last-scenes.ts";

const written = (from, count) =>
  Array.from({ length: count }, (_, index) => ({
    scene_id: `w${from + index}`,
    title: "",
    number: `1.${from + index}`,
  }));
const plain = (...ids) => ids.map((scene_id) => ({ scene_id, title: "" }));
const ids = (scenes) => scenes.map(({ scene_id }) => scene_id);

test("written scenes hide the planned ones", () => {
  const chapters = [
    { scenes: written(1, 39) },
    { scenes: [] },
    { scenes: written(40, 1) },
  ];
  const last = lastStoryScenes({ chapters, planned: plain("p1", "p2") });
  assert.deepEqual(ids(last), ["w38", "w39", "w40"]);
  assert.equal(last[2].number, "1.40");
});

test("a story that is only planned shows its planned scenes", () => {
  const last = lastStoryScenes({
    chapters: [{ scenes: [] }],
    planned: plain("p1", "p2"),
  });
  assert.deepEqual(ids(last), ["p1", "p2"]);
  assert.equal(last[0].number, null);
  assert.deepEqual(lastStoryScenes({ chapters: [], planned: [] }), []);
});

test("a standalone timeline keeps its last three events", () => {
  const view = { volumes: [], unallocated: plain("a", "b", "c", "d") };
  assert.deepEqual(ids(lastEvents(view)), ["b", "c", "d"]);
});

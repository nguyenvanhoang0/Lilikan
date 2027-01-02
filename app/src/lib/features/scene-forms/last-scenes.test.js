import assert from "node:assert/strict";
import { test } from "node:test";
import { lastEvents } from "./last-scenes.ts";

const plain = (...ids) => ids.map((scene_id) => ({ scene_id, title: "" }));
const ids = (scenes) => scenes.map(({ scene_id }) => scene_id);

test("a standalone timeline keeps its last three events", () => {
  const view = { volumes: [], unallocated: plain("a", "b", "c", "d") };
  assert.deepEqual(ids(lastEvents(view)), ["b", "c", "d"]);
});

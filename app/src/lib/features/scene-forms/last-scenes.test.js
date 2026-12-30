import assert from "node:assert/strict";
import { test } from "node:test";
import { lastScenes } from "./last-scenes.ts";

const scene = (scene_id, number) => ({ scene_id, title: scene_id, number });
const chapter = (volume_id, ...scenes) => ({ volume_id, scenes });
const volume = (volume_id, ...ids) => ({
  volume_id,
  planned_scenes: ids.map((id) => scene(id)),
});
const names = (view, chapters) =>
  lastScenes({ unallocated: [], ...view }, { chapters }).map(
    ({ scene_id, number }) => [scene_id, number],
  );

test("written scenes come in narrative order, planned ones after their volume", () => {
  const chapters = [
    chapter("v1", scene("a", "1.1"), scene("b", "1.2")),
    chapter("v2", scene("c", "2.1")),
  ];
  assert.deepEqual(
    names({ volumes: [volume("v1", "p1"), volume("v2", "p2")] }, chapters),
    [
      ["p1", null],
      ["c", "2.1"],
      ["p2", null],
    ],
  );
});

test("a volume without chapters follows the volume before it", () => {
  const chapters = [
    chapter("v1", scene("a", "1.1")),
    chapter("v3", scene("c", "2.1")),
  ];
  assert.deepEqual(
    names(
      { volumes: [volume("v1"), volume("v2", "p2"), volume("v3")] },
      chapters,
    ),
    [
      ["a", "1.1"],
      ["p2", null],
      ["c", "2.1"],
    ],
  );
  assert.deepEqual(names({ volumes: [volume("v0", "p0")] }, chapters), [
    ["p0", null],
    ["a", "1.1"],
    ["c", "2.1"],
  ]);
});

test("unallocated scenes show only when nothing else has a place", () => {
  const unallocated = [scene("u")];
  assert.deepEqual(names({ volumes: [], unallocated }, []), [["u", null]]);
  assert.deepEqual(
    names({ volumes: [], unallocated }, [chapter(null, scene("a", "1.1"))]),
    [["a", "1.1"]],
  );
});

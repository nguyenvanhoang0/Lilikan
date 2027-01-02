// Dòng gần nhất còn lại khi kết quả đã đổi, và nơi tìm đã chọn (phiếu P-F39, ca 14 và 15).
import assert from "node:assert/strict";
import { test } from "node:test";
import { pickScope } from "./scopes.ts";
import { keepPlace, keptPlace, nearestKey } from "./seen-place.ts";

test("the_selected_row_or_the_nearest_one_left", () => {
  const seen = { keys: ["a", "b", "c", "d"], selected: "c" };
  assert.equal(nearestKey(seen, ["x", "c"]), "c");
  assert.equal(nearestKey(seen, ["a", "b", "d"]), "d");
  assert.equal(nearestKey(seen, ["a", "b"]), "b");
  assert.equal(nearestKey(seen, ["x"]), null);
});

test("another_vault_or_another_list_remembers_nothing", () => {
  const place = { vault: "v1", list: "l", keys: ["a"], selected: "a" };
  keepPlace({ ...place, segment: 2 });
  assert.equal(keptPlace("v1", "l").segment, 2);
  assert.equal(keptPlace("v2", "l"), null);
  assert.equal(keptPlace("v1", "other"), null);
});

const option = (kind, key, current) => ({
  kind,
  key,
  current,
  owner: { kind: "story", id: "s" },
});

test("a_chosen_part_that_does_not_hold_the_writing_place_falls_back_to_the_story", () => {
  const at = (volume, chapter) => [
    option("story", "story", true),
    option("volume", "q2", volume === "q2"),
    option("volume", "q4", volume === "q4"),
    option("doc", chapter, true),
  ];
  const pick = (options, kind, was) =>
    pickScope(options, { kind, key: null, was }, false).key;
  assert.equal(pick(at("q2", "c30"), "volume", "q2"), "q2");
  assert.equal(pick(at("q4", "c80"), "volume", "q2"), "story");
  assert.equal(pick(at("q2", "c30"), "doc", "c30"), "c30");
  assert.equal(pick(at("q4", "c80"), "doc", "c30"), "story");
});

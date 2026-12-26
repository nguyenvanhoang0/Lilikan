import assert from "node:assert/strict";
import test from "node:test";
import {
  applyCommand,
  archiveRows,
  isEmptyVolume,
  nextFocus,
} from "./archive.ts";

// Luật của P-A60, P-A63 và Hợp đồng P-B80 trên một Truyện nhỏ.

const volume = (id, number, extra) => ({
  id,
  story_id: "s",
  number,
  title: id,
  anchors: 0,
  planned_scenes: 0,
  ...extra,
});
const chapter = (id, number, volumeId) => ({
  id,
  story_id: "s",
  volume_id: volumeId,
  number,
  title: id,
  label: id,
  note: "",
  stage: "planned",
  words: null,
  attached: [],
});
const draft = (id, volumeId) => ({
  id,
  story_id: "s",
  volume_id: volumeId,
  title: id,
  words: 0,
});
const batch = (seq, root_id, member_ids = []) => ({
  seq,
  day: "2026-12-17",
  root_id,
  member_ids,
});

// Quyển 4: `own` lưu trữ riêng trước, rồi Quyển kéo theo `along` và bản thảo `note`.
const START = {
  stories: [{ id: "s", title: "Truyện" }],
  volumes: [volume("v3", 3), volume("v4", 4), volume("v7", 7)],
  chapters: [
    chapter("c1", 28, "v3"),
    chapter("own", 34, "v4"),
    chapter("along", 35, "v4"),
  ],
  drafts: [draft("note", "v4")],
  others: [],
  batches: [batch(2, "v4", ["note", "along"]), batch(1, "own")],
  gone: [],
};
const run = (state, command) => {
  const applied = applyCommand(state, command, "2026-12-18");
  assert.ok(applied);
  return applied;
};
const restore = (id, outside_volume = false) => ({
  kind: "restore",
  id,
  outside_volume,
});
const ids = (state) => archiveRows(state).map((row) => row.id);
const row = (state, id) => archiveRows(state).find((item) => item.id === id);
const content = ({ volumes, chapters, drafts, batches }) => ({
  volumes,
  chapters,
  drafts,
  batches,
});

test("lists newest batch first: root, chapters in order, then drafts", () => {
  assert.deepEqual(ids(START), ["v4", "along", "note", "own"]);
  assert.equal(row(START, "along").carrier.number, 4);
  assert.equal(row(START, "note").carrier.number, 4);
  assert.equal(row(START, "own").carrier, null);
  assert.equal(row(START, "own").parent.id, "v4");
  assert.deepEqual(row(START, "v4").kept, { chapters: 1, drafts: 0 });
});

test("a member never leaves the archive without its root", () => {
  for (const command of [
    restore("along"),
    restore("along", true),
    restore("note", true),
    { kind: "purge", id: "along" },
  ])
    assert.equal(applyCommand(START, command, "2026-12-18"), null);
});

test("a chapter archived alone needs a choice while its volume is archived", () => {
  assert.equal(applyCommand(START, restore("own"), "2026-12-18"), null);
  const outside = run(START, restore("own", true));
  assert.deepEqual(ids(outside.state), ["v4", "along", "note"]);
  assert.equal(outside.state.chapters[1].volume_id, null);
  // Hoàn tác trả về Lưu trữ mà vẫn thuộc Quyển 4, nên lần sau vẫn hỏi.
  assert.deepEqual(content(outside.undo(outside.state)), content(START));
});

test("undo after the volume was purged keeps the chapter outside", () => {
  const outside = run(START, restore("own", true));
  const purged = run(outside.state, { kind: "purge", id: "v4" });
  const back = outside.undo(purged.state);
  assert.deepEqual(ids(back), ["own"]);
  assert.equal(row(back, "own").volume, null);
  assert.equal(row(back, "own").parent, null);
});

test("restoring a volume brings back its own batch only", () => {
  const restored = run(START, restore("v4"));
  assert.deepEqual(ids(restored.state), ["own"]);
  assert.equal(row(restored.state, "own").parent, null);
  assert.deepEqual(content(restored.undo(restored.state)), content(START));
});

test("purging a volume keeps chapters archived alone, outside any volume", () => {
  const purged = run(START, { kind: "purge", id: "v4" });
  assert.equal(purged.undo, null);
  assert.deepEqual(ids(purged.state), ["own"]);
  assert.equal(row(purged.state, "own").volume, null);
  assert.equal(run(purged.state, restore("own")).state.batches.length, 0);
});

test("removing a volume frees active and archived content, undo joins it again", () => {
  const start = run(START, restore("v4")).state;
  const removed = run(start, { kind: "ungroup", id: "v4" });
  assert.ok(removed.state.chapters.slice(1).every((c) => c.volume_id === null));
  assert.equal(row(removed.state, "own").volume, null);
  assert.deepEqual(content(removed.undo(removed.state)), content(start));
});

test("a volume with archived content or planned scenes is not empty", () => {
  assert.equal(isEmptyVolume(START, START.volumes[2]), true);
  assert.equal(
    isEmptyVolume(START, volume("v7", 7, { planned_scenes: 1 })),
    false,
  );
  const only = { ...START, chapters: [chapter("own", 34, "v7")] };
  assert.equal(isEmptyVolume(only, only.volumes[2]), false);
});

test("focus goes to the next row left, else the nearest above", () => {
  const list = (text) => [...text].map((id) => ({ id }));
  assert.equal(nextFocus(list("abcd"), list("ad"), "b"), "d");
  assert.equal(nextFocus(list("abcd"), list("ab"), "c"), "b");
  assert.equal(nextFocus(list("a"), [], "a"), null);
});

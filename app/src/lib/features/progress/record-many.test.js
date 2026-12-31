// Ghi nhiều Chương đã đăng một lượt (phiếu P-F57, ca 4, 6b).
import assert from "node:assert/strict";
import { test } from "node:test";
import { applyAction } from "./progress.ts";
import { changedSince, manyRange, paceDay, parsePace } from "./record-many.ts";

const chapter = (chapter_id) => ({ chapter_id, revisions: [] });
const record = (chapter_id, extra) => ({
  publication_id: `p-${chapter_id}`,
  chapter_id,
  target_id: "blog",
  language_tag: "vi",
  record_kind: "publish",
  replaces_publication_id: null,
  published_utc_ms: new Date(2026, 11, 1, 12).getTime(),
  published_link: null,
  revision_id: null,
  ...extra,
});
const data = (records) => ({
  language_tag: "vi",
  chapters: ["a", "b", "c", "d"].map(chapter),
  targets: [{ target_id: "blog", name: "Blog", is_default: true }],
  records,
  readiness: [],
  untargeted: [],
});
const ids = (items) => items.map((item) => item.chapter_id);

test("case 4: only a record at this target and language takes a chapter out", () => {
  const page = data([
    record("b"),
    record("c", { target_id: "other" }),
    record("d", { language_tag: "en" }),
  ]);
  const range = manyRange(page, "a", "d", "blog");
  assert.deepEqual(ids(range.items), ["a", "c", "d"]);
  assert.deepEqual(ids(range.recorded), ["b"]);
  assert.deepEqual(ids(manyRange(page, "d", "c", "blog").items), ["c", "d"]);
  assert.deepEqual(manyRange(page, "a", "", "blog").items, []);
});

test("case 4: a pace counts calendar days and never passes today", () => {
  const now = new Date(2026, 11, 5, 9, 30);
  const first = new Date(2026, 10, 29, 12).getTime();
  const days = [0, 1, 2, 3].map((index) => paceDay(first, 3, index, now));
  assert.deepEqual(days, [
    first,
    new Date(2026, 11, 2, 12).getTime(),
    now.getTime(),
    null,
  ]);
  assert.equal(paceDay(first, 0, 31, now), first);
  assert.deepEqual(["1", " 7 ", "0", "", "1,5", "-2"].map(parsePace), [
    1,
    7,
    null,
    null,
    null,
    null,
  ]);
});

test("case 6b: an edited, dropped or replaced record counts as changed", () => {
  const written = ["a", "b", "c", "d"].map((id) => record(id));
  // Lõi đặt ID riêng cho từng lần trong lượt.
  const stored = written.map((item) => ({
    ...item,
    publication_id: `core-${item.chapter_id}`,
  }));
  assert.deepEqual(changedSince(stored, written), []);
  const now = [
    { ...stored[0], published_utc_ms: stored[0].published_utc_ms - 86400000 },
    stored[1],
    stored[3],
    record("d", {
      publication_id: "removed",
      record_kind: "unpublish",
      replaces_publication_id: "core-d",
    }),
  ];
  assert.deepEqual(ids(changedSince(now, written)), ["a", "c", "d"]);
});

test("undoing the batch keeps every other record", () => {
  const older = record("a", { target_id: "other", publication_id: "older" });
  const action = {
    kind: "record_many",
    batch_id: "batch",
    records: [record("a"), record("b")],
  };
  const after = applyAction(data([older]), action);
  assert.equal(after.records.length, 3);
  assert.deepEqual(applyAction(after, { ...action, kind: "void_many" }), {
    ...data([older]),
  });
});

// Mốc sẵn sàng dời được khi đổi nơi mặc định, và gửi tiếp phần còn thiếu (phiếu P-F57, ca 5).
import assert from "node:assert/strict";
import { test } from "node:test";
import { movableReadiness } from "./progress.ts";

const ready = (id, target_id = "blog") => ({
  progress_id: `g-${id}`,
  chapter_id: id,
  target_id,
  revision_id: `r-${id}`,
});
const record = (chapter_id, extra) => ({
  publication_id: `p-${chapter_id}`,
  chapter_id,
  target_id: "forum",
  language_tag: "vi",
  record_kind: "publish",
  replaces_publication_id: null,
  published_utc_ms: 10,
  published_link: null,
  revision_id: `r-${chapter_id}`,
  ...extra,
});
const data = (extra) => ({
  language_tag: "vi",
  chapters: ["a", "b", "c"].map((chapter_id) => ({ chapter_id })),
  targets: [
    { target_id: "blog", name: "Blog", is_default: true },
    { target_id: "forum", name: "Diễn đàn", is_default: false },
  ],
  readiness: [],
  records: [],
  ...extra,
});
const ids = (list) => list.map((item) => item.chapter_id);

test("P-F57 case 5: only Chapters waiting at the default place move", () => {
  const readiness = [ready("a"), ready("b", "forum"), ready("gone")];
  assert.deepEqual(ids(movableReadiness(data({ readiness }), "forum")), ["a"]);
  assert.deepEqual(movableReadiness(data({ readiness }), "blog"), []);
});

test("P-F57 case 5: a version already live at the new place has nothing to wait for", () => {
  const readiness = [ready("a"), ready("b"), ready("c")];
  const records = [
    record("a"),
    record("b", { revision_id: "older" }),
    record("c", { record_kind: "unpublish" }),
  ];
  assert.deepEqual(
    ids(movableReadiness(data({ readiness, records }), "forum")),
    ["b", "c"],
  );
});

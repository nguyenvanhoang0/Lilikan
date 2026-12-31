// Câu đếm ở đầu trang Tiến độ (phiếu P-F57 phần 2, ca 1, 4).
import assert from "node:assert/strict";
import { test } from "node:test";
import { ALL, levelCounts } from "./progress.ts";

const chapter = (index, stage) => ({
  chapter_id: `c${index}`,
  chapter_no: index,
  title: "",
  volume_id: null,
  stage,
  revisions: [{ revision_id: `r${index}`, version_no: 1 }],
});
const record = (id, extra) => ({
  publication_id: `p-${id}`,
  chapter_id: id,
  target_id: "site",
  language_tag: "vi",
  record_kind: "publish",
  replaces_publication_id: null,
  published_utc_ms: 10,
  published_link: null,
  revision_id: null,
  ...extra,
});
const ready = (id) => ({
  progress_id: `g-${id}`,
  chapter_id: id,
  target_id: "site",
  revision_id: "r",
});
const data = (extra) => ({
  story_title: "",
  language_tag: "vi",
  enabled_stages: [],
  volumes: [],
  chapters: [],
  targets: [{ target_id: "site", name: "Trang", is_default: true }],
  readiness: [],
  untargeted: [],
  records: [],
  ...extra,
});

test("60 drafts, 48 edited, 32 published, 16 in stock", () => {
  const chapters = Array.from({ length: 60 }, (_, index) =>
    chapter(index, index < 48 ? "edited" : "draft_done"),
  );
  const value = data({
    chapters,
    records: chapters.slice(0, 32).map((item) => record(item.chapter_id)),
    readiness: chapters.slice(32, 48).map((item) => ready(item.chapter_id)),
  });
  assert.deepEqual(levelCounts(value, ALL), {
    draft_done: 60,
    edited: 48,
    published: 32,
    stock: 16,
    archived: 0,
  });
});

test("a published chapter counts as edited; its update is not stock", () => {
  const value = data({
    chapters: [chapter(1, "draft_done")],
    records: [record("c1")],
    readiness: [ready("c1")],
  });
  assert.deepEqual(levelCounts(value, ALL), {
    draft_done: 1,
    edited: 1,
    published: 1,
    stock: 0,
    archived: 0,
  });
});

test("a removed publication no longer counts", () => {
  const value = data({
    chapters: [chapter(1, null)],
    records: [
      record("c1"),
      record("c1", {
        publication_id: "p2",
        record_kind: "unpublish",
        published_utc_ms: 90_000_000,
      }),
    ],
  });
  assert.equal(levelCounts(value, ALL).published, 0);
  assert.equal(levelCounts(value, ALL).edited, 0);
});

test("a published chapter in the archive still counts, once, and is named", () => {
  const archived_chapter = { title: "", chapter_no: 9, version_no: 1 };
  const value = data({
    chapters: [chapter(1, null)],
    records: [
      record("c1"),
      record("gone", { archived_chapter }),
      record("gone", {
        archived_chapter,
        publication_id: "again",
        published_utc_ms: 20,
      }),
      record("off", { archived_chapter }),
      record("off", {
        archived_chapter,
        publication_id: "off-2",
        record_kind: "unpublish",
        published_utc_ms: 90_000_000,
      }),
    ],
  });
  const { published, archived } = levelCounts(value, ALL);
  assert.deepEqual({ published, archived }, { published: 2, archived: 1 });
  assert.equal(levelCounts(value, "elsewhere").archived, 0);
});

test("a chapter set back to writing leaves edited and stays in stock", () => {
  const value = data({
    chapters: [chapter(1, "writing"), chapter(2, "edited")],
    readiness: [ready("c1")],
  });
  assert.deepEqual(levelCounts(value, ALL), {
    draft_done: 1,
    edited: 1,
    published: 0,
    stock: 1,
    archived: 0,
  });
});

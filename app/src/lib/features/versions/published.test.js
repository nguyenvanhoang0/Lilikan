// Lần đăng của từng phiên bản ở cột Phiên bản (phiếu P-F46, ca 3, 3b, 3c).
import assert from "node:assert/strict";
import { test } from "node:test";
import { publishedVersions } from "./published.ts";

const list = {
  versions: [
    { version_id: "V1", version_no: 1 },
    { version_id: "V2", version_no: 2 },
  ],
  revisions: [
    { revision_id: "r1", version_id: "V1" },
    { revision_id: "r1b", version_id: "V1" },
    { revision_id: "r2", version_id: "V2" },
  ],
};
const record = (publication_id, revision_id, at, more = {}) => ({
  publication_id,
  revision_id,
  chapter_id: "c",
  target_id: "blog",
  language_tag: "vi",
  record_kind: "publish",
  replaces_publication_id: null,
  published_utc_ms: at,
  ...more,
});
const removal = (publication_id, replaces_publication_id, at) =>
  record(publication_id, null, at, {
    record_kind: "unpublish",
    replaces_publication_id,
  });
const read = (records, untargeted = []) =>
  publishedVersions(
    {
      language_tag: "vi",
      chapters: [
        {
          chapter_id: "c",
          doc_id: "d",
          revisions: [{ revision_id: "gone", version_no: 1 }],
        },
      ],
      records,
      untargeted,
    },
    "d",
    list,
  );

test("case 3: the latest publication and the number of them, over every target", () => {
  const found = read([
    record("p2", "r1b", 200, { target_id: "news" }),
    record("p1", "r1", 100),
  ]);
  assert.deepEqual(found.get("V1"), {
    revisionId: "r1b",
    publishedUtcMs: 200,
    count: 2,
    removed: false,
  });
  assert.equal(found.has("V2"), false);
});

test("case 3b: a version is taken down only when no target still has it", () => {
  const both = [
    record("p1", "r1", 100),
    record("p2", "r1", 150, { target_id: "news" }),
    removal("u1", "p1", 200),
  ];
  assert.equal(read(both).get("V1").removed, false);
  assert.equal(
    read([...both, removal("u2", "p2", 210)]).get("V1").removed,
    true,
  );
});

test("case 3b: taking down the republished text also ends the first one, publishing again does not", () => {
  const again = [
    record("p1", "r1", 100),
    record("p2", "r1", 150, {
      record_kind: "republish",
      replaces_publication_id: "p1",
    }),
  ];
  assert.equal(read(again).get("V1").removed, false);
  assert.equal(
    read([...again, removal("u", "p2", 200)]).get("V1").removed,
    true,
  );
});

test("case 3c: a mark without a target opens its own revision and never hides a real publication", () => {
  const mark = {
    chapter_id: "c",
    stage: "published",
    language_tag: "vi",
    revision_id: "r2",
  };
  assert.deepEqual(read([], [mark]).get("V2"), {
    revisionId: "r2",
    publishedUtcMs: null,
    count: 1,
    removed: false,
  });
  assert.equal(
    read([record("p", "r2", 100)], [mark]).get("V2").publishedUtcMs,
    100,
  );
  assert.equal(read([], [{ ...mark, stage: "ready" }]).size, 0);
});

test("case 2: another language stays out, a pruned revision keeps its version number", () => {
  assert.equal(read([record("p", "r1", 100, { language_tag: "en" })]).size, 0);
  assert.equal(read([record("p", "gone", 100)]).get("V1").revisionId, "gone");
});

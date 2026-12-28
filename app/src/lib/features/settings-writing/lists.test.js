// Trùng tên, gộp, và áp bộ của Thư viện cho Truyện (phiếu P-B78).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

// `lists.ts` dùng `foldVi` theo đường dẫn không đuôi, nên nạp qua Vite như `palette.test.js`.
let server;
let applyChange,
  applyLibrary,
  EMPTY_LISTS,
  findDuplicate,
  libraryView,
  numberedName,
  previewApply,
  storyView;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng, không gom phụ thuộc: lý do ở `palette.test.js`.
    cacheDir: "node_modules/.cache/vite-settings-writing-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({
    applyChange,
    applyLibrary,
    EMPTY_LISTS,
    findDuplicate,
    libraryView,
    numberedName,
    previewApply,
    storyView,
  } = await server.ssrLoadModule(
    "/src/lib/features/settings-writing/lists.ts",
  ));
});
after(() => server.close());

const item = (id, name, hidden = false) => ({
  id,
  name,
  color: "default",
  hidden,
});
const story = (story_id, mode, tag, uses) => ({
  story_id,
  title: story_id,
  mode,
  items: { ...EMPTY_LISTS, tag },
  uses,
});
const data = () => ({
  library: {
    ...EMPTY_LISTS,
    tag: [item("t1", "Nhân vật phụ"), item("t2", "Bến sông", true)],
  },
  stories: [
    story("a", "reference", [], { t1: ["p1", "p2"], t2: ["p2"] }),
    story("b", "reference", [], { t1: ["p3"] }),
    story(
      "c",
      "own",
      [item("c1", "ben song"), item("c2", "Đò ngang"), item("c3", "Xóm chài")],
      { c1: ["p7"], c2: ["p8", "p9"] },
    ),
  ],
});
const counter = () => {
  let next = 0;
  return () => `new${(next += 1)}`;
};
const tags = (view) => view.tag.map(({ name, usedBy }) => [name, usedBy]);

test("names match without marks, case or outer spaces, but not with a number", () => {
  const items = [item("1", "Bến sông"), item("2", "Đò ngang")];
  assert.equal(findDuplicate(items, " BEN song ", null)?.id, "1");
  assert.equal(findDuplicate(items, "do ngang", null)?.id, "2");
  assert.equal(findDuplicate(items, "Bến sông 2", null), undefined);
  assert.equal(findDuplicate(items, "ben song", "1"), undefined);
  assert.equal(findDuplicate(items, "  ", null), undefined);
});

test("keeping both takes the next free number", () => {
  const items = [item("1", "Bến sông"), item("2", "ben song (2)")];
  assert.equal(numberedName(items, "Bến sông", null), "Bến sông (3)");
  assert.equal(
    numberedName(items.slice(0, 1), "Bến sông", null),
    "Bến sông (2)",
  );
});

test("merging counts a shared profile once and shows a hidden target again", () => {
  const start = data();
  const after = applyChange(
    start,
    null,
    "tag",
    { kind: "merge", id: "t1", target: "t2" },
    counter(),
  );
  assert.deepEqual(tags(libraryView(after)), [
    ["Bến sông", ["p2", "p1", "p3"]],
  ]);
  assert.equal(after.library.tag[0].hidden, false);
  assert.deepEqual(start, data());
});

test("a library change reaches followers and leaves an own copy alone", () => {
  const after = applyChange(
    data(),
    null,
    "tag",
    { kind: "edit", id: "t2", name: "Bến đò", color: "blue", keptBoth: false },
    counter(),
  );
  assert.equal(storyView(after, after.stories[0]).tag[1].name, "Bến đò");
  assert.deepEqual(after.stories[2], data().stories[2]);
});

test("a change in one story leaves the library and other stories alone", () => {
  const after = applyChange(
    data(),
    "c",
    "tag",
    { kind: "merge", id: "c1", target: "c2" },
    counter(),
  );
  assert.deepEqual(after.library, data().library);
  assert.deepEqual(after.stories.slice(0, 2), data().stories.slice(0, 2));
  assert.deepEqual(tags(storyView(after, after.stories[2])), [
    ["Đò ngang", ["p8", "p9", "p7"]],
    ["Xóm chài", []],
  ]);
});

test("following the library links same names, keeps used ones and drops the rest", () => {
  const start = data();
  assert.deepEqual(previewApply(start, start.stories[2]), {
    linked: [{ list: "tag", name: "Bến sông" }],
    kept: [{ list: "tag", name: "Đò ngang", count: 2 }],
    dropped: [{ list: "tag", name: "Xóm chài" }],
  });
  const after = applyLibrary(start, "c", "reference", counter());
  const view = storyView(after, after.stories[2]).tag;
  assert.deepEqual(tags({ tag: view }), [
    ["Nhân vật phụ", []],
    ["Bến sông", ["p7"]],
    ["Đò ngang", ["p8", "p9"]],
  ]);
  assert.deepEqual(
    view.map((entry) => entry.onlyHere === true),
    [false, false, true],
  );
});

test("copying gives new ids and keeps every use", () => {
  for (const id of ["a", "c"]) {
    const start = data();
    const after = applyLibrary(start, id, "copy", counter());
    const copied = after.stories.find((entry) => entry.story_id === id);
    assert.equal(copied.mode, "own");
    const ids = copied.items.tag.map((entry) => entry.id);
    assert.ok(!ids.includes("t1") && !ids.includes("t2"));
    const uses = (source) => new Set(Object.values(source.uses).flat());
    assert.deepEqual(
      uses(copied),
      uses(start.stories.find((entry) => entry.story_id === id)),
    );
  }
});

test("applying again links a kept item once the library has the same name", () => {
  const followed = applyLibrary(data(), "c", "reference", counter());
  const added = applyChange(
    followed,
    null,
    "tag",
    { kind: "add", name: "Đò ngang", color: "default", keptBoth: false },
    counter(),
  );
  // Chưa có tên trùng thì áp lại không đổi gì; có rồi thì xem trước nêu mục sẽ nối.
  assert.equal(previewApply(followed, followed.stories[2]), null);
  assert.deepEqual(previewApply(added, added.stories[2]), {
    linked: [{ list: "tag", name: "Đò ngang" }],
    kept: [],
    dropped: [],
  });
  const copied = applyLibrary(added, "c", "copy", counter()).stories[2];
  assert.deepEqual(
    copied.items.tag.map((entry) => entry.name),
    ["Nhân vật phụ", "Bến sông", "Đò ngang"],
  );
  assert.deepEqual(copied.uses[copied.items.tag[2].id], ["p8", "p9"]);
});

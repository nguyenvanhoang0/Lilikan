// Bộ thử hàm thuần đánh số và dời Chương (phiếu P-B79; đối chiếu `read_chapters`, `lib_chapter_move`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let gatheredVolumeNumber;
let lastPlace;
let moveChapters;
let numberChapters;
let numberRanges;
let planMove;
let volumeOrderPlace;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng và không gom phụ thuộc: các bộ thử chạy song song tranh nhau đổi tên `deps_ssr` trên Windows.
    cacheDir: "node_modules/.cache/vite-renumber-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({
    gatheredVolumeNumber,
    lastPlace,
    moveChapters,
    numberChapters,
    numberRanges,
    planMove,
  } = await server.ssrLoadModule("/src/lib/features/structure/renumber.ts"));
  ({ volumeOrderPlace } = await server.ssrLoadModule(
    "/src/lib/workspace/chapter-place.ts",
  ));
});

after(() => server.close());

const KINDS = [
  { kind_id: "main", numbering: "main_seq", counts_in_order: true },
  { kind_id: "part", numbering: "main_seq", counts_in_order: true },
  { kind_id: "side", numbering: "own_seq", counts_in_order: false },
  { kind_id: "insert", numbering: "none", counts_in_order: true },
];

// "a1" là Chương a của Quyển 1, "b" là ngoài Quyển, "s1:side" thêm loại.
function chapters(text) {
  return text.split(" ").map((word) => {
    const [name, kind_id = "main"] = word.split(":");
    const volume_id = /\d$/.test(name) ? name.at(-1) : null;
    return { chapter_id: name.replace(/\d$/, ""), volume_id, kind_id };
  });
}

const show = (list) =>
  list.map((item) => `${item.chapter_id}${item.volume_id ?? ""}`).join(" ");
const numbers = (list, first = 1) => [
  ...numberChapters(list, KINDS, first).values(),
];
const structure = (text) => ({
  rev: 3,
  chapters: chapters(text),
  kinds: KINDS,
  first_chapter_no: 1,
});
const pairs = (changes) =>
  changes.map(({ chapter, from, to }) => `${chapter.chapter_id}:${from}>${to}`);

test("numbers the main sequence through the whole story, inside volumes or not", () => {
  assert.deepEqual(numbers(chapters("a1 b1 c2 d e2 f")), [1, 2, 3, 4, 5, 6]);
});

test("kinds of the main sequence share it; own sequences and unnumbered kinds do not", () => {
  assert.deepEqual(
    numbers(chapters("a1 s1:side p1:part i1:insert b2 t:side c")),
    [1, 1, 2, null, 3, 2, 4],
  );
});

for (const [name, place, shown, changed] of [
  [
    "first",
    { before: "a" },
    "e1 a1 b1 c2 d2 f2",
    ["a:1>2", "b:2>3", "c:3>4", "d:4>5"],
  ],
  [
    "in the middle",
    { after: "a" },
    "a1 e1 b1 c2 d2 f2",
    ["b:2>3", "c:3>4", "d:4>5"],
  ],
  ["last", { after: "b" }, "a1 b1 e1 c2 d2 f2", ["c:3>4", "d:4>5"]],
]) {
  test(`moves a chapter ${name} in another volume`, () => {
    const source = structure("a1 b1 c2 d2 e2 f2");
    assert.equal(show(moveChapters(source.chapters, ["e"], "1", place)), shown);
    assert.deepEqual(
      pairs(planMove(source, ["e"], "1", place).shifted),
      changed,
    );
  });
}

test("moves within one volume, both ways", () => {
  const source = structure("a1 b1 c1 d1");
  assert.deepEqual(
    pairs(planMove(source, ["a"], "1", { after: "c" }).shifted),
    ["b:2>1", "c:3>2"],
  );
  assert.deepEqual(
    pairs(planMove(source, ["d"], "1", { before: "b" }).shifted),
    ["b:2>3", "c:3>4"],
  );
});

test("an empty or a new volume keeps the narrative place and every number", () => {
  const source = structure("a1 b1 c1");
  for (const volume of ["2", "new"]) {
    const place = lastPlace(source.chapters, ["b"], volume);
    assert.equal(place, "keep");
    const plan = planMove(source, ["b"], volume, place);
    assert.deepEqual(plan.shifted, []);
    assert.deepEqual(pairs(plan.moved), ["b:2>2"]);
    assert.equal(plan.unchanged, false);
    assert.deepEqual(plan.request.moves, [
      { chapter_id: "b", before_chapter_id: "c" },
    ]);
  }
});

const { cases: EMPTY_VOLUME_CASES } = JSON.parse(
  readFileSync(
    new URL(
      "../../../../tests/fixtures/p-g74/empty-volume-place.json",
      import.meta.url,
    ),
    "utf8",
  ),
);

// Nghiệm thu P-G74 ca 7: cùng bảng ca với lõi, Chương được dời đang đứng cuối hoặc đầu Truyện.
test("a chapter moved into an empty volume follows the volume order like the core", () => {
  for (const item of EMPTY_VOLUME_CASES) {
    const { name, before, archived = "", target, after } = item;
    const volumes = Array.from({ length: item.volumes }, (_, index) => ({
      volume_id: String(index + 1),
    }));
    // Giao diện chỉ thấy Chương không ở Lưu trữ.
    const kept = before
      .split(" ")
      .filter((word) => word && !archived.split(" ").includes(word[0]));
    for (const order of [
      [...kept, "n"],
      ["n", ...kept],
    ]) {
      const source = { ...structure(order.join(" ")), volumes };
      const volume = String(target);
      const place = volumeOrderPlace(volumes, source.chapters, ["n"], volume);
      assert.equal(
        show(moveChapters(source.chapters, ["n"], volume, place)),
        after.replace("new", "n"),
        name,
      );
    }
  }
});

// Nghiệm thu P-G74 ca 7b.
test("scattered chapters moved into an empty volume stand together in their order", () => {
  const source = structure("a b2 c d3 e");
  const volumes = ["1", "2", "3"].map((volume_id) => ({ volume_id }));
  const ids = ["a", "c", "e"];
  const place = volumeOrderPlace(volumes, source.chapters, ids, "1");
  const plan = planMove(source, ids, "1", place);
  assert.equal(
    show(moveChapters(source.chapters, ids, "1", place)),
    "a1 c1 e1 b2 d3",
  );
  // Lõi nhận đúng ba lượt này ở `src-tauri/src/tests/empty_volume.rs`.
  assert.deepEqual(plan.request.moves, [
    { chapter_id: "e", before_chapter_id: "b" },
    { chapter_id: "c", before_chapter_id: "e" },
    { chapter_id: "a", before_chapter_id: "c" },
  ]);
});

// Nghiệm thu P-G69 ca 4, 5b: dãy chính cộng thêm, dãy riêng không đổi; xem trước lượt dời theo số đó.
test("the main sequence starts at the story's first number, own sequences at one", () => {
  const list = chapters("a1 s1:side b1 i:insert t:side c:part");
  assert.deepEqual(numbers(list, 41), [41, 1, 42, null, 2, 43]);
  assert.deepEqual(numbers(list, 0), [0, 1, 1, null, 2, 2]);
  const source = { ...structure("a1 b1 c1"), first_chapter_no: 41 };
  const plan = planMove(source, ["a"], null, "end");
  assert.deepEqual(pairs(plan.moved), ["a:41>43"]);
  assert.deepEqual(pairs(plan.shifted), ["b:42>41", "c:43>42"]);
});

test("leaving every volume goes to the end of the story and keeps counting", () => {
  const source = structure("a1 b1 c1 d");
  const plan = planMove(
    source,
    ["b"],
    null,
    lastPlace(source.chapters, ["b"], null),
  );
  assert.deepEqual(pairs(plan.moved), ["b:2>4"]);
  assert.deepEqual(pairs(plan.shifted), ["c:3>2", "d:4>3"]);
  assert.deepEqual(plan.request.moves, [
    { chapter_id: "b", before_chapter_id: null },
  ]);
});

test("a chapter outside the volumes can be placed inside one", () => {
  const source = structure("a1 b1 c2 d");
  const plan = planMove(source, ["d"], "1", { after: "a" });
  assert.deepEqual(pairs(plan.moved), ["d:4>2"]);
  assert.deepEqual(pairs(plan.shifted), ["b:2>3", "c:3>4"]);
});

test("moving a side story only renumbers its own sequence", () => {
  const source = structure("a1 s1:side b1 t1:side c1");
  const plan = planMove(source, ["t"], "1", { before: "a" });
  assert.deepEqual(pairs(plan.moved), ["t:2>1"]);
  assert.deepEqual(pairs(plan.shifted), ["s:1>2"]);
});

test("moving an unnumbered chapter changes no number", () => {
  const source = structure("a1 i1:insert b1");
  const plan = planMove(source, ["i"], "1", { after: "b" });
  assert.deepEqual(pairs(plan.moved), ["i:null>null"]);
  assert.deepEqual(plan.shifted, []);
  assert.equal(plan.unchanged, false);
});

test("gathering keeps the order and follows the last chapter of the volume", () => {
  const source = structure("a1 b1 c2 d2 s:side e f");
  const ids = ["f", "e"];
  const into1 = planMove(
    source,
    ids,
    "1",
    lastPlace(source.chapters, ids, "1"),
  );
  assert.deepEqual(pairs(into1.moved), ["e:5>3", "f:6>4"]);
  assert.deepEqual(pairs(into1.shifted), ["c:3>5", "d:4>6"]);
  const into2 = planMove(
    source,
    ids,
    "2",
    lastPlace(source.chapters, ids, "2"),
  );
  assert.deepEqual(into2.shifted, []);
});

test("the same place is not a change", () => {
  const source = structure("a1 b1 c1");
  assert.equal(planMove(source, ["b"], "1", { after: "a" }).unchanged, true);
  assert.equal(planMove(source, ["c"], "1", { after: "a" }).unchanged, false);
});

test("the requested steps, run one by one like the core, give the preview", () => {
  const source = structure("a1 b1 c2 d2 s:side e f");
  for (const [ids, volume, place] of [
    [["e", "s", "f"], "1", { after: "a" }],
    [["a", "d"], "2", { after: "c" }],
    [["b", "e"], "2", "keep"],
    [["a", "c"], null, "end"],
  ]) {
    const { request } = planMove(source, ids, volume, place);
    assert.equal(request.expected_rev, 3);
    const done = request.moves.reduce(
      (list, { chapter_id, before_chapter_id }) =>
        moveChapters(
          list,
          [chapter_id],
          volume,
          before_chapter_id === null ? "end" : { before: before_chapter_id },
        ),
      source.chapters,
    );
    assert.equal(
      show(done),
      show(moveChapters(source.chapters, ids, volume, place)),
    );
  }
});

test("groups numbers into ranges", () => {
  assert.deepEqual(numberRanges([9, 5, 4, 6]), [
    [4, 6],
    [9, 9],
  ]);
  assert.deepEqual(numberRanges([]), []);
});

// Nghiệm thu P-A96 phần 2 ca 1, 5: cùng luật với `place_gathered_volume` của lõi.
for (const [name, text, ids, expected] of [
  ["told before the first volume", "a b c1 d2", ["a", "b"], 1],
  ["told between two volumes", "a1 b c2", ["b"], 2],
  ["told last", "a1 b2 c", ["c"], 3],
  ["a volume that loses its first chapter", "a1 b1", ["a"], 1],
  ["volumes without chapters are no anchor", "a b2", ["a"], 2],
])
  test(`a gathered volume gets its number: ${name}`, () => {
    const story = {
      chapters: chapters(text),
      volumes: [{ volume_id: "1" }, { volume_id: "2" }],
    };
    assert.equal(gatheredVolumeNumber(story, ids, "keep"), expected);
  });

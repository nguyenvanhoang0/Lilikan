// Bộ thử hàm thuần đánh số và dời Chương (phiếu P-B79; đối chiếu `read_chapters`, `lib_chapter_move`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let gatheredVolumeNumber;
let gatherVolume;
let moveChapters;
let numberChapters;
let numberRanges;
let planGather;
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
    gatherVolume,
    moveChapters,
    numberChapters,
    numberRanges,
    planGather,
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
    const plan = planGather(source, ["b"], volume);
    assert.equal(plan.spot, "keep");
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
  const plan = planMove(source, ["b"], null, "end");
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

// Chạy từng bước của lượt ghi như lõi: dời một Chương tới ngay trước mốc của nó.
const written = (source, volume, { request }) =>
  request.moves.reduce(
    (list, { chapter_id, before_chapter_id }) =>
      moveChapters(
        list,
        [chapter_id],
        volume,
        before_chapter_id === null ? "end" : { before: before_chapter_id },
      ),
    source.chapters,
  );

// Bảng ca P-K51, hàng 1 đến 5: [tên, trước, Chương được gom, Quyển, sau, chỗ, mọi Chương đổi số].
for (const [name, text, ids, volume, after, spot, changed] of [
  [
    "ca 1: chapters told just before the volume keep every number",
    "a b c d e f g h i1",
    "a b c d e f g h",
    "1",
    "a1 b1 c1 d1 e1 f1 g1 h1 i1",
    "same_order",
    "",
  ],
  [
    "ca 2: chapters told after the volume go last, in their order",
    "a1 b1 c2 d2 s:side e f",
    "f e",
    "1",
    "a1 b1 e1 f1 c2 d2 s",
    "last",
    "c:3>5 d:4>6 e:5>3 f:6>4",
  ],
  [
    "ca 3: one side goes first and the other last",
    "a b c2 d1 e1 f2 g h",
    "a b g h",
    "1",
    "c2 a1 b1 d1 e1 g1 h1 f2",
    "story_order",
    "a:1>2 b:2>3 c:3>1 f:6>8 g:7>6 h:8>7",
  ],
  [
    "ca 4: a chapter between the volume's own stays where it is",
    "a1 b c1 d2",
    "b",
    "1",
    "a1 b1 c1 d2",
    "same_order",
    "",
  ],
  [
    "ca 4: only the chapters outside the volume's span move",
    "a b2 c1 d e f1",
    "a d",
    "1",
    "b2 a1 c1 d1 e f1",
    "story_order",
    "a:1>2 b:2>1",
  ],
  [
    "ca 5: another volume in between, going down",
    "a b c1 d1 e2",
    "a b",
    "2",
    "c1 d1 a2 b2 e2",
    "first",
    "a:1>3 b:2>4 c:3>1 d:4>2",
  ],
])
  test(`P-K51 ${name}`, () => {
    const source = structure(text);
    const plan = planGather(source, ids.split(" "), volume);
    assert.equal(show(written(source, volume, plan)), after);
    assert.equal(plan.spot, spot);
    assert.deepEqual(
      pairs(
        [...plan.moved, ...plan.shifted].filter(({ from, to }) => from !== to),
      ).sort(),
      changed.split(" ").filter(Boolean),
    );
  });

// Lượt ghi chỉ nêu Chương được gom, từ cuối lên.
test("P-K51 only the gathered chapters are written", () => {
  const source = structure("a b2 c1 d e f1");
  assert.deepEqual(planGather(source, ["a", "d"], "1").request.moves, [
    { chapter_id: "d", before_chapter_id: "e" },
    { chapter_id: "a", before_chapter_id: "c" },
  ]);
});

const withVolumes = (text, count) => ({
  ...structure(text),
  volumes: Array.from({ length: count }, (_, index) => ({
    volume_id: String(index + 1),
  })),
});

for (const [name, text, count, ids, expected] of [
  ["ca 6: the volume told right after them", "a b c1 d2 e2", 2, "a b", "1"],
  ["ca 6: a tie goes to the later volume", "a1 b c2", 2, "b", "2"],
  ["ca 6: nothing picked", "a1 b c2", 2, "", "2"],
  // Ba Chương đứng trước, năm Chương đứng sau: vào Quyển 3 đổi 14 số, vào Quyển 1 chỉ đổi 7.
  [
    "ca 6b: three before volume 1, five after volume 3",
    "a b c d1 e1 f1 g1 h1 i1 j1 k1 l1 m1 n2 o3 p q r s t",
    3,
    "a b c p q r s t",
    "1",
  ],
  // Quyển trống giữ mọi số nên phải đứng ngoài lượt so, dù nằm cuối hay giữa.
  [
    "ca 6d: ca 1 with an empty volume 2",
    "a b c d e f g h i1",
    2,
    "a b c d e f g h",
    "1",
  ],
  [
    "ca 6e: ca 6b with an empty volume 4",
    "a b c d1 e1 f1 g1 h1 i1 j1 k1 l1 m1 n2 o3 p q r s t",
    4,
    "a b c p q r s t",
    "1",
  ],
  ["ca 6d: an empty volume in between", "a b c1 d3", 3, "a b", "1"],
  ["ca 6d: a volume left empty by the gathering", "a2 b1 c", 2, "a", "1"],
  ["ca 6d: every volume is empty", "a b", 2, "a b", "1"],
  ["ca 7: no volume yet", "a b", 0, "a b", "new"],
])
  test(`P-K51 ${name}`, () => {
    const source = withVolumes(text, count);
    const picked = ids.split(" ").filter(Boolean);
    assert.equal(gatherVolume(source, picked), expected);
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

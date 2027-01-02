// Phiên bản và so sánh theo đoạn (phiếu P-B82): đúng quy tắc của lõi, và các chỗ khác để đi qua.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import {
  canSetMain,
  createVersion,
  lastEdited,
  newestFirst,
  nextVersionNo,
  recordWrite,
  setMain,
  setWorking,
  tipContent,
  workingVersionId,
} from "./version-book.ts";

// Các tệp này nhập tệp khác không kèm đuôi nên phải nạp qua Vite.
let server;
let blocksOf;
let changedWords;
let splitRuns;
let buildPlaces;
let compareContents;
let runsOf;
let markNames;
let createdText;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-versions-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ compareContents } = await server.ssrLoadModule(
    "/src/lib/workspace/compare.sample.ts",
  ));
  ({ blocksOf, buildPlaces, changedWords, runsOf, splitRuns } =
    await server.ssrLoadModule("/src/lib/features/versions/compare.ts"));
  ({ markNames, createdText } = await server.ssrLoadModule(
    "/src/lib/features/versions/labels.ts",
  ));
});

after(() => server.close());

const p = (id, text, marks) => ({
  type: "paragraph",
  ...(id && { attrs: { id } }),
  content: [{ type: "text", text, ...(marks && { marks }) }],
});
const doc = (...content) => ({ type: "doc", content });
const placesOf = (before, after) => buildPlaces(compareContents(before, after));
const brief = (before, after) =>
  placesOf(before, after).map((place) => [
    place.before,
    place.after,
    place.kinds.join("+"),
  ]);

const V1 = doc(p("a", "một"));
const book = (main_auto) => ({
  list: {
    main_version_id: "v1",
    main_auto,
    working_revision_id: "r1",
    versions: [
      {
        version_id: "v1",
        version_no: 1,
        label: "v1",
        source_revision_id: null,
        tip_revision_id: "r1",
        created_utc_ms: 1,
      },
    ],
    revisions: [
      {
        revision_id: "r1",
        version_id: "v1",
        parent_revision_id: null,
        save_kind: "manual",
        is_content_write: true,
        saved_utc_ms: 1,
      },
    ],
    checkpoints: [],
  },
  contents: { r1: V1 },
});
const create = (from, number) =>
  createVersion(from, {
    version_id: `v${number}`,
    revision_id: `r${number}`,
    label: null,
    now: number,
  });
const write = (from, content = doc(p("a", "hai"))) =>
  recordWrite(from, { revision_id: "written", content, now: 9 });
const marks = ({ list }) => [
  list.main_version_id,
  list.main_auto,
  workingVersionId(list),
];

test("creating a version moves writing there and leaves the main version alone", () => {
  for (const auto of [true, false]) {
    const next = create(book(auto), 2);
    assert.deepEqual(marks(next), ["v1", auto, "v2"]);
    assert.deepEqual(tipContent(next, "v2"), V1);
  }
});

test("the automatic main version follows only new text, a chosen one never moves", () => {
  assert.deepEqual(marks(write(create(book(true), 2))), ["v2", true, "v2"]);
  const chosen = write(create(book(false), 2));
  assert.deepEqual(marks(chosen), ["v1", false, "v2"]);
  assert.deepEqual(tipContent(chosen, "v1"), V1);
});

test("setting the main version leaves the writing place alone, moving it leaves the main version alone", () => {
  const set = setMain(write(create(book(false), 2)), "v2");
  assert.deepEqual(marks(set), ["v2", false, "v2"]);
  assert.deepEqual(marks(setMain(set, "v1")), ["v1", false, "v2"]);
  assert.deepEqual(marks(setWorking(set, "v1")), ["v2", false, "v1"]);
});

test("back to automatic picks the version with the last written text", () => {
  const copied = setMain(create(book(true), 2), "v2");
  assert.deepEqual(marks(setMain(copied, null)), ["v1", true, "v2"]);
  const written = setMain(write(create(book(true), 2)), "v2");
  assert.deepEqual(marks(setMain(written, null)), ["v2", true, "v2"]);
});

test("an automatic main version can still be pinned", () => {
  assert.equal(canSetMain(book(true).list, "v1"), true);
  assert.equal(canSetMain(book(false).list, "v1"), false);
});

test("versions are ordered by number, not by text", () => {
  let many = book(true);
  for (let number = 2; number <= 10; number += 1) many = create(many, number);
  assert.deepEqual(
    newestFirst(many.list).map((item) => item.version_no),
    [10, 9, 8, 7, 6, 5, 4, 3, 2, 1],
  );
});

test("swapping the two versions swaps added and removed", () => {
  const long = doc(p("a", "một"), p("b", "hai"));
  assert.deepEqual(brief(V1, long), [[null, 1, "added"]]);
  assert.deepEqual(brief(long, V1), [[1, null, "removed"]]);
  assert.deepEqual(brief(long, structuredClone(long)), []);
});

test("a moved paragraph is one place, and one place with two kinds when also edited", () => {
  const before = doc(p("a", "1"), p("b", "2"), p("c", "3"), p("d", "4"));
  assert.deepEqual(
    brief(before, doc(p("d", "4"), p("a", "1"), p("b", "2"), p("c", "3"))),
    [[3, 0, "moved"]],
  );
  assert.deepEqual(
    brief(before, doc(p("d", "4!"), p("a", "1"), p("b", "2"), p("c", "3"))),
    [[3, 0, "moved+changed"]],
  );
});

test("paragraphs without an id, or sharing one, stay separate places", () => {
  assert.deepEqual(
    brief(doc(p(null, "1"), p(null, "2")), doc(p(null, "1!"), p(null, "2!"))),
    [
      [0, 0, "changed"],
      [1, 1, "changed"],
    ],
  );
  assert.deepEqual(brief(doc(p("a", "1")), doc(p("a", "1!"), p("a", "2"))), [
    [0, 0, "changed"],
    [null, 1, "added"],
  ]);
});

test("a new id alone is no place, a new format is not an edit", () => {
  assert.deepEqual(brief(doc(p(null, "1")), doc(p("a", "1"))), []);
  assert.deepEqual(
    brief(doc({ ...p(null, "1"), attrs: { id: null } }), doc(p("a", "1"))),
    [],
  );
  assert.deepEqual(
    brief(doc(p("a", "1")), doc(p("b", "0"), p("a", "1", [{ type: "bold" }]))),
    [
      [null, 0, "added"],
      [0, 1, "format"],
    ],
  );
  const heading = { ...p("a", "1"), type: "heading", attrs: { id: "a" } };
  assert.deepEqual(brief(doc(p("a", "1")), doc(heading)), [[0, 0, "format"]]);
});

test("a pane without the paragraph goes to the nearest one before it, or stays", () => {
  const before = doc(p("a", "1"), p("b", "2"), p("c", "3"));
  const after = doc(p("x", "0"), p("a", "1"), p("y", "5"), p("b", "2"));
  assert.deepEqual(
    placesOf(before, after).map((place) => [
      place.kinds[0],
      place.scrollBefore,
      place.scrollAfter,
    ]),
    [
      ["added", null, 0],
      ["removed", 2, 3],
      ["added", 0, 2],
    ],
  );
});

test("an unchanged paragraph that crossed one without an id keeps its own pair", () => {
  // Lõi khớp đoạn không có ID theo vị trí, nên «n» đứng yên còn «a» đi qua nó mà không bị coi là dời.
  const before = doc(p("a", "1"), p(null, "n"), p("c", "3"));
  const after = doc(p("x", "0"), p(null, "n"), p("a", "1"), p("y", "5"));
  assert.deepEqual(
    placesOf(before, after).map((place) => [
      place.kinds[0],
      place.scrollBefore,
      place.scrollAfter,
    ]),
    [
      ["added", null, 0],
      ["removed", 2, 1],
      ["added", 0, 3],
    ],
  );
});

test("a scene break is drawn but does not count as a position", () => {
  const content = doc(p("a", "1"), { type: "horizontalRule" }, p("b", "2"));
  assert.deepEqual(
    blocksOf(content).map((block) => block.position),
    [0, null, 1],
  );
});

test("text keeps its format when split for drawing", () => {
  const node = p("a", "đậm", [{ type: "bold" }, { type: "italic" }]);
  const plain = {
    bold: false,
    italic: false,
    underline: false,
    strike: false,
    link: false,
  };
  assert.deepEqual(runsOf(node), [
    { ...plain, text: "đậm", bold: true, italic: true },
  ]);
  // P-F07 ca 6: ba dấu mới cũng hiện khi so hai phiên bản.
  const linked = p("b", "bến", [
    { type: "link", attrs: { href: "https://example.com/" } },
    { type: "underline" },
    { type: "strike" },
  ]);
  assert.deepEqual(runsOf(linked), [
    { ...plain, text: "bến", underline: true, strike: true, link: true },
  ]);
});

test("assigning ids keeps untouched paragraphs in unchanged and leaves only real edits", () => {
  const old = doc(
    p(null, "một"),
    { type: "paragraph", attrs: {}, content: [{ type: "text", text: "hai" }] },
    {
      type: "paragraph",
      attrs: { id: null },
      content: [{ type: "text", text: "ba" }],
    },
  );
  const next = doc(p("a", "một"), p("b", "hai"), p("c", "ba!"));
  const res = compareContents(old, next);
  assert.deepEqual(
    res.changed.map((item) => [item.before_position, item.after_position]),
    [[2, 2]],
  );
  assert.deepEqual(res.unchanged, [
    { before_position: 0, after_position: 0 },
    { before_position: 1, after_position: 1 },
  ]);
  assert.deepEqual(res.added, []);
  assert.deepEqual(res.removed, []);
  assert.deepEqual(res.moved, []);
});

test("child node id changes stay in changed, while moved pairs stay out of unchanged", () => {
  const childOld = {
    type: "paragraph",
    attrs: { id: "p1" },
    content: [{ type: "mention", attrs: { id: "c1" } }],
  };
  const childNew = {
    type: "paragraph",
    attrs: { id: "p1" },
    content: [{ type: "mention", attrs: { id: "c2" } }],
  };
  assert.equal(compareContents(doc(childOld), doc(childNew)).changed.length, 1);

  const moved = compareContents(
    doc(p("a", "1"), p("b", "2"), p("c", "3")),
    doc(p("c", "3"), p("a", "1"), p("b", "2")),
  );
  assert.deepEqual(
    moved.moved.map((item) => [item.before_position, item.after_position]),
    [[2, 0]],
  );
  assert.deepEqual(moved.unchanged, [
    { before_position: 0, after_position: 1 },
    { before_position: 1, after_position: 2 },
  ]);

  const inserted = compareContents(
    doc(p("a", "1"), p("b", "2")),
    doc(p("x", "0"), p("a", "1"), p("b", "2")),
  );
  assert.deepEqual(inserted.unchanged, [
    { before_position: 0, after_position: 1 },
    { before_position: 1, after_position: 2 },
  ]);

  const noIds = compareContents(
    doc(p(null, "1"), p(null, "2")),
    doc(p(null, "1"), p(null, "2")),
  );
  assert.deepEqual(noIds.unchanged, [
    { before_position: 0, after_position: 0 },
    { before_position: 1, after_position: 1 },
  ]);
});

// P-F77, hàng 7: cùng kết quả với lõi ở các ca của `compare_pasted.rs` (P-G18), mỗi bên một bộ ID.
test("the sample pairs pasted paragraphs by their words, like the core", () => {
  const side = (prefix, texts) =>
    doc(...texts.map((text, index) => p(`${prefix}-${index}`, text)));
  const pasted = (before, after) => {
    const res = compareContents(side("old", before), side("new", after));
    const places = (items) =>
      items.map((item) => [item.before_position, item.after_position]);
    return {
      added: places(res.added),
      removed: places(res.removed),
      changed: places(res.changed),
      moved: places(res.moved),
      unchanged: places(res.unchanged),
    };
  };
  const none = { added: [], removed: [], changed: [], moved: [] };

  // Chữa một câu, thêm một đoạn ở đầu.
  assert.deepEqual(
    pasted(
      ["Hạnh chèo thuyền ra giữa sông.", "Trời đổ mưa.", "—"],
      ["Mở đầu mới.", "Hạnh chèo thuyền ra bến sông.", "Trời đổ mưa.", "—"],
    ),
    {
      ...none,
      added: [[null, 0]],
      changed: [[0, 1]],
      unchanged: [
        [1, 2],
        [2, 3],
      ],
    },
  );
  // Đoạn giống hệt nhau ghép theo thứ tự.
  assert.deepEqual(
    pasted(["—", "Im lặng.", "—"], ["—", "Im lặng.", "Im lặng.", "—"]),
    {
      ...none,
      added: [[null, 2]],
      unchanged: [
        [0, 0],
        [1, 1],
        [2, 3],
      ],
    },
  );
  // Đúng nửa số tiếng chung thì ghép, dưới nửa thì không; đoạn chỉ có dấu thì phải giống hệt.
  assert.deepEqual(pasted(["Đi."], ["Đi thôi con."]).changed, [[0, 0]]);
  assert.deepEqual(pasted(["Đi."], ["Đi thôi con à."]), {
    ...none,
    added: [[null, 0]],
    removed: [[0, null]],
    unchanged: [],
  });
  assert.deepEqual(pasted(["***"], ["—"]).changed, []);
  assert.deepEqual(pasted(["Đi."], ["Đi!", "Đi."]), {
    ...none,
    added: [[null, 0]],
    unchanged: [[0, 1]],
  });
  // Khác dạng tổ hợp dấu và khoảng trắng cuối đoạn thì vẫn là đứng nguyên.
  assert.deepEqual(
    pasted(["Hạnh về bến."], ["Hạnh về bến. ".normalize("NFD")]).unchanged,
    [[0, 0]],
  );
});

test("buildPlaces derives scroll pairs from unchanged, moved, and changed", () => {
  const places = buildPlaces({
    added: [
      {
        paragraph_id: "x",
        before_position: null,
        after_position: 0,
        before: null,
        after: p("x", "0"),
      },
    ],
    removed: [
      {
        paragraph_id: "c",
        before_position: 2,
        after_position: null,
        before: p("c", "3"),
        after: null,
      },
    ],
    changed: [],
    moved: [],
    unchanged: [
      { before_position: 0, after_position: 1 },
      { before_position: 1, after_position: 2 },
    ],
  });
  assert.deepEqual(
    places.map((place) => [
      place.kinds[0],
      place.scrollBefore,
      place.scrollAfter,
    ]),
    [
      ["added", null, 0],
      ["removed", 2, 2],
    ],
  );
});

test("identical snapshots keep every position even with duplicate ids", () => {
  const content = doc(p("a", "1"), p("a", "2"), p(null, "3"));
  assert.deepEqual(compareContents(content, structuredClone(content)), {
    added: [],
    removed: [],
    changed: [],
    moved: [],
    unchanged: [
      { before_position: 0, after_position: 0 },
      { before_position: 1, after_position: 1 },
      { before_position: 2, after_position: 2 },
    ],
  });
});

test("a mark is named by its time, with the day or the seconds only when needed", () => {
  const today = new Date();
  today.setHours(9, 8, 21, 0);
  const at = (days, seconds) => {
    const date = new Date(today);
    date.setDate(date.getDate() - days);
    date.setSeconds(seconds);
    return date;
  };
  const dates = [at(0, 21), at(0, 5), at(1, 21)];
  const names = markNames(
    { version_no: 1 },
    dates.map((date, index) => ({
      checkpoint_id: `m${index}`,
      created_utc_ms: date.getTime(),
    })),
  );
  const two = (number) => String(number).padStart(2, "0");
  const day = `${two(dates[2].getDate())}/${two(dates[2].getMonth() + 1)}`;
  assert.deepEqual(
    [...names.values()],
    ["v1 · 09:08:21", "v1 · 09:08:05", `v1 · ${day} 09:08`],
  );
});

test("a version created today shows the time, this year the day, another year the full date", () => {
  const now = new Date();
  const at = (year, month, day) =>
    createdText({
      created_utc_ms: new Date(year, month, day, 9, 8, 21).getTime(),
    });
  const year = now.getFullYear();
  assert.equal(at(year, now.getMonth(), now.getDate()), "Tạo 09:08");
  // Một ngày của năm nay chắc chắn không phải hôm nay.
  const month = now.getMonth() === 5 ? 6 : 5;
  assert.equal(at(year, month, 15), `Tạo 15/0${month + 1} 09:08`);
  assert.equal(at(year - 1, 11, 29), `Tạo 29/12/${year - 1}, 09:08`);
});

test("the last edit skips saves that changed no text", () => {
  const save = (version_id, is_content_write, saved_utc_ms) => ({
    version_id,
    is_content_write,
    saved_utc_ms,
  });
  const list = {
    revisions: [
      save("a", true, 10),
      save("a", true, 30),
      save("a", false, 40),
      save("b", false, 50),
    ],
  };
  assert.equal(lastEdited(list, "a"), 30);
  assert.equal(lastEdited(list, "b"), undefined);
});

// Các khúc chữ khác nhau, đọc thẳng bằng chữ (phiếu P-F46, ca 8).
const wordsIn = (before, after) => {
  const words = changedWords(before, after);
  const cut = (text, ranges) =>
    ranges.map(({ start, end }) => text.slice(start, end));
  return words && [cut(before, words.before), cut(after, words.after)];
};

test("case 8: only the changed words of a long paragraph are picked, on both sides", () => {
  const same = "gió ".repeat(149);
  assert.deepEqual(wordsIn(`${same}bắc`, `${same}nam`), [["bắc"], ["nam"]]);
  assert.deepEqual(wordsIn("Trời lạnh, gió to.", "Trời rất lạnh, gió to."), [
    [],
    ["rất"],
  ]);
  // Tiếng liền nhau là một khúc; tiếng chung ở giữa thì tách.
  assert.deepEqual(
    wordsIn("một hai ba bốn năm sáu", "một HAI BA bốn NĂM sáu"),
    [
      ["hai ba", "năm"],
      ["HAI BA", "NĂM"],
    ],
  );
  assert.deepEqual(wordsIn("tạm  biệt", "tạm biệt"), [[], []]);
  // Chữ ngoài BMP: vị trí tính theo UTF-16, không cắt đôi.
  assert.deepEqual(wordsIn("sao 🌙🌙 sáng", "sao 🌙🌙 mờ"), [["sáng"], ["mờ"]]);
});

test("case 8: a paragraph that is mostly new is not marked in bits", () => {
  assert.equal(wordsIn("một hai ba bốn", "một năm sáu bảy"), undefined);
  assert.equal(wordsIn("", "một"), undefined);
  // Đúng nửa số tiếng còn chung thì vẫn tô.
  assert.deepEqual(wordsIn("một hai ba bốn", "một hai sáu bảy"), [
    ["ba bốn"],
    ["sáu bảy"],
  ]);
});

test("case 8: marking changed words keeps the format of each run", () => {
  const plain = {
    italic: false,
    underline: false,
    strike: false,
    link: false,
  };
  assert.deepEqual(
    splitRuns(
      [
        { ...plain, text: "gió b", bold: false },
        { ...plain, text: "ắc to", bold: true },
      ],
      [{ start: 4, end: 7 }],
    ).map(({ text, bold, differs }) => [text, bold, differs]),
    [
      ["gió ", false, false],
      ["b", false, true],
      ["ắc", true, true],
      [" to", true, false],
    ],
  );
});

test("the next version number comes from the list when it says so", () => {
  const { list } = create(book(true), 2);
  assert.equal(nextVersionNo({ ...list, next_version_no: 7 }), 7);
  assert.equal(nextVersionNo({ ...list, next_version_no: undefined }), 3);
});

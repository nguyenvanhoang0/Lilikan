import assert from "node:assert/strict";
import { test } from "node:test";
import {
  columnRows,
  contentDoc,
  contentParagraphs,
  hasText,
  neighbourChapter,
  passageOf,
  placedParts,
  rowPassages,
  sceneGaps,
  sceneItems,
  sceneName,
  scenesOfChapter,
  typeBefore,
} from "./scenes.ts";

const scene = (scene_id, first, last = first, type_code = "action") => ({
  scene_id,
  title: scene_id,
  type_code,
  chapter_id: "c12",
  passage: first === null ? null : { first, last },
});

test("scene name runs from the first letter to the end of the first clause", () => {
  const cases = [
    ["– Ông Sáu ơi, trời sắp mưa.", "Ông Sáu ơi"],
    ["Hạnh bước lên cầu, từng nhịp ván kêu.", "Hạnh bước lên cầu"],
    ["\u00a0«Đừng chèo nữa» ông nói; rồi thôi", "Đừng chèo nữa» ông nói"],
    ["(«Đợi đã»)", "Đợi đã"],
    ["Con đò… lùi", "Con đò"],
    ["Đi đâu? Về", "Đi đâu"],
    ["Hết đoạn một\nđoạn hai", "Hết đoạn một"],
    ["12 giờ đêm!", "12 giờ đêm"],
  ];
  for (const [text, name] of cases) assert.equal(sceneName(text), name);
});

test("scene name keeps decomposed Vietnamese marks and has no length cap", () => {
  const decomposed = "Ông Sáu ở".normalize("NFD");
  assert.equal(sceneName(`— ${decomposed}, rồi`), decomposed);
  const long = "nước ròng ".repeat(60).trim();
  assert.equal(sceneName(long), long);
});

test("scene name is empty when nothing readable is selected", () => {
  for (const text of ["", " \u00a0", "— … !", "\n"])
    assert.equal(sceneName(text), "");
});

test("every whitespace kind counts as blank", () => {
  for (const text of ["", " ", "\u00a0", "\u202f", "\u2007", " \n\t\u00a0"])
    assert.equal(hasText(text), false);
  assert.equal(hasText("–"), true);
});

test("a passage ignores blocks the selection only touches", () => {
  const blocks = [
    { no: 1, text: "" },
    { no: 2, text: "hai" },
    { no: 3, text: "" },
    { no: 4, text: "bốn" },
    { no: 5, text: "\u00a0" },
  ];
  assert.deepEqual(passageOf(blocks), { first: 2, last: 4 });
  assert.equal(passageOf([{ no: 1, text: " " }]), null);
  assert.equal(passageOf([]), null);
});

test("scenes follow paragraph order with planned scenes last", () => {
  const scenes = [
    scene("planned-1", null),
    scene("late", 4),
    scene("planned-2", null),
    scene("wide", 2, 4),
    scene("narrow", 2),
    { ...scene("other", 1), chapter_id: "c13" },
  ];
  assert.deepEqual(
    scenesOfChapter(scenes, "c12").map((item) => item.scene_id),
    ["narrow", "wide", "late", "planned-1", "planned-2"],
  );
});

test("a new scene takes the type of the scene before it", () => {
  const scenes = [scene("a", 1, 1, "dialogue"), scene("b", 3, 3, "rest")];
  const type = (passage) => typeBefore(scenes, "c12", passage, "action");
  assert.equal(type({ first: 2, last: 2 }), "dialogue");
  assert.equal(type({ first: 4, last: 4 }), "rest");
  assert.equal(type(null), "rest");
  assert.equal(typeBefore([], "c12", null, "action"), "action");
});

test("chapter steps stop at both ends", () => {
  const chapters = ["a", "b"].map((chapter_id, index) => ({
    chapter_id,
    chapter_no: index + 1,
    title: chapter_id,
  }));
  assert.equal(neighbourChapter(chapters, "a", 1)?.chapter_id, "b");
  assert.equal(neighbourChapter(chapters, "a", -1), undefined);
  assert.equal(neighbourChapter(chapters, "b", 1), undefined);
});

test("scenes of the vault take their paragraph numbers from the text", () => {
  const part = (first, last) => ({
    part_id: `${first}-${last}`,
    doc_id: "d",
    place: first && { first_paragraph: first, last_paragraph: last },
  });
  const res = {
    enabled: true,
    timeline: null,
    scene_types: [{ type_code: "duel", name: "Đấu kiếm" }],
    scenes: [
      {
        scene_id: "two",
        title: "",
        type_code: "duel",
        parts: [part("b", "c")],
      },
      { scene_id: "gone", title: "", type_code: null, parts: [part(null)] },
      {
        scene_id: "many",
        title: "",
        type_code: null,
        parts: [part(null), part("d", "d"), part("a", "x")],
      },
    ],
    continued: [],
    planned: [{ scene_id: "plan", title: "", type_code: null }],
  };
  const read = (ids) => sceneItems(res, "c12", ids);
  const [two, gone, many, plan] = read(["a", "b", "c", "d"]);
  assert.deepEqual(two.passage, { first: 2, last: 3 });
  assert.equal(two.type_name, "Đấu kiếm");
  assert.equal(gone.passage, "lost");
  assert.deepEqual(many.parts, ["lost", { first: 4, last: 4 }, "lost"]);
  assert.deepEqual(placedParts(many), [{ first: 4, last: 4 }]);
  assert.equal(plan.passage, null);
  // Chèn một đoạn phía trên.
  assert.deepEqual(read(["new", "a", "b", "c", "d"])[0].passage, {
    first: 3,
    last: 4,
  });
  assert.deepEqual(
    scenesOfChapter(read(["a", "b", "c", "d"]), "c12").map(
      ({ scene_id }) => scene_id,
    ),
    ["two", "many", "gone", "plan"],
  );
  assert.equal(
    typeBefore([gone], "c12", { first: 1, last: 1 }, "action"),
    "action",
  );
});

// Nghiệm thu P-K46 ca 1, 2: phần tiếp của cảnh ở Chương trước lấp dải «Chưa gắn cảnh» và đứng trước cảnh kế.
test("the rest of a scene from the chapter before leaves no gap", () => {
  const ids = ["a", "b", "c", "d"];
  const at = (first, last) => [
    {
      part_id: first,
      doc_id: "d",
      place: { first_paragraph: first, last_paragraph: last },
    },
  ];
  const origin = { first_chapter: null, follows: true };
  const res = {
    scene_types: [],
    scenes: [
      { scene_id: "own", title: "Bến", type_code: null, parts: at("c", "d") },
    ],
    continued: [
      {
        scene_id: "rest",
        title: "Bếp",
        type_code: "rest",
        parts: at("a", "b"),
        ...origin,
      },
    ],
    planned: [],
  };
  const items = sceneItems(res, "c15", ids);
  const gaps = sceneGaps(items, { ids, blank: [] });
  assert.deepEqual(gaps, []);
  const rows = columnRows(scenesOfChapter(items, "c15"), gaps);
  assert.deepEqual(
    rows.map(({ scene }) => [scene.scene_id, scene.origin]),
    [
      ["rest", origin],
      ["own", undefined],
    ],
  );
  assert.deepEqual(rowPassages("rest", items, gaps), [{ first: 1, last: 2 }]);
});

test("paragraphs of saved text are counted like the core does", () => {
  const block = (type, id, content) => ({ type, attrs: { id }, content });
  const doc = {
    type: "doc",
    content: [
      block("heading", "h"),
      { type: "horizontalRule" },
      { type: "blockquote", content: [block("paragraph", "p")] },
    ],
  };
  assert.deepEqual(contentParagraphs(doc), ["h", "p"]);
});

const doc = (count, blank = []) => ({
  ids: Array.from({ length: count }, (_, index) => `p${index + 1}`),
  blank: blank.map((no) => `p${no}`),
});
const spans = (gaps) =>
  gaps.map(({ passage }) => [passage.first, passage.last]);

test("gaps are the written paragraphs that no scene holds", () => {
  const whole = { ...scene("m", 2), parts: [{ first: 2, last: 2 }, "lost"] };
  const cases = [
    [[], doc(3), [[1, 3]]],
    [[], doc(3, [1, 2, 3]), []],
    [[], doc(0), []],
    // Đoạn trống ở hai đầu dải bỏ đi, ở giữa thì giữ.
    [[], doc(6, [1, 3, 6]), [[2, 5]]],
    [
      [scene("a", 2, 3)],
      doc(5),
      [
        [1, 1],
        [4, 5],
      ],
    ],
    // Hai cảnh chồng nhau, sát nhau; cảnh dự kiến và phần mất chỗ không giữ đoạn nào.
    [[scene("a", 1, 3), scene("b", 2, 4)], doc(4), []],
    [[whole, scene("plan", null)], doc(2), [[1, 1]]],
    // Dải trống giữa hai cảnh không thành hàng.
    [[scene("a", 1), scene("b", 3)], doc(3, [2]), []],
  ];
  for (const [scenes, paragraphs, expected] of cases)
    assert.deepEqual(spans(sceneGaps(scenes, paragraphs)), expected);
});

test("a gap stands before the first scene that starts after it", () => {
  const list = [
    scene("a", 2, 3),
    scene("b", 5),
    { ...scene("gone", 1), passage: "lost" },
    scene("plan", null),
  ];
  const gaps = sceneGaps(list, doc(7));
  const rows = columnRows(list, gaps).map((row) =>
    row.kind === "scene" ? row.scene.scene_id : row.gap.gap_id,
  );
  assert.deepEqual(rows, [
    "gap:p1",
    "a",
    "gap:p4",
    "b",
    "gap:p6",
    "gone",
    "plan",
  ]);
  assert.deepEqual(rowPassages("gap:p6", list, gaps), [{ first: 6, last: 7 }]);
  assert.deepEqual(rowPassages("a", list, gaps), [{ first: 2, last: 3 }]);
  assert.deepEqual(rowPassages("plan", list, gaps), []);
  assert.deepEqual(rowPassages(null, list, gaps), []);
});

test("saved paragraphs with only spaces count as blank", () => {
  const block = (id, ...texts) => ({
    type: "paragraph",
    attrs: { id },
    content: texts.map((text) => ({ type: "text", text })),
  });
  const content = [block("a", "Gió"), block("b"), block("c", " ", "\u00a0")];
  assert.deepEqual(contentDoc({ type: "doc", content }), {
    ids: ["a", "b", "c"],
    blank: ["b", "c"],
  });
});

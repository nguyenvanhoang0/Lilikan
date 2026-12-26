import assert from "node:assert/strict";
import { test } from "node:test";
import {
  hasText,
  neighbourChapter,
  passageOf,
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

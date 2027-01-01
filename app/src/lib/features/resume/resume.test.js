// Ghép ca của dải, câu của từng ca, dời điểm và mục trên thanh trạng thái (phiếu P-B76).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import {
  inArchive,
  movePoint,
  noticeMessage,
  placeMessage,
  resumeNotice,
} from "./resume.ts";
import {
  DEFAULT_STATUS_ITEMS,
  foldedItems,
  itemText,
  itemTip,
  STATUS_ITEMS,
  visibleItems,
} from "./status.ts";

const messages = JSON.parse(
  readFileSync(new URL("./vi.json", import.meta.url), "utf8"),
);
const say = ({ key, params = {} }) =>
  messages[key].replace(/\{(\w+)\}/g, (_, name) => String(params[name]));

const error = (code) => ({ code, retry: false, detail: null, fields: null });
const outcome = (point_source, fallback, code, lost = null) => ({
  point_source,
  fallback,
  lost_version_id: lost,
  lost_archive_item: null,
  reason: code ? error(code) : null,
});

test("joins every core outcome with its notice", () => {
  const rows = [
    [outcome("saved_point", null), null],
    [outcome("saved_point", "nearest_paragraph"), "lost_position"],
    [outcome("saved_point", "document_start"), "document_start"],
    [
      outcome("saved_point", "main_version", "notfound.archived", "v2"),
      "archived",
    ],
    [
      outcome("saved_point", "main_version", "notfound.object", "v2"),
      "lost_version",
    ],
    [outcome("main_pane", null), "new_device"],
    // Không có gì để mở.
    [outcome(null, null), null],
    [outcome(null, null, "notfound.object"), null],
    // Mã giống ca phiên bản ở Lưu trữ, nhưng nói về Chương.
    [outcome("main_pane", null, "notfound.archived"), "lost_doc"],
    [outcome("main_pane", null, "notfound.object"), "lost_doc_gone"],
    // Mất phiên bản khi mở từ khung dự phòng: không nói «đang ở Lưu trữ».
    [
      outcome("main_pane", "main_version", "notfound.archived", "v2"),
      "lost_version",
    ],
  ];
  for (const [input, expected] of rows)
    assert.equal(resumeNotice(input), expected, JSON.stringify(input));
});

test("says one sentence per case and never names a lost version", () => {
  const labels = {
    version: "v2",
    main: "v1",
    doc: "Cầu Bến Gió",
    paragraph: 3,
  };
  const sentence = (name, extra) =>
    say(noticeMessage(name, { ...labels, ...extra }));
  assert.equal(
    sentence("lost_position", { paragraph: 5 }),
    "Đoạn bạn viết lần trước không còn. Lilikan mở ở đoạn 5, đoạn gần nhất còn lại.",
  );
  assert.equal(
    sentence("lost_version"),
    "Bản bạn viết lần trước không còn nên Lilikan mở bản chính v1, từ đầu bài.",
  );
  assert.equal(
    sentence("archived"),
    "Bản bạn viết lần trước đã vào Lưu trữ nên Lilikan mở bản chính v1, từ đầu bài.",
  );
  assert.equal(
    sentence("document_start"),
    "Không tìm lại được đoạn bạn viết lần trước nên Lilikan mở v2 từ đầu bài.",
  );
  assert.equal(
    sentence("lost_doc_gone"),
    "Bài bạn viết lần trước không còn nên Lilikan mở «Cầu Bến Gió», bài đang ở khung Chính.",
  );
  // Nút mở Lưu trữ theo hàng lõi trả, không theo ca: phiên bản đã cất chưa có hàng (P-F20 ca 10).
  assert.equal(inArchive({ lost_archive_item: null }), false);
  assert.equal(
    inArchive({ lost_archive_item: { kind: "chapter", id: "c" } }),
    true,
  );
});

test("the card names a chapter, an unnumbered chapter and a draft", () => {
  const chapter = {
    kind: "chapter",
    story: "Mùa gió chướng",
    no: 11,
    title: "Bến đợi",
    version: "bản chính",
  };
  const place = (value) => say(placeMessage(value));
  assert.equal(
    place(chapter),
    "Mùa gió chướng › Chương 11 · Bến đợi · bản chính",
  );
  assert.equal(
    place({ ...chapter, no: null }),
    "Mùa gió chướng › Bến đợi · bản chính",
  );
  const draft = { kind: "draft", story: "Mùa gió chướng", title: "Ghi vội" };
  assert.equal(place(draft), "Mùa gió chướng › Bản thảo «Ghi vội»");
  assert.equal(place({ ...draft, story: null }), "Bản thảo «Ghi vội»");
});

test("announces a move only when the point leaves another version", () => {
  const at = (versionId, paragraph, docId = "a") => ({
    docId,
    versionId,
    paragraph,
    savedAt: 0,
  });
  assert.equal(movePoint(at("v2", 4), at("v2", 6)).announce, false);
  assert.equal(movePoint(at("v2", 4), at("v1", 1)).announce, true);
  assert.equal(movePoint(null, at("v1", 1)).announce, false);
  assert.deepEqual(movePoint(at("v2", 4), at("v1", 1)).point, at("v1", 1));
});

const VALUES = {
  writing: true,
  words: 1500,
  characters: 7000,
  paragraph: 4,
  paragraphs: 6,
  version: "v2",
  isMainVersion: false,
  language: "Tiếng Việt",
  languages: 2,
  reviewCount: 4,
  goal: 2000,
  todayGoal: "450 / 800 tiếng",
  ideas: 12,
  sessionMinutes: 42,
  frames: 2,
  tabs: 2,
  editDoc: "Chương 1",
  editTab: "Cầu Bến Gió",
  mainTab: "Cầu Bến Gió",
  backupAt: "11:44",
};
const shown = (extra, enabled = STATUS_ITEMS) =>
  visibleItems(new Set(enabled), { ...VALUES, ...extra });
const missing = (extra) =>
  STATUS_ITEMS.filter((id) => !shown(extra).includes(id));

test("hides an enabled item while it has nothing to say", () => {
  assert.deepEqual(missing({}), []);
  assert.deepEqual(missing({ frames: 1 }), ["edit_right"]);
  assert.deepEqual(missing({ tabs: 1 }), ["main_version"]);
  assert.deepEqual(missing({ languages: 1 }), ["language"]);
  assert.deepEqual(missing({ reviewCount: 0 }), ["review_queue"]);
  assert.deepEqual(missing({ goal: null }), ["chapter_goal"]);
  assert.deepEqual(missing({ todayGoal: null }), ["today_goal"]);
  assert.deepEqual(missing({ version: "" }), ["version"]);
  // Ngoài vùng viết chỉ còn Sao lưu gần nhất (A0; Quyết định TL 25/12).
  assert.deepEqual(shown({ writing: false }), ["last_backup"]);
});

test("keeps the default choice", () => {
  assert.deepEqual(shown({}, DEFAULT_STATUS_ITEMS), DEFAULT_STATUS_ITEMS);
});

test("has a label, a name and a tip for every item", () => {
  for (const id of STATUS_ITEMS) {
    assert.ok(say(itemText(id, VALUES)).length > 0);
    assert.ok(messages[`resume.status.name.${id}`]);
    assert.ok(messages[`resume.status.tip.${id}`]);
  }
  assert.equal(say(itemText("words", VALUES)), "1.500 tiếng");
  assert.equal(say(itemText("chapter_goal", VALUES)), "75 % độ dài dự kiến");
  assert.equal(
    say(itemTip("chapter_goal", VALUES)),
    "1.500 / 2.000 tiếng · độ dài Chương dự kiến",
  );
  // Bài không phải tiếng Việt đếm từ (phiếu P-F79).
  const english = { ...VALUES, vietnamese: false };
  assert.equal(say(itemText("words", english)), "1.500 từ");
  assert.equal(
    say(itemTip("chapter_goal", english)),
    "1.500 / 2.000 từ · độ dài Chương dự kiến",
  );
  assert.equal(
    say(itemText("chapter_goal", { ...VALUES, words: 9000 })),
    "450 % độ dài dự kiến",
  );
  assert.equal(
    messages["resume.status.name.chapter_goal"],
    "Độ dài Chương dự kiến",
  );
  assert.equal(
    messages["resume.status.tip.chapter_goal"],
    "{count} / {goal} tiếng · độ dài Chương dự kiến",
  );
});

const fold = (widths, available) =>
  foldedItems(
    Object.entries(widths).map(([id, width]) => ({ id, width })),
    1,
    available,
    24,
  );

test("moves items into the overflow menu from the end, words then the version last", () => {
  const widths = { words: 100, paragraph: 80, ideas: 60 };
  assert.deepEqual(fold(widths, 243), []);
  // Thiếu một px: phải chừa thêm chỗ cho nút ⋯.
  assert.deepEqual(fold(widths, 242), ["ideas"]);
  assert.deepEqual(fold(widths, 206), ["paragraph", "ideas"]);
  assert.deepEqual(fold(widths, 10), ["words", "paragraph", "ideas"]);
  assert.deepEqual(fold({}, 0), []);
  // Số tiếng đứng sau hai mục mang tên nhưng vào ⋯ sau chúng; Phiên bản sau cùng (phiếu P-F69).
  const named = { edit_right: 100, main_version: 90, words: 80, version: 60 };
  assert.deepEqual(fold(named, 268), ["main_version"]);
  assert.deepEqual(fold(named, 267), ["edit_right", "main_version"]);
  assert.deepEqual(fold(named, 167), ["edit_right", "main_version"]);
  assert.deepEqual(fold(named, 166), ["edit_right", "main_version", "words"]);
  assert.deepEqual(fold(named, 86), ["edit_right", "main_version", "words"]);
  assert.equal(fold(named, 85).length, 4);
});

test("long names shrink to 160 px before any item folds", () => {
  const widths = { edit_right: 600, main_version: 500, words: 80 };
  assert.deepEqual(fold(widths, 403), []);
  assert.deepEqual(fold(widths, 402), ["main_version"]);
  // Tên ngắn giữ bề rộng của nó.
  assert.deepEqual(fold({ ...widths, main_version: 100 }, 343), []);
});

test("a tab named after its document is written once, the tip has the full name", () => {
  const same = { ...VALUES, editDoc: "Bến đợi", editTab: "Bến đợi" };
  assert.equal(say(itemText("edit_right", same)), "✎ Quyền sửa: Bến đợi");
  assert.equal(
    say(itemTip("edit_right", same)),
    "Khung đang giữ quyền sửa: Bến đợi",
  );
  assert.equal(
    say(itemText("edit_right", VALUES)),
    "✎ Quyền sửa: Chương 1 · Cầu Bến Gió",
  );
  assert.equal(
    say(itemTip("edit_right", VALUES)),
    "Khung đang giữ quyền sửa: Chương 1 · Cầu Bến Gió",
  );
  assert.equal(
    say(itemTip("main_version", VALUES)),
    "Tab có khung Chính: Cầu Bến Gió",
  );
  assert.equal(
    say(itemTip("words", VALUES)),
    "Số tiếng của tài liệu đang viết",
  );
});

test("the version names the main version", () => {
  const text = (extra) =>
    say(itemText("version", { version: "v2", isMainVersion: false, ...extra }));
  assert.equal(text({ mainVersion: "v1" }), "v2 · bản chính là v1");
  assert.equal(
    text({ isMainVersion: true, mainVersion: "v2" }),
    "v2 · bản chính",
  );
  assert.equal(text({}), "v2");
});

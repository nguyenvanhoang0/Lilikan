// Ghép ca của dải, câu của từng ca, dời điểm và mục trên thanh trạng thái (phiếu P-B76).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { inArchive, movePoint, noticeMessage, resumeNotice } from "./resume.ts";
import {
  DEFAULT_STATUS_ITEMS,
  fitCount,
  itemText,
  STATUS_ITEMS,
  visibleItems,
} from "./status.ts";

const messages = JSON.parse(
  readFileSync(new URL("./vi.json", import.meta.url), "utf8"),
);
const say = ({ key, params = {} }) =>
  messages[key].replace(/\{(\w+)\}/g, (_, name) => String(params[name]));

const error = (code) => ({ code, retry: false, detail: null, fields: null });
const outcome = (point_source, fallback, code) => ({
  point_source,
  fallback,
  reason: code ? error(code) : null,
});

test("joins every core outcome with its notice", () => {
  const rows = [
    [outcome("saved_point", null), null],
    [outcome("saved_point", "nearest_paragraph"), "lost_position"],
    [outcome("saved_point", "document_start"), "document_start"],
    [outcome("saved_point", "main_version", "notfound.archived"), "archived"],
    [outcome("saved_point", "main_version", "notfound.object"), "lost_version"],
    [outcome("main_pane", null), "new_device"],
    [outcome(null, null), "new_device"],
    // Mã giống ca phiên bản ở Lưu trữ, nhưng nói về Chương.
    [outcome("main_pane", null, "notfound.archived"), "lost_doc"],
    [outcome("main_pane", "main_version", "notfound.archived"), "lost_doc"],
    [outcome(null, null, "notfound.object"), "lost_doc"],
  ];
  for (const [input, expected] of rows)
    assert.equal(resumeNotice(input), expected, JSON.stringify(input));
});

test("says one sentence per case and survives an unnamed lost version", () => {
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
    "Đoạn đang viết lần trước không còn. Mở ở đoạn 5, chỗ gần nhất còn đúng.",
  );
  assert.equal(
    sentence("lost_version"),
    "Bản v2 không còn nên mở bản chính v1 từ đầu Chương.",
  );
  assert.equal(
    sentence("lost_version", { version: null }),
    "Bản đang viết lần trước không còn nên mở bản chính v1 từ đầu Chương.",
  );
  assert.deepEqual(
    ["archived", "lost_doc", "lost_version", "lost_position"].map(inArchive),
    [true, true, false, false],
  );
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
  ideas: 12,
  sessionMinutes: 42,
  frames: 2,
  tabs: 2,
  editDoc: "Chương 1",
  editTab: "Cầu Bến Gió",
  mainTab: "Cầu Bến Gió",
  backupAt: "11:44",
};
const shown = (extra, enabled = STATUS_ITEMS, backupError = false) =>
  visibleItems(new Set(enabled), { ...VALUES, ...extra }, backupError);
const missing = (extra) =>
  STATUS_ITEMS.filter((id) => !shown(extra).includes(id));

test("hides an enabled item while it has nothing to say", () => {
  assert.deepEqual(missing({}), []);
  assert.deepEqual(missing({ frames: 1 }), ["edit_rights"]);
  assert.deepEqual(missing({ tabs: 1 }), ["main_version"]);
  assert.deepEqual(missing({ languages: 1 }), ["language"]);
  assert.deepEqual(missing({ reviewCount: 0 }), ["review"]);
  assert.deepEqual(missing({ goal: null }), ["goal"]);
  // Ngoài vùng viết chỉ còn Lần sao lưu (A0; Quyết định TL 25/12).
  assert.deepEqual(shown({ writing: false }), ["backup"]);
});

test("keeps the default choice and replaces backup by its error", () => {
  assert.deepEqual(shown({}, DEFAULT_STATUS_ITEMS), DEFAULT_STATUS_ITEMS);
  assert.equal(shown({}, STATUS_ITEMS, true).includes("backup"), false);
});

test("has a label, a name and a tip for every item", () => {
  for (const id of STATUS_ITEMS) {
    assert.ok(say(itemText(id, VALUES)).length > 0);
    assert.ok(messages[`resume.status.name.${id}`]);
    assert.ok(messages[`resume.status.tip.${id}`]);
  }
  assert.equal(say(itemText("words", VALUES)), "1.500 tiếng");
  assert.equal(say(itemText("goal", VALUES)), "Độ dài 75 %");
  assert.equal(
    say(itemText("goal", { ...VALUES, words: 9000 })),
    "Độ dài 100 %",
  );
  assert.equal(messages["resume.status.name.goal"], "Độ dài chương dự kiến");
  assert.equal(messages["resume.status.tip.goal"], "Độ dài chương dự kiến");
});

test("moves items into the overflow menu from the end", () => {
  const widths = [100, 80, 60];
  assert.equal(fitCount(widths, 1, 243, 24), 3);
  // Thiếu một px: phải chừa thêm chỗ cho nút ⋯.
  assert.equal(fitCount(widths, 1, 242, 24), 2);
  assert.equal(fitCount(widths, 1, 206, 24), 1);
  assert.equal(fitCount(widths, 1, 10, 24), 0);
  assert.equal(fitCount([], 1, 0, 24), 0);
});

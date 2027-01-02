// Bản chọn sẵn khi ghi lần đăng (phiếu P-F57, ca 1, 2, 2b, 4b).
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  dayEnd,
  recordChoices,
  savedAfter,
  suggestedChoice,
} from "./record-choice.ts";

const at = (day, hour, minute = 0) =>
  new Date(2026, 11, day, hour, minute).getTime();
const save = (id, version, time) => ({
  revision_id: id,
  version_no: version,
  saved_utc_ms: time,
});
const chapter = (extra) => ({
  chapter_id: "c",
  chapter_no: 13,
  title: "",
  volume_id: null,
  stage: "edited",
  revisions: [
    { revision_id: "ready", version_no: 1, pickable: false },
    { revision_id: "new", version_no: 1, pickable: true },
  ],
  saves: [
    save("new", 1, at(5, 9)),
    save("night", 1, at(1, 21, 40)),
    save("noon", 1, at(1, 12)),
  ],
  ...extra,
});
const data = (readiness = []) => ({ readiness });
const confirmed = (id, target = "site") => ({
  progress_id: "g",
  chapter_id: "c",
  target_id: target,
  revision_id: id,
});
const pick = (value, item, day) =>
  suggestedChoice(recordChoices(value, item, "site"), day)?.revision_id ?? null;

test("the save before the end of the published day is suggested", () => {
  assert.equal(pick(data(), chapter(), at(5, 12)), "new");
  assert.equal(pick(data(), chapter(), at(4, 12)), "night");
  assert.equal(pick(data(), chapter(), at(1, 12)), "night");
});

test("a save at midnight belongs to the next day", () => {
  const item = chapter({
    saves: [save("b", 1, dayEnd(at(1, 12))), save("a", 1, at(1, 23, 59))],
  });
  assert.equal(pick(data(), item, at(1, 12)), "a");
  assert.equal(pick(data(), item, at(2, 12)), "b");
});

test("no save before that day suggests nothing", () => {
  const item = chapter({ revisions: [] });
  assert.equal(pick(data(), item, new Date(2026, 10, 30, 12).getTime()), null);
});

test("the confirmed version is listed and suggested even without its save", () => {
  const value = data([confirmed("ready")]);
  assert.deepEqual(
    recordChoices(value, chapter(), "site").map((item) => item.revision_id),
    ["ready", "new", "night", "noon"],
  );
  assert.equal(pick(value, chapter(), at(5, 12)), "ready");
});

test("P-F57 case 2b: a confirmed version missing from the saves stands at its own saved time", () => {
  const value = {
    ...data([confirmed("ready")]),
    chapter_targets: [
      {
        chapter_id: "c",
        target_id: "site",
        edited_after_published: "no",
        edited_after_ready: "yes",
        ready_saved_utc_ms: at(1, 21),
      },
    ],
  };
  const choices = recordChoices(value, chapter(), "site");
  assert.deepEqual(
    choices.map((item) => [item.revision_id, item.saved_utc_ms]),
    [
      ["new", at(5, 9)],
      ["night", at(1, 21, 40)],
      ["ready", at(1, 21)],
      ["noon", at(1, 12)],
    ],
  );
  assert.equal(pick(value, chapter(), at(1, 12)), "ready");
  // Đăng trước ngày đó thì không chọn bản chưa có.
  assert.equal(pick(value, chapter(), new Date(2026, 10, 30).getTime()), null);
});

test("the confirmed save wins over a newer one, unless it is after that day", () => {
  assert.equal(pick(data([confirmed("noon")]), chapter(), at(5, 12)), "noon");
  assert.equal(pick(data([confirmed("new")]), chapter(), at(1, 12)), "night");
});

test("a version confirmed for another target is not marked", () => {
  const choices = recordChoices(
    data([confirmed("noon", "mail")]),
    chapter(),
    "site",
  );
  assert.ok(choices.every((item) => !item.confirmed));
});

test("without saves the pickable versions are used, newest first", () => {
  const item = chapter({
    saves: undefined,
    revisions: [
      { revision_id: "a", version_no: 1 },
      { revision_id: "b", version_no: 2 },
      { revision_id: "hidden", version_no: 3, pickable: false },
    ],
  });
  assert.equal(pick(data(), item, at(1, 12)), "b");
  assert.equal(recordChoices(data(), item, "site").length, 2);
});

test("only a save after the published day is flagged", () => {
  const [late, early] = recordChoices(data(), chapter(), "site");
  assert.ok(savedAfter(late, at(1, 12)));
  assert.ok(!savedAfter(early, at(1, 12)));
});

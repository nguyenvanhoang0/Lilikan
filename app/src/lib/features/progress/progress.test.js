// Nhãn của Chương, việc ghi và ngày đăng của màn Tiến độ (phiếu P-B73).
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  ALL,
  applyAction,
  chapterLabels,
  chapterMatches,
  chapterStatus,
  EDITED,
  formatDay,
  isUpdateRecord,
  nextRecordKind,
  NO_FILTER,
  parseDay,
  recordRevision,
  shownStage,
  untargetedMark,
  updatedRecord,
} from "./progress.ts";

const chapter = {
  chapter_id: "c",
  chapter_no: 1,
  title: "Cầu",
  volume_id: null,
  stage: "edited",
  revisions: [{ revision_id: "r1", version_no: 1 }],
};
const record = (extra) => ({
  publication_id: "p1",
  chapter_id: "c",
  target_id: "site",
  language_tag: "vi",
  record_kind: "publish",
  replaces_publication_id: null,
  local_day: 10,
  published_utc_ms: 10,
  published_link: null,
  revision_id: "r1",
  ...extra,
});
const ready = (extra) => ({
  progress_id: "g1",
  chapter_id: "c",
  target_id: "site",
  revision_id: "r1",
  ...extra,
});
const mark = (extra) => ({
  progress_id: "u1",
  chapter_id: "c",
  stage: "published",
  revision_id: "r1",
  ...extra,
});
const data = (extra) => ({
  story_title: "",
  language_tag: "vi",
  enabled_stages: ["draft_done", "ready", "published"],
  volumes: [],
  chapters: [chapter],
  targets: [
    { target_id: "site", name: "Trang", is_default: true },
    { target_id: "mail", name: "Tin", is_default: false },
  ],
  readiness: [],
  untargeted: [],
  records: [],
  ...extra,
});
const stage = (value, target = ALL) =>
  chapterStatus(value, chapter, target).stage;

test("a disabled label falls back to the nearest enabled one on its axis", () => {
  const enabled = ["draft_done", "ready", "published"];
  assert.equal(shownStage("edited", enabled), "draft_done");
  assert.equal(shownStage("published", ["draft_done"]), "draft_done");
  assert.equal(shownStage("ready", enabled), "ready");
  assert.equal(shownStage("writing", enabled), null);
  assert.equal(shownStage("writing", ["planned"]), "planned");
  assert.equal(shownStage("draft_done", ["writing", "ready"]), null);
});

test("the latest event at each target decides Published", () => {
  const removed = record({
    publication_id: "p2",
    record_kind: "unpublish",
    local_day: 20,
    published_utc_ms: 20,
  });
  assert.equal(stage(data()), "edited");
  assert.equal(stage(data({ records: [record()] })), "published");
  // Lần gỡ mới hơn thắng dù được ghi trước.
  assert.equal(stage(data({ records: [removed, record()] })), "edited");
  const again = record({
    publication_id: "p3",
    local_day: 20,
    published_utc_ms: 20,
  });
  // Cùng thời điểm thì lần ghi sau thắng.
  assert.equal(
    stage(data({ records: [record(), removed, again] })),
    "published",
  );
  assert.equal(stage(data({ records: [record(), again, removed] })), "edited");
});

test("targets are judged apart and other languages do not count", () => {
  const mail = record({ publication_id: "p2", target_id: "mail" });
  const gone = record({
    publication_id: "p3",
    record_kind: "unpublish",
    local_day: 20,
    published_utc_ms: 20,
  });
  const both = data({ records: [record(), mail, gone] });
  assert.equal(stage(both), "published");
  assert.equal(stage(both, "site"), "edited");
  assert.equal(stage(both, "mail"), "published");
  const english = record({ language_tag: "en", published_utc_ms: 30 });
  assert.equal(stage(data({ records: [english] })), "edited");
});

test("ready belongs to one target and yields to Published", () => {
  const waiting = data({ readiness: [ready()] });
  assert.equal(stage(waiting), "ready");
  assert.equal(stage(waiting, "mail"), "edited");
  const mail = record({ target_id: "mail" });
  const other = applyAction(waiting, { kind: "record", record: mail });
  assert.equal(other.readiness.length, 1);
  assert.equal(stage(other), "published");
  assert.equal(stage(other, "site"), "ready");
  const same = applyAction(waiting, { kind: "record", record: record() });
  assert.deepEqual(same.readiness, []);
});

test("a chapter keeps one ready mark, whatever the target", () => {
  const next = applyAction(data({ readiness: [ready()] }), {
    kind: "confirm",
    readiness: ready({ progress_id: "g2", target_id: "mail" }),
  });
  assert.deepEqual(next.readiness, [
    ready({ progress_id: "g2", target_id: "mail" }),
  ]);
  assert.equal(stage(next, "site"), "edited");
  assert.equal(stage(next, "mail"), "ready");
});

test("a published mark without a target counts until a real record exists", () => {
  const start = data({ untargeted: [mark()] });
  // Lõi đếm mốc này ở mọi đích khi Chương chưa có lần đăng nào.
  for (const target of [ALL, "site", "mail"])
    assert.equal(stage(start, target), "published", target);
  assert.equal(untargetedMark(start, "c")?.progress_id, "u1");
  assert.equal(untargetedMark(start, "other"), null);
  const revoke = {
    kind: "revoke_untargeted",
    chapter_id: "c",
    progress_id: "u1",
  };
  const revoked = applyAction(start, revoke);
  assert.equal(stage(revoked), "edited");
  assert.equal(untargetedMark(revoked, "c"), null);
  assert.deepEqual(applyAction(revoked, revoke), revoked);

  // Đã có lần đăng thật thì mốc hết tác dụng, kể cả sau khi gỡ; lõi cũng từ chối thu hồi.
  const gone = record({ record_kind: "unpublish" });
  const recorded = applyAction(start, { kind: "record", record: gone });
  assert.equal(stage(recorded), "edited");
  assert.equal(untargetedMark(recorded, "c"), null);
  // Lần đăng ở ngôn ngữ khác không đụng tới mốc.
  const english = data({
    untargeted: [mark()],
    records: [record({ language_tag: "en" })],
  });
  assert.equal(untargetedMark(english, "c")?.progress_id, "u1");
});

test("a ready mark without a target belongs to no target", () => {
  const start = data({ untargeted: [mark({ stage: "ready" })] });
  assert.equal(stage(start), "ready");
  assert.equal(stage(start, "site"), "edited");
  // Ghi lần đăng không đụng mốc Sẵn sàng đăng; xác nhận cho một đích thì thay mốc.
  const recorded = applyAction(start, { kind: "record", record: record() });
  assert.equal(untargetedMark(recorded, "c")?.progress_id, "u1");
  const confirmed = applyAction(start, { kind: "confirm", readiness: ready() });
  assert.equal(untargetedMark(confirmed, "c"), null);
  assert.equal(stage(confirmed, "site"), "ready");
  // Có cả hai thì thu hồi nhãn đang hiện trước.
  const both = data({
    untargeted: [mark({ stage: "ready" }), mark({ progress_id: "u2" })],
  });
  assert.equal(untargetedMark(both, "c")?.progress_id, "u2");
});

test("applying an action twice changes nothing more", () => {
  const start = data({
    readiness: [ready()],
    records: [record({ revision_id: null })],
  });
  const actions = [
    { kind: "record", record: record({ publication_id: "p9" }) },
    {
      kind: "bind",
      chapter_id: "c",
      publication_id: "p1",
      revision_id: "r1",
    },
    { kind: "confirm", readiness: ready({ progress_id: "g2" }) },
    { kind: "revoke", chapter_id: "c", progress_id: "g1" },
  ];
  for (const action of actions) {
    const once = applyAction(start, action);
    assert.notDeepEqual(once, start, action.kind);
    assert.deepEqual(applyAction(once, action), once, action.kind);
  }
  assert.equal(applyAction(start, actions[2]).readiness.length, 1);
});

test("publishing after a removal is a republish linked to it", () => {
  assert.equal(nextRecordKind(data(), "c", "site", 30).record_kind, "publish");
  const gone = record({
    publication_id: "p2",
    record_kind: "unpublish",
    local_day: 20,
    published_utc_ms: 20,
    replaces_publication_id: "p1",
    revision_id: null,
  });
  const removed = data({ records: [record(), gone] });
  assert.deepEqual(nextRecordKind(removed, "c", "site", 30), {
    record_kind: "republish",
    replaces_publication_id: "p2",
  });
  assert.equal(nextRecordKind(removed, "c", "mail", 30).record_kind, "publish");
  assert.equal(recordRevision(removed, gone), "r1");
  // Ghi bù một lần trước khi gỡ: không phải đăng lại, không đổi nhãn, không làm mất mốc sẵn sàng.
  assert.equal(nextRecordKind(removed, "c", "site", 15).record_kind, "publish");
  const late = applyAction(
    { ...removed, readiness: [ready()] },
    {
      kind: "record",
      record: record({ publication_id: "p3", published_utc_ms: 15 }),
    },
  );
  assert.equal(stage(late, "site"), "ready");
});

test("P-F57: the edited filter takes only what the core says was edited", () => {
  const flags = (edited_after_published, target_id = "site") => [
    {
      chapter_id: "c",
      target_id,
      edited_after_published,
      edited_after_ready: "no",
    },
  ];
  const match = (value, extra = {}) =>
    chapterMatches(value, chapter, { ...NO_FILTER, status: EDITED, ...extra });
  const out = (chapter_targets) =>
    data({ records: [record()], chapter_targets });
  assert.ok(chapterMatches(data(), chapter, NO_FILTER));
  assert.ok(match(out(flags("yes"))));
  assert.ok(!match(out(flags("yes")), { target: "mail" }));
  for (const flag of ["no", "unknown"]) assert.ok(!match(out(flags(flag))));
  // Chưa đăng, hoặc lượt đọc không có cờ.
  assert.ok(!match(data({ chapter_targets: flags("yes") })));
  assert.ok(!match(data({ records: [record()] })));
  // Đăng kỳ tắt: lõi gộp mọi nơi vào cặp không đích.
  assert.ok(match(out(flags("yes", null))));
});

test("P-F57: a flag is dropped once its publication changes, until the next read", () => {
  const start = data({
    records: [record()],
    chapter_targets: [
      {
        chapter_id: "c",
        target_id: "site",
        edited_after_published: "yes",
        edited_after_ready: "yes",
      },
    ],
  });
  const own = { chapter_id: "c", publication_id: "p1" };
  const flags = (action) => {
    const [item] = applyAction(start, action).chapter_targets;
    return [item.edited_after_published, item.edited_after_ready];
  };
  const later = record({ publication_id: "p2", local_day: 11 });
  const older = record({ publication_id: "p0", local_day: 9 });
  assert.deepEqual(flags({ kind: "record", record: later }), ["no", "yes"]);
  assert.deepEqual(flags({ kind: "record", record: older }), ["yes", "yes"]);
  assert.deepEqual(flags({ kind: "bind", ...own, revision_id: "r2" }), [
    "no",
    "yes",
  ]);
  assert.deepEqual(flags({ kind: "void", ...own }), ["no", "yes"]);
  assert.deepEqual(
    flags({ kind: "update", ...own, published_link: "https://a" }),
    ["yes", "yes"],
  );
  assert.deepEqual(flags({ kind: "confirm", readiness: ready() }), [
    "yes",
    "no",
  ]);
});

test("dates are day first, real and never in the future", () => {
  const now = new Date(2026, 11, 21, 9, 30);
  assert.deepEqual(parseDay("21/12/2026", now), {
    kind: "ok",
    utc_ms: now.getTime(),
  });
  const past = parseDay(" 1/3/2026 ", now);
  assert.equal(formatDay(past.utc_ms), "01/03/2026");
  assert.equal(parseDay("22/12/2026", now).kind, "future");
  assert.equal(parseDay("29/02/2028", now).kind, "future");
  for (const text of ["", "31/02/2026", "2026-12-21", "21/13/2026", "21/12/26"])
    assert.equal(parseDay(text, now).kind, "invalid", text);
});

// Nghiệm thu P-E09: lần ghi sau cùng ngày nhưng giờ đăng sớm hơn.
test("same local day follows insertion order", async () => {
  const { newestFirst } = await import("./progress.ts");
  const late = { local_day: 1, published_utc_ms: 18 };
  const early = { local_day: 1, published_utc_ms: 9 };
  assert.deepEqual(newestFirst([late, early]), [early, late]);
});

test("editing a record keeps what was not sent", () => {
  const before = data({ records: [record({ published_link: "https://a" })] });
  const edit = {
    kind: "update",
    chapter_id: "c",
    publication_id: "p1",
    published_link: null,
  };
  assert.deepEqual(applyAction(before, edit).records, [record()]);
  const day = Date.UTC(2026, 11, 1, 5);
  const [moved] = applyAction(before, {
    ...edit,
    date: { published_utc_ms: day, tz_offset_min: 420 },
    revision_id: null,
  }).records;
  assert.equal(moved.local_day, Math.floor(day / 86400000));
  assert.equal(moved.revision_id, null);
});

test("dropping a mistaken record gives the label back", () => {
  const value = applyAction(data({ records: [record()] }), {
    kind: "void",
    chapter_id: "c",
    publication_id: "p1",
  });
  assert.deepEqual(value.records, []);
  assert.equal(stage(value), "edited");
});

test("P-F57: the label is the working stage, published and ready are marks beside it", () => {
  const enabled_stages = [
    "planned",
    "writing",
    "draft_done",
    "ready",
    "published",
  ];
  const labels = (stage, more = {}, revisions = chapter.revisions) =>
    chapterLabels(
      data({ enabled_stages, ...more }),
      { ...chapter, stage, revisions },
      ALL,
    );
  const out = { records: [record()] };
  assert.deepEqual(labels("draft_done", out), {
    label: "draft_done",
    mark: "published",
  });
  assert.deepEqual(labels("writing", { readiness: [ready()] }), {
    label: "writing",
    mark: "ready",
  });
  assert.deepEqual(labels(null, out), { label: null, mark: "published" });
  assert.deepEqual(labels(null), { label: "writing", mark: null });
  assert.deepEqual(labels(null, {}, []), { label: "planned", mark: null });
  // Dấu bị tắt thì không hiện, nhãn vẫn là mức đang viết.
  assert.deepEqual(
    labels("draft_done", { ...out, enabled_stages: ["draft_done"] }),
    {
      label: "draft_done",
      mark: null,
    },
  );
});

test("P-F57 MD-351: the second time at one place is an update, unless it was taken down", () => {
  const first = record();
  const second = record({ publication_id: "p2" });
  const elsewhere = record({ publication_id: "p3", target_id: "mail" });
  const all = data({ records: [first, second, elsewhere] });
  assert.deepEqual(
    [first, second, elsewhere].map((item) => isUpdateRecord(all, item)),
    [false, true, false],
  );
  const down = record({ publication_id: "p4", record_kind: "unpublish" });
  assert.equal(
    isUpdateRecord(data({ records: [first, down, second] }), second),
    false,
  );
  // `local_day` của các lần mẫu là 10.
  const now = 12 * 86400000;
  assert.equal(updatedRecord(all, "c", "site", now), second);
  assert.equal(updatedRecord(all, "c", "site", 5 * 86400000), null);
  assert.equal(
    updatedRecord(data({ records: [first, down] }), "c", "site", now),
    null,
  );
});

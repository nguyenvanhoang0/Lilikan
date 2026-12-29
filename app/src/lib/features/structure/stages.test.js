// Bộ thử áp và hoàn tác nhãn Chương (phiếu P-B79).
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  applyStage,
  currentStage,
  outdatedRevision,
  stageAllowed,
  STAGES,
  undoStage,
} from "./stages.ts";

const mark = (stage_code, revision_id, confirmed_utc_ms) => ({
  progress_id: `${stage_code}-${confirmed_utc_ms}`,
  stage_code,
  doc_id: revision_id && "doc",
  revision_id,
  confirmed_utc_ms,
});
const chapter = (saved, ...progress) => ({
  doc_id: "doc",
  revisions: Array.from({ length: saved }, (_, index) => ({
    revision_id: `r${index + 1}`,
    saved_utc_ms: index + 1,
  })),
  progress,
});
const id = () => "new";
const allowed = (item, pub) =>
  STAGES.filter((stage) => stageAllowed(item, stage, pub));

test("the latest confirmation is the label", () => {
  const item = chapter(
    7,
    mark("writing", null, 9),
    mark("draft_done", "r5", 4),
  );
  assert.equal(currentStage(item), "writing");
  assert.equal(currentStage(chapter(0)), "planned");
});

test("milestones need a saved revision, publishing ones also need a target when publishing is on", () => {
  assert.deepEqual(allowed(chapter(0), false), ["planned", "writing"]);
  assert.deepEqual(allowed(chapter(0), true), ["planned", "writing"]);
  assert.deepEqual(allowed(chapter(2), true), [
    "planned",
    "writing",
    "draft_done",
    "edited",
  ]);
  assert.deepEqual(allowed(chapter(2), false), [...STAGES]);
});

test("undoing a first milestone revokes it", () => {
  const before = chapter(2, mark("writing", null, 1));
  const command = applyStage(before, "draft_done", id);
  assert.deepEqual(command, {
    kind: "confirm",
    progress_id: "new",
    stage_code: "draft_done",
    doc_id: "doc",
    revision_id: "r2",
  });
  assert.deepEqual(undoStage(before, command, id), [
    { kind: "revoke", progress_id: "new" },
  ]);
});

test("undoing r7 confirms r5 again instead of only revoking", () => {
  const before = chapter(7, mark("draft_done", "r5", 1));
  assert.equal(outdatedRevision(before).saved_utc_ms, 5);
  const command = applyStage(before, "draft_done", id);
  assert.equal(command.revision_id, "r7");
  assert.deepEqual(undoStage(before, command, id), [
    {
      kind: "confirm",
      progress_id: "new",
      stage_code: "draft_done",
      doc_id: "doc",
      revision_id: "r5",
    },
  ]);
});

test("the label shown before comes back last when it was another one", () => {
  const before = chapter(
    7,
    mark("draft_done", "r5", 1),
    mark("writing", null, 2),
  );
  const commands = undoStage(before, applyStage(before, "draft_done", id), id);
  assert.deepEqual(
    commands.map((item) => [item.kind, item.stage_code, item.revision_id]),
    [
      ["confirm", "draft_done", "r5"],
      ["confirm", "writing", undefined],
    ],
  );
});

test("choosing the label already on the latest revision does nothing", () => {
  assert.equal(
    applyStage(chapter(0, mark("planned", null, 1)), "planned", id),
    null,
  );
  assert.equal(
    applyStage(chapter(5, mark("draft_done", "r5", 1)), "draft_done", id),
    null,
  );
});

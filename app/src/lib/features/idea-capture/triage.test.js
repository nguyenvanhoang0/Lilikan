// Lượt Duyệt nhanh và bộ lọc Phạm vi (phiếu P-B69).
import assert from "node:assert/strict";
import { test } from "node:test";
import { ideaText } from "../../workspace/idea-text.ts";
import { filterByScope, isQuickIdeaKey } from "./ideas.ts";
import {
  actionForKey,
  currentCard,
  gradeCard,
  isUndoKey,
  isUnfinished,
  startRun,
  undoStep,
} from "./triage.ts";

const idea = (id, extra = {}) => ({
  id,
  scope_id: "story",
  title: id,
  body: "",
  archived: false,
  lifecycle_code: "new",
  updated_utc_ms: 1,
  tags: [],
  uses: [],
  ...extra,
});
const key = (name, extra = {}) => ({
  key: name,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  metaKey: false,
  ...extra,
});

function play(ideas, actions) {
  let state = { ideas, run: startRun(ideas, "story", "new") };
  let now = 10;
  for (const action of actions)
    state = gradeCard(state.ideas, state.run, action, (now += 1));
  return state;
}

test("a run takes one scope and one lifecycle, fixed at the start", () => {
  const ideas = [
    idea("a"),
    idea("kept", { lifecycle_code: "keep" }),
    idea("library", { scope_id: "library" }),
    idea("archived", { archived: true }),
    idea("b"),
  ];
  const run = startRun(ideas, "story", "new");
  assert.deepEqual(run.queue, ["a", "b"]);
  assert.equal(currentCard([idea("later"), ...ideas], run).idea.id, "a");
});

test("undo goes back one step at a time, from skip, archive and lifecycle", () => {
  let { ideas, run } = play(
    [idea("a"), idea("b"), idea("c")],
    ["keep", "archive", "skip"],
  );
  assert.equal(currentCard(ideas, run), undefined);
  for (const [id, number] of [
    ["c", 3],
    ["b", 2],
    ["a", 1],
  ]) {
    const result = undoStep(ideas, run, 99);
    assert.equal(result.kind, "done");
    ({ ideas, run } = result);
    const card = currentCard(ideas, run);
    assert.deepEqual([card.idea.id, card.number], [id, number]);
    assert.equal(card.idea.archived, false);
    assert.equal(card.idea.lifecycle_code, "new");
  }
  assert.equal(undoStep(ideas, run, 99), undefined);
});

test("an idea can be graded again after undo", () => {
  const first = play([idea("a")], ["keep"]);
  const back = undoStep(first.ideas, first.run, 20);
  const again = gradeCard(back.ideas, back.run, "later", 21);
  assert.equal(undoStep(again.ideas, again.run, 22).kind, "done");
});

test("undo is refused when the idea changed or disappeared elsewhere", () => {
  const { ideas, run } = play([idea("a"), idea("b")], ["keep"]);
  const changed = ideas.map((item) =>
    item.id === "a" ? { ...item, updated_utc_ms: 50 } : item,
  );
  assert.deepEqual(undoStep(changed, run, 99), {
    kind: "changed",
    title: "a",
    lifecycle: "new",
  });
  assert.deepEqual(undoStep([idea("b")], run, 99), { kind: "gone" });

  // Ép hoàn tác như `force` của lõi: ý đã đổi thì ghi đè, ý đã mất thì chỉ lùi vị trí.
  const forced = undoStep(changed, run, 99, true);
  assert.equal(forced.kind, "done");
  assert.equal(forced.ideas[0].lifecycle_code, "new");
  assert.equal(forced.ideas[0].updated_utc_ms, 99);
  assert.deepEqual([forced.run.position, forced.run.steps.length], [0, 0]);
  const rest = [idea("b")];
  const dropped = undoStep(rest, run, 99, true);
  assert.equal(dropped.kind, "done");
  assert.equal(dropped.ideas, rest);
  assert.deepEqual([dropped.run.position, dropped.run.steps.length], [0, 0]);
});

test("cards that no longer match are passed over", () => {
  const ideas = [idea("a"), idea("b"), idea("c")];
  const run = startRun(ideas, "story", "new");
  const now = [idea("a", { lifecycle_code: "keep" }), idea("c")];
  const card = currentCard(now, run);
  assert.deepEqual([card.idea.id, card.number], ["c", 3]);
});

test("a run is unfinished only after a step and before the last card", () => {
  const ideas = [idea("a"), idea("b")];
  const fresh = startRun(ideas, "story", "new");
  assert.equal(isUnfinished(ideas, fresh), false);
  const one = play(ideas, ["skip"]);
  assert.equal(isUnfinished(one.ideas, one.run), true);
  const all = play(ideas, ["skip", "keep"]);
  assert.equal(isUnfinished(all.ideas, all.run), false);
});

test("grading keys ignore Ctrl, Alt and Meta", () => {
  assert.equal(actionForKey(key("g")), "keep");
  assert.equal(actionForKey(key("S")), "later");
  assert.equal(actionForKey(key("ArrowRight")), "skip");
  assert.equal(actionForKey(key("a")), "archive");
  assert.equal(actionForKey(key("ArrowLeft")), undefined);
  for (const held of ["ctrlKey", "altKey", "metaKey"])
    for (const name of ["g", "s", "a", "ArrowRight"])
      assert.equal(actionForKey(key(name, { [held]: true })), undefined);
  assert.equal(isUndoKey(key("z", { ctrlKey: true })), true);
  assert.equal(isUndoKey(key("Z", { ctrlKey: true, shiftKey: true })), false);
  assert.equal(
    isQuickIdeaKey(key("I", { ctrlKey: true, shiftKey: true })),
    true,
  );
  assert.equal(isQuickIdeaKey(key("i", { ctrlKey: true })), false);
});

test("the scope filter separates library, story and attached ideas", () => {
  const use = (target_id) => ({
    target_id,
    target_label: "",
    use_code: "used",
  });
  const ideas = [
    idea("story-only"),
    idea("here", { uses: [use("chapter")] }),
    idea("elsewhere", { uses: [use("other")] }),
    idea("library", { scope_id: "library" }),
    idea("library-here", { scope_id: "library", uses: [use("chapter")] }),
    idea("archived", { archived: true, uses: [use("chapter")] }),
  ];
  const ids = (filter) =>
    filterByScope(ideas, filter, {
      story_id: "story",
      target_id: "chapter",
    }).map((item) => item.id);
  assert.equal(ids("all").length, 5);
  assert.deepEqual(ids("free"), ["library", "library-here"]);
  assert.deepEqual(ids("story"), ["story-only", "here", "elsewhere"]);
  assert.deepEqual(ids("draft"), ["here", "library-here"]);
});

test("a blank line has nothing to save; # and @ stay as typed", () => {
  assert.equal(ideaText(" \u00a0"), undefined);
  assert.equal(ideaText(" #đèn @Hạnh "), "#đèn @Hạnh");
});

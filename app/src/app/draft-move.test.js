// Thứ tự của lượt dời bản thảo với vỏ giả (phiếu P-F89, Bất biến 1, 3); trên màn thật ở `draft-move-side.spec.js`.
import assert from "node:assert/strict";
import { after, before, beforeEach, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const DOC = { context_id: "library", doc_id: "d1" };
const MOVED = {
  target: { context_id: "story", doc_id: "d1" },
  title: "Ý mở đầu",
  story_id: "s1",
  volume_id: null,
  where: "Truyện",
};
const SEAT = { frameId: "side", point: null };
const DRAFT = { target: DOC, title: "Ý mở đầu" };

let server;
let DraftMoves;
let log;
let saves;
let open;
let moves;
let kept;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../..", import.meta.url)),
    appType: "custom",
    logLevel: "error",
    server: { middlewareMode: true, hmr: false, ws: false },
  });
  ({ DraftMoves } = await server.ssrLoadModule(
    "/src/app/draft-move.svelte.ts",
  ));
});
after(() => server.close());

beforeEach(() => {
  log = [];
  kept = [];
  saves = true;
  open = true;
  moves = new DraftMoves({
    finishTitles: async () => {
      log.push("titles");
      return true;
    },
    hold: async (doc, seat) => {
      log.push(`hold ${doc.context_id}`);
      kept.push(seat);
      return saves
        ? { seat: seat ?? SEAT, release: () => log.push("release") }
        : null;
    },
    rehome: ({ target }) => log.push(`rehome ${target.context_id}`),
    isOpen: () => open,
    reread: ({ context_id }) => log.push(`reread ${context_id}`),
    openDoc: ({ context_id }) => log.push(`open ${context_id}`),
    focusEditor: (back) => log.push(`focus ${back}`),
    toast: ({ onview }) => {
      log.push(onview ? "toast with a way in" : "toast");
      onview?.();
    },
  });
});

test("the session closes before the write and reopens once the frames moved", async () => {
  moves.askMove(DRAFT);
  const request = moves.dialog;
  assert.equal(await request.gate.enter(), true);
  request.onwritten(MOVED);
  moves.moveClosed(request, MOVED, false, false);
  assert.deepEqual(log, [
    "titles",
    "hold library",
    "rehome story",
    "release",
    "focus true",
    "toast",
  ]);
  assert.equal(moves.dialog, null);
});

test("unsaved text refuses the write and moves nothing", async () => {
  saves = false;
  moves.askMove(DRAFT);
  const request = moves.dialog;
  assert.equal(await request.gate.enter(), false);
  moves.moveClosed(request, null, false, false);
  assert.deepEqual(log, ["titles", "hold library", "focus false"]);
});

test("a failed write gives the document back once, and can be tried again", async () => {
  moves.askMove(DRAFT);
  const { gate } = moves.dialog;
  await gate.enter();
  gate.leave();
  gate.leave();
  await gate.enter();
  gate.leave();
  assert.equal(log.filter((step) => step === "release").length, 2);
});

test("a retry holds the frame that was being written on first", async () => {
  moves.askMove(DRAFT);
  const { gate } = moves.dialog;
  await gate.enter();
  gate.leave();
  saves = false;
  assert.equal(await gate.enter(), false);
  saves = true;
  await gate.enter();
  gate.leave();
  moves.askMove(DRAFT);
  await moves.dialog.gate.enter();
  assert.deepEqual(kept, [null, SEAT, SEAT, null]);
});

test("a write that ends after the dialog was dismissed still moves and reopens", async () => {
  moves.askMove(DRAFT);
  const request = moves.dialog;
  await request.gate.enter();
  moves.dismiss();
  request.onwritten(MOVED);
  assert.deepEqual(log.slice(-2), ["rehome story", "release"]);
  assert.equal(moves.dialog, null);
});

test("Create Chapter on a Library draft asks again at its new place", async () => {
  moves.askMove(DRAFT, true);
  const request = moves.dialog;
  await request.gate.enter();
  request.onwritten(MOVED);
  moves.moveClosed(request, MOVED, false, false);
  assert.equal(moves.dialog.kind, "ask");
  assert.equal(moves.asking, true);
  moves.askAnswered(true);
  const chapter = moves.dialog;
  assert.deepEqual(chapter.draft.target, MOVED.target);
  moves.chapterClosed(
    chapter,
    { chapter_id: "c1", title: "Ý mở đầu", number: 2 },
    false,
  );
  assert.deepEqual(log.slice(-3), ["reread story", "focus true", "toast"]);
});

test("a document no longer on screen gets a way in from the notice", async () => {
  open = false;
  moves.askMove(DRAFT);
  const request = moves.dialog;
  await request.gate.enter();
  request.onwritten(MOVED);
  moves.moveClosed(request, MOVED, false, false);
  assert.deepEqual(log.slice(-2), ["toast with a way in", "open story"]);
});

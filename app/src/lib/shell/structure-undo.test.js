// Cửa hoàn tác lượt cấu trúc (phiếu P-F74): giới hạn, thứ tự, và không chỗ nào đi vòng qua nó.
import assert from "node:assert/strict";
import { glob, readFile } from "node:fs/promises";
import path from "node:path";
import { after, before, beforeEach, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const root = fileURLToPath(new URL("../../../", import.meta.url));
let server;
let undo;
let toasts;
let limit;

before(async () => {
  server = await createServer({
    root,
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  undo = await server.ssrLoadModule("/src/lib/shell/structure-undo.ts");
  toasts = await server.ssrLoadModule("/src/lib/shell/toast.ts");
  const { PARAMS } = await server.ssrLoadModule("/src/lib/types/gen/params.ts");
  limit = PARAMS.cua_so.luot_hoan_tac_nho;
});
after(() => server.close());
beforeEach(() => undo.clearUndo());

const at = (story, inLibrary = false) => ({ story, inLibrary });
const message = () => toasts.currentToast()?.message;
const EMPTY = "Không còn gì để hoàn tác ở đây.";

// Nhớ một lượt tên `name`; hoàn tác thì ghi tên vào `done`.
function turn(home, name, done, ids) {
  undo.offerUndo(
    home,
    { message: name },
    async () => {
      done.push(name);
    },
    ids,
  );
}

test("keeps the newest turns of each story, twenty by the parameters", async () => {
  assert.equal(limit, 20);
  const done = [];
  turn(at("b"), "b", done);
  for (let index = 0; index <= limit; index += 1)
    turn(at("a"), `a${index}`, done);
  for (let index = 0; index <= limit; index += 1) await undo.undoLast("a");
  assert.equal(done.length, limit);
  assert.deepEqual([done[0], done.at(-1)], [`a${limit}`, "a1"]);
  assert.equal(message(), EMPTY);
  await undo.undoLast("b");
  assert.equal(done.at(-1), "b");
});

test("the Library reaches turns made there, a story page reaches its own from both", async () => {
  const done = [];
  turn(at("a"), "on the page", done);
  turn(at("a", true), "in the library", done);
  turn(at(null, true), "loose", done);
  await undo.undoLast("library");
  await undo.undoLast("a");
  await undo.undoLast("library");
  assert.equal(message(), EMPTY);
  await undo.undoLast("a");
  assert.deepEqual(done, ["loose", "in the library", "on the page"]);
});

test("the button and the key run a turn once between them", async () => {
  const done = [];
  turn(at("a"), "older", done);
  turn(at("a"), "newer", done);
  const { onundo } = toasts.currentToast();
  onundo();
  onundo();
  await undo.undoLast("a");
  onundo();
  assert.deepEqual(done, ["newer", "older"]);
});

test("a turn that can be sent again goes back to its own place, not to the top", async () => {
  const done = [];
  let fail = true;
  undo.offerUndo(at("a"), { message: "first" }, async (again) => {
    if (fail) {
      fail = false;
      // Trong lúc lượt này đang chạy, tác giả đã làm thêm một lượt.
      turn(at("a"), "second", done);
      again({ message: "failed" });
    } else done.push("first");
  });
  await undo.undoLast("a");
  assert.equal(message(), "failed");
  assert.equal(typeof toasts.currentToast().onundo, "function");
  await undo.undoLast("a");
  await undo.undoLast("a");
  assert.deepEqual(done, ["second", "first"]);
});

test("a blocked turn says so once and then lets the one before it through", async () => {
  const done = [];
  turn(at("a"), "moved", done);
  undo.blockUndo(at("a"), "no way back");
  await undo.undoLast("a");
  assert.deepEqual([message(), done], ["no way back", []]);
  await undo.undoLast("a");
  assert.deepEqual(done, ["moved"]);
});

test("a retry from the vault before does not enter the list of the new one", async () => {
  const done = [];
  undo.offerUndo(at("a"), { message: "old vault" }, async (again) => {
    undo.clearUndo();
    done.push("tried");
    again({ message: "failed" });
  });
  await undo.undoLast("a");
  await undo.undoLast("a");
  assert.deepEqual([done, message()], [["tried"], EMPTY]);
});

test("purged items leave the list and take only their own message along", async () => {
  const done = [];
  turn(at("a", true), "kept", done, ["x"]);
  turn(at("a", true), "purged", done, ["y", "z"]);
  undo.dropUndo(["z"]);
  assert.equal(toasts.currentToast(), null);
  await undo.undoLast("a");
  assert.deepEqual(done, ["kept"]);
  turn(at("a", true), "shown", done, ["x"]);
  undo.dropUndo(["y"]);
  assert.equal(message(), "shown");
});

test("replacing the message keeps its button, and only for that message", async () => {
  const done = [];
  turn(at("a"), "moved", done);
  const notice = toasts.currentToast();
  undo.replaceNotice(notice, { message: "moved, volume left" });
  const { onundo, undoKey } = toasts.currentToast();
  assert.equal(undoKey, true);
  onundo();
  await undo.undoLast("a");
  assert.deepEqual(done, ["moved"]);
  undo.replaceNotice(null, { message: "volume left" });
  assert.equal(toasts.currentToast().onundo, undefined);
});

// Chỗ gọi thẳng thì có nút Hoàn tác mà Ctrl+Z không biết.
const GATED = ["library", "structure", "archive"];
const DIRECT = /\bonundo\b/;

test("every undo button of a structure change goes through the gate", async () => {
  const offenders = [];
  let read = 0;
  for (const folder of GATED)
    for await (const file of glob(
      `src/lib/features/${folder}/**/*.{ts,svelte}`,
      {
        cwd: root,
      },
    )) {
      read += 1;
      const text = await readFile(path.join(root, file), "utf8");
      if (DIRECT.test(text)) offenders.push(file);
    }
  assert.ok(read > 50);
  assert.deepEqual(offenders, []);
});

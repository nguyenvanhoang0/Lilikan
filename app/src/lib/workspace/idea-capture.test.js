// Chữ ghi ý giữ riêng theo kho, và lượt chưa rõ kết quả giữ `op_id` qua lúc kho bận (phiếu P-F11, Bảng ca 4b, 5, 5b).
import assert from "node:assert/strict";
import { after, before, beforeEach, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let IdeaCapture;
let PendingOp;
let gate;
let ERROR_RETRY;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    appType: "custom",
    logLevel: "error",
    server: { middlewareMode: true, hmr: false, ws: false },
  });
  const load = (path) => server.ssrLoadModule(`/src/lib/${path}`);
  ({ IdeaCapture } = await load("workspace/idea-capture.svelte.ts"));
  ({ PendingOp } = await load("features/ideas/pending-op.ts"));
  ({ ERROR_RETRY } = await load("types/gen/codes.ts"));
  gate = await load("workspace/pending-saves.ts");
});
after(() => server.close());

const fail = (code) => ({
  code,
  retry: ERROR_RETRY[code],
  detail: "",
  fields: null,
});
const place = (scope_id) => ({ scope_id, scope_label: scope_id });
let vault;
let sent;
let faults;
let capture;

beforeEach(() => {
  globalThis.document = { activeElement: null, body: null };
  vault = "A";
  sent = [];
  faults = [];
  capture = new IdeaCapture(
    {
      vaultFolder: () => vault,
      features: { invalidate: () => undefined },
      ideaCreate: (req) => {
        sent.push({ vault, ...req });
        const code = faults.shift();
        return code
          ? Promise.reject(fail(code))
          : Promise.resolve({ idea_id: req.op_id });
      },
    },
    () => undefined,
  );
  capture.visible = 1;
});

const write = (text, scope) => {
  capture.aim(place(scope));
  capture.input(text);
};

test("each vault keeps its own text and place", () => {
  write("Ý ở A", "thu-vien-a");
  vault = "B";
  capture.aim(undefined);
  assert.equal(capture.text, "");
  write("Ý ở B", "thu-vien-b");
  vault = "A";
  capture.aim(undefined);
  assert.equal(capture.text, "Ý ở A");
  assert.equal(capture.place.scope_id, "thu-vien-a");
  assert.equal(capture.cancel(), true);
  vault = "B";
  capture.aim(undefined);
  assert.equal(capture.text, "Ý ở B");
  assert.equal(capture.cancel(), true);
});

test("closing in vault B asks, and never writes the text of vault A", async () => {
  write("Ý ở A", "thu-vien-a");
  vault = "B";
  assert.equal(await gate.sendPendingSaves(), "done");
  assert.equal(await gate.sendPendingSaves(true), "ask");
  assert.deepEqual(sent, []);
  // Quay lại A, chưa mở ô: chữ vẫn thành ý lúc đóng.
  vault = "A";
  assert.equal(await gate.sendPendingSaves(true), "done");
  assert.deepEqual(
    sent.map(({ vault: at, body, scope_id }) => [at, body, scope_id]),
    [["A", "Ý ở A", "thu-vien-a"]],
  );
  assert.equal(gate.hasPendingSaves(), false);
});

// P-F25, ca 4b.
test("switching saves the text into the open vault, a refusal asks at once", async () => {
  write("Ý ở A", "thu-vien-a");
  faults = ["db.busy"];
  assert.equal(await gate.sendSavesBeforeSwitch(), "ask");
  assert.equal(capture.text, "Ý ở A");
  assert.notEqual(capture.error, "");
  assert.equal(await gate.sendSavesBeforeSwitch(), "done");
  assert.deepEqual(
    sent.map(({ vault: at, body }) => [at, body]),
    [
      ["A", "Ý ở A"],
      ["A", "Ý ở A"],
    ],
  );
  assert.equal(gate.hasPendingSaves(), false);
});

test("dropping before the switch forgets the text, leaving a screen keeps it", async () => {
  write("Ý ở A", "thu-vien-a");
  assert.equal(await gate.sendPendingSaves(), "done");
  // Màn khác phải hỏi, tác giả bỏ phần đó: chữ «Ghi ý» không phải thứ vừa hỏi nên còn.
  let dropped = 0;
  const unregister = gate.registerPendingSave(() => Promise.resolve("ask"), {
    discard: () => (dropped += 1),
  });
  assert.equal(await gate.sendPendingSaves(), "ask");
  gate.discardAskedSaves();
  assert.equal(dropped, 1);
  assert.equal(capture.text, "Ý ở A");
  unregister();

  faults = ["db.busy"];
  assert.equal(await gate.sendSavesBeforeSwitch(), "ask");
  gate.discardAskedSaves();
  assert.equal(capture.text, "");
  assert.equal(gate.hasPendingSaves(), false);
});

test("a lost reply then a busy vault keeps the same operation", async () => {
  write("Một ý", "thu-vien-a");
  faults = ["op.timeout", "db.busy"];
  assert.equal(await capture.save(), undefined);
  assert.equal(await capture.save(), undefined);
  assert.equal(capture.uncertain, true);
  assert.equal((await capture.save()).ideaId, sent[0].op_id);
  assert.equal(new Set(sent.map(({ op_id }) => op_id)).size, 1);
});

test("a refusal of the text itself frees the operation", async () => {
  write("Quá dài", "thu-vien-a");
  faults = ["op.timeout", "input.too_large"];
  await capture.save();
  await capture.save();
  assert.equal(capture.uncertain, false);
  capture.input("Ngắn");
  await capture.save();
  assert.equal(sent[2].body, "Ngắn");
  assert.notEqual(sent[2].op_id, sent[0].op_id);
});

test("tag and use writes keep the operation through a busy retry", async () => {
  const pending = new PendingOp();
  const ops = [];
  const send = (code) => (op) => {
    ops.push(op);
    return code ? Promise.reject(fail(code)) : Promise.resolve();
  };
  await assert.rejects(pending.run("k", send("op.timeout")));
  await assert.rejects(pending.run("k", send("db.busy")));
  await pending.run("k", send());
  assert.equal(new Set(ops).size, 1);
  // Kho bận ngay lượt đầu thì chắc chắn chưa ghi: lượt sau là thao tác mới.
  await assert.rejects(pending.run("k", send("db.busy")));
  await pending.run("k", send());
  assert.notEqual(ops[3], ops[4]);
});

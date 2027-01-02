// Chữ ghi ý giữ riêng theo kho, và lượt chưa rõ kết quả giữ `op_id` qua lúc kho bận (phiếu P-F11, Bảng ca 4b, 5, 5b).
import assert from "node:assert/strict";
import { after, before, beforeEach, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let IdeaCapture;
let PendingOp;
let PARAMS;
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
  ({ PendingOp } = await load("bridge/pending-op.ts"));
  ({ ERROR_RETRY } = await load("types/gen/codes.ts"));
  ({ PARAMS } = await load("types/gen/params.ts"));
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

test("P-F25 case 4b: switching vaults saves into the open one and ignores the text of others", async () => {
  sent.length = 0;
  write("Ý ở A", "thu-vien-a");
  vault = "B";
  // Chữ của A nằm lại ở A: đổi kho không mất nó nên không hỏi.
  assert.equal(await gate.sendPendingSaves(true, "vault"), "done");
  assert.deepEqual(sent, []);
  write("Ý ở B", "thu-vien-b");
  assert.equal(await gate.sendPendingSaves(true, "vault"), "done");
  assert.deepEqual(
    sent.map(({ vault: at, body }) => [at, body]),
    [["B", "Ý ở B"]],
  );
  vault = "A";
  assert.equal(await gate.sendPendingSaves(true, "vault"), "done");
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

// P-F77, hàng 8c: lõi im lặng thì lượt gửi thành lỗi có mã, và lần sau gửi lại đúng lượt đó.
test("a silent core fails the write after the deadline and keeps its operation", async (t) => {
  const { nodeClock } = await import("../../../tests/support/sample-ipc.js");
  const clock = nodeClock(t);
  const pending = new PendingOp();
  const ops = [];
  let failed;
  pending
    .run("k", (op) => {
      ops.push(op);
      return new Promise(() => {});
    })
    .catch((error) => (failed = error));
  await clock.advance(PARAMS.luu.cho_ket_qua_toi_da - 1);
  assert.equal(failed, undefined);
  await clock.advance(1);
  assert.equal(failed?.code, "op.timeout");
  assert.equal(pending.unsure, true);
  await pending.run("k", (op) => {
    ops.push(op);
    return Promise.resolve();
  });
  assert.equal(ops[1], ops[0]);
});

// P-C43 hàng 6: `notfound` ở lượt gửi lại nói lượt đầu chưa vào kho, nên đổi nơi chứa là một lượt mới, không kẹt ở mã cũ.
test("a lost reply then a missing place lets the idea go elsewhere", async () => {
  write("Bến sớm", "truyen-da-mat");
  faults = ["op.timeout", "notfound.object"];
  await capture.save();
  await capture.save();
  assert.equal(sent[1].op_id, sent[0].op_id);
  assert.equal(capture.uncertain, false);
  assert.equal(capture.text, "Bến sớm");
  capture.aim(place("thu-vien-a"));
  await capture.save();
  assert.equal(sent.length, 3);
  assert.equal(sent[2].scope_id, "thu-vien-a");
  assert.equal(sent[2].body, "Bến sớm");
  assert.notEqual(sent[2].op_id, sent[0].op_id);
  assert.equal(capture.text, "");
});

test("a lost reply then a resend writes one idea", async () => {
  faults = ["op.timeout"];
  write("Bến sớm", "thu-vien-a");
  await capture.save();
  assert.equal(capture.text, "Bến sớm");
  await capture.save();
  assert.equal(new Set(sent.map(({ op_id }) => op_id)).size, 1);
  assert.equal(capture.text, "");
});

test("tag and use writes start over once the target is known to be gone", async () => {
  const pending = new PendingOp();
  const ops = [];
  const send = (code) =>
    pending
      .run("tag", (opId) => {
        ops.push(opId);
        return code ? Promise.reject(fail(code)) : Promise.resolve();
      })
      .catch(() => undefined);
  await send("op.timeout");
  await send("notfound.object");
  await send();
  assert.equal(ops[1], ops[0]);
  assert.notEqual(ops[2], ops[0]);
});

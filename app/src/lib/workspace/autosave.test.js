// Bộ thử vòng tự lưu (phiếu P-B05): hàng đợi theo đích và gửi lại cùng op_id (MHT-06).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let Autosave;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ Autosave } = await server.ssrLoadModule("/src/lib/workspace/autosave.ts"));
});

after(() => server.close());

const target = { context_id: "c", doc_id: "d" };
const appError = (code, retry) => ({ code, retry, detail: null, fields: null });

function recordingSave(results) {
  const calls = [];
  const save = (req) => {
    calls.push(structuredClone(req));
    const next = results.shift();
    return next instanceof Error || "code" in next
      ? Promise.reject(next)
      : Promise.resolve(next);
  };
  return { calls, save };
}

test("resends the unanswered save with the same op_id before a newer one", async () => {
  const { calls, save } = recordingSave([
    new Error("ipc lost"),
    { revision_id: "r1" },
    { revision_id: "r2" },
  ]);
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
  });
  autosave.change({ type: "doc", n: 1 });
  await assert.rejects(autosave.flush("auto"));
  autosave.change({ type: "doc", n: 2 });
  assert.equal(await autosave.flush("session_end"), "r2");
  autosave.dispose();

  assert.equal(calls.length, 3);
  assert.deepEqual(calls[1], calls[0]);
  assert.notEqual(calls[2].op_id, calls[0].op_id);
  assert.equal(calls[2].expected_rev, "r1");
  assert.equal(calls[2].save_kind, "session_end");
  assert.equal(autosave.hasUnsaved, false);
});

test("stops after a non-retryable error and keeps the unsaved content", async () => {
  const { calls, save } = recordingSave([appError("conflict.stale", false)]);
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: "r0",
    save,
  });
  autosave.change({ type: "doc" });
  await assert.rejects(autosave.flush("auto"));
  await assert.rejects(autosave.flush("manual"));
  autosave.dispose();
  assert.equal(calls.length, 1);
  assert.equal(autosave.hasUnsaved, true);
});

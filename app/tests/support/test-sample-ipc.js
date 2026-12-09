import assert from "node:assert/strict";
import { after, afterEach, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { installSampleHook, nodeClock, sampleIpc } from "./sample-ipc.js";

const root = fileURLToPath(new URL("../..", import.meta.url));
let server;
let Autosave;
let sampleCommands;
let saveIdleMs;
let replyDeadlineMs;
let busyError;

before(async () => {
  server = await createServer({
    root,
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
  });
  const [autosave, sample, params, codes] = await Promise.all([
    server.ssrLoadModule("/src/lib/workspace/autosave.ts"),
    server.ssrLoadModule("/src/lib/bridge/sample-commands.ts"),
    server.ssrLoadModule("/src/lib/types/gen/params.ts"),
    server.ssrLoadModule("/src/lib/types/gen/codes.ts"),
  ]);
  Autosave = autosave.Autosave;
  sampleCommands = sample.sampleCommands;
  saveIdleMs = params.PARAMS.luu.tu_luu_lang;
  replyDeadlineMs = params.PARAMS.luu.cho_ket_qua_toi_da;
  busyError = {
    code: codes.ERROR_CODE["db.busy"],
    retry: codes.ERROR_RETRY["db.busy"],
    detail: null,
    fields: null,
  };
});

after(() => server.close());
afterEach(() => {
  delete globalThis.lilikanSample;
});

function commandsWithEmptyStorage() {
  const values = new Map();
  return sampleCommands(
    {
      getItem: (key) => values.get(key) ?? null,
      setItem: (key, value) => values.set(key, value),
    },
    { empty: true, failLibraryWith: null },
  );
}

async function writingSession(t) {
  const commands = commandsWithEmptyStorage();
  const { story_id } = await commands.libStoryCreate({ op_id: "story" });
  const { context_id } = await commands.libStoryGet({ story_id });
  const { doc_id } = await commands.libChapterCreate({
    story_id,
    op_id: "chapter",
    volume_id: null,
    context_id,
  });
  const target = { context_id, doc_id };
  const { revision_id } = await commands.edDocOpen({
    ...target,
    workspace_key: null,
  });

  installSampleHook();
  const ipc = sampleIpc();
  const clock = nodeClock(t);
  const saved = [];
  const autosave = new Autosave({
    target,
    paneId: "main",
    revision: revision_id,
    save: commands.edDocSave,
    onSaved: (revision) => saved.push(revision),
  });
  t.after(() => autosave.dispose());
  const content = { type: "doc", content: [{ type: "paragraph" }] };
  autosave.change(content);
  return { ipc, clock, autosave, content, saved, commands, target };
}

test("P-B19 1–2: sends once at the idle boundary", async (t) => {
  // Hồi quy, xanh trên mã cũ: hai phía của biên nhịp lưu đã đúng.
  const { ipc, clock, content } = await writingSession(t);

  await clock.advance(saveIdleMs - 1);
  assert.deepEqual(ipc.calls(), []);

  await clock.advance(1);
  const calls = ipc.calls();
  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, "edDocSave");
  assert.deepEqual(calls[0].req.content, content);
});

test("P-B19 3: resends the identical request once at the reply deadline", async (t) => {
  // Hồi quy, xanh trên mã cũ: hạn, số lượt và nội dung gửi lại.
  const { ipc, clock, autosave } = await writingSession(t);
  ipc.hold("edDocSave", 1);
  ipc.hold("edDocSave", 2);
  const saving = autosave.flush("session_end");
  await clock.advance(0);
  // Lấy mốc từ lượt IPC đã treo. Biên nhịp tự lưu được kiểm riêng ở ca 1–2.
  assert.deepEqual(ipc.held(), [{ command: "edDocSave", callNumber: 1 }]);

  await clock.advance(replyDeadlineMs - 1);
  assert.equal(ipc.calls().length, 1);

  await clock.advance(1);
  const calls = ipc.calls();
  assert.equal(calls.length, 2);
  assert.deepEqual(
    calls.map(({ done }) => done),
    [false, false],
  );
  assert.ok(calls[0].req.op_id);
  assert.deepEqual(calls[1].req, calls[0].req);
  await ipc.release("edDocSave", 1);
  await ipc.release("edDocSave", 2);
  await saving;
});

test("P-B19 4: fails only the second call of the named command", async () => {
  installSampleHook();
  const ipc = sampleIpc();
  const commands = commandsWithEmptyStorage();
  ipc.fail("libStoryCreate", 2, busyError.code);

  const results = [];
  for (const op_id of ["first", "second", "third"]) {
    results.push(
      await commands.libStoryCreate({ op_id }).catch((error) => error),
    );
  }
  assert.deepEqual(results, [
    { story_id: "first" },
    busyError,
    { story_id: "third" },
  ]);
});

test("P-B19 5: accepts the first success while the resend is still held", async (t) => {
  const { ipc, clock, saved, commands, target } = await writingSession(t);
  ipc.hold("edDocSave", 1);
  ipc.hold("edDocSave", 2);
  await clock.advance(saveIdleMs);
  await clock.advance(replyDeadlineMs);
  assert.deepEqual(
    ipc.calls().map(({ done }) => done),
    [false, false],
  );

  // Hồi quy, xanh trên mã cũ qua cổng FIFO: chỉ nhận revision của lượt về đầu tiên.
  await ipc.release("edDocSave", 1);
  await clock.advance(0);
  assert.deepEqual(
    ipc.calls().map(({ done }) => done),
    [true, false],
  );
  const { revision_id } = await commands.edDocOpen({
    ...target,
    workspace_key: null,
  });
  assert.deepEqual(saved, [revision_id]);

  await clock.advance(replyDeadlineMs);
  await ipc.release("edDocSave", 2);
  await clock.advance(0);
  assert.deepEqual(saved, [revision_id]);
  assert.equal(
    ipc.calls().filter(({ command }) => command === "edDocSave").length,
    2,
  );
});

test("P-B19 6: records send order and counts per command despite reversed replies", async () => {
  installSampleHook();
  const ipc = sampleIpc();
  const commands = commandsWithEmptyStorage();
  ipc.hold("libStoryCreate", 1);
  ipc.hold("libStoryCreate", 2);
  ipc.hold("vaultOpen", 1);

  const first = commands.libStoryCreate({ op_id: "a" });
  const middle = commands.vaultOpen({ op_id: "b", vault_folder: null });
  const last = commands.libStoryCreate({ op_id: "a" });
  const journal = () =>
    ipc
      .calls()
      .map(({ command, req, callNumber }) => [command, req.op_id, callNumber]);
  const expected = [
    ["libStoryCreate", "a", 1],
    ["vaultOpen", "b", 1],
    ["libStoryCreate", "a", 2],
  ];
  assert.deepEqual(journal(), expected);
  await assert.rejects(ipc.release("libStoryCreate", 3), /No held call/);
  assert.equal(ipc.held().length, 3);

  await ipc.release("libStoryCreate", 2);
  const result = await last;
  assert.deepEqual(
    ipc.calls().map(({ done }) => done),
    [false, false, true],
  );
  await ipc.release("vaultOpen", 1);
  await middle;
  await ipc.release("libStoryCreate", 1);
  assert.deepEqual(await first, result);
  assert.deepEqual(
    ipc.calls().map(({ done }) => done),
    [true, true, true],
  );
  assert.deepEqual(journal(), expected);
});

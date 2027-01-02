// Gửi lại lượt dời chưa rõ kết quả (MHT-06) khi dời đi qua lệnh dời nhóm, vốn kèm dấu thứ tự kể (phiếu P-F74).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let moveSession;
before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../../", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ moveSession } = await server.ssrLoadModule(
    "/src/lib/features/structure/live-moves.ts",
  ));
});
after(() => server.close());

const timeout = { code: "op.timeout", retry: true, detail: null, fields: null };

// Cổng giả: `order` là thứ tự đang có trong kho, dấu đổi theo nó.
function book(order) {
  const sent = [];
  const state = { order, answers: [] };
  const read = async () => ({
    story: { volumes: [] },
    chapters: state.order.map((chapter_id) => ({
      chapter_id,
      volume_id: null,
    })),
    stamp: state.order.join(),
  });
  const session = moveSession({
    read,
    show: () => undefined,
    refresh: async () => undefined,
    moveChapters: async (batch) => {
      sent.push(batch);
      const answer = state.answers.shift();
      if (answer) throw answer;
      return { volume_id: null, volume_created: false };
    },
  });
  const submit = () =>
    session.submit(
      {
        expected_rev: 1,
        volume: null,
        moves: [{ chapter_id: "a", before_chapter_id: null }],
      },
      state.order.map((chapter_id) => ({ chapter_id, volume_id: null })),
    );
  return { state, sent, submit };
}

test("the same place in the same order is sent again with the same id", async () => {
  const { state, sent, submit } = book(["a", "b", "c"]);
  state.answers.push(timeout);
  assert.equal((await submit()).kind, "failed");
  assert.equal((await submit()).kind, "done");
  assert.deepEqual(sent[1], sent[0]);
});

test("an order changed since makes it a new write with the new stamp", async () => {
  const { state, sent, submit } = book(["a", "b", "c"]);
  state.answers.push(timeout);
  await submit();
  state.order = ["a", "c", "b"];
  assert.equal((await submit()).kind, "done");
  assert.notEqual(sent[1].op_id, sent[0].op_id);
  assert.equal(sent[1].stamp, "a,c,b");
});

test("a write that had landed is asked again as it was sent", async () => {
  const { state, sent, submit } = book(["a", "b", "c"]);
  state.answers.push(timeout);
  await submit();
  state.order = ["b", "c", "a"];
  assert.equal((await submit()).kind, "done");
  assert.deepEqual(sent[1], sent[0]);
});

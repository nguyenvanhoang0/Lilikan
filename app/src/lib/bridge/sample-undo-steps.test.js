// Cầu mẫu dời Chương và hoàn tác từng lượt như lõi, kể cả nhiều lượt chồng trên một Chương (phiếu P-F74, ca 4c). Lõi đọc
// cùng tệp ca ở `n2_library/tests/undo_steps.rs`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { cases } = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-f74/undo-steps.json", import.meta.url),
    "utf8",
  ),
);
let server;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

const op = () => ({ op_id: crypto.randomUUID() });

// «a1» là Chương a của Quyển 1, không có số là Chương ngoài Quyển; viết theo thứ tự kể.
async function shelf({ volumes: count, before: text }) {
  const items = new Map();
  const app = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: true, failLibraryWith: null },
  );
  const { story_id } = await app.libStoryCreate(op());
  const { context_id } = await app.libStoryGet({ story_id });
  const volumes = [];
  for (let index = 0; index < count; index += 1) {
    const { volume_id } = await app.libVolumeCreate({ ...op(), story_id });
    const title = `Quyển ${index}`;
    await app.libVolumeUpdate({ ...op(), story_id, volume_id, title });
    volumes.push(volume_id);
  }
  const names = new Map();
  const list = () =>
    app.libChapterList({
      story_id,
      context_id: null,
      scope: "story",
      volume_id: null,
    });
  const move = async (moved, to, next) => {
    const request = {
      ...op(),
      story_id,
      context_id,
      stamp: (await list()).stamp,
      volume:
        to === 0
          ? { kind: "none" }
          : { kind: "existing", volume_id: volumes[to - 1] },
      moves: moved.map((name) => ({
        chapter_id: names.get(name),
        before_chapter_id: next === undefined ? null : names.get(next),
      })),
    };
    await app.libChaptersMove(request);
    return request.op_id;
  };
  for (const word of text.split(" ")) {
    const { chapter_id } = await app.libChapterCreate({
      ...op(),
      story_id,
      context_id: null,
      volume_id: null,
    });
    await app.libChapterUpdate({
      ...op(),
      story_id,
      chapter_id,
      title: word[0],
    });
    names.set(word[0], chapter_id);
    if (word[1]) await move([word[0]], Number(word[1]));
  }
  const shown = async () =>
    (await list()).chapters
      .map(
        ({ title, volume_id }) =>
          title + (volume_id === null ? "" : volumes.indexOf(volume_id) + 1),
      )
      .join(" ");
  return { app, move, shown };
}

for (const { name, steps, ...start } of cases)
  test(`undo steps answer like the core: ${name}`, async () => {
    const { app, move, shown } = await shelf(start);
    assert.equal(await shown(), start.before);
    const made = [];
    for (const step of steps) {
      if (step.move !== undefined)
        made.push(await move(step.move.split(" "), step.to, step.next));
      else {
        const undo = app.libChaptersMoveUndo({
          ...op(),
          move_op_id: made[step.undo],
        });
        if (step.error)
          await assert.rejects(undo, ({ code }) => code === step.error);
        else await undo;
      }
      assert.equal(await shown(), step.after);
    }
  });

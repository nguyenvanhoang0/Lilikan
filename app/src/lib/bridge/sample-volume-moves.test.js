// Cầu mẫu dời Quyển cùng các Chương đúng như lõi (phiếu P-G80; lõi đọc cùng tệp ở
// `src-tauri/src/tests/gather.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { answer_keys, cases } = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-g80/volume-moves.json", import.meta.url),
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
    cacheDir: "node_modules/.cache/vite-sample-volume-moves-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

const op = () => ({ op_id: crypto.randomUUID() });

async function layOut({ volumes: count, places, archived }, options = {}) {
  const items = new Map();
  const storage = {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => items.set(key, value),
    removeItem: (key) => items.delete(key),
  };
  const open = (more) =>
    sampleCommands(storage, { empty: false, failLibraryWith: null, ...more });
  const app = open();
  const { story_id } = await app.libStoryCreate(op());
  const { context_id } = await app.libStoryGet({ story_id });
  const volumes = [];
  for (let index = 0; index < count; index += 1) {
    const { volume_id } = await app.libVolumeCreate({ ...op(), story_id });
    const title = `Quyển ${index}`;
    await app.libVolumeUpdate({ ...op(), story_id, volume_id, title });
    volumes.push(volume_id);
  }
  const chapters = [];
  for (const index of places.keys()) {
    const { chapter_id } = await app.libChapterCreate({
      ...op(),
      story_id,
      context_id: null,
      volume_id: null,
    });
    const title = `Chương ${index}`;
    await app.libChapterUpdate({ ...op(), story_id, chapter_id, title });
    chapters.push(chapter_id);
  }
  for (const [index, place] of places.entries())
    if (place !== null)
      await app.libChapterMove({
        ...op(),
        story_id,
        context_id: null,
        chapter_id: chapters[index],
        volume_id: volumes[place],
        before_chapter_id: chapters[index + 1] ?? null,
      });
  if (archived !== undefined)
    await app.vaultArchive({
      ...op(),
      object_id: chapters[archived],
      undo_of_op_id: null,
    });
  const read = async () => ({
    list: await app.libChapterList({
      story_id,
      context_id: null,
      scope: "story",
      volume_id: null,
    }),
    volumes: (await app.libStoryGet({ story_id })).volumes,
  });
  return {
    app: options.readOnly ? open(options) : app,
    story_id,
    context_id,
    volumes,
    chapters,
    read,
  };
}

const request = (book, { volume, before }, stamp) => ({
  ...op(),
  story_id: book.story_id,
  context_id: book.context_id,
  stamp,
  volume_id: book.volumes[volume],
  before_volume_id: before === null ? null : book.volumes[before],
});

for (const item of cases)
  test(`volume move answers like the core: ${item.name}`, async () => {
    const book = await layOut(item);
    const { app } = book;
    const old = await book.read();
    const req = request(book, item, old.list.stamp);
    if (item.error) {
      await assert.rejects(app.libVolumeChaptersMove(req), (error) => {
        assert.equal(error.code, item.error);
        assert.equal(error.fields?.[0]?.field ?? null, item.field);
        return true;
      });
      assert.deepEqual(await book.read(), old);
      return;
    }
    const res = await app.libVolumeChaptersMove(req);
    assert.deepEqual(Object.keys(res).sort(), answer_keys);
    assert.deepEqual(
      res.volumes.map(({ volume_id }) => book.volumes.indexOf(volume_id)),
      item.volume_order,
    );
    assert.deepEqual(
      res.chapters.map(({ chapter_id }) => book.chapters.indexOf(chapter_id)),
      item.order,
    );
    const { list, volumes } = await book.read();
    assert.deepEqual(res, {
      chapters: list.chapters,
      stamp: list.stamp,
      volumes,
    });
    assert.deepEqual(await app.libVolumeChaptersMove(req), res);

    const undo = () =>
      app.libChaptersMoveUndo({ ...op(), move_op_id: req.op_id });
    assert.deepEqual(await undo(), {});
    assert.deepEqual(await book.read(), old);
    await assert.rejects(undo(), { code: "conflict.state" });
    if (item.archived !== undefined) {
      // Ca 9, 9b: lấy lại giữa lượt dời và Hoàn tác.
      const again = { ...req, ...op() };
      await app.libVolumeChaptersMove(again);
      await app.vaultRestore({
        ...op(),
        object_id: book.chapters[item.archived],
        outside_volume: false,
      });
      const told = async () =>
        (await book.read()).list.chapters.map(({ chapter_id }) =>
          book.chapters.indexOf(chapter_id),
        );
      assert.deepEqual(await told(), item.restored_order);
      await app.libChaptersMoveUndo({ ...op(), move_op_id: again.op_id });
      assert.deepEqual(await told(), [...book.chapters.keys()]);
    }
    await assert.rejects(
      app.libVolumeChaptersMove({ ...req, ...op(), stamp: "stale" }),
      { code: "conflict.stale" },
    );
  });

test("a resent volume move answers with the order of now", async () => {
  const [item] = cases;
  const book = await layOut(item);
  const req = request(book, item, (await book.read()).list.stamp);
  await book.app.libVolumeChaptersMove(req);
  await book.app.libChapterCreate({
    ...op(),
    story_id: book.story_id,
    context_id: null,
    volume_id: null,
  });
  const res = await book.app.libVolumeChaptersMove(req);
  const { list, volumes } = await book.read();
  assert.equal(res.chapters.length, item.places.length + 1);
  assert.deepEqual(res, {
    chapters: list.chapters,
    stamp: list.stamp,
    volumes,
  });
});

test("a read-only vault refuses the volume move", async () => {
  const [item] = cases;
  const book = await layOut(item, { readOnly: true });
  const req = request(book, item, (await book.read()).list.stamp);
  await assert.rejects(book.app.libVolumeChaptersMove(req), {
    code: "vault.read_only",
  });
});

// Cầu mẫu trả hai thiết lập của Truyện và số Chương như lõi (phiếu P-G69): cùng chuỗi lệnh với
// `src-tauri/src/tests/story_settings.rs`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const QUOTE = "ed.quote_style";
const FIRST = "lib.first_chapter_no";
const STEPS = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-g69/story-settings.json",
      import.meta.url,
    ),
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
    cacheDir: "node_modules/.cache/vite-sample-story-settings-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

function open(options = {}) {
  const items = new Map();
  const storage = {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => items.set(key, value),
    removeItem: (key) => items.delete(key),
  };
  return sampleCommands(storage, {
    empty: true,
    failLibraryWith: null,
    ...options,
  });
}

const op_id = () => crypto.randomUUID();
const entry = ({ value, source }) => [value, source.kind];

test("the sample bridge answers story settings like the real core", async () => {
  const commands = open();
  const stories = new Map();
  for (const step of STEPS) {
    const label = JSON.stringify(step);
    const story_id = stories.get(step.story);
    const target = { kind: step.target ?? "story", id: story_id };
    if (step.do === "machine")
      await commands.cfgLocalSet({
        op_id: op_id(),
        key: QUOTE,
        target: null,
        value: step.value,
      });
    else if (step.do === "story")
      stories.set(
        step.name,
        (await commands.libStoryCreate({ op_id: op_id() })).story_id,
      );
    else if (step.do === "read") {
      const { settings } = await commands.cfgScopeGet({ target });
      assert.deepEqual(
        { quote: entry(settings[QUOTE]), first: entry(settings[FIRST]) },
        step.result,
        label,
      );
    } else if (step.do === "set") {
      const sent = commands.cfgScopeSet({
        op_id: op_id(),
        target,
        key: step.key,
        value: step.value,
      });
      if (step.error)
        await assert.rejects(sent, ({ code, fields }) => {
          assert.deepEqual([code, fields[0].field], step.error, label);
          return true;
        });
      else assert.deepEqual(entry(await sent), step.result, label);
    } else if (step.do === "chapter") {
      const { chapter_id, chapter_no } = await commands.libChapterCreate({
        op_id: op_id(),
        story_id,
        context_id: null,
        volume_id: null,
      });
      await commands.libChapterUpdate({
        op_id: op_id(),
        story_id,
        chapter_id,
        title: "Nước lớn",
      });
      assert.equal(chapter_no, step.result, label);
    } else {
      const list = await commands.libChapterList({
        story_id,
        context_id: null,
        scope: "story",
        volume_id: null,
      });
      assert.deepEqual(
        list.chapters.map(({ chapter_no }) => chapter_no),
        step.result,
        label,
      );
      assert.equal(list.first_chapter_no, step.first, label);
    }
  }
});

test("a read-only sample vault refuses the settings", async () => {
  const commands = open({ empty: false, readOnly: true });
  const [{ story_id }] = (
    await commands.libShelfList({
      offset: 0,
      limit: 1,
      title_filter: null,
      sort: null,
    })
  ).stories;
  await assert.rejects(
    commands.cfgScopeSet({
      op_id: op_id(),
      target: { kind: "story", id: story_id },
      key: FIRST,
      value: 41,
    }),
    ({ code }) => code === "vault.read_only",
  );
});

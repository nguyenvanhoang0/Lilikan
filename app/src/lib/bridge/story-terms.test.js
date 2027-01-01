// Bảng thuật ngữ nhớ theo Truyện và phần cầu mẫu mà dòng «Tên theo ngôn ngữ» dựa vào (phiếu P-F76 Phần 2). Tệp mẫu
// do lõi trả, `src-tauri/src/tests/translation/terms.rs` đối chiếu mỗi lượt chạy.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const core = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-f76/profile-terms.json",
      import.meta.url,
    ),
    "utf8",
  ),
);
const STORY = "00000000-0000-0000-0000-000000000010";
const PROFILE = "00000000-0000-0000-0000-000000000061";

let server;
let sampleCommands;
let watchStoryTerms;
let languageNames;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-story-terms-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
  ({ watchStoryTerms } = await server.ssrLoadModule(
    "/src/lib/bridge/story-terms.ts",
  ));
  ({ languageNames } = await server.ssrLoadModule(
    "/src/lib/features/wiki-browse/language-names.ts",
  ));
});

after(() => server.close());

test("the sample bridge answers like the real vault", async () => {
  const saved = JSON.stringify({
    stories: [{ story: { story_id: STORY, title: "Truyện" }, volumes: [] }],
    chapters: [],
    docs: {},
    ops: {},
    diagnostics: [],
    doc_points: {},
    space_point: null,
    termBook: {
      terms: [],
      profiles: [
        {
          id: PROFILE,
          title: core.profile.title,
          type: "item",
          translated: {},
          other: [core.profile.other_name],
        },
      ],
    },
  });
  const sample = sampleCommands(
    { getItem: () => saved, setItem: () => undefined },
    { empty: true, failLibraryWith: null, terms: "on" },
  );
  const names = [[PROFILE, "$profile"]];
  for (const { as, target_lang, target_text, status } of core.add) {
    const { term_id } = await sample.trTermSave({
      op_id: crypto.randomUUID(),
      story_id: STORY,
      term_id: null,
      source_lang: "vi",
      target_lang,
      source_text: core.profile.title,
      target_text,
      note: null,
      profile_id: PROFILE,
    });
    if (status !== "pending")
      await sample.trTermStatusSet({
        op_id: crypto.randomUUID(),
        story_id: STORY,
        term_id,
        status,
      });
    names.push([term_id, as]);
  }
  const list = (pair) => sample.trTermList({ story_id: STORY, pair });
  const { other_names } = await sample.wikiProfileGet({ profile_id: PROFILE });
  const text = names.reduce(
    (found, [id, name]) => found.replaceAll(id, name),
    JSON.stringify({
      first: await list(null),
      ja: await list({ source_lang: "vi", target_lang: "ja" }),
      other_names,
    }),
  );
  const actual = JSON.parse(text);
  // Lõi không hứa thứ tự giữa hai cách dịch cùng tên gốc, nên hai bên cùng so theo nhãn mục.
  for (const { terms } of [actual.first, actual.ja])
    terms.sort((a, b) => a.term_id.localeCompare(b.term_id));
  assert.deepEqual(actual, core.expect);
});

// Truyện có ba ngôn ngữ đích, mỗi bảng `size` thuật ngữ, mỗi hồ sơ một thuật ngữ ở mỗi bảng.
function vault(size) {
  const pairs = ["en", "ja", "zh"].map((target_lang) => ({
    source_lang: "vi",
    target_lang,
  }));
  const reads = [];
  const state = { folder: "a", broken: false };
  const commands = {
    trTermList: ({ story_id, pair }) => {
      const shown = pair ?? pairs[0];
      reads.push(`${story_id}/${shown.target_lang}`);
      if (state.broken) return Promise.reject(new Error("busy"));
      return Promise.resolve({
        enabled: true,
        wiki_off: false,
        pairs,
        pair: shown,
        terms: Array.from({ length: size }, (_, no) => ({
          term_id: `${shown.target_lang}-${no}`,
          target_text: `${shown.target_lang} ${no}`,
          status: "approved",
          profile_id: `p${no}`,
          profile: null,
        })),
      });
    },
    trTermSave: () => Promise.resolve({ term_id: "new" }),
    trTermStatusSet: () => Promise.reject(new Error("timeout")),
  };
  return {
    reads,
    state,
    ...watchStoryTerms(commands, () => state.folder),
  };
}

test("twenty profiles over three tables of two thousand terms read each table once", async () => {
  const { reads, storyTerms } = vault(2000);
  for (let no = 0; no < 20; no += 1) {
    const { tables } = await storyTerms.read("s1");
    assert.deepEqual(
      languageNames(tables, `p${no}`).map(({ term }) => term.target_text),
      [`en ${no}`, `ja ${no}`, `zh ${no}`],
    );
  }
  assert.deepEqual(reads, ["s1/en", "s1/ja", "s1/zh"]);
  await storyTerms.read("s2");
  assert.equal(reads.length, 6);
});

test("a write that may change the tables drops them, even when it fails", async () => {
  const { reads, writes, storyTerms } = vault(1);
  let told = 0;
  const stop = storyTerms.onchange(() => (told += 1));
  await storyTerms.read("s1");
  await writes.trTermSave({});
  assert.equal(told, 1);
  await storyTerms.read("s1");
  assert.equal(reads.length, 6);
  await assert.rejects(writes.trTermStatusSet({}), /timeout/);
  assert.equal(told, 2);
  await storyTerms.read("s1");
  assert.equal(reads.length, 9);
  stop();
  await writes.trTermSave({});
  assert.equal(told, 2);
});

test("another vault and a failed read are read again", async () => {
  const { reads, state, storyTerms } = vault(1);
  await storyTerms.read("s1");
  state.folder = "b";
  await storyTerms.read("s1");
  assert.equal(reads.length, 6);
  state.folder = "c";
  state.broken = true;
  await assert.rejects(storyTerms.read("s1"), /busy/);
  state.broken = false;
  assert.equal((await storyTerms.read("s1")).tables.length, 3);
});

test("the ways to translate one name stand approved first inside each language", () => {
  const term = (term_id, status, profile_id, current) => ({
    term_id,
    status,
    profile_id,
    profile: current ? { profile_id: current } : null,
  });
  const names = languageNames(
    [
      {
        pair: { source_lang: "vi", target_lang: "en" },
        terms: [
          term("a", "rejected", "p"),
          term("b", "pending", "p"),
          // Gắn vào hồ sơ đã gộp vào hồ sơ này.
          term("c", "approved", "old", "p"),
          term("d", "approved", "other"),
        ],
      },
      {
        pair: { source_lang: "vi", target_lang: "ja" },
        terms: [term("e", "pending", "p")],
      },
    ],
    "p",
  );
  assert.deepEqual(
    names.map(({ term: { term_id } }) => term_id),
    ["c", "b", "a", "e"],
  );
});

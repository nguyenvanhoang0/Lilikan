// Tag của hồ sơ trên cầu mẫu khớp lõi trên cùng bộ ca (phiếu P-F17; lõi đọc ở `src-tauri/src/tests/wiki/tags.rs`).
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { cases } = JSON.parse(
  readFileSync(
    new URL(
      "../../../../docs/phat-trien/hop-dong/mau-tag-wiki/wiki_tag_cases.json",
      import.meta.url,
    ),
    "utf8",
  ),
);

let server;
let sampleWiki;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-wiki-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleWiki } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-wiki.ts",
  ));
});

after(() => server.close());

async function start(state = {}) {
  const wiki = sampleWiki({
    state,
    empty: true,
    wikiOff: false,
    stories: () =>
      ["story", "other"].map((story_id) => ({ story_id, title: story_id })),
    read: async (run) => run(),
    write: async (_, run) => run(),
    fail: (code) => {
      throw Object.assign(new Error(code), { code });
    },
  });
  const send = (command, req) =>
    wiki.commands[command]({ op_id: randomUUID(), ...req });
  const create = async (scope_id, title) =>
    (await send("wikiProfileCreate", { scope_id, title, type_codes: [] }))
      .profile_id;
  const ids = {
    sau: await create("story", "Ông Sáu"),
    hai: await create("story", "Hai Đò"),
    khach: await create("other", "Khách lạ"),
    missing: randomUUID(),
  };
  return { wiki, send, ids };
}

const codeOf = (sent) =>
  sent.then(
    () => undefined,
    ({ code, message }) => code ?? message,
  );

test("shared_cases_match_the_sample_bridge", async () => {
  assert.ok(cases.length >= 10);
  for (const { name, steps, expect } of cases) {
    const { wiki, send, ids } = await start();
    for (const step of steps) {
      if (step.copy) {
        const copied = await send("wikiProfileCopy", {
          profile_id: ids[step.copy],
          story_id: "other",
        });
        ids[step.as] = copied.profile_id;
        continue;
      }
      const sent = step.archive
        ? send("wikiProfileArchive", { profile_id: ids[step.archive] })
        : send("wikiProfileTagSet", {
            profile_id: ids[step.profile],
            name: step.name,
            linked: step.linked,
          });
      const label = `${name}: ${JSON.stringify(step)}`;
      assert.equal(await codeOf(sent), step.error, label);
    }
    const rows = wiki.list({}).items;
    for (const [profile, tags] of Object.entries(expect.tags)) {
      const read = wiki.get(ids[profile]);
      const shown = tags.map((tag) => ({ name: tag, merged: false }));
      assert.deepEqual(read.tags, shown, `${name}: ${profile}`);
      // Hồ sơ Lưu trữ không có hàng ở danh sách.
      const row = rows.find(({ id }) => id === ids[profile]);
      assert.equal(row === undefined, read.archived, `${name}: ${profile}`);
      if (row) assert.deepEqual(row.tags, tags, `${name}: ${profile}`);
    }
    for (const [scope_id, tags] of Object.entries(expect.used)) {
      const used = await send("wikiTagList", { scope_id });
      assert.deepEqual(used, { tags }, `${name}: ${scope_id}`);
    }
  }
});

test("a_copy_leaves_tags_of_merged_profiles_behind", async () => {
  const state = {};
  const { wiki, send, ids } = await start(state);
  state.wiki.find(({ id }) => id === ids.sau).tags = [
    { name: "Bến Gió", merged: false },
    { name: "Lái đò", merged: true },
  ];
  const { profile_id } = await send("wikiProfileCopy", {
    profile_id: ids.sau,
    story_id: "other",
  });
  assert.deepEqual(wiki.get(profile_id).tags, [
    { name: "Bến Gió", merged: false },
  ]);
});

// Gộp có lựa chọn trên cầu mẫu (phiếu P-K22). Cùng tệp mẫu với ca IPC ở `src-tauri/src/tests/wiki/merge_fields.rs`.
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const steps = JSON.parse(
  await readFile(
    new URL("../../../tests/fixtures/p-k22/merge-fields.json", import.meta.url),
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
    cacheDir: "node_modules/.cache/vite-sample-wiki-merge-fields-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleWiki } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-wiki.ts",
  ));
});

after(() => server.close());

const codeOf = (sent) =>
  sent.then(
    () => undefined,
    ({ code }) => code,
  );

async function start() {
  const state = {};
  const wiki = sampleWiki({
    state,
    empty: true,
    wikiOff: false,
    stories: () => [{ story_id: "story", title: "story" }],
    read: async (run) => run(),
    write: async (_, run) => run(),
    fail: (code) => {
      throw Object.assign(new Error(code), { code });
    },
  });
  const send = (command, req) =>
    wiki.commands[command]({ op_id: randomUUID(), ...req });
  const ids = [];
  for (const { title, summary, fields } of [steps.source, steps.destination]) {
    const { profile_id } = await send("wikiProfileCreate", {
      scope_id: "story",
      title,
      type_codes: [],
    });
    const found = state.wiki.find((p) => p.id === profile_id);
    found.summary = summary;
    found.sections.push({
      code: "overview",
      name: "Tổng quan",
      parent_code: null,
      position: 0,
      collapsed: false,
      hidden: false,
      on_page: true,
      fields: fields.map(({ code, name, text }, position) => ({
        attribute_id: randomUUID(),
        code,
        name,
        kind: "text",
        unit: null,
        hidden: false,
        position,
        updated_utc_ms: 0,
        unreadable: false,
        value: { kind: "text", text },
      })),
    });
    ids.push(profile_id);
  }
  const [source_id, destination_id] = ids;
  const kept = () => state.wiki.find((p) => p.id === destination_id);
  const shown = () => ({
    summary: kept().summary,
    fields: kept()
      .sections.flatMap(({ fields }) => fields)
      .map(({ name, value }) => `${name}: ${value.text}`)
      .sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))),
  });
  const look = () =>
    wiki.commands.wikiMergePreview({ source_id, destination_id });
  const merge = async (choices) =>
    send("wikiProfileMerge", {
      source_id,
      destination_id,
      stamp: (await look()).stamp,
      choices,
    });
  return { send, kept, shown, look, merge };
}

test("the_sample_merges_fields_like_the_vault", async () => {
  const { send, kept, shown, look, merge } = await start();
  const seen = await look();
  const names = (rows) => rows.map(({ name }) => name);
  assert.deepEqual(
    {
      added: names(seen.added),
      conflicts: names(seen.conflicts),
      can_keep_both: seen.conflicts.map((item) => item.can_keep_both),
      fields_left: seen.fields_left,
    },
    steps.preview,
  );
  const [{ field }] = seen.conflicts;
  assert.equal(await codeOf(merge([])), steps.without_choices);
  assert.equal(
    await codeOf(
      merge([
        { field, pick: "source" },
        { field: { kind: "summary" }, pick: "source" },
      ]),
    ),
    steps.extra_choice,
  );
  for (const { pick, summary, fields } of steps.merges) {
    const { merge_id } = await merge([{ field, pick }]);
    assert.deepEqual(shown(), { summary, fields });
    await send("wikiMergeUndo", { merge_id });
    assert.deepEqual(shown(), steps.undone);
  }
  const { merge_id } = await merge([{ field, pick: "source" }]);
  kept().sections[0].fields.find(({ name }) => name === "Nghề").value.text =
    "Chèo đò";
  assert.equal(
    await codeOf(send("wikiMergeUndo", { merge_id })),
    steps.undo_after_edit,
  );
});

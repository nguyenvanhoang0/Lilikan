// Bản riêng nhận chỗ nối trên cầu mẫu (phiếu P-G82). Cùng trình tự với ca IPC ở `src-tauri/src/tests/wiki/sharing.rs`.
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let sampleWiki;
let library;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-wiki-take-over-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleWiki } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-wiki.ts",
  ));
  const { SAMPLE_WORKSPACE } = await server.ssrLoadModule(
    "/src/lib/samples/workspace.ts",
  );
  library = SAMPLE_WORKSPACE.library_id;
});

after(() => server.close());

const codeOf = (sent) =>
  sent.then(
    () => undefined,
    ({ code, message }) => code ?? message,
  );

async function start() {
  const state = {};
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
  // Trường «Cha» của `owner` trỏ tới `target`, đặt thẳng vào sổ mẫu.
  const point = (owner, target) => {
    const at = (id) => state.wiki.find((p) => p.id === id);
    at(owner).sections.push({
      code: "overview",
      name: "Tổng quan",
      parent_code: null,
      hidden: false,
      fields: [
        {
          value: {
            kind: "ref",
            targets: [{ id: target, title: at(target).title }],
          },
        },
      ],
    });
  };
  const father = (id) =>
    wiki.get(id).sections[0].fields[0].value.targets.map((t) => t.id);
  const listed = () =>
    wiki
      .list({ scope_id: "story" })
      .items.map(({ id }) => id)
      .sort();
  return { state, wiki, send, create, point, father, listed };
}

const copy = (send, profile_id, more = {}) =>
  send("wikiProfileCopy", { profile_id, story_id: "story", ...more });

test("a_story_takes_over_a_shared_profile_and_gives_it_back", async () => {
  const { state, wiki, send, create, point, father, listed } = await start();
  const shared = await create(library, "Ông Sáu");
  const own = await create("story", "Hạnh");
  await send("wikiProfileShare", { profile_id: shared, story_id: "story" });
  point(own, shared);
  state.wikiUses = { counts: { [shared]: { text_places: 42 } } };
  const uses = { text_links: 42, attribute_refs: 1, skill_nodes: 0 };
  const ask = { profile_id: shared, story_id: "story" };
  assert.deepEqual(await send("wikiProfileTakeOverPreview", ask), uses);
  assert.equal(
    await codeOf(
      send("wikiProfileTakeOverPreview", {
        profile_id: own,
        story_id: "other",
      }),
    ),
    "input.invalid",
  );

  const plain = await copy(send, shared);
  assert.equal(plain.moved, null);
  assert.equal(
    await codeOf(
      send("wikiProfileTakeOverUndo", { copy_op_id: plain.profile_id }),
    ),
    "conflict.state",
  );
  await send("wikiProfileArchive", { profile_id: plain.profile_id });

  const op_id = randomUUID();
  const taken = await copy(send, shared, { op_id, take_over: true });
  assert.deepEqual([taken.profile_id, taken.moved], [op_id, uses]);
  assert.deepEqual(father(own), [op_id]);
  assert.deepEqual(listed(), [own, op_id].sort());
  assert.deepEqual(wiki.get(shared).used_in, []);

  const undo = { op_id: randomUUID(), copy_op_id: op_id };
  for (let n = 0; n < 2; n += 1)
    assert.deepEqual(await send("wikiProfileTakeOverUndo", undo), {});
  assert.deepEqual(father(own), [shared]);
  assert.deepEqual(listed(), [own, shared].sort());
  assert.deepEqual(await send("wikiProfileTakeOverPreview", ask), uses);
  assert.equal(wiki.get(op_id).archived, true);
});

test("a_copy_in_use_or_without_a_shared_profile_is_not_given_back", async () => {
  const { state, send, create } = await start();
  const shared = await create(library, "Ông Sáu");
  const { profile_id } = await copy(send, shared, { take_over: true });
  const undo = () =>
    codeOf(send("wikiProfileTakeOverUndo", { copy_op_id: profile_id }));
  state.wikiUses = { counts: { [profile_id]: { facts: 1 } } };
  assert.equal(await undo(), "conflict.state");
  // Truyện chưa từng dùng bản chung nên không có chỗ để trả về.
  state.wikiUses = { counts: { [profile_id]: { text_places: 1 } } };
  assert.equal(await undo(), "conflict.state");
  state.wikiUses = { counts: {} };
  await send("wikiProfileArchive", { profile_id: shared });
  assert.equal(await undo(), "conflict.state");
  await send("wikiProfileRestore", { profile_id: shared });
  assert.equal(await undo(), undefined);
  assert.deepEqual(state.wikiShares, []);
});

test("a_copied_field_points_to_the_only_copy_in_the_story", async () => {
  const { send, create, point, father } = await start();
  const sau = await create(library, "Ông Sáu");
  const hanh = await create(library, "Hạnh");
  point(hanh, sau);
  const none = await copy(send, hanh);
  assert.deepEqual(none.omitted_refs, [{ id: sau, title: "Ông Sáu" }]);
  const first = await copy(send, sau, { take_over: true });
  const one = await copy(send, hanh);
  assert.deepEqual(father(one.profile_id), [first.profile_id]);
  await copy(send, sau);
  const two = await copy(send, hanh);
  assert.deepEqual(two.omitted_refs, [{ id: sau, title: "Ông Sáu" }]);
});

// Như lõi: kỹ năng cũng là chỗ nối, kể cả khi bài và trường không nhắc tới hồ sơ (phiếu P-U14).
test("skills_move_with_the_copy_and_come_back", async () => {
  const { state, send, create } = await start();
  const shared = await create(library, "Ông Sáu");
  state.wikiUses = { counts: {}, skill_nodes: { [shared]: 3 } };
  const uses = { text_links: 0, attribute_refs: 0, skill_nodes: 3 };
  const ask = { profile_id: shared, story_id: "story" };
  assert.deepEqual(await send("wikiProfileTakeOverPreview", ask), uses);
  const { profile_id, moved } = await copy(send, shared, { take_over: true });
  assert.deepEqual(moved, uses);
  assert.deepEqual(state.wikiUses.skill_nodes, {
    [shared]: 0,
    [profile_id]: 3,
  });
  await send("wikiProfileTakeOverUndo", { copy_op_id: profile_id });
  assert.deepEqual(await send("wikiProfileTakeOverPreview", ask), uses);
});

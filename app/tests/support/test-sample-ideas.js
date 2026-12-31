import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

// Cầu mẫu lọc ý theo đích như lõi (phiếu P-A88).

const root = fileURLToPath(new URL("../..", import.meta.url));
let sampleCommands;

before(async () => {
  const server = await createServer({
    root,
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
  });
  try {
    ({ sampleCommands } = await server.ssrLoadModule(
      "/src/lib/bridge/sample-commands.ts",
    ));
  } finally {
    await server.close();
  }
});

async function emptyStory() {
  const values = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => values.get(key) ?? null,
      setItem: (key, value) => values.set(key, value),
    },
    { empty: true, failLibraryWith: null },
  );
  const { story_id } = await commands.libStoryCreate({ op_id: "story" });
  return { commands, story_id };
}

async function linkedIdeas() {
  const { commands, story_id } = await emptyStory();
  const { context_id } = await commands.libStoryGet({ story_id });
  const chapters = [];
  for (const op_id of ["fifth", "twelfth"]) {
    const { chapter_id } = await commands.libChapterCreate({
      story_id,
      op_id,
      volume_id: null,
      context_id,
    });
    await commands.libChapterUpdate({
      op_id: `${op_id}-title`,
      story_id,
      chapter_id,
      title: op_id,
    });
    chapters.push(chapter_id);
  }
  const [fifth, twelfth] = chapters;
  assert.notEqual(fifth, twelfth);
  for (const id of ["moved", "used", "detached", "free"]) {
    await commands.ideaCreate({
      op_id: id,
      scope_id: story_id,
      title: null,
      body: `Mái chèo ${id}`,
    });
    const { tag } = await commands.ideaTagCreate({
      op_id: `tag-${id}`,
      scope_id: story_id,
      name: id,
    });
    await commands.ideaTagLink({
      op_id: `link-${id}`,
      idea_id: id,
      tag_id: tag.id,
      linked: true,
    });
  }
  for (const [idea_id, target_id, use_code] of [
    ["moved", fifth, "used"],
    ["moved", twelfth, "reference"],
    ["used", twelfth, "used"],
    ["detached", twelfth, "used"],
  ]) {
    const { use_id } = await commands.ideaUseAttach({
      op_id: `${idea_id}-${target_id}`,
      idea_id,
      target_id,
    });
    await commands.ideaUseSet({ op_id: `set-${use_id}`, use_id, use_code });
    if (idea_id === "detached")
      await commands.ideaUseDetach({ op_id: "detach", use_id });
  }
  const list = (filters) =>
    commands.ideaList({ archived: false, limit: 24, ...filters });
  return { list, story_id, twelfth };
}

const ids = ({ items }) => items.map(({ id }) => id).sort();

test("P-A88: the sample bridge filters ideas by the linked target", async () => {
  const { list, twelfth } = await linkedIdeas();
  for (const [filters, expected] of [
    [{}, ["moved", "used"]],
    [{ use_code: "used" }, ["used"]],
    [{ use_code: "reference" }, ["moved"]],
    [{ use_code: "none" }, []],
    [{ text: "mai cheo", use_code: "used" }, ["used"]],
    [{ tag_name: "free" }, []],
  ]) {
    const page = await list({ target_id: twelfth, ...filters });
    assert.deepEqual(ids(page), expected, JSON.stringify(filters));
    assert.equal(page.total, expected.length);
  }
  const page = await list({ target_id: twelfth });
  assert.deepEqual([...page.tag_names].sort(), ["moved", "used"]);
  const moved = page.items.find(({ id }) => id === "moved");
  assert.deepEqual(moved.use_summary, { reference: 1, planned: 0, used: 1 });
  assert.deepEqual(ids(await list({ target_id: "missing" })), []);
});

test("P-A88: the sample bridge keeps the full list without a target", async () => {
  // Hồi quy, xanh trên mã cũ.
  const { list } = await linkedIdeas();
  assert.equal((await list({})).total, 4);
  assert.deepEqual(ids(await list({ use_code: "none" })), ["detached", "free"]);
});

test("P-G02: the sample bridge finds ideas like the core", async () => {
  // Cùng tệp ca với `sample_bridge_cases_hold_on_a_real_vault` ở lõi.
  const { ideas, cases } = JSON.parse(
    await readFile(new URL("idea-search-cases.json", import.meta.url), "utf8"),
  );
  const { commands, story_id } = await emptyStory();
  for (const { key, title, body, tags } of ideas) {
    await commands.ideaCreate({ op_id: key, scope_id: story_id, title, body });
    for (const name of tags) {
      const { tag } = await commands.ideaTagCreate({
        op_id: `${key}-${name}`,
        scope_id: story_id,
        name,
      });
      await commands.ideaTagLink({
        op_id: `link-${key}-${name}`,
        idea_id: key,
        tag_id: tag.id,
        linked: true,
      });
    }
  }
  for (const { text, expected } of cases) {
    const page = await commands.ideaList({ archived: false, limit: 24, text });
    assert.deepEqual(ids(page), [...expected].sort(), text);
    assert.equal(page.index_updating, false);
  }
});

test("P-G02: «unused» looks only at the current place", async () => {
  const { list, story_id, twelfth } = await linkedIdeas();
  for (const [filters, expected] of [
    [{}, ["detached", "free"]],
    [{ scope_id: story_id }, ["detached", "free"]],
    [{ target_id: twelfth }, ["moved"]],
  ])
    assert.deepEqual(
      ids(await list({ use_code: "unused", ...filters })),
      expected,
      JSON.stringify(filters),
    );
});

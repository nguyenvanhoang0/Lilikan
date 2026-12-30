import assert from "node:assert/strict";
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

async function linkedIdeas() {
  const values = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => values.get(key) ?? null,
      setItem: (key, value) => values.set(key, value),
    },
    { empty: true, failLibraryWith: null },
  );
  const { story_id } = await commands.libStoryCreate({ op_id: "story" });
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
  return { list, twelfth };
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

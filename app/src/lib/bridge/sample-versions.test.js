// Cầu mẫu của các lệnh phiên bản cho cùng danh sách và cùng mã lỗi như lõi (phiếu P-F46): cùng tệp ca với bộ thử
// `version_commands_match_the_cases_shared_with_the_sample` của lõi.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const cases = JSON.parse(
  await readFile(
    new URL(
      "../../../../docs/phat-trien/hop-dong/mau-ke/version_commands.json",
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
    cacheDir: "node_modules/.cache/vite-sample-versions-test",
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

test("the sample version commands answer like the core", async () => {
  const items = new Map();
  const storage = {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => items.set(key, value),
    removeItem: (key) => items.delete(key),
  };
  const commands = sampleCommands(storage, {
    empty: true,
    failLibraryWith: null,
  });
  const op_id = () => crypto.randomUUID();
  const { story_id } = await commands.libStoryCreate({ op_id: op_id() });
  const { context_id } = await commands.libStoryGet({ story_id });
  const { doc_id } = await commands.libChapterCreate({
    op_id: op_id(),
    story_id,
    volume_id: null,
    title: null,
  });
  const target = { context_id, doc_id };
  const { working_revision_id } = await commands.verList(target);
  const { revision_id: start } = await commands.edDocSave({
    op_id: op_id(),
    ...target,
    pane_id: "main",
    expected_rev: working_revision_id,
    save_kind: "auto",
    content: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          attrs: { id: op_id() },
          content: [{ type: "text", text: "Gió" }],
        },
      ],
    },
  });

  for (const [index, step] of cases.steps.entries()) {
    const list = await commands.verList(target);
    const version = (no) =>
      list.versions.find(({ version_no }) => version_no === no);
    const head = { op_id: op_id(), ...target };
    const expected_rev =
      step.rev === "start" ? start : list.working_revision_id;
    const version_id = version(step.version)?.version_id ?? null;
    const send = {
      create: () =>
        commands.verCreate({
          ...head,
          expected_rev,
          source_revision_id: null,
          label: null,
        }),
      undo_create: () =>
        commands.verCreateUndo({
          ...head,
          version_id,
          return_revision_id: version(step.back).tip_revision_id,
        }),
      set_main: () =>
        commands.verSetMain({ ...head, expected_rev, version_id }),
      set_working: () =>
        commands.verSetWorking({ ...head, expected_rev, version_id }),
    }[step.run];
    const error = await send().then(
      () => undefined,
      ({ code }) => code,
    );
    assert.equal(error, step.error, `step ${index}`);

    const now = await commands.verList(target);
    const noOf = (id) =>
      now.versions.find((item) => item.version_id === id)?.version_no;
    const working = now.revisions.find(
      (item) => item.revision_id === now.working_revision_id,
    );
    const { run, version: _, rev, back, error: __, ...expected } = step;
    assert.deepEqual(
      {
        versions: now.versions.map(({ version_no }) => version_no),
        main: noOf(now.main_version_id),
        main_auto: now.main_auto,
        working: noOf(working?.version_id),
        next: now.next_version_no,
      },
      expected,
      `step ${index}: ${[run, rev, back].join(" ")}`,
    );
  }
});

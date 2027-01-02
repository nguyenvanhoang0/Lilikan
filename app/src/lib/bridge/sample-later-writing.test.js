// Cầu mẫu của lượt phục hồi lấy kèm gói Truyện mới hơn (phiếu P-G72): cùng tệp mẫu với bộ thử
// `the_sample_bridge_reports_later_writing_alike` của adapter.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const expected = JSON.parse(
  await readFile(
    new URL(
      "../../../../docs/phat-trien/hop-dong/mau-kho/later_writing.json",
      import.meta.url,
    ),
    "utf8",
  ),
);
const STORIES = ["Mùa gió chướng", "Bến cũ"].map((title, index) => ({
  id: `story-${index + 1}`,
  title,
}));
let server;
let sampleBackup;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ sampleBackup } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-backup.ts",
  ));
});

after(() => server.close());

const op_id = () => crypto.randomUUID();
const LIBRARY = { scope: { kind: "library" } };

function sample(options) {
  const items = new Map();
  const storage = {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => items.set(key, value),
  };
  return sampleBackup(storage, options, () => STORIES);
}

const bridge = (options) => sample(options).commands;

async function finished(commands, job_id) {
  for (;;) {
    const status = await commands.vaultJobStatus({ job_id });
    if (status.phase === "done" || status.phase === "failed") return status;
    await new Promise((resolve) => setTimeout(resolve, 20));
  }
}

async function restored(commands, generation, include_later) {
  const { job_id } = await commands.vaultBackupRestore({
    op_id: op_id(),
    package_directory: generation.directory,
    vault_folder: null,
    include_later,
  });
  const { later } = (await finished(commands, job_id)).receipt;
  const named = ({ scope, ...rest }) => ({ scope: scope.kind, ...rest });
  return {
    merged: later.merged.map((part) => {
      const { created_utc_ms, ...rest } = named(part);
      assert.equal(typeof created_utc_ms, "number");
      return rest;
    }),
    skipped: later.skipped.map(named),
  };
}

test("the sample bridge reports later writing like the core", async () => {
  const commands = bridge({ later: "taken" });
  const { generations } = await commands.vaultBackupList(LIBRARY);
  const { latest_utc_ms, ...counts } = generations[0].later;
  assert.deepEqual(counts, expected.later);
  assert.ok(latest_utc_ms > generations[0].published_utc_ms);
  assert.deepEqual(
    await restored(commands, generations[0], true),
    expected.taken,
  );
  assert.deepEqual(
    await restored(commands, generations[0], false),
    expected.left_out,
  );

  const damaged = bridge({ later: "damaged" });
  const list = await damaged.vaultBackupList(LIBRARY);
  assert.deepEqual(
    await restored(damaged, list.generations[0], true),
    expected.damaged,
  );
});

// Ca 10 với P-G11: thay kho hỏng tại chỗ cũng trả phần viết sau, như ca `a_damaged_vault_gets_the_evening_in_place`.
test("a damaged vault restored in place reports later writing too", async () => {
  const { commands, check, folder } = sample({
    later: "taken",
    workspace: "damaged",
  });
  const { backup } = check(null);
  const { job_id } = await commands.vaultBackupRestore({
    op_id: op_id(),
    package_directory: backup.generations[0].directory,
    vault_folder: folder(),
    include_later: true,
  });
  assert.equal(backup.generations[0].later.stories, 2);
  const { receipt } = await finished(commands, job_id);
  assert.equal(receipt.replaced, true);
  assert.equal(receipt.later.merged.length, 2);
});

// Ca 4, 6: sao lưu Truyện rồi cả kho thì chỉ bản cả kho cũ có phần viết sau.
test("a library backup covers every story backup taken before it", async () => {
  const commands = bridge({});
  const backUp = async (scope) => {
    const { job_id } = await commands.vaultBackupNow({
      scope,
      op_id: op_id(),
    });
    assert.equal((await finished(commands, job_id)).phase, "done");
  };
  const later = async () =>
    (await commands.vaultBackupList(LIBRARY)).generations
      .slice(0, 2)
      .map((generation) => generation.later?.stories);
  assert.deepEqual(await later(), [undefined, 1]);
  await backUp({ kind: "story", id: STORIES[1].id });
  await backUp({ kind: "story", id: STORIES[1].id });
  assert.deepEqual(await later(), [1, 2]);
  await backUp({ kind: "library" });
  assert.deepEqual(await later(), [undefined, 1]);
});

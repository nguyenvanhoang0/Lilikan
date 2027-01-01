// Cầu mẫu của lượt phục hồi kho hỏng trả cùng hình dạng và mã lỗi với lõi (phiếu P-G11): cùng tệp mẫu với bộ thử
// `the_sample_bridge_follows_the_same_sequence` của adapter.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const expected = JSON.parse(
  await readFile(
    new URL(
      "../../../../docs/phat-trien/hop-dong/mau-kho/damaged_vault.json",
      import.meta.url,
    ),
    "utf8",
  ),
);
const VAULT = "D:\\Viết\\Kho Lilikan";
let server;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

test("the sample bridge restores a damaged vault like the core", async () => {
  const items = new Map();
  const storage = {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => items.set(key, value),
    removeItem: (key) => items.delete(key),
  };
  const commands = sampleCommands(storage, {
    empty: true,
    failLibraryWith: null,
    backup: { workspace: "damaged" },
  });
  const op_id = () => crypto.randomUUID();
  const open = () =>
    commands.vaultOpen({ op_id: op_id(), vault_folder: VAULT });
  const check = () =>
    commands.vaultWorkspaceCheck({ vault_folder: VAULT, backup_folder: null });

  await assert.rejects(open, { code: expected.open_damaged });
  const found = await check();
  assert.deepEqual(Object.keys(found).sort(), expected.check);
  assert.deepEqual(Object.keys(found.backup).sort(), expected.check_backup);

  const restore = async () => {
    const { job_id } = await commands.backup.commands.vaultBackupRestore({
      op_id: op_id(),
      package_directory: found.backup.generations[0].directory,
      vault_folder: found.vault_folder,
    });
    for (;;) {
      const status = await commands.backup.commands.vaultJobStatus({ job_id });
      if (status.phase === "done" || status.phase === "failed") return status;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
  };
  const { receipt } = await restore();
  assert.equal(receipt.vault_folder, VAULT);
  for (const [key, value] of Object.entries(expected.receipt))
    assert.equal(receipt[key], value, key);
  await open();
  assert.deepEqual(await check(), expected.check_after);
  const { error } = await restore();
  assert.deepEqual(
    {
      code: error.code,
      field: error.fields[0].field,
      reason_key: error.fields[0].reason_key,
    },
    expected.restore_sound,
  );
});

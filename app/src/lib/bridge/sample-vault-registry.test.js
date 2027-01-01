// Sổ kho của cầu mẫu khớp lõi thật (phiếu P-F88, ca 24). Tệp mẫu do lõi trả, `src-tauri/src/tests/side_vault.rs`
// đối chiếu mỗi lượt chạy.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const core = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-f88/vault-registry.json",
      import.meta.url,
    ),
    "utf8",
  ),
);
const MAIN = "D:\\Viết\\Kho Lilikan";
const COPY = "D:\\Viết\\Kho bản sao";

let server;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-sample-vault-registry-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

let ops = 0;
const op = () => `00000000-0000-4000-9000-${String(++ops).padStart(12, "0")}`;

// Như `stable_registry` bên lõi.
function stable(value) {
  if (Array.isArray(value)) return value.map(stable);
  if (typeof value === "number") return 0;
  if (value === MAIN) return "main";
  if (value === COPY) return "copy";
  if (typeof value === "string" && /^[\da-f]{8}-/.test(value)) return "id";
  if (value === null || typeof value !== "object") return value;
  return Object.fromEntries(
    Object.entries(value).map(([key, item]) => [key, stable(item)]),
  );
}

test("the sample registry goes through the same states as the core", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const saved = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => saved.get(key) ?? null,
      setItem: (key, value) => saved.set(key, value),
    },
    { empty: true, failLibraryWith: null },
  );
  const registry = async () =>
    stable((await commands.vaultRegistryList({})).vaults);
  const open = (vault_folder) =>
    commands.vaultOpen({ op_id: op(), vault_folder });
  await open(null);

  const backup = commands.backup.commands;
  const { generations } = await backup.vaultBackupList({
    scope: { kind: "library" },
    destination: null,
  });
  const restore = op();
  await backup.vaultBackupRestore({
    op_id: restore,
    package_directory: generations[0].directory,
    vault_folder: COPY,
  });
  t.mock.timers.tick(60_000);
  const { phase } = await backup.vaultJobStatus({ job_id: restore });
  assert.equal(phase, "done");
  const restored = await registry();

  await open(COPY);
  const { library_context_id: context_id } = await commands.libShelfList({
    offset: 0,
    limit: 1,
    title_filter: null,
    sort: null,
  });
  const { doc_id } = await commands.edDocCreate({
    op_id: op(),
    context_id,
    title: "",
    doc_kind: "prose",
    language_tag: "",
  });
  const opened = await commands.edDocOpen({
    op_id: op(),
    context_id,
    doc_id,
    pane_id: "main",
    mode: "edit",
  });
  await commands.edDocSave({
    op_id: op(),
    context_id,
    doc_id,
    pane_id: "main",
    expected_rev: opened.revision_id,
    save_kind: "auto",
    content: {
      type: "doc",
      content: [
        {
          type: "paragraph",
          attrs: { id: "p-1" },
          content: [{ type: "text", text: "Gió đổi chiều." }],
        },
      ],
    },
  });
  const written = await registry();

  await open(MAIN);
  const returned = await registry();
  assert.deepEqual({ restored, written, returned }, core);
});

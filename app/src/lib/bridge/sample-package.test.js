// Lệnh xuất gói Truyện của cầu mẫu khớp lõi thật (phiếu P-A90). `src-tauri/src/tests/package_export.rs` chạy cùng tệp mẫu
// trên kho thật; `$…` là giá trị chỉ biết lúc chạy.
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const steps = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-a90/package-export.json",
      import.meta.url,
    ),
    "utf8",
  ),
);
const NAMES = {
  vault_package_export: "vaultPackageExport",
  vault_job_status: "vaultJobStatus",
  vault_job_folder_show: "vaultJobFolderShow",
};

let server;
let sampleCommands;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-sample-package-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
});

after(() => server.close());

async function finished(commands, req) {
  for (;;) {
    const status = await commands.vaultJobStatus(req);
    if (!["queued", "running"].includes(status.phase)) return status;
  }
}

test("the sample bridge answers like the core", async () => {
  const story = {
    story_id: "story",
    title: "Mùa gió chướng",
    description: null,
    cover_asset_id: null,
    created_utc_ms: 0,
    updated_utc_ms: 0,
  };
  const saved = JSON.stringify({
    stories: [{ story, context_id: "context", volumes: [], genre: null }],
    chapters: [],
    docs: {},
    ops: {},
    diagnostics: [],
    doc_points: {},
    space_point: null,
  });
  // Hộp lưu trả Hủy, như bộ thử của lõi.
  const commands = sampleCommands(
    { getItem: () => saved, setItem: () => undefined },
    { empty: true, failLibraryWith: null, backup: { picker: "cancel" } },
  );
  const known = { $story: story.story_id, $path: "D:\\Gói\\goi.lilikan" };
  const fill = (value, answer) => {
    if (Array.isArray(value)) return value.map((item) => fill(item, answer));
    if (value !== null && typeof value === "object")
      return Object.fromEntries(
        Object.entries(value).map(([key, item]) => [key, fill(item, answer)]),
      );
    if (value === "$size") {
      assert.ok(answer.receipt.size_bytes > 0);
      return answer.receipt.size_bytes;
    }
    if (typeof value !== "string" || !value.startsWith("$")) return value;
    return (known[value] ??= randomUUID());
  };
  for (const step of steps) {
    const req = fill(step.req);
    const answer =
      step.command === "vault_job_status"
        ? await finished(commands, req)
        : await commands[NAMES[step.command]](req).catch(({ code }) => ({
            code,
          }));
    if (answer.error) delete answer.error.detail;
    assert.deepEqual(answer, fill(step.answer, answer), JSON.stringify(step));
  }
});

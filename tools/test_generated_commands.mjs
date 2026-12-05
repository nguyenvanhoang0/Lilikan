// Chạy bằng Node 22.13+: node --experimental-vm-modules --test tools/test_generated_commands.mjs.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { stripTypeScriptTypes } from "node:module";
import { createContext, SourceTextModule, SyntheticModule } from "node:vm";

const ROOT = new URL("../app/src/lib/", import.meta.url);

async function loadCommands(invoke) {
  const context = createContext({ Error });
  const read = (path) => stripTypeScriptTypes(readFileSync(new URL(path, ROOT), "utf8"));
  const commands = new SourceTextModule(read("bridge/gen/commands.ts"), { context });
  const codes = new SourceTextModule(read("types/gen/codes.ts"), { context });
  const tauri = new SyntheticModule(["invoke"], function () {
    this.setExport("invoke", invoke);
  }, { context });

  await commands.link((specifier) => {
    if (specifier === "@tauri-apps/api/core") return tauri;
    assert.equal(specifier, "../../types/gen/codes");
    return codes;
  });
  await commands.evaluate();
  return commands.namespace;
}

test("passes the wire command name and request to invoke", async () => {
  const req = {};
  const result = {};
  const { vaultStatus } = await loadCommands(async (command, args) => {
    assert.equal(command, "vault_status");
    assert.equal(args.req, req);
    return result;
  });
  assert.equal(await vaultStatus(req), result);
});

test("preserves valid Rust errors, including field details", async () => {
  for (const error of [
    { code: "vault.not_found", retry: false, detail: null, fields: null },
    { code: "db.busy", retry: true, detail: null, fields: null },
    {
      code: "input.invalid",
      retry: false,
      detail: "invalid input",
      fields: [{ field: "path", reason_key: "required" }],
    },
  ]) {
    const { vaultStatus } = await loadCommands(async () => { throw error; });
    await assert.rejects(vaultStatus({}), (value) => value === error);
  }
});

test("normalizes strings, Error objects and malformed AppError records", async () => {
  const validShape = { code: "vault.not_found", retry: false, detail: null, fields: null };
  const cases = [
    [new Error("IPC disconnected"), "IPC disconnected"],
    ["IPC disconnected", "IPC disconnected"],
    [{ code: "vault.not_found", retry: false }, null],
    [{ ...validShape, code: "transport.invalid" }, null],
    [{ ...validShape, code: "toString" }, null],
    [{ ...validShape, detail: 123 }, null],
    [{ ...validShape, fields: [{ field: "path", reason_key: 123 }] }, null],
  ];

  for (const [rejection, detail] of cases) {
    const { vaultStatus } = await loadCommands(async () => { throw rejection; });
    await assert.rejects(vaultStatus({}), (error) => {
      assert.equal(error.code, "internal.bug");
      assert.equal(error.retry, false);
      assert.equal(error.detail, detail);
      assert.equal(error.fields, null);
      return true;
    });
  }
});

// Nghiệm thu P-C01: theo MHT-03, cả hai chiều lệch cờ thử lại đều là lỗi lõi.
for (const [code, retry] of [["vault.not_found", true], ["db.busy", false]]) {
  test(`rejects ${code} with retry=${retry} against the catalog`, async () => {
    const rejection = { code, retry, detail: null, fields: null };
    const { vaultStatus } = await loadCommands(async () => { throw rejection; });
    await assert.rejects(vaultStatus({}), (error) => {
      assert.equal(error.code, "internal.bug");
      assert.equal(error.retry, false);
      assert.equal(error.detail, null);
      assert.equal(error.fields, null);
      return true;
    });
  });
}

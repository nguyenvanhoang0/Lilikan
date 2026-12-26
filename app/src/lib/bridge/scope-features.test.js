import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let createScopeFeatures;

function scopeRes(features) {
  return {
    modules: {},
    features: Object.fromEntries(
      Object.entries(features).map(([key, value]) => [
        key,
        { value, source: { kind: "catalog" } },
      ]),
    ),
    settings: {},
    rules: {},
    missing_dependencies: {},
  };
}

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ createScopeFeatures } = await server.ssrLoadModule(
    "/src/lib/bridge/scope-features.ts",
  ));
});

after(() => server.close());

test("reads single and multiple features and caches per scope", async () => {
  const calls = [];
  const storyA = { kind: "story", id: "story-a" };
  const storyB = { kind: "story", id: "story-b" };
  const reader = createScopeFeatures({
    vaultFolder: () => "D:\\vault-1",
    cfgScopeGet: async ({ target }) => {
      calls.push(target);
      return scopeRes(
        target.id === "story-a"
          ? { "idea.quick": false, "wiki.prof": true }
          : { "idea.quick": true, "wiki.prof": false },
      );
    },
  });

  assert.equal(await reader.isEnabled(storyA, "idea.quick"), false);
  assert.deepEqual(await reader.read(storyA, ["idea.quick", "wiki.prof"]), {
    "idea.quick": false,
    "wiki.prof": true,
  });
  assert.equal(await reader.isEnabled(storyB, "idea.quick"), true);
  assert.deepEqual(calls, [storyA, storyB]);
});

test("deduplicates concurrent requests for the same scope", async () => {
  const pending = deferred();
  let calls = 0;
  const storyA = { kind: "story", id: "story-a" };
  const reader = createScopeFeatures({
    vaultFolder: () => "D:\\vault-1",
    cfgScopeGet: () => {
      calls += 1;
      return pending.promise;
    },
  });

  const first = reader.isEnabled(storyA, "idea.quick");
  const second = reader.read(storyA, ["idea.quick", "wiki.prof"]);
  assert.equal(calls, 1);

  pending.resolve(scopeRes({ "idea.quick": false, "wiki.prof": true }));
  assert.equal(await first, false);
  assert.deepEqual(await second, { "idea.quick": false, "wiki.prof": true });
  assert.equal(calls, 1);
});

test("propagates errors without caching and refuses unknown feature keys", async () => {
  let calls = 0;
  const storyA = { kind: "story", id: "story-a" };
  const readError = {
    code: "db.busy",
    retry: true,
    detail: "busy",
    fields: null,
  };
  const reader = createScopeFeatures({
    vaultFolder: () => "D:\\vault-1",
    cfgScopeGet: async () => {
      calls += 1;
      if (calls === 1) throw readError;
      return scopeRes({ "idea.quick": true });
    },
  });

  await assert.rejects(
    () => reader.isEnabled(storyA, "idea.quick"),
    (error) => error === readError,
  );
  assert.equal(calls, 1);

  assert.equal(await reader.isEnabled(storyA, "idea.quick"), true);
  assert.equal(calls, 2);

  await assert.rejects(
    () => reader.isEnabled(storyA, "missing.feature"),
    /missing\.feature/,
  );
});

test("clears cache when vault changes or invalidate is called, ignoring stale responses", async () => {
  let vault = "D:\\writable";
  let calls = 0;
  const storyA = { kind: "story", id: "story-a" };
  const storyB = { kind: "story", id: "story-b" };
  const stale = deferred();
  const reader = createScopeFeatures({
    vaultFolder: () => vault,
    cfgScopeGet: async ({ target }) => {
      calls += 1;
      if (calls === 3) return stale.promise;
      if (target.id === "story-b") return scopeRes({ "idea.quick": true });
      return scopeRes({ "idea.quick": vault === "D:\\writable" });
    },
  });

  assert.equal(await reader.isEnabled(storyA, "idea.quick"), true);
  assert.equal(await reader.isEnabled(storyB, "idea.quick"), true);
  assert.equal(calls, 2);

  // Báo module.off cho riêng Truyện A: Truyện B còn nhớ.
  reader.invalidate(storyA);
  const oldInflight = reader.isEnabled(storyA, "idea.quick");
  assert.equal(calls, 3);
  assert.equal(await reader.isEnabled(storyB, "idea.quick"), true);
  assert.equal(calls, 3);

  // Đổi sang kho chỉ đọc trước khi lượt cũ trả về: bỏ cache và không cho kết quả cũ ghi đè.
  vault = "D:\\read-only";
  assert.equal(await reader.isEnabled(storyA, "idea.quick"), false);
  assert.equal(calls, 4);

  stale.resolve(scopeRes({ "idea.quick": true }));
  await oldInflight;
  assert.equal(await reader.isEnabled(storyA, "idea.quick"), false);
  assert.equal(calls, 4);

  // Mở lại cùng đường dẫn kho: invalidate() xóa toàn bộ.
  reader.invalidate();
  assert.equal(await reader.isEnabled(storyB, "idea.quick"), true);
  assert.equal(calls, 5);
});

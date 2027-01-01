// Tìm hồ sơ trên cầu mẫu khớp lõi trên cùng bộ ca (phiếu P-K19; lõi đọc ở `m02_wiki/tests/profile_search.rs`).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { profiles, cases } = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-k19/profile-search.json",
      import.meta.url,
    ),
    "utf8",
  ),
);

let server;
let searchProfiles;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-wiki-search-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ searchProfiles } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-wiki-search.ts",
  ));
});

after(() => server.close());

const stored = profiles.map(({ title, aliases, summary, field, hidden }) => ({
  id: title,
  title,
  summary,
  other_names: aliases.map((text) => ({ text, merged: false })),
  sections: field
    ? [
        {
          code: "abilities",
          parent_code: null,
          hidden,
          fields: [
            {
              name: "Dấu vết",
              hidden: false,
              value: { kind: "text", text: field },
            },
          ],
        },
      ]
    : [],
}));

test("the sample bridge finds what the core finds", () => {
  for (const { text, matches } of cases) {
    const result = searchProfiles(stored, { text }, () => undefined);
    assert.deepEqual(
      result,
      {
        matches: matches.map(({ title, ...match }) => ({
          profile_id: title,
          ...match,
        })),
        total: matches.length,
        index_updating: false,
      },
      text,
    );
  }
});

// Cầu mẫu tìm hồ sơ khớp lõi trên cùng bộ ca (phiếu P-K19; lõi đọc ở `m02_wiki/tests/search.rs`).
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

const section = (code, rest) => ({
  code,
  name: code,
  parent_code: null,
  hidden: false,
  fields: [],
  ...rest,
});

const stored = profiles.map(({ key, title, aliases, summary, fields }) => ({
  id: key,
  title,
  summary,
  type_codes: ["character"],
  other_names: aliases.map((text) => ({ text, merged: false })),
  sections: fields.map((field) =>
    section(field.section, {
      hidden: field.hidden,
      fields: [
        {
          name: field.name,
          code: field.name,
          hidden: false,
          value: { kind: "text", text: field.text },
        },
      ],
    }),
  ),
}));

const find = (text, rest = {}, all = stored, bodyText = () => []) =>
  searchProfiles(all, { text, ...rest }, bodyText);

test("shared_cases_match_the_sample_bridge", () => {
  assert.ok(cases.length >= 10);
  for (const { text, expected } of cases) {
    const found = find(text).items.map(
      ({ profile_id, place, hidden, excerpt, match_utf16 }) => ({
        key: profile_id,
        place,
        hidden,
        excerpt,
        match: excerpt.slice(...match_utf16),
      }),
    );
    assert.deepEqual(found, expected, text);
  }
});

test("bodies, types and the limit follow the core", () => {
  const withBody = [
    {
      ...stored[2],
      sections: [section("Ngoại hình", { body: { doc_id: "d" } })],
    },
  ];
  const bodyText = ({ doc_id }) =>
    doc_id === "d" ? ["Tóc dài. Răng khểnh."] : [];
  const [item] = find("khểnh", {}, withBody, bodyText).items;
  assert.deepEqual(item.place, { kind: "body", section: "Ngoại hình" });
  assert.equal(item.excerpt, "Răng khểnh.");

  const page = find("bảy", { limit: 1 });
  assert.deepEqual([page.items.length, page.total], [1, 3]);
  assert.equal(find("bảy", { types: ["place"] }).total, 0);
});

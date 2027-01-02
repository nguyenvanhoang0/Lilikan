// Mục, trường gợi ý và tóm tắt của cầu mẫu khớp danh mục và lõi (phiếu P-F77, ca 8d).
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

// Git trên Windows trả tệp xuống dòng bằng CRLF.
const readText = (path) =>
  readFileSync(new URL(`../../../../${path}`, import.meta.url), "utf8").replace(
    /\r\n/g,
    "\n",
  );

// Một bảng của danh mục: mã → các giá trị trong ngoặc nhọn.
function catalog(table) {
  const text = readText("docs/phat-trien/sqlite/danh_muc_ma.toml");
  const [, body] = text.split(`\n[${table}]\n`);
  const rows = body.split(/\n\[/, 1)[0].matchAll(/^(\w+) = \{(.*)\}$/gm);
  return [...rows].map(([, code, fields]) => ({
    code,
    name: /\bten = "([^"]*)"/.exec(fields)[1],
    section: /\bmuc = "([^"]*)"/.exec(fields)?.[1],
    applies: /\bap_dung = (\[[^\]]*\])/.exec(fields)?.[1],
    feature: /\bfeature = "([^"]*)"/.exec(fields)?.[1],
  }));
}

let server;
let fields;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    cacheDir: "node_modules/.cache/vite-sample-wiki-fields-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  fields = await server.ssrLoadModule("/src/lib/bridge/sample-wiki-fields.ts");
});

after(() => server.close());

const fail = (code) => {
  throw Object.assign(new Error(code), { code });
};

function start() {
  const profile = {
    id: "sau",
    scope_id: "story",
    type_codes: ["character"],
    summary: null,
    sections: [],
  };
  const commands = fields.sampleWikiFields({
    state: {},
    wikiOff: false,
    profiles: () => [profile],
    active: () => profile,
    read: async (run) => run(),
    write: async (_, run) => run(),
    fail,
  });
  return { profile, commands };
}

test("the sample sections are the catalog's for every label", () => {
  const sections = catalog("wiki_section").filter((row) => !row.feature);
  assert.equal(sections.length, 14);
  const types = new Set(
    sections.flatMap(({ applies }) => JSON.parse(applies)).sort(),
  );
  for (const type of types) {
    const expected = sections
      .filter(({ applies }) =>
        JSON.parse(applies).some((code) => code === "*" || code === type),
      )
      .map(({ code, name }) => ({ code, name }));
    assert.deepEqual(fields.suggestedSections([type]), expected, type);
  }
});

test("the sample field suggestions are rows of the catalog", async () => {
  const known = new Map(
    catalog("wiki_field_suggestion").map((row) => [row.code, row]),
  );
  const { suggestions } = await start().commands.wikiDefinitionList({
    scope_id: "story",
  });
  assert.equal(suggestions.length, 6);
  for (const { code, name, section_code } of suggestions)
    assert.deepEqual(
      { name, section_code },
      { name: known.get(code)?.name, section_code: known.get(code)?.section },
      code,
    );
});

// Lõi đọc cùng tệp ở `m02_wiki/tests/summary.rs`.
test("a summary is measured like the core measures it", async () => {
  const cases = JSON.parse(
    readText("app/tests/fixtures/p-f77/summary-lengths.json"),
  );
  for (const { name, unit, repeat, fits } of cases) {
    const { profile, commands } = start();
    const summary = unit.repeat(repeat);
    const sent = commands.wikiProfileSummarySet({
      op_id: randomUUID(),
      profile_id: "sau",
      summary,
      expected_summary: null,
    });
    if (fits) await sent;
    else await assert.rejects(sent, { code: "input.invalid" }, name);
    assert.equal(profile.summary, fits ? summary : null, name);
  }
});

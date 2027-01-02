// «Lấy từ Truyện khác…» trên cầu mẫu (phiếu P-G91). Tệp mẫu do lõi trả,
// `src-tauri/src/tests/translation/term_copy.rs` đối chiếu mỗi lượt chạy.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const core = JSON.parse(
  readFileSync(
    new URL("../../../tests/fixtures/p-g91/term-copy.json", import.meta.url),
    "utf8",
  ),
);
const SOURCE = "10000000-0000-4000-8000-000000000001";
const TARGET = "10000000-0000-4000-8000-000000000002";
const PAIR = { source_lang: "vi", target_lang: "en" };
const op = () => crypto.randomUUID();

let server;
let sampleCommands;
let watchStoryTerms;
let copyRows;
let namesText;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true, ws: false, watch: null },
    cacheDir: "node_modules/.cache/vite-term-copy-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
  ({ watchStoryTerms } = await server.ssrLoadModule(
    "/src/lib/bridge/story-terms.ts",
  ));
  ({ copyRows } = await server.ssrLoadModule(
    "/src/lib/features/translation-terms/copy-terms.ts",
  ));
  ({ namesText } = await server.ssrLoadModule(
    "/src/lib/features/translation-terms/labels.ts",
  ));
});

after(() => server.close());

function sample() {
  const sides = [
    [SOURCE, core.source],
    [TARGET, core.target],
  ];
  const profiles = sides.flatMap(([story_id, side], at) =>
    side.profiles.map((title, no) => ({
      id: `profile-${at}-${no}`,
      story_id,
      title,
      type: "character",
      translated: {},
    })),
  );
  const terms = sides.flatMap(([story_id, side], at) =>
    side.terms.map(([source_text, target_text, status, note, title], no) => ({
      term_id: `term-${at}-${no}`,
      story_id,
      ...PAIR,
      source_text,
      target_text,
      note,
      status,
      profile_id:
        profiles.find(
          (item) => item.story_id === story_id && item.title === title,
        )?.id ?? null,
    })),
  );
  const saved = JSON.stringify({
    stories: sides.map(([story_id, { title }]) => ({
      story: { story_id, title },
      volumes: [],
    })),
    chapters: [],
    docs: {},
    ops: {},
    diagnostics: [],
    doc_points: {},
    space_point: null,
    termBook: { terms, profiles },
  });
  return sampleCommands(
    { getItem: () => saved, setItem: () => undefined },
    { empty: true, failLibraryWith: null, terms: "on" },
  );
}

const compare = (a, b) => (a < b ? -1 : Number(a > b));

test("the sample bridge copies and undoes like the real vault", async () => {
  const commands = sample();
  const list = async (story_id) =>
    (await commands.trTermList({ story_id, pair: PAIR })).terms;
  const rows = async () =>
    (await list(TARGET))
      .map((term) => [
        term.source_text,
        term.target_text,
        term.status,
        term.note,
        term.profile?.title ?? null,
      ])
      .sort((a, b) => compare(a[0], b[0]) || compare(a[1], b[1]));
  const from = { story_id: SOURCE, pair: PAIR };
  const send = (change, op_id = op()) =>
    commands.trTermCopy({ op_id, story_id: TARGET, change });
  const refused = async (change, op_id) => {
    try {
      await send(change, op_id);
    } catch (error) {
      return error.code;
    }
    return "accepted";
  };
  const { expect } = core;
  const before = await list(SOURCE);

  const seen = await commands.trTermCopyPreview({ story_id: TARGET, from });
  assert.deepEqual(
    seen.stories.map(({ story_id, ...story }) => {
      assert.equal(story_id, SOURCE);
      return story;
    }),
    expect.stories,
  );
  assert.deepEqual(seen.preview, expect.preview);

  const copy = { kind: "copy", from, link_profiles: true };
  const run = op();
  for (let times = 0; times < 2; times += 1) {
    assert.deepEqual(await send(copy, run), expect.copy);
    assert.deepEqual(await rows(), expect.table);
  }
  const [source_text, target_text] = core.edit;
  const edited = (await list(TARGET)).find(
    (term) => term.source_text === source_text && term.status === "approved",
  );
  await commands.trTermSave({
    op_id: op(),
    story_id: TARGET,
    term_id: edited.term_id,
    ...PAIR,
    source_text,
    target_text,
    note: null,
    profile_id: null,
  });
  const { errors } = expect;
  assert.equal(
    await refused({ ...copy, link_profiles: false }, run),
    errors.copy_op_with_other_request,
  );
  const undo = { kind: "undo", target_op_id: run };
  const undoing = op();
  for (let times = 0; times < 2; times += 1) {
    assert.deepEqual(await send(undo, undoing), expect.undo);
    assert.deepEqual(await rows(), expect.after_undo);
  }
  assert.equal(await refused(copy, run), errors.copy_after_undo);
  assert.equal(await refused(undo), errors.undo_again);
  assert.equal(
    await refused({ kind: "undo", target_op_id: op() }),
    errors.undo_unknown,
  );
  for (const [story_id, code] of [
    [TARGET, errors.from_itself],
    [op(), errors.from_nowhere],
  ])
    assert.equal(await refused({ ...copy, from: { ...from, story_id } }), code);
  assert.deepEqual(await list(SOURCE), before);
});

// Ca 4b: hồ sơ đang mở đọc lại «Tên theo ngôn ngữ» sau lượt lấy, không giữ bảng cũ.
test("a copy makes the remembered tables of the story read again", async () => {
  const { storyTerms, writes } = watchStoryTerms(sample(), () => "vault");
  const names = async () =>
    (await storyTerms.read(TARGET)).tables.flatMap(({ terms }) =>
      terms.flatMap(({ profile, target_text }) =>
        profile ? [`${profile.title} ${target_text}`] : [],
      ),
    );
  assert.deepEqual(await names(), []);
  await writes.trTermCopy({
    op_id: op(),
    story_id: TARGET,
    change: {
      kind: "copy",
      from: { story_id: SOURCE, pair: PAIR },
      link_profiles: true,
    },
  });
  assert.deepEqual((await names()).sort(), [
    "Lão Lục Old Six",
    "Lão Lục Uncle Six",
  ]);
});

test("the story list says why a story cannot be chosen", () => {
  const counts = { pending: 0, approved: 2, rejected: 0 };
  const stories = [
    {
      story_id: "a",
      title: "Phần một",
      archived: false,
      pairs: [
        { ...PAIR, ...counts },
        { source_lang: "vi", target_lang: "ja", ...counts },
      ],
    },
    {
      story_id: "b",
      title: "",
      archived: true,
      pairs: [{ ...PAIR, ...counts, approved: 0, pending: 3 }],
    },
  ];
  const shown = (pair) =>
    copyRows(stories, pair).map(({ label, reason, from }) => [
      label,
      reason ?? null,
      from?.pair.target_lang ?? null,
    ]);
  assert.deepEqual(shown(PAIR), [
    ["Phần một", null, "en"],
    ["Truyện chưa đặt tên · Lưu trữ", "Chưa có mục Đã duyệt cho VI → EN", null],
  ]);
  // Bảng chưa có cặp nào: chọn Truyện là chọn luôn cặp.
  assert.deepEqual(shown(null), [
    ["Phần một · VI → EN", null, "en"],
    ["Phần một · VI → JA", null, "ja"],
    ["Truyện chưa đặt tên · Lưu trữ", "Chưa có mục Đã duyệt", null],
  ]);
});

test("a long list of names ends with how many are left", () => {
  assert.equal(namesText(["a", "b"]), "a, b");
  assert.equal(
    namesText(["a", "b", "c", "d", "e", "f", "g"]),
    "a, b, c, d, e và 2 mục khác",
  );
});

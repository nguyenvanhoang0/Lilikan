// Cầu mẫu đặt Chương đầu tiên của một Quyển trống như lõi, và số xem trước ở hộp «Tạo Chương từ …» khớp chỗ đó
// (phiếu P-G74). Lõi đọc cùng tệp ca ở `n2_library/tests/empty_volume.rs`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const { cases: CASES } = JSON.parse(
  readFileSync(
    new URL(
      "../../../tests/fixtures/p-g74/empty-volume-place.json",
      import.meta.url,
    ),
    "utf8",
  ),
);
let server;
let sampleCommands;
let previewNumber;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
  });
  ({ sampleCommands } = await server.ssrLoadModule(
    "/src/lib/bridge/sample-commands.ts",
  ));
  ({ previewNumber } = await server.ssrLoadModule(
    "/src/lib/features/library/draft-moves.ts",
  ));
});

after(() => server.close());

const op_id = () => crypto.randomUUID();
const words = (text) => text.split(" ").filter(Boolean);

// "a1" là Chương a của Quyển 1, không có số là Chương ngoài Quyển.
async function shelf({ volumes: count, before: text, archived = "" }) {
  const items = new Map();
  const commands = sampleCommands(
    {
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => items.set(key, value),
      removeItem: (key) => items.delete(key),
    },
    { empty: true, failLibraryWith: null },
  );
  const { story_id } = await commands.libStoryCreate({ op_id: op_id() });
  const { context_id } = await commands.libStoryGet({ story_id });
  const volumes = [];
  for (let index = 0; index < count; index += 1) {
    const { volume_id } = await commands.libVolumeCreate({
      op_id: op_id(),
      story_id,
    });
    await commands.libVolumeUpdate({
      op_id: op_id(),
      story_id,
      volume_id,
      title: `Quyển ${index}`,
    });
    volumes.push(volume_id);
  }
  const names = new Map();
  for (const word of words(text)) {
    const [name, volume] = word;
    const { chapter_id } = await commands.libChapterCreate({
      op_id: op_id(),
      story_id,
      context_id: null,
      volume_id: null,
    });
    // Có tên thì lượt tạo sau không mở lại Chương này.
    await commands.libChapterUpdate({
      op_id: op_id(),
      story_id,
      chapter_id,
      title: name,
    });
    if (volume !== undefined)
      await commands.libChapterMove({
        op_id: op_id(),
        story_id,
        context_id: null,
        chapter_id,
        volume_id: volumes[volume - 1],
        before_chapter_id: null,
      });
    names.set(chapter_id, name);
  }
  for (const name of words(archived)) {
    const [chapter_id] = [...names].find(([, known]) => known === name);
    await commands.vaultArchive({
      op_id: op_id(),
      object_id: chapter_id,
      undo_of_op_id: null,
    });
  }
  const list = async () =>
    (
      await commands.libChapterList({
        story_id,
        context_id: null,
        scope: "story",
        volume_id: null,
      })
    ).chapters;
  const shown = async () =>
    (await list())
      .map(
        ({ chapter_id, volume_id }) =>
          (names.get(chapter_id) ?? "new") +
          (volume_id === null ? "" : volumes.indexOf(volume_id) + 1),
      )
      .join(" ");
  return { commands, story_id, context_id, volumes, list, shown };
}

const numberOf = (text) =>
  words(text).findIndex((word) => word.startsWith("new")) + 1;

for (const item of CASES) {
  const { name, before: text, archived, target, after: wanted } = item;
  const later = words(wanted).length - numberOf(wanted);

  test(`a new chapter · ${name}`, async () => {
    const { commands, story_id, volumes, shown } = await shelf(item);
    if (archived === undefined) assert.equal(await shown(), text);
    const created = await commands.libChapterCreate({
      op_id: op_id(),
      story_id,
      context_id: null,
      volume_id: volumes[target - 1],
    });
    assert.equal(await shown(), wanted);
    assert.deepEqual(
      [created.chapter_no, created.renumbered_count],
      [numberOf(wanted), later],
    );
  });

  test(`a chapter from a draft, and its preview · ${name}`, async () => {
    const { commands, context_id, volumes, list, shown } = await shelf(item);
    const { doc_id } = await commands.edDocCreate({
      op_id: op_id(),
      context_id,
      volume_id: null,
      title: "Bản thảo",
      doc_kind: "prose",
      language_tag: "vi",
    });
    const place = { volume_id: volumes[target - 1], after_chapter_id: null };
    const preview = previewNumber(
      volumes.map((volume_id) => ({ volume_id })),
      await list(),
      place,
      1,
    );
    await commands.libDraftToChapter({
      op_id: op_id(),
      context_id,
      doc_id,
      ...place,
    });
    assert.equal(await shown(), wanted);
    assert.equal(preview.number, numberOf(wanted));
    assert.equal(preview.shifted?.count ?? 0, later);
  });
}

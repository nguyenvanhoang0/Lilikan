// nhóm: editor
// Bản văn của P-G47: trình soạn thật chạy từng thao tác, tệp mẫu giữ các đoạn ở mỗi lượt lưu, lõi đọc đúng tệp đó
// (`crates/lilikan-core/src/modules/m02_wiki/tests/text_links/moves.rs`) để dời tên đã gắn.
import { expect, test } from "@playwright/test";
import { readFile } from "node:fs/promises";

const FIXTURE = new URL(
  "./fixtures/p-g47/paragraph-moves.json",
  import.meta.url,
);

const BODY = [
  "Ông Sáu chống sào. Bà Tư gọi Ông Sáu.",
  "Đêm ấy Hạnh chờ. Hạnh thắp đèn. Rồi Hạnh ngủ.",
  "Trời sáng, Ông Sáu ra bến.",
  "Bến vắng.",
];

// Đặt con trỏ hay vùng chọn trong một đoạn theo vị trí chữ.
const select = (page, paragraph, from, to = from) =>
  page.evaluate(
    ([index, start, end]) => {
      const starts = [];
      window.docEditor.editor.state.doc.descendants((node, pos) => {
        if (node.isTextblock) starts.push(pos + 1);
      });
      window.docEditor.editor.view.focus();
      window.docEditor.editor.commands.setTextSelection({
        from: starts[index] + start,
        to: starts[index] + end,
      });
    },
    [paragraph, from, to],
  );

const caretBefore = (page, paragraph, words) =>
  select(page, paragraph, BODY[paragraph].indexOf(words));
const press = (page, ...keys) =>
  keys.reduce(
    (done, key) => done.then(() => page.keyboard.press(key)),
    Promise.resolve(),
  );
const cut = (page) => press(page, "ControlOrMeta+x");
const wholeParagraph = (page, paragraph) =>
  select(page, paragraph, 0, BODY[paragraph].length);
const newLastParagraph = (page) => press(page, "ControlOrMeta+End", "Enter");

// Mỗi bước là phần gõ trước một lượt lưu.
const MOVES = {
  split_before_two_names: [
    async (page) => {
      await caretBefore(page, 0, "Bà Tư");
      await press(page, "Enter");
    },
  ],
  split_between_repeats: [
    async (page) => {
      await caretBefore(page, 1, "Rồi Hạnh");
      await press(page, "Enter");
    },
  ],
  split_into_three: [
    async (page) => {
      await caretBefore(page, 1, "Rồi Hạnh");
      await press(page, "Enter");
      await caretBefore(page, 1, "Hạnh thắp");
      await press(page, "Enter");
    },
  ],
  split_at_start: [
    async (page) => {
      await select(page, 1, 0);
      await press(page, "Enter");
    },
  ],
  join_up: [
    async (page) => {
      await select(page, 1, 0);
      await press(page, "Backspace");
    },
  ],
  cut_to_the_end: [
    async (page) => {
      await wholeParagraph(page, 1);
      await cut(page);
      await newLastParagraph(page);
      await press(page, "ControlOrMeta+v");
    },
  ],
  cut_saved_then_pasted: [
    async (page) => {
      await wholeParagraph(page, 1);
      await cut(page);
    },
    async (page) => {
      await newLastParagraph(page);
      await press(page, "ControlOrMeta+v");
    },
  ],
  cut_a_sentence: [
    async (page) => {
      const from = BODY[1].indexOf("Hạnh thắp");
      await select(page, 1, from, from + "Hạnh thắp đèn. ".length);
      await cut(page);
      await select(page, 2, BODY[2].length);
      await press(page, "ControlOrMeta+v");
    },
  ],
  copied_to_the_end: [
    async (page) => {
      await wholeParagraph(page, 1);
      await press(page, "ControlOrMeta+c");
      await newLastParagraph(page);
      await press(page, "ControlOrMeta+v");
    },
  ],
  split_then_undone: [
    async (page) => {
      await caretBefore(page, 0, "Bà Tư");
      await press(page, "Enter");
    },
    (page) => press(page, "ControlOrMeta+z"),
  ],
  split_inside_a_name: [
    async (page) => {
      await select(page, 2, BODY[2].indexOf("Sáu"));
      await press(page, "Enter");
    },
    (page) => press(page, "ControlOrMeta+z"),
  ],
};

// ID mới đổi mỗi lần chạy: đặt lại theo thứ tự xuất hiện.
function readSave(tree, names) {
  return tree.content.map(({ attrs, content = [] }) => {
    if (!names.has(attrs.id)) names.set(attrs.id, `new${names.size - 3}`);
    return [names.get(attrs.id), content.map(({ text }) => text).join("")];
  });
}

test("P-G47: the paragraphs the editor saves match what the core test reads", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/");
  const written = {};
  for (const [name, steps] of Object.entries(MOVES)) {
    await page.evaluate(async (body) => {
      const { createDocEditor } =
        await import("/src/lib/editor/create-editor.ts");
      window.docEditor?.destroy();
      const host = document.createElement("div");
      document.body.replaceChildren(host);
      window.docEditor = createDocEditor({
        element: host,
        content: {
          type: "doc",
          content: body.map((text, index) => ({
            type: "paragraph",
            attrs: { id: `p${index}` },
            content: [{ type: "text", text }],
          })),
        },
        label: "editor",
        lang: "vi",
        onChange: () => {},
      });
    }, BODY);
    const names = new Map(BODY.map((_, index) => [`p${index}`, `p${index}`]));
    const saves = [];
    for (const step of steps) {
      await step(page);
      const tree = await page.evaluate(() => window.docEditor.getContent());
      saves.push(readSave(tree, names));
    }
    written[name] = saves;
  }
  expect({ body: BODY, moves: written }).toEqual(
    JSON.parse(await readFile(FIXTURE, "utf8")),
  );
});

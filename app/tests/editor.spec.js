// nhóm: editor
import { expect, test } from "@playwright/test";
import { scrollPageTo } from "./support/page-scroll.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";
import Ajv2020 from "ajv/dist/2020.js";
import { readFile } from "node:fs/promises";

const readJson = async (relative) =>
  JSON.parse(await readFile(new URL(relative, import.meta.url), "utf8"));

const editorSchema = await readJson("../src/lib/editor/content-schema.json");
const frameSchema = await readJson(
  "../../docs/phat-trien/sqlite/json/noi_dung.schema.json",
);
const ajv = new Ajv2020({ allErrors: true, strict: false });
const validateEditor = ajv.compile(editorSchema);
const validateFrame = ajv.compile(frameSchema);

function expectValidContent(content) {
  expect(validateEditor(content), JSON.stringify(validateEditor.errors)).toBe(
    true,
  );
  expect(validateFrame(content), JSON.stringify(validateFrame.errors)).toBe(
    true,
  );
}

// Dựng editor trên trang gốc bằng mô-đun thật, không cần route riêng.
// window.changes ghi mọi nội dung editor báo qua onChange; window.marks ghi các dấu thao tác đi kèm (P-B14).
async function mountEditor(page, content, options = {}) {
  await page.goto("/");
  await page.evaluate(
    async ([initial, extra]) => {
      const { createDocEditor } =
        await import("/src/lib/editor/create-editor.ts");
      const host = document.createElement("div");
      document.body.append(host);
      window.changes = [];
      window.marks = [];
      window.docEditor = createDocEditor({
        element: host,
        content: initial ?? undefined,
        label: "editor",
        lang: "vi",
        onChange: (next, marks) => {
          window.changes.push(next);
          window.marks.push(...marks);
        },
        ...extra,
      });
    },
    [content ?? null, options],
  );
  const area = page.getByRole("textbox", { name: "editor" });
  await area.click();
  return area;
}

// Bỏ attrs.id để so cấu trúc; ID được kiểm riêng ở các ca B04-1.
function stripIds(node) {
  const copy = { ...node };
  if (copy.attrs) {
    const { id: _id, ...rest } = copy.attrs;
    if (Object.keys(rest).length > 0) copy.attrs = rest;
    else delete copy.attrs;
  }
  if (copy.content) copy.content = copy.content.map(stripIds);
  return copy;
}

const blockIds = (content) =>
  content.content
    .filter((node) => node.type === "paragraph" || node.type === "heading")
    .map((node) => node.attrs?.id);

// Dán qua sự kiện paste như trình duyệt gửi; plain = Ctrl+Shift+V.
async function paste(page, data, plain = false) {
  if (plain) await page.keyboard.down("Shift");
  await page.evaluate((entries) => {
    const transfer = new DataTransfer();
    for (const [type, value] of Object.entries(JSON.parse(entries)))
      transfer.setData(type, value);
    window.docEditor.editor.view.dom.dispatchEvent(
      new ClipboardEvent("paste", {
        clipboardData: transfer,
        bubbles: true,
        cancelable: true,
      }),
    );
  }, JSON.stringify(data));
  if (plain) await page.keyboard.up("Shift");
}

// Sao chép vùng chọn qua sự kiện copy, trả dữ liệu editor đặt vào clipboard.
const copySelection = (page) =>
  page.evaluate(() => {
    const transfer = new DataTransfer();
    window.docEditor.editor.view.dom.dispatchEvent(
      new ClipboardEvent("copy", {
        clipboardData: transfer,
        bubbles: true,
        cancelable: true,
      }),
    );
    return {
      "text/plain": transfer.getData("text/plain"),
      "text/html": transfer.getData("text/html"),
    };
  });

const getContent = (page) => page.evaluate(() => window.docEditor.getContent());
const getText = (page) =>
  page.evaluate(() =>
    window.docEditor.editor.getText({ blockSeparator: "\n" }),
  );
// Vị trí con trỏ trong đoạn, theo trạng thái của trình soạn chứ không theo trang.
const caretOffset = (page) =>
  page.evaluate(
    () => window.docEditor.editor.state.selection.$from.parentOffset,
  );

// Một lượt IME: các bước cập nhật composition rồi chốt chữ (như bộ gõ Windows gửi qua WebView2).
async function compose(client, steps, committed) {
  for (const text of steps) {
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  }
  await client.send("Input.insertText", { text: committed });
}

// Nghiệm thu P-B04: chuỗi composition (bắt đầu, cập nhật, chốt) không mất, không nhân đôi ký tự.
test("keeps composed text exactly once across IME sessions", async ({
  page,
}) => {
  await mountEditor(page);
  const client = await page.context().newCDPSession(page);

  // Telex qua IME tiếng Việt của Windows: t → ti → tie → tiê → tiế → tiến → tiếng.
  await compose(
    client,
    ["t", "ti", "tie", "tiê", "tiế", "tiến", "tiếng"],
    "tiếng",
  );
  await page.keyboard.insertText(" ");
  await compose(client, ["V", "Vi", "Vie", "Viê", "Việ", "Việt"], "Việt");
  await page.keyboard.insertText(" ");
  // Nhật: kana rồi đổi sang kanji khi chốt.
  await compose(client, ["か", "かん", "かんじ", "漢字"], "漢字");
  // Hàn: ghép Hangul từng âm tiết.
  await compose(client, ["ㅎ", "하", "한"], "한");
  await compose(client, ["ㄱ", "그", "글"], "글");
  // Trung: Pinyin rồi chọn chữ.
  await compose(client, ["f", "fe", "fen", "feng", "风"], "风");

  expect(await getText(page)).toBe("tiếng Việt 漢字한글风");
  expectValidContent(await getContent(page));

  // Hoàn tác bỏ chữ đã chốt, làm lại trả đúng chữ, không còn dư chữ đang soạn.
  await page.evaluate(() => {
    for (let i = 0; i < 20; i += 1) window.docEditor.undo();
  });
  expect(await getText(page)).toBe("");
  await page.evaluate(() => {
    for (let i = 0; i < 20; i += 1) window.docEditor.redo();
  });
  expect(await getText(page)).toBe("tiếng Việt 漢字한글风");
});

test("keeps a composition cancelled mid-way out of the document", async ({
  page,
}) => {
  await mountEditor(page);
  const client = await page.context().newCDPSession(page);
  await page.keyboard.insertText("Gió ");
  await client.send("Input.imeSetComposition", {
    text: "chư",
    selectionStart: 3,
    selectionEnd: 3,
  });
  // Bộ gõ hủy lượt soạn (Escape trong IME): chữ đang soạn bị bỏ.
  await client.send("Input.imeSetComposition", {
    text: "",
    selectionStart: 0,
    selectionEnd: 0,
  });
  await page.keyboard.insertText("chướng");
  expect(await getText(page)).toBe("Gió chướng");
});

// Unikey gửi phím xóa lùi rồi ký tự có dấu, không qua composition.
test("keeps Unikey style backspace replacement exact", async ({ page }) => {
  await mountEditor(page);
  const steps = [
    ["t"],
    ["i"],
    ["e"],
    ["e", "Backspace", "Backspace", "ê"],
    ["n"],
    ["g"],
    ["s", "Backspace", "Backspace", "Backspace", "Backspace", "ếng"],
    [" "],
    ["d"],
    ["d", "Backspace", "Backspace", "đ"],
    ["u"],
    ["o"],
    ["w", "Backspace", "Backspace", "Backspace", "ươ"],
    ["n"],
    ["g"],
    [
      "f",
      "Backspace",
      "Backspace",
      "Backspace",
      "Backspace",
      "Backspace",
      "ường",
    ],
  ];
  for (const step of steps) {
    for (const key of step) {
      if (key === "Backspace") await page.keyboard.press("Backspace");
      else if (key.length === 1 && /[a-z ]/.test(key))
        await page.keyboard.press(key === " " ? "Space" : key);
      else await page.keyboard.insertText(key);
    }
  }
  expect(await getText(page)).toBe("tiếng đường");
});

test("applies formatting, scene break and grouped undo and redo", async ({
  page,
}) => {
  const area = await mountEditor(page);
  await page.keyboard.insertText("Cầu Bến Gió");
  await page.evaluate(() => window.docEditor.setHeading(2));
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.insertText("Gió chướng về ");
  await page.keyboard.press("ControlOrMeta+b");
  await page.keyboard.insertText("sớm");
  await page.keyboard.press("ControlOrMeta+b");
  await page.keyboard.insertText(" hơn ");
  await page.keyboard.press("ControlOrMeta+i");
  await page.keyboard.insertText("mọi năm");
  await page.keyboard.press("ControlOrMeta+i");
  await page.evaluate(() => window.docEditor.insertSceneBreak());
  await page.keyboard.insertText("Sáng hôm sau.");

  const expected = {
    type: "doc",
    content: [
      {
        type: "heading",
        attrs: { level: 2 },
        content: [{ type: "text", text: "Cầu Bến Gió" }],
      },
      {
        type: "paragraph",
        content: [
          { type: "text", text: "Gió chướng về " },
          { type: "text", marks: [{ type: "bold" }], text: "sớm" },
          { type: "text", text: " hơn " },
          { type: "text", marks: [{ type: "italic" }], text: "mọi năm" },
        ],
      },
      { type: "sceneBreak" },
      {
        type: "paragraph",
        content: [{ type: "text", text: "Sáng hôm sau." }],
      },
    ],
  };
  const content = await getContent(page);
  expect(stripIds(content)).toEqual(expected);
  expectValidContent(content);
  await expect(area.locator("hr")).toHaveCount(1);

  // Ký hiệu tác giả gõ giữ nguyên chữ, không thành định dạng (A14).
  await page.keyboard.insertText(" *nghĩ* **to** ---");
  expect(await getText(page)).toContain("Sáng hôm sau. *nghĩ* **to** ---");

  await page.keyboard.press("ControlOrMeta+z");
  expect(await getText(page)).not.toContain("*nghĩ*");
  await page.keyboard.press("ControlOrMeta+Shift+z");
  expect(await getText(page)).toContain("*nghĩ* **to** ---");
});

// Nghiệm thu P-B04: nội dung xuất qua schema JSON đạt, nạp lại cho cùng cây.
test("exports content through the schema and loads it back unchanged", async ({
  page,
}) => {
  const source = {
    type: "doc",
    content: [
      {
        type: "heading",
        attrs: { level: 3, id: "h-thu" },
        content: [{ type: "text", text: "Thư gửi Hạnh" }],
      },
      {
        type: "paragraph",
        attrs: { id: "p-gio" },
        content: [
          // Dấu tổ hợp (e + U+0302 + U+0301), khoảng trắng không ngắt, ZWJ trong emoji ghép.
          { type: "text", text: "Tiếng gió 👩‍👩‍👧 " },
          {
            type: "text",
            marks: [{ type: "bold" }, { type: "italic" }],
            text: "khẽ",
          },
        ],
      },
      { type: "sceneBreak" },
      { type: "paragraph", attrs: { id: "p-trong" } },
    ],
  };
  expectValidContent(source);
  await mountEditor(page, source);
  expect(await getContent(page)).toEqual(source);

  await page.evaluate(() => {
    window.docEditor.setContent({
      type: "doc",
      content: [
        {
          type: "paragraph",
          attrs: { id: "p-khac" },
          content: [{ type: "text", text: "khác" }],
        },
      ],
    });
  });
  // Nạp lại không đi vào lịch sử hoàn tác.
  await page.evaluate(() => window.docEditor.undo());
  expect(await getText(page)).toBe("khác");

  await page.evaluate((json) => window.docEditor.setContent(json), source);
  const reloaded = await getContent(page);
  expect(reloaded).toEqual(source);
  expectValidContent(reloaded);
});

// Hồi quy B04-1 · I1: ID đoạn có sẵn giữ nguyên khi nạp lúc dựng, khi setContent và khi xuất.
test("keeps existing paragraph ids when loading and reloading", async ({
  page,
}) => {
  const example = frameSchema.examples[0];
  await mountEditor(page, example);
  expect(await getContent(page)).toEqual(example);
  await page.evaluate((json) => window.docEditor.setContent(json), example);
  expect(await getContent(page)).toEqual(example);
});

// Hồi quy B04-1 · I2: mọi đoạn và tiêu đề trong cây xuất có ID, không trùng trong Doc.
test("gives every new paragraph a unique id", async ({ page }) => {
  await mountEditor(page);
  await page.keyboard.insertText("Gió chướng về sớm");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Enter");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.insertText("Đoạn ba");
  await page.evaluate(() => window.docEditor.setHeading(2));
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  // Dán lại một đoạn chép từ chính Doc: bản dán không được mang ID trùng.
  await page.keyboard.press("ControlOrMeta+a");
  const copied = await copySelection(page);
  // Thu vùng chọn về cuối Doc ngay trong editor: phím End chỉ đổi vùng chọn DOM, PM đọc lại bất đồng bộ.
  await page.evaluate(() => window.docEditor.editor.commands.focus("end"));
  await paste(page, copied);

  const content = await getContent(page);
  expectValidContent(content);
  const ids = blockIds(content);
  expect(ids.length).toBeGreaterThanOrEqual(7);
  for (const id of ids)
    expect(typeof id === "string" && id.length > 0).toBe(true);
  expect(new Set(ids).size).toBe(ids.length);
});

// Hồi quy B04-1 · I3: sửa chữ hoặc tách đoạn không đổi ID của đoạn đang có.
test("keeps a paragraph id while its text is edited or split", async ({
  page,
}) => {
  await mountEditor(page, frameSchema.examples[0]);
  await page.keyboard.press("ControlOrMeta+End");
  await page.keyboard.insertText(" Trời chuyển");
  // Trình soạn đọc vùng chọn của trang ở lượt sau, và chữ vừa chèn có thể kéo con trỏ về cuối: bấm lại tới khi con
  // trỏ đã ở đầu dòng rồi mới Enter, nếu không Enter rơi vào cuối đoạn.
  await expect(async () => {
    await page.keyboard.press("Home");
    await expect.poll(() => caretOffset(page), { timeout: 500 }).toBe(0);
  }).toPass();
  await page.keyboard.press("Enter");
  const content = await getContent(page);
  const ids = blockIds(content);
  // Tách ở đầu đoạn: đoạn rỗng mới đứng trước, đoạn chữ giữ ID cũ.
  expect(ids).toContain("p1");
  const kept = content.content.find((node) => node.attrs?.id === "p1");
  expect(kept.content[0].text).toBe("Gió chướng về. Trời chuyển");
  expect(new Set(ids).size).toBe(ids.length);
});

// Phiếu P-G63, Phần 2: tách đoạn thì ID đi theo chữ. Số ca theo Bảng ca của Phần 2.
const HANH = "Hạnh bước lên cầu.";
const idAndText = (content) =>
  content.content.map((node) => [
    node.attrs.id,
    (node.content ?? []).map((part) => part.text ?? "\n").join(""),
  ]);
const NEW_ID = expect.stringMatching(/^[0-9a-f-]{36}$/);

test("P-G63 cases 1 and 6: Enter at the start keeps the id on the sentence, also after undo and redo", async ({
  page,
}) => {
  const before = docOf(block("p1", HANH), block("p2", "Gió thổi."));
  await mountEditor(page, before);
  await placeCaret(page, 1);
  await page.keyboard.press("Enter");
  const split = await getContent(page);
  expectValidContent(split);
  expect(idAndText(split)).toEqual([
    [NEW_ID, ""],
    ["p1", HANH],
    ["p2", "Gió thổi."],
  ]);
  expect(await caretOffset(page)).toBe(0);
  // Một lần Ctrl+Z là về bản đầu: việc đổi ID không thành bước hoàn tác riêng.
  await page.keyboard.press("ControlOrMeta+z");
  expect(await getContent(page)).toEqual(before);
  await page.keyboard.press("ControlOrMeta+Shift+z");
  expect(await getContent(page)).toEqual(split);
  await page.keyboard.press("Backspace");
  expect(await getContent(page)).toEqual(before);
});

test("P-G63 cases 2 and 5: Enter in the middle, at the end and in an empty paragraph keeps the id above", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("p1", HANH), block("p2")));
  await placeCaret(page, 1 + "Hạnh".length);
  await page.keyboard.press("Enter");
  expect(idAndText(await getContent(page))).toEqual([
    ["p1", "Hạnh"],
    [NEW_ID, " bước lên cầu."],
    ["p2", ""],
  ]);
  await page.keyboard.press("ControlOrMeta+z");
  await placeCaret(page, 1 + HANH.length);
  await page.keyboard.press("Enter");
  expect(idAndText(await getContent(page))).toEqual([
    ["p1", HANH],
    [NEW_ID, ""],
    ["p2", ""],
  ]);
  await page.keyboard.press("ControlOrMeta+z");
  await placeCaret(page, 1 + HANH.length + 2);
  await page.keyboard.press("Enter");
  expect(idAndText(await getContent(page))).toEqual([
    ["p1", HANH],
    ["p2", ""],
    [NEW_ID, ""],
  ]);
});

test("P-G63 case 3: pressing Enter three times at the start keeps the id on the sentence", async ({
  page,
}) => {
  const before = docOf(block("p1", HANH));
  await mountEditor(page, before);
  await placeCaret(page, 1);
  for (let time = 0; time < 3; time += 1) await page.keyboard.press("Enter");
  const content = await getContent(page);
  expectValidContent(content);
  expect(idAndText(content)).toEqual([
    [NEW_ID, ""],
    [NEW_ID, ""],
    [NEW_ID, ""],
    ["p1", HANH],
  ]);
  expect(new Set(blockIds(content)).size).toBe(4);
});

test("P-G63 case 4: Enter at the start of a heading keeps the id on the heading", async ({
  page,
}) => {
  const heading = { ...block("h1", "Đêm trên đò"), type: "heading" };
  heading.attrs = { id: "h1", level: 2 };
  await mountEditor(page, docOf(heading));
  await placeCaret(page, 1);
  await page.keyboard.press("Enter");
  const content = await getContent(page);
  expectValidContent(content);
  expect(types(content)).toEqual(["paragraph", "heading"]);
  expect(idAndText(content)).toEqual([
    [NEW_ID, ""],
    ["h1", "Đêm trên đò"],
  ]);
});

for (const [what, lead] of [
  ["spaces", "  "],
  ["a line break", { type: "hardBreak" }],
]) {
  test(`P-G63 case 1: an upper half holding only ${what} leaves the id to the text below`, async ({
    page,
  }) => {
    await mountEditor(page, docOf(block("p1", lead, HANH)));
    await placeCaret(page, 1 + (typeof lead === "string" ? lead.length : 1));
    await page.keyboard.press("Enter");
    expect(idAndText(await getContent(page))).toEqual([
      [NEW_ID, typeof lead === "string" ? lead : "\n"],
      ["p1", HANH],
    ]);
  });
}

test("P-G63 case 1: Enter over the first word keeps the id on what is left", async ({
  page,
}) => {
  const before = docOf(block("p1", HANH));
  await mountEditor(page, before);
  await placeCaret(page, 1, 1 + "Hạnh ".length);
  await page.keyboard.press("Enter");
  expect(idAndText(await getContent(page))).toEqual([
    [NEW_ID, ""],
    ["p1", "bước lên cầu."],
  ]);
  await page.keyboard.press("ControlOrMeta+z");
  expect(await getContent(page)).toEqual(before);
});

test("P-G63 case 7: pasting a paragraph with the same id before the original leaves the id where it was", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("p0", "Mở đầu."), block("p1", HANH)));
  await placeCaret(page, 1 + "Mở đầu.".length);
  await paste(page, {
    "text/html": `<p data-id="p0"></p><p data-id="p1">${HANH}</p>`,
  });
  const content = await getContent(page);
  expectValidContent(content);
  const ids = blockIds(content);
  expect(new Set(ids).size).toBe(ids.length);
  expect(ids[0]).toBe("p0");
  expect(ids.at(-1)).toBe("p1");
  expect(idAndText(content).at(-1)).toEqual(["p1", HANH]);
});

test("P-G63: text put in by a command never takes the id of the paragraph it replaces", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("p1", HANH)));
  await page.evaluate(() => {
    const { state, view } = window.docEditor.editor;
    const { paragraph } = state.schema.nodes;
    view.dispatch(
      state.tr.replaceWith(0, state.doc.content.size, [
        paragraph.create({ id: "p1" }),
        paragraph.create(null, state.schema.text("Chữ mới.")),
      ]),
    );
  });
  expect(idAndText(await getContent(page))).toEqual([
    ["p1", ""],
    [NEW_ID, "Chữ mới."],
  ]);
});

test("P-G63 case 8: Enter right after composing at the start loses no text", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("p1", HANH)));
  await placeCaret(page, 1);
  const cdp = await page.context().newCDPSession(page);
  await compose(cdp, ["d", "de", "dê", "đê", "đêm"], "đêm");
  await page.keyboard.press("Enter");
  // Cả hai nửa có chữ: nửa trên giữ ID.
  expect(idAndText(await getContent(page))).toEqual([
    ["p1", "đêm"],
    [NEW_ID, HANH],
  ]);
  // Từ đang ghép bị bỏ hết thì nửa trên trống: như ca 1.
  await page.evaluate(
    (content) => window.docEditor.setContent(content),
    docOf(block("p1", HANH)),
  );
  await placeCaret(page, 1);
  await compose(cdp, ["d", "de", ""], "");
  await page.keyboard.press("Enter");
  expect(idAndText(await getContent(page))).toEqual([
    [NEW_ID, ""],
    ["p1", HANH],
  ]);
});

// Hồi quy B04-2 · I1: Shift+Enter là xuống dòng chủ ý trong cùng đoạn.
test("keeps an intentional line break inside the paragraph", async ({
  page,
}) => {
  await mountEditor(page);
  await page.keyboard.insertText("Dòng một");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.insertText("Dòng hai");
  const content = await getContent(page);
  expect(stripIds(content)).toEqual({
    type: "doc",
    content: [
      {
        type: "paragraph",
        content: [
          { type: "text", text: "Dòng một" },
          { type: "hardBreak" },
          { type: "text", text: "Dòng hai" },
        ],
      },
    ],
  });
});

// Hồi quy B04-2 · I2: dán HTML có <br> giữ xuống dòng và chữ nghiêng.
test("keeps line breaks and italics when pasting html", async ({ page }) => {
  await mountEditor(page);
  await paste(page, {
    "text/html": "<p><em>Dòng một</em><br>Dòng hai</p>",
    "text/plain": "Dòng một\nDòng hai",
  });
  expect(stripIds(await getContent(page))).toEqual({
    type: "doc",
    content: [
      {
        type: "paragraph",
        content: [
          { type: "text", marks: [{ type: "italic" }], text: "Dòng một" },
          { type: "hardBreak" },
          { type: "text", text: "Dòng hai" },
        ],
      },
    ],
  });
});

// Hồi quy B04-2 · I3: xuống dòng chủ ý qua xuất và nạp lại theo schema.
test("exports and reloads intentional line breaks through the schema", async ({
  page,
}) => {
  const poem = {
    type: "doc",
    content: [
      {
        type: "paragraph",
        attrs: { id: "p-tho" },
        content: [
          { type: "text", text: "Gió đưa cây cải về trời" },
          { type: "hardBreak" },
          { type: "text", text: "Rau răm ở lại chịu lời đắng cay" },
        ],
      },
    ],
  };
  expectValidContent(poem);
  await mountEditor(page, poem);
  expect(await getContent(page)).toEqual(poem);
  await page.evaluate((json) => window.docEditor.setContent(json), poem);
  expect(await getContent(page)).toEqual(poem);
});

// Hồi quy B04-3 · I1: dán thuần nội dung chép từ editor giữ đủ đoạn, kể cả đoạn trống.
test("keeps empty paragraphs when pasting plain text", async ({ page }) => {
  await mountEditor(page);
  await page.keyboard.insertText("Dòng một");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.insertText("Dòng hai");
  const source = stripIds(await getContent(page));
  await page.keyboard.press("ControlOrMeta+a");
  const copied = await copySelection(page);
  await page.evaluate(() =>
    window.docEditor.setContent({
      type: "doc",
      content: [{ type: "paragraph" }],
    }),
  );
  await paste(page, copied, true);
  expect(stripIds(await getContent(page)).content).toEqual(source.content);
});

// Hồi quy B04-3 · I2: dán thuần bỏ định dạng.
test("drops formatting when pasting plain text", async ({ page }) => {
  await mountEditor(page);
  await paste(
    page,
    {
      "text/html": "<p><strong>Đậm</strong> và <em>nghiêng</em></p>",
      "text/plain": "Đậm và nghiêng",
    },
    true,
  );
  expect(stripIds(await getContent(page))).toEqual({
    type: "doc",
    content: [
      {
        type: "paragraph",
        content: [{ type: "text", text: "Đậm và nghiêng" }],
      },
    ],
  });
});

// Quyết định 05/12 (17 §5.2, `ed.scene_break_backspace`): chọn trước rồi xóa, hoặc xóa ngay.
const SCENE = {
  type: "doc",
  content: [
    {
      type: "paragraph",
      attrs: { id: "p-truoc" },
      content: [{ type: "text", text: "Trước" }],
    },
    { type: "sceneBreak" },
    {
      type: "paragraph",
      attrs: { id: "p-sau" },
      content: [{ type: "text", text: "Sau" }],
    },
  ],
};
const types = (content) => content.content.map((node) => node.type);
const getTextOf = (content, index) =>
  (content.content[index].content ?? []).map((node) => node.text).join("");
const caretAt = (page, where) =>
  page.evaluate((target) => {
    const { editor } = window.docEditor;
    // Vị trí đầu đoạn "Sau" và cuối đoạn "Trước" trong SCENE.
    const pos = target === "start-after" ? 9 : 6;
    editor.commands.setTextSelection(pos);
  }, where);

test("selects the scene break first, then deletes it (select)", async ({
  page,
}) => {
  await mountEditor(page, SCENE);
  await caretAt(page, "start-after");
  await page.keyboard.press("Backspace");
  expect(types(await getContent(page))).toEqual([
    "paragraph",
    "sceneBreak",
    "paragraph",
  ]);
  expect(
    await page.evaluate(
      () => window.docEditor.editor.state.selection.node?.type.name,
    ),
  ).toBe("sceneBreak");
  await page.keyboard.press("Backspace");
  expect(types(await getContent(page))).toEqual(["paragraph", "paragraph"]);

  await page.evaluate((json) => window.docEditor.setContent(json), SCENE);
  await caretAt(page, "end-before");
  await page.keyboard.press("Delete");
  expect(types(await getContent(page))).toHaveLength(3);
  await page.keyboard.press("Delete");
  expect(types(await getContent(page))).toEqual(["paragraph", "paragraph"]);
});

test("deletes the scene break at once (delete)", async ({ page }) => {
  await mountEditor(page, SCENE, { sceneBreakBackspace: "delete" });
  await caretAt(page, "start-after");
  await page.keyboard.press("Backspace");
  expect(stripIds(await getContent(page)).content).toEqual([
    { type: "paragraph", content: [{ type: "text", text: "Trước" }] },
    { type: "paragraph", content: [{ type: "text", text: "Sau" }] },
  ]);

  await page.evaluate((json) => window.docEditor.setContent(json), SCENE);
  await caretAt(page, "end-before");
  await page.keyboard.press("Delete");
  expect(types(await getContent(page))).toEqual(["paragraph", "paragraph"]);
});

test("changes the scene break setting on the open editor", async ({ page }) => {
  await mountEditor(page, SCENE);
  await page.evaluate(() => window.docEditor.setSceneBreakBackspace("delete"));
  await caretAt(page, "start-after");
  await page.keyboard.press("Backspace");
  expect(types(await getContent(page))).toEqual(["paragraph", "paragraph"]);
});

test("types next to a selected scene break instead of replacing it", async ({
  page,
}) => {
  await mountEditor(page, SCENE);
  await caretAt(page, "start-after");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("x");
  const content = stripIds(await getContent(page));
  expect(types(content)).toEqual(["paragraph", "sceneBreak", "paragraph"]);
  expect(content.content[2].content[0].text).toBe("xSau");
});

// Quyết định 05/12 (17 §5.2): onChange chỉ nhận nội dung đã chốt, không nhận chuỗi IME đang soạn.
test("reports content only after the IME commits", async ({ page }) => {
  await mountEditor(page);
  const client = await page.context().newCDPSession(page);
  await compose(
    client,
    ["t", "ti", "tie", "tiê", "tiế", "tiến", "tiếng"],
    "tiếng",
  );
  const read = () =>
    page.evaluate(() =>
      window.changes.map((doc) =>
        (doc.content ?? [])
          .flatMap((block) => block.content ?? [])
          .map((node) => node.text ?? "")
          .join(""),
      ),
    );
  // Bộ gõ chốt chữ ở lượt sau của trang: chờ chữ đã chốt rồi mới xét cả danh sách (phiếu P-F88, ca 10).
  await expect.poll(async () => (await read()).at(-1)).toBe("tiếng");
  const reported = await read();
  for (const text of reported) expect(["", "tiếng"]).toContain(text);
});

// Quyết định 05/12 (17 §5.2): đổi nhãn và ngôn ngữ trên editor đang mở, không dựng lại.
test("updates label and language on the open editor", async ({ page }) => {
  await mountEditor(page);
  await page.keyboard.insertText("Giữ nguyên");
  await page.evaluate(() => {
    window.sameEditor = window.docEditor.editor;
    window.docEditor.setLabel("vùng viết");
    window.docEditor.setLang("en");
  });
  const area = page.getByRole("textbox", { name: "vùng viết" });
  await expect(area).toHaveAttribute("lang", "en");
  // Mặc định tắt (P-E57, MD-140).
  await expect(area).toHaveAttribute("spellcheck", "false");
  expect(await getText(page)).toBe("Giữ nguyên");
  expect(
    await page.evaluate(() => window.sameEditor === window.docEditor.editor),
  ).toBe(true);
});

// Hai đơn vị đếm (03 §4 KT-ED-07): mục tách theo khoảng trắng, và từ theo Intl.Segmenter("vi").
function countWords(text) {
  const segmenter = new Intl.Segmenter("vi", { granularity: "word" });
  let segmented = 0;
  for (const part of segmenter.segment(text))
    if (part.isWordLike) segmented += 1;
  return {
    whitespace: text.split(/\s+/).filter(Boolean).length,
    segmenter: segmented,
  };
}

// Chương mẫu trên 20.000 từ: đoạn Việt có dấu, xen tiêu đề, dấu phân cảnh, đậm, nghiêng và đoạn Đông Á.
// Đếm trên văn bản đã ghép của từng khối (B04-4), sinh dư MARGIN từ để không sát ngưỡng.
const MARGIN = 300;
function longChapter(targetWords) {
  const sentences = [
    "Gió chướng về sớm hơn mọi năm, tre gõ vào nhau khô khốc ngoài hiên.",
    "Hạnh nghe tiếng sóng dồn dưới chân cầu Bến Gió, đếm từng nhịp như đếm điều không muốn nói.",
    "“Ừ, ngủ đi,” bà thì thầm, ánh đèn dầu lay ở khoé mắt.",
    "Đường làng ướt đẫm, những bước chân để lại vệt bùn đỏ quạch.",
  ];
  const content = [];
  const total = { whitespace: 0, segmenter: 0 };
  const add = (node) => {
    content.push(node);
    const text = (node.content ?? []).map((child) => child.text).join("");
    const counted = countWords(text);
    total.whitespace += counted.whitespace;
    total.segmenter += counted.segmenter;
  };
  let index = 0;
  while (Math.min(total.whitespace, total.segmenter) < targetWords + MARGIN) {
    if (index % 40 === 0) {
      add({
        type: "heading",
        attrs: { level: 2, id: `h-${index}` },
        content: [{ type: "text", text: `Cảnh ${index / 40 + 1}` }],
      });
    } else if (index % 40 === 20) {
      add({ type: "sceneBreak" });
    }
    const plain = sentences
      .map((_, i) => sentences[(index + i) % sentences.length])
      .join(" ");
    add({
      type: "paragraph",
      attrs: { id: `p-${index}` },
      content: [
        { type: "text", text: `${plain} ` },
        { type: "text", marks: [{ type: "bold" }], text: "Bến Gió" },
        { type: "text", text: " và " },
        { type: "text", marks: [{ type: "italic" }], text: "mùa nước nổi" },
        { type: "text", text: index % 10 === 0 ? ". 風が強く吹いた夜。" : "." },
      ],
    });
    index += 1;
  }
  return { content: { type: "doc", content }, blocks: content.length };
}

// Nghiệm thu P-B04: nạp chương 20.000 từ và đo thời gian một giao dịch gõ.
test("loads a 20,000 word chapter and measures one typing transaction", async ({
  page,
}, testInfo) => {
  const chapter = longChapter(20000);
  expectValidContent(chapter.content);

  await page.goto("/");
  const loadMs = await page.evaluate(async (content) => {
    const { createDocEditor } =
      await import("/src/lib/editor/create-editor.ts");
    const host = document.createElement("div");
    document.body.append(host);
    const start = performance.now();
    window.docEditor = createDocEditor({
      element: host,
      content,
      label: "editor",
      lang: "vi",
    });
    return performance.now() - start;
  }, chapter.content);

  // Hồi quy B04-4: đếm trên văn bản đã ghép của Doc đã nạp, theo hai đơn vị.
  const counted = countWords(
    await page.evaluate(() =>
      window.docEditor.editor.getText({ blockSeparator: "\n" }),
    ),
  );
  expect(counted.whitespace).toBeGreaterThanOrEqual(20000);
  expect(counted.segmenter).toBeGreaterThanOrEqual(20000);

  // Đặt con trỏ giữa chương rồi đo từ keydown tới lúc giao dịch đã áp vào DOM.
  await page.evaluate(() => {
    const { editor } = window.docEditor;
    const middle = Math.floor(editor.state.doc.content.size / 2);
    editor.commands.setTextSelection(middle);
    editor.commands.focus();
    window.typingSamples = [];
    let pressedAt = 0;
    editor.view.dom.addEventListener(
      "keydown",
      () => {
        pressedAt = performance.now();
      },
      { capture: true },
    );
    editor.on("transaction", ({ transaction }) => {
      if (transaction.docChanged && pressedAt > 0) {
        window.typingSamples.push(performance.now() - pressedAt);
        pressedAt = 0;
      }
    });
  });
  // Tiptap dời focus() sang khung hình sau: chờ vùng viết nhận focus rồi mới gõ, kẻo mất phím đầu.
  await page.waitForFunction(() => window.docEditor.editor.view.hasFocus());
  // ProseMirror đọc chữ gõ từ DOM bất đồng bộ: chờ giao dịch của phím này trước khi bấm phím sau,
  // để mỗi mẫu đo đúng một phím.
  let pressed = 0;
  for (const key of "giochuong".repeat(4)) {
    await page.keyboard.press(key);
    pressed += 1;
    await page.waitForFunction(
      (count) => window.typingSamples.length >= count,
      pressed,
      { polling: 10, timeout: 5000 },
    );
  }
  const samples = await page.evaluate(() =>
    [...window.typingSamples].sort((a, b) => a - b),
  );
  expect(samples).toHaveLength(36);
  const median = samples[Math.floor(samples.length / 2)];
  const max = samples[samples.length - 1];

  const content = await getContent(page);
  expectValidContent(content);

  const report = `words_whitespace=${counted.whitespace} words_segmenter=${counted.segmenter} blocks=${chapter.blocks} load_ms=${loadMs.toFixed(1)} typing_median_ms=${median.toFixed(2)} typing_max_ms=${max.toFixed(2)} samples=${samples.length}`;
  testInfo.annotations.push({ type: "measurement", description: report });
  console.log(`P-B04 long chapter: ${report}`);
});

// ---- Duyệt vòng 2 (quyết định 05/12, vòng 2) ----
// Bất biến của hardBreak:
//   HB1 định dạng qua chỗ xuống dòng: chữ mang dấu, hardBreak không mang, cây đạt schema; hoàn tác về cây cũ;
//   HB2 dán HTML có định dạng bao cả chỗ <br>: như HB1;
//   HB3 định dạng đang bật ở con trỏ giữ qua lần xuống dòng chủ ý;
//   HB4 xuất rồi nạp lại cây có hardBreak cạnh chữ định dạng cho cùng cây.
const BOLD_ITALIC = [{ type: "bold" }, { type: "italic" }];

test("formats across a line break without marks on the break", async ({
  page,
}) => {
  await mountEditor(page);
  await page.keyboard.insertText("Dòng một");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.insertText("Dòng hai");
  const plain = await getContent(page);
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("ControlOrMeta+b");
  await page.keyboard.press("ControlOrMeta+i");
  const formatted = await getContent(page);
  expectValidContent(formatted);
  expect(stripIds(formatted).content[0].content).toEqual([
    { type: "text", marks: BOLD_ITALIC, text: "Dòng một" },
    { type: "hardBreak" },
    { type: "text", marks: BOLD_ITALIC, text: "Dòng hai" },
  ]);

  await page.keyboard.press("ControlOrMeta+z");
  await page.keyboard.press("ControlOrMeta+z");
  const undone = await getContent(page);
  expectValidContent(undone);
  expect(undone).toEqual(plain);
});

test("pastes formatting around a line break without marks on the break", async ({
  page,
}) => {
  await mountEditor(page);
  await paste(page, {
    "text/html": "<p><strong><em>Dòng một<br>Dòng hai</em></strong></p>",
    "text/plain": "Dòng một\nDòng hai",
  });
  const content = await getContent(page);
  expectValidContent(content);
  expect(stripIds(content).content[0].content).toEqual([
    { type: "text", marks: BOLD_ITALIC, text: "Dòng một" },
    { type: "hardBreak" },
    { type: "text", marks: BOLD_ITALIC, text: "Dòng hai" },
  ]);
});

test("keeps active formatting after an intentional line break", async ({
  page,
}) => {
  await mountEditor(page);
  await page.keyboard.press("ControlOrMeta+i");
  await page.keyboard.insertText("Dòng một");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.insertText("Dòng hai");
  const content = await getContent(page);
  expectValidContent(content);
  expect(stripIds(content).content[0].content).toEqual([
    { type: "text", marks: [{ type: "italic" }], text: "Dòng một" },
    { type: "hardBreak" },
    { type: "text", marks: [{ type: "italic" }], text: "Dòng hai" },
  ]);
});

test("reloads formatted line breaks unchanged", async ({ page }) => {
  await mountEditor(page);
  await page.keyboard.insertText("Dòng một");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.insertText("Dòng hai");
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("ControlOrMeta+b");
  const exported = await getContent(page);
  await page.evaluate((json) => window.docEditor.setContent(json), exported);
  const reloaded = await getContent(page);
  expectValidContent(reloaded);
  expect(reloaded).toEqual(exported);
});

// Bất biến của chế độ chọn dấu phân cảnh (Q3):
//   SB1 gõ khi một dấu đang chọn không xóa dấu nào; chữ vào đầu đoạn chữ sau, không có thì cuối
//       đoạn chữ trước; hai bên đều là dấu thì vào đoạn chữ kế tiếp, không có thì một đoạn mới
//       ngay sau dấu đang chọn; cây đạt schema;
//   SB2 như SB1 khi gõ qua IME, chữ đúng một lần;
//   SB3 dấu ở đầu Doc, cuối Doc, Doc chỉ có dấu;
//   SB4 Delete hoặc Backspace khi dấu đang chọn chỉ xóa dấu đó;
//   SB5 một lần hoàn tác trả lại cây trước khi gõ.
const para = (id, text) => ({
  type: "paragraph",
  attrs: { id },
  content: [{ type: "text", text }],
});
const BREAK = { type: "sceneBreak" };
const RUN = {
  type: "doc",
  content: [
    para("p-truoc", "Trước"),
    BREAK,
    BREAK,
    BREAK,
    para("p-sau", "Sau"),
  ],
};
const breaks = (content) =>
  content.content.filter((node) => node.type === "sceneBreak").length;

// Chọn dấu thứ index bằng chuột, như tác giả bấm vào dấu.
async function selectBreak(page, index) {
  await page.locator(".ProseMirror hr").nth(index).click();
  expect(
    await page.evaluate(
      () => window.docEditor.editor.state.selection.node?.type.name,
    ),
  ).toBe("sceneBreak");
}

test("types beside the middle of three selected scene breaks", async ({
  page,
}) => {
  await mountEditor(page, RUN);
  await selectBreak(page, 1);
  await page.keyboard.press("x");
  const content = await getContent(page);
  expectValidContent(content);
  expect(types(content)).toEqual([
    "paragraph",
    "sceneBreak",
    "sceneBreak",
    "sceneBreak",
    "paragraph",
  ]);
  expect(getTextOf(content, 4)).toBe("xSau");
  await page.keyboard.press("y");
  expect(getTextOf(await getContent(page), 4)).toBe("xySau");
});

test("composes beside the middle of three selected scene breaks", async ({
  page,
}) => {
  await mountEditor(page, RUN);
  await selectBreak(page, 1);
  const client = await page.context().newCDPSession(page);
  await compose(client, ["c", "ch", "chư", "chữ"], "chữ");
  const content = await getContent(page);
  expectValidContent(content);
  expect(breaks(content)).toBe(3);
  expect(getTextOf(content, 4)).toBe("chữSau");
});

test("types beside a selected scene break at either end of the doc", async ({
  page,
}) => {
  await mountEditor(page, {
    type: "doc",
    content: [BREAK, para("p-sau", "Sau")],
  });
  await selectBreak(page, 0);
  await page.keyboard.press("x");
  let content = await getContent(page);
  expectValidContent(content);
  expect(types(content)).toEqual(["sceneBreak", "paragraph"]);
  expect(getTextOf(content, 1)).toBe("xSau");

  await page.evaluate((json) => window.docEditor.setContent(json), {
    type: "doc",
    content: [para("p-truoc", "Trước"), BREAK],
  });
  await selectBreak(page, 0);
  await page.keyboard.press("x");
  content = await getContent(page);
  expectValidContent(content);
  expect(types(content)).toEqual(["paragraph", "sceneBreak"]);
  expect(getTextOf(content, 0)).toBe("Trướcx");

  // Dấu cuối Doc nằm sau một dấu khác: không có đoạn chữ kề hay kế tiếp, tạo đoạn mới cuối Doc.
  await page.evaluate((json) => window.docEditor.setContent(json), {
    type: "doc",
    content: [para("p-truoc", "Trước"), BREAK, BREAK],
  });
  await selectBreak(page, 1);
  await page.keyboard.press("x");
  content = await getContent(page);
  expectValidContent(content);
  expect(types(content)).toEqual([
    "paragraph",
    "sceneBreak",
    "sceneBreak",
    "paragraph",
  ]);
  expect(getTextOf(content, 3)).toBe("x");
});

test("creates a paragraph when only scene breaks surround the selection", async ({
  page,
}) => {
  await mountEditor(page, { type: "doc", content: [BREAK, BREAK] });
  await selectBreak(page, 0);
  await page.keyboard.press("x");
  const content = await getContent(page);
  expectValidContent(content);
  expect(types(content)).toEqual(["sceneBreak", "paragraph", "sceneBreak"]);
  expect(getTextOf(content, 1)).toBe("x");

  await page.keyboard.press("ControlOrMeta+z");
  expect(stripIds(await getContent(page))).toEqual({
    type: "doc",
    content: [BREAK, BREAK],
  });
});

test("deletes only the selected scene break", async ({ page }) => {
  for (const key of ["Delete", "Backspace"]) {
    await mountEditor(page, RUN);
    await selectBreak(page, 1);
    await page.keyboard.press(key);
    const content = await getContent(page);
    expectValidContent(content);
    expect(types(content)).toEqual([
      "paragraph",
      "sceneBreak",
      "sceneBreak",
      "paragraph",
    ]);
    expect(stripIds(content).content[0]).toEqual(stripIds(RUN.content[0]));
    expect(stripIds(content).content[3]).toEqual(stripIds(RUN.content[4]));
  }
});

test("undoes typing beside a selected scene break in one step", async ({
  page,
}) => {
  await mountEditor(page, RUN);
  await selectBreak(page, 1);
  await page.keyboard.press("x");
  await page.keyboard.press("ControlOrMeta+z");
  const content = await getContent(page);
  expectValidContent(content);
  expect(content).toEqual(RUN);
});

async function mountEditorComponent(page, content) {
  await page.goto("/");
  await page.evaluate(async (initial) => {
    const source = await (
      await fetch("/src/lib/editor/DocEditor.svelte")
    ).text();
    // Dùng đúng bản svelte mà thành phần đã biên dịch nạp, để mount và props cùng một runtime.
    const runtime = (name) =>
      source.match(
        new RegExp(`from "(/node_modules/[^"]*/${name}\\.js[^"]*)"`),
      )[1];
    const { mount, flushSync } = await import(runtime("svelte"));
    const { proxy } = await import(runtime("svelte_internal_client"));
    const { default: Component } =
      await import("/src/lib/editor/DocEditor.svelte");
    const host = document.createElement("div");
    document.body.append(host);
    const props = proxy({
      content: initial,
      label: "editor",
      lang: "vi",
      sceneBreakBackspace: "delete",
    });
    const component = mount(Component, { target: host, props });
    flushSync();
    window.docEditor = component.docEditor();
    window.mountComponent = mount;
    window.clearProp = () => {
      props.sceneBreakBackspace = undefined;
      flushSync();
    };
  }, content);
  return page.getByRole("textbox", { name: "editor" });
}

// Nên sửa vòng 2: bỏ prop sceneBreakBackspace của thành phần Svelte thì về mặc định select.
test("falls back to select when the component prop is cleared", async ({
  page,
}) => {
  await mountEditorComponent(page, SCENE);
  await page.evaluate(() => window.clearProp());
  await page.getByRole("textbox", { name: "editor" }).click();
  await caretAt(page, "start-after");
  await page.keyboard.press("Backspace");
  expect(types(await getContent(page))).toEqual([
    "paragraph",
    "sceneBreak",
    "paragraph",
  ]);
});

// Dấu thao tác cho nhật ký (phiếu P-B14; 17 §6.6, bất biến 1–4): loại, số tiếng thêm/bỏ.
const takeMarks = (page) =>
  page.evaluate(() => {
    const marks = window.marks.map(({ kind, added, removed }) => [
      kind,
      added,
      removed,
    ]);
    window.marks = [];
    return marks;
  });

// Nghiệm thu P-B14: gõ trong lúc IME đang soạn không sinh dấu; chốt IME sinh một dấu `typing`.
test("an IME composition gives no mark until it commits, then one typing mark", async ({
  page,
}) => {
  await mountEditor(page);
  const client = await page.context().newCDPSession(page);
  for (const text of ["t", "ti", "tie", "tiê", "tiế", "tiến", "tiếng"]) {
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  }
  expect(await takeMarks(page)).toEqual([]);
  await client.send("Input.insertText", { text: "tiếng" });
  await expect.poll(() => page.evaluate(() => window.marks.length)).toBe(1);
  expect(await takeMarks(page)).toEqual([["typing", 1, 0]]);
  expect(await getText(page)).toBe("tiếng");
});

// P-B14, bất biến 1–2 và 4: mỗi giao dịch đã chốt một dấu; gõ thêm chữ trong một tiếng và thay một tiếng bằng
// một tiếng cho 0/0; xóa, dán, hoàn tác đúng loại; đổi định dạng không cho dấu.
test("each committed transaction gives one mark of the right kind", async ({
  page,
}) => {
  await mountEditor(page);
  await page.keyboard.type("Xin");
  expect(await takeMarks(page)).toEqual([
    ["typing", 1, 0],
    ["typing", 0, 0],
    ["typing", 0, 0],
  ]);
  await page.keyboard.type(" mèo");
  expect(await takeMarks(page)).toEqual([
    ["typing", 0, 0],
    ["typing", 1, 0],
    ["typing", 0, 0],
    ["typing", 0, 0],
  ]);
  // Chọn "mèo" rồi gõ "c": thay vùng chọn bằng gõ là `typing`, một tiếng thay một tiếng.
  for (let i = 0; i < 3; i += 1) await page.keyboard.press("Shift+ArrowLeft");
  await page.keyboard.type("c");
  expect(await takeMarks(page)).toEqual([["typing", 0, 0]]);
  await page.keyboard.press("Backspace");
  expect(await takeMarks(page)).toEqual([["delete", 0, 1]]);
  await paste(page, { "text/plain": "Hà Nội, 2026" });
  expect(await takeMarks(page)).toEqual([["paste", 2, 0]]);
  // Hoàn tác và làm lại: một giao dịch, một dấu `undo` (lịch sử có thể gộp nhiều bước gõ liền nhau).
  const kinds = async () => (await takeMarks(page)).map(([kind]) => kind);
  await page.keyboard.press("ControlOrMeta+z");
  expect(await kinds()).toEqual(["undo"]);
  await page.keyboard.press("ControlOrMeta+Shift+z");
  expect(await kinds()).toEqual(["undo"]);
  // Đổi định dạng không đổi văn bản: không có dấu, kể cả khi hoàn tác bước định dạng đó.
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("ControlOrMeta+b");
  await page.keyboard.press("ControlOrMeta+z");
  expect(await takeMarks(page)).toEqual([]);
});

// Duyệt vòng 1 #93 C1 (17 §6.6 bất biến 2): gõ đè vùng chọn là `typing` dù chữ gõ trùng chữ đầu vùng chọn;
// phân loại theo sự kiện nhập, không so chuỗi đầu/cuối.
test("typing over a selection that keeps its first letter is typing", async ({
  page,
}) => {
  await mountEditor(page);
  await page.keyboard.type("mèo");
  await takeMarks(page);
  for (let i = 0; i < 3; i += 1) await page.keyboard.press("Shift+ArrowLeft");
  await page.keyboard.type("m");
  expect(await getText(page)).toBe("m");
  expect(await takeMarks(page)).toEqual([["typing", 0, 0]]);
  // Xóa vùng chọn bằng phím vẫn là `delete`.
  await page.keyboard.press("Shift+ArrowLeft");
  await page.keyboard.press("Delete");
  expect(await takeMarks(page)).toEqual([["delete", 0, 1]]);
});

// Duyệt vòng 1 #93 B14-Q4: Enter tách khối là `typing` theo vùng chạm; chèn dấu phân cảnh và đổi kiểu khối
// bằng lệnh là thao tác cấu trúc, không cho dấu.
test("enter is typing, scene breaks and block types give no mark", async ({
  page,
}) => {
  await mountEditor(page);
  await page.keyboard.type("Gióbấc");
  await takeMarks(page);
  for (let i = 0; i < 3; i += 1) await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Enter");
  // "Gióbấc" thành "Gió" và "bấc": vùng chạm từ một tiếng thành hai (17 §6.6 bất biến 3–4).
  expect(await takeMarks(page)).toEqual([["typing", 1, 0]]);
  const changes = await page.evaluate(() => window.changes.length);
  await page.evaluate(() => window.docEditor.insertSceneBreak());
  await page.evaluate(() => window.docEditor.setHeading(2));
  await page.evaluate(() => window.docEditor.setParagraph());
  await expect
    .poll(() => page.evaluate(() => window.changes.length))
    .toBe(changes + 3);
  expect(await takeMarks(page)).toEqual([]);
});

// Duyệt vòng 2 #93, 17 §6.6 bất biến 9: hoàn tác, làm lại chỉ gỡ hay chèn dấu phân cảnh, đổi kiểu khối thì không
// cho dấu; hoàn tác tách khối (Enter) vẫn cho `undo`.
test("undoing a structure-only change gives no mark", async ({ page }) => {
  await mountEditor(page);
  await page.keyboard.type("mèo chó");
  for (let i = 0; i < 3; i += 1) await page.keyboard.press("ArrowLeft");
  await takeMarks(page);
  await page.evaluate(() => window.docEditor.insertSceneBreak());
  expect(await takeMarks(page)).toEqual([]);
  await page.keyboard.press("ControlOrMeta+z");
  expect(await getText(page)).toBe("mèo chó");
  expect(await takeMarks(page)).toEqual([]);
  await page.keyboard.press("ControlOrMeta+Shift+z");
  expect(await takeMarks(page)).toEqual([]);
  await page.keyboard.press("ControlOrMeta+z");
  await page.evaluate(() => window.docEditor.setHeading(2));
  await page.keyboard.press("ControlOrMeta+z");
  expect(await takeMarks(page)).toEqual([]);
  await page.keyboard.press("Enter");
  expect((await takeMarks(page)).map(([kind]) => kind)).toEqual(["typing"]);
  await page.keyboard.press("ControlOrMeta+z");
  expect((await takeMarks(page)).map(([kind]) => kind)).toEqual(["undo"]);
});

// Mẫu Clipboard HTML kiểu Word có hai cấp danh sách và định dạng ngoài lược đồ.
const WORD_CLIPBOARD = {
  "text/html": `<html xmlns:o="urn:schemas-microsoft-com:office:office"><head>
    <style>.MsoNormal { color: red }</style></head><body>
    <!--StartFragment--><p class="MsoNormal"><span style="font-style:italic">e\u0302\u0301\u00a0Việt</span></p>
    <ol><li>Cầu Bến Gió<ul><li><a href="https://example.com/">Bến\u202fGió</a></li></ul></li>
    <li><u>Gia đình 👩‍👩‍👧\u2007về</u></li></ol>
    <blockquote><p><s>Đêm xuống.</s></p></blockquote>
    <p><span style="color:red">Về nhà.</span></p><!--EndFragment-->
    </body></html>`,
};

test("P-B25 keeps Word text and allowed marks within the published schema", async ({
  page,
}) => {
  await mountEditor(page);
  await paste(page, WORD_CLIPBOARD);
  const content = await getContent(page);
  expectValidContent(content);
  const paragraphs = stripIds(content).content;
  expect(paragraphs).toEqual(
    [
      ["e\u0302\u0301\u00a0Việt", { type: "italic" }],
      ["Cầu Bến Gió"],
      // P-F07: liên kết, gạch chân, gạch ngang được giữ.
      [
        "Bến\u202fGió",
        { type: "link", attrs: { href: "https://example.com/" } },
      ],
      ["Gia đình 👩‍👩‍👧\u2007về", { type: "underline" }],
      ["Đêm xuống.", { type: "strike" }],
      ["Về nhà."],
    ].map(([text, ...marks]) => ({
      type: "paragraph",
      content: [
        {
          type: "text",
          text,
          ...(marks.length > 0 ? { marks } : {}),
        },
      ],
    })),
  );
  await page.evaluate((json) => window.docEditor.setContent(json), content);
  expect(await getContent(page)).toEqual(content);
});

test("P-B25 pastes literal text and keeps a blank line and tabs", async ({
  page,
}) => {
  await mountEditor(page);
  await paste(
    page,
    {
      "text/html": "<p><strong>HTML</strong></p>",
      "text/plain": "A\tB\r\n\r\ne\u0302\u0301\u00a0👩‍👩‍👧",
    },
    true,
  );
  const content = await getContent(page);
  expectValidContent(content);
  expect(stripIds(content).content).toEqual([
    { type: "paragraph", content: [{ type: "text", text: "A\tB" }] },
    { type: "paragraph" },
    {
      type: "paragraph",
      content: [{ type: "text", text: "e\u0302\u0301\u00a0👩‍👩‍👧" }],
    },
  ]);
});

test("P-B25 pastes only text when the clipboard offers only HTML", async ({
  page,
}) => {
  await mountEditor(page);
  await paste(
    page,
    {
      "text/html":
        "<h2><strong>Chữ đậm</strong></h2><p></p><p><i>Chữ nghiêng</i></p>",
    },
    true,
  );
  const content = await getContent(page);
  expectValidContent(content);
  expect(stripIds(content).content).toEqual([
    { type: "paragraph", content: [{ type: "text", text: "Chữ đậm" }] },
    { type: "paragraph" },
    { type: "paragraph", content: [{ type: "text", text: "Chữ nghiêng" }] },
  ]);
});

for (const { name, clipboard, plain } of [
  {
    name: "lone surrogate in plain text",
    clipboard: { "text/plain": "Y\ud800" },
  },
  { name: "NUL in plain text", clipboard: { "text/plain": "Y\0" } },
  {
    name: "control in HTML text",
    clipboard: { "text/html": "<p>Y\u0085</p>" },
  },
  {
    name: "encoded control in HTML text",
    clipboard: { "text/html": "<p>Y&#x81;</p>" },
  },
  { name: "NUL in HTML text", clipboard: { "text/html": "<p>Y\0</p>" } },
  {
    name: "invalid plain text with valid HTML",
    clipboard: { "text/html": "<p>Hợp lệ</p>", "text/plain": "Y\0" },
    plain: true,
  },
]) {
  test(`P-B25 rejects ${name} before replacing a selection`, async ({
    page,
  }) => {
    await mountEditor(page);
    await page.keyboard.insertText("X");
    await page.evaluate(() => {
      window.docEditor.editor.commands.setTextSelection({ from: 1, to: 2 });
      window.changes = [];
    });
    const before = await getContent(page);

    await paste(page, clipboard, plain);
    expect(await getContent(page)).toEqual(before);
    expect(await page.evaluate(() => window.changes)).toEqual([]);
    expect(
      await page.evaluate(() => window.docEditor.editor.state.selection.empty),
    ).toBe(false);
  });
}

test("P-B25 undoes each paste independently of typing and adjacent pastes", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date("2026-12-18T00:00:00Z"));
  await mountEditor(page);
  await page.keyboard.insertText("Trước ");
  const before = await getContent(page);
  await paste(page, { "text/html": "<em>e\u0302\u0301</em>" });
  const first = await getContent(page);
  await paste(page, { "text/plain": "\u00a0👩‍👩‍👧" });
  const second = await getContent(page);
  await page.keyboard.insertText(" sau");
  const after = await getContent(page);
  expectValidContent(after);
  expect(await getText(page)).toBe("Trước e\u0302\u0301\u00a0👩‍👩‍👧 sau");

  for (const expected of [second, first, before]) {
    await page.keyboard.press("ControlOrMeta+z");
    expect(await getContent(page)).toEqual(expected);
  }
  for (const expected of [first, second, after]) {
    await page.keyboard.press("ControlOrMeta+Shift+z");
    expect(await getContent(page)).toEqual(expected);
  }
});

test("P-B25 restores a multi-paragraph rich paste with the same block IDs", async ({
  page,
}) => {
  await mountEditor(page);
  await page.keyboard.insertText("Đoạn cũ");
  await page.keyboard.press("ControlOrMeta+a");
  const before = await getContent(page);
  await paste(page, { "text/html": "<p>Đoạn mới</p><p><i>Đoạn thêm</i></p>" });
  const after = await getContent(page);
  expectValidContent(after);
  expect(blockIds(after)).toHaveLength(2);
  expect(new Set(blockIds(after)).size).toBe(2);
  await page.keyboard.press("ControlOrMeta+z");
  expect(await getContent(page)).toEqual(before);
  await page.keyboard.press("ControlOrMeta+Shift+z");
  expect(await getContent(page)).toEqual(after);
});

const DECOMPOSED = "Trước e\u0302\u0301\u00a0👩‍👩‍👧";
const STARTING_DOC = {
  type: "doc",
  content: [{ type: "paragraph", content: [{ type: "text", text: "Gốc" }] }],
};
const plainParagraph = (text) =>
  text
    ? { type: "paragraph", content: [{ type: "text", text }] }
    : { type: "paragraph" };

async function writeHtmlClipboard(page, context, html) {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.evaluate(
    (value) =>
      navigator.clipboard.write([
        new ClipboardItem({
          "text/html": new Blob([value], { type: "text/html" }),
        }),
      ]),
    html,
  );
}

test("P-B25 R1 pastes HTML-only from the native keyboard shortcut", async ({
  page,
  context,
}) => {
  const area = await mountEditor(page, STARTING_DOC);
  const before = await getContent(page);
  await writeHtmlClipboard(
    page,
    context,
    `<p><i>${DECOMPOSED}</i></p><p></p><p>Sau</p>`,
  );
  await area.evaluate((element) => {
    window.pasteEvents = [];
    element.addEventListener(
      "paste",
      (event) => {
        if (event.isTrusted)
          window.pasteEvents.push([...event.clipboardData.types]);
      },
      true,
    );
  });

  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("ControlOrMeta+v");
  expect(await page.evaluate(() => window.pasteEvents[0])).toContain(
    "text/html",
  );
  expect((await getContent(page)).content[0].content[0].marks).toEqual([
    { type: "italic" },
  ]);
  await page.keyboard.press("ControlOrMeta+z");
  expect(await getContent(page)).toEqual(before);

  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("ControlOrMeta+Shift+v");
  expect(await page.evaluate(() => window.pasteEvents)).toHaveLength(2);
  await expect.poll(() => getText(page)).toBe(`${DECOMPOSED}\n\nSau`);
  const after = await getContent(page);
  expectValidContent(after);
  expect(stripIds(after).content).toEqual([
    plainParagraph(DECOMPOSED),
    plainParagraph(""),
    plainParagraph("Sau"),
  ]);
  await page.keyboard.press("ControlOrMeta+z");
  expect(await getContent(page)).toEqual(before);
  await page.keyboard.press("ControlOrMeta+Shift+z");
  expect(await getContent(page)).toEqual(after);
});

for (const browserHtml of [true, false]) {
  test(`P-B25 R1 keeps a blank paragraph from ${browserHtml ? "native editable HTML" : "an explicit empty paragraph"}`, async ({
    page,
  }) => {
    await mountEditor(page, STARTING_DOC);
    const before = await getContent(page);
    let html = `<p><strong>${DECOMPOSED}</strong></p><p></p><p>Sau</p>`;
    if (browserHtml) {
      await page.evaluate(() => {
        const source = document.createElement("div");
        source.id = "clipboard-source";
        source.contentEditable = "true";
        document.body.append(source);
        source.focus();
      });
      await page.keyboard.insertText(DECOMPOSED);
      await page.keyboard.press("Enter");
      await page.keyboard.press("Enter");
      await page.keyboard.insertText("Sau");
      html = await page.locator("#clipboard-source").innerHTML();
      expect(html).toContain("<div><br></div>");
      await page
        .locator("#clipboard-source")
        .evaluate((source) => source.remove());
    }
    await page.evaluate(() => {
      window.docEditor.editor.view.focus();
      window.docEditor.editor.commands.selectAll();
    });
    await paste(page, { "text/html": html }, true);
    const after = await getContent(page);
    expectValidContent(after);
    expect(stripIds(after).content).toEqual([
      plainParagraph(DECOMPOSED),
      plainParagraph(""),
      plainParagraph("Sau"),
    ]);
    await page.keyboard.press("ControlOrMeta+z");
    expect(await getContent(page)).toEqual(before);
    await page.keyboard.press("ControlOrMeta+Shift+z");
    expect(await getContent(page)).toEqual(after);
  });
}

test("P-B25 R1 leaves the selection when a copied separator has no plain content", async ({
  page,
  context,
}) => {
  await mountEditor(page, SCENE);
  await selectBreak(page, 0);
  const copied = await copySelection(page);
  expect(copied["text/html"]).toContain("<hr");
  expect(copied["text/plain"]).toBe("");
  await page.evaluate((content) => {
    window.docEditor.setContent(content);
    window.docEditor.editor.commands.selectAll();
    window.changes = [];
  }, STARTING_DOC);
  const before = await getContent(page);
  const selection = () =>
    page.evaluate(() => window.docEditor.editor.state.selection.toJSON());
  const beforeSelection = await selection();
  await paste(page, copied, true);
  expect(await getContent(page)).toEqual(before);
  expect(await selection()).toEqual(beforeSelection);
  expect(await page.evaluate(() => window.changes)).toEqual([]);
  await writeHtmlClipboard(page, context, copied["text/html"]);
  await page.evaluate(() => {
    const read = navigator.clipboard.read.bind(navigator.clipboard);
    navigator.clipboard.read = async () =>
      (await read()).map((item) => ({
        types: item.types,
        getType: async (type) => {
          const blob = await item.getType(type);
          return {
            text: async () => {
              const html = await blob.text();
              window.sceneClipboardRead = true;
              return html;
            },
          };
        },
      }));
    window.docEditor.editor.view.dom.addEventListener(
      "paste",
      (event) => {
        if (event.isTrusted)
          window.sceneNativeFormats = event.clipboardData.types.length;
      },
      { capture: true, once: true },
    );
  });
  await page.keyboard.press("ControlOrMeta+Shift+v");
  await expect
    .poll(() =>
      page.evaluate(
        () => !!window.sceneClipboardRead || window.sceneNativeFormats > 0,
      ),
    )
    .toBe(true);
  expect(await getContent(page)).toEqual(before);
  expect(await selection()).toEqual(beforeSelection);
  expect(await page.evaluate(() => window.changes)).toEqual([]);
});

for (const width of [760, 1200]) {
  test(
    `P-B25 R1 fits a pasted scene break between paragraphs at ${width}px`,
    { tag: width === 760 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 950 });
      const area = await mountEditorComponent(page, STARTING_DOC);
      await area.click();
      await page.keyboard.press("ControlOrMeta+a");
      await paste(page, { "text/html": "<p>Trước</p><hr><p>Sau</p>" });
      expect(types(await getContent(page))).toEqual([
        "paragraph",
        "sceneBreak",
        "paragraph",
      ]);
      const geometry = await area.evaluate((element) => {
        const [before, separator, after] = element.children;
        const bounds = element.getBoundingClientRect();
        const line = separator.getBoundingClientRect();
        return {
          centerOffset:
            (line.left + line.right - bounds.left - bounds.right) / 2,
          alignment: getComputedStyle(separator, "::after").textAlign,
          beforeGap: line.top - before.getBoundingClientRect().bottom,
          afterGap: after.getBoundingClientRect().top - line.bottom,
        };
      });
      expect(geometry.centerOffset).toBeCloseTo(0);
      expect(geometry.alignment).toBe("center");
      // 14 px mỗi phía theo T1 (phiếu P-E17).
      expect(geometry.beforeGap).toBeCloseTo(14);
      expect(geometry.afterGap).toBeCloseTo(14);
    },
  );
}

for (const denied of [false, true]) {
  test(`P-B25 R1 preserves the document when clipboard reading ${denied ? "is denied" : "finishes after an edit"}`, async ({
    page,
    context,
  }) => {
    const html = "<p>Chờ dán</p>";
    await mountEditor(page, STARTING_DOC);
    await writeHtmlClipboard(page, context, html);
    await page.evaluate((text) => {
      navigator.clipboard.read = () =>
        new Promise((resolve, reject) => {
          window.finishClipboard = (rejectRead) => {
            if (rejectRead) {
              reject(new DOMException("Permission denied", "NotAllowedError"));
            } else {
              resolve([
                {
                  types: ["text/html"],
                  getType: async () => ({ text: async () => text }),
                },
              ]);
            }
          };
        });
      window.docEditor.editor.commands.selectAll();
      window.changes = [];
    }, html);
    await page.keyboard.press("ControlOrMeta+Shift+v");
    await expect
      .poll(() => page.evaluate(() => typeof window.finishClipboard))
      .toBe("function");
    if (!denied) {
      await page.keyboard.insertText("Lượt gõ mới");
      await expect.poll(() => getText(page)).toBe("Lượt gõ mới");
    }
    const snapshot = () =>
      page.evaluate(() => ({
        content: window.docEditor.getContent(),
        selection: window.docEditor.editor.state.selection.toJSON(),
        changes: window.changes,
      }));
    const before = await snapshot();
    await page.evaluate(async (rejectRead) => {
      window.finishClipboard(rejectRead);
      await new Promise((resolve) => requestAnimationFrame(resolve));
    }, denied);
    expect(await snapshot()).toEqual(before);
  });
}

// Tìm và thay trong Chương (phiếu P-B74). Số ca theo Bảng ca của phiếu; phần so khớp thuần ở find-match.test.js.
const bold = (text) => ({ type: "text", text, marks: [{ type: "bold" }] });
const block = (id, ...parts) => ({
  type: "paragraph",
  attrs: { id },
  content: parts.map((part) =>
    typeof part === "string" ? { type: "text", text: part } : part,
  ),
});
const docOf = (...content) => ({ type: "doc", content });
const SOFT_BREAK = { type: "hardBreak" };

// Gọi lệnh của `docEditor.find`, trả giá trị của lệnh.
const finder = (page, method, ...args) =>
  page.evaluate(
    ([name, values]) => window.docEditor.find[name](...values),
    [method, args],
  );
const search = (page, query, matchCase = false) =>
  finder(page, "setQuery", query, matchCase);
// Số đếm kèm vị trí thật của chỗ đang xem trong Doc, để số đúng mà sai chỗ vẫn đỏ.
const position = (page) =>
  page.evaluate(() => {
    const { current, total } = window.docEditor.find.snapshot();
    const { view } = window.docEditor.editor;
    const hit = view.dom.querySelector(".find-current");
    return {
      count: `${current}/${total}`,
      at: hit === null ? null : view.posAtDOM(hit, 0),
    };
  });
// Thêm một đoạn ở đầu Doc; mọi vị trí sau đó dời `text.length + 2`.
const prependParagraph = (page, text) =>
  page.evaluate((value) => {
    const { state, view } = window.docEditor.editor;
    const paragraph = state.schema.nodes.paragraph.create(
      null,
      state.schema.text(value),
    );
    view.dispatch(state.tr.insert(0, paragraph));
  }, text);
const placeCaret = (page, from, to = from) =>
  page.evaluate(
    (range) => window.docEditor.editor.commands.setTextSelection(range),
    { from, to },
  );

test("P-B74 case 1 highlights the whole decomposed word and stores nothing", async ({
  page,
}) => {
  const word = "tiếng".normalize("NFD");
  const content = docOf(block("a", `một ${word} vang`));
  await mountEditor(page, content);
  await search(page, "tiếng");
  await expect(page.locator(".find-hit")).toHaveText([word]);
  expect(await getContent(page)).toEqual(content);
  expect(await page.evaluate(() => window.changes)).toEqual([]);
  await finder(page, "close");
  await expect(page.locator(".find-hit")).toHaveCount(0);
});

test("P-B74 case 5 replaces across formatting with the format of the first letter", async ({
  page,
}) => {
  await mountEditor(
    page,
    docOf(
      block("a", "Ông ", bold("Sáu"), " đi"),
      block("b", bold("Ông"), " Sáu về"),
    ),
  );
  await search(page, "ông sáu");
  // Đậm đang bật ở con trỏ không được dính vào chữ thay.
  await placeCaret(page, 1);
  await page.evaluate(() => window.docEditor.toggleBold());
  expect(await finder(page, "replaceAll", "ông Bảy")).toBe(2);
  expect(await getContent(page)).toEqual(
    docOf(block("a", "ông Bảy đi"), block("b", bold("ông Bảy"), " về")),
  );
});

for (const [name, content] of [
  ["6 across paragraphs", docOf(block("a", "gặp ông"), block("b", "Sáu"))],
  [
    "6 across paragraphs after a space",
    docOf(block("a", "gặp ông "), block("b", "Sáu")),
  ],
  ["15 across a line break", docOf(block("a", "ông", SOFT_BREAK, "Sáu"))],
  [
    "15 across a line break after a space",
    docOf(block("a", "ông ", SOFT_BREAK, "Sáu")),
  ],
  [
    "15 across a scene break",
    docOf(block("a", "ông"), { type: "sceneBreak" }, block("b", "Sáu")),
  ],
  [
    "15 across a scene break after a space",
    docOf(block("a", "ông "), { type: "sceneBreak" }, block("b", "Sáu")),
  ],
]) {
  test(`P-B74 case ${name} finds nothing`, async ({ page }) => {
    await mountEditor(page, content);
    await search(page, "ông Sáu");
    expect((await position(page)).count).toBe("0/0");
    // Chữ sau điểm ngắt vẫn tìm được đúng chỗ.
    await search(page, "sáu");
    await expect(page.locator(".find-current")).toHaveText("Sáu");
  });
}

for (const [before, after] of [
  ["aaa", "aaaaaa"],
  ["a-a-a", "aa-aa-aa"],
]) {
  test(`P-B74 case 7 replaces every match of ${before} once and undoes in one step`, async ({
    page,
  }) => {
    await mountEditor(page, docOf(block("a", before)));
    await search(page, "a");
    expect(await finder(page, "replaceAll", "aa")).toBe(3);
    expect(await getText(page)).toBe(after);
    expect(blockIds(await getContent(page))).toEqual(["a"]);
    await page.keyboard.press("Control+z");
    expect(await getText(page)).toBe(before);
  });
}

test("P-B74 cases 10 and 11 keep the same match while the text changes", async ({
  page,
}) => {
  await mountEditor(
    page,
    docOf(block("a", "Mở đầu."), block("b", "x1 x2 x3 x4")),
  );
  await placeCaret(page, 1);
  await search(page, "x");
  await finder(page, "next");
  await finder(page, "next");
  const third = await position(page);
  expect(third.count).toBe("3/4");

  await prependParagraph(page, "Gió.");
  expect(await position(page)).toEqual({ count: "3/4", at: third.at + 6 });
  await prependParagraph(page, "x.");
  expect(await position(page)).toEqual({ count: "4/5", at: third.at + 10 });
  await page.keyboard.press("Control+z");

  const now = await position(page);
  await page.evaluate(
    (at) =>
      window.docEditor.editor.commands.deleteRange({ from: at, to: at + 3 }),
    now.at,
  );
  // Chỗ kế trượt về đúng vị trí chỗ vừa xóa.
  expect((await position(page)).at).toBe(now.at);
  expect((await position(page)).count).toMatch(/^3\/3$/);
  await expect(page.locator(".find-current")).toHaveText("x");
  expect((await getText(page)).endsWith("x1 x2 x4")).toBe(true);
});

test("P-B74 steps through matches in both directions and wraps", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "x x x")));
  await placeCaret(page, 2);
  expect(await finder(page, "start")).toBe("");
  await search(page, "x");
  expect(await position(page)).toEqual({ count: "2/3", at: 3 });
  await finder(page, "next");
  await finder(page, "next");
  expect(await position(page)).toEqual({ count: "1/3", at: 1 });
  await finder(page, "previous");
  expect(await position(page)).toEqual({ count: "3/3", at: 5 });
  // Thay một chỗ thì sang chỗ kế, không dừng trong chữ vừa thay.
  await finder(page, "next");
  await finder(page, "replaceCurrent", "xx");
  expect(await position(page)).toEqual({ count: "3/4", at: 4 });
});

test("P-B74 case 12 a replace command leaves a read-only doc unchanged", async ({
  page,
}) => {
  const content = docOf(block("a", "ông Sáu"));
  await mountEditor(page, content);
  await page.evaluate(() => window.docEditor.editor.setEditable(false));
  await search(page, "sáu");
  expect((await position(page)).count).toBe("1/1");
  expect(await finder(page, "replaceCurrent", "Bảy")).toBe(0);
  expect(await finder(page, "replaceAll", "Bảy")).toBe(0);
  expect(await getContent(page)).toEqual(content);
});

test("P-B74 case 13 an empty replacement deletes the match and keeps the paragraph", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "Sáu"), block("b", "x")));
  await placeCaret(page, 1);
  await search(page, "Sáu");
  expect(await finder(page, "replaceCurrent", "")).toBe(1);
  expect(blockIds(await getContent(page))).toEqual(["a", "b"]);
  expect(await getText(page)).toBe("\nx");
});

test("P-B74 refuses a replacement with a control character or a lone surrogate", async ({
  page,
}) => {
  const content = docOf(block("a", "Sáu"));
  await mountEditor(page, content);
  await search(page, "Sáu");
  // Tạo ký tự trong trang: surrogate lẻ không đi qua được lớp truyền của bộ thử.
  const counts = await page.evaluate(() =>
    ["a\u0000", String.fromCharCode(0xd83d), "a\nb"].map((text) =>
      window.docEditor.find.replaceAll(text),
    ),
  );
  expect(counts).toEqual([0, 0, 0]);
  expect(await getContent(page)).toEqual(content);
});

test("P-B74 case 16 composing in the writing area freezes the count and blocks replacing", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "sau sau "), block("b", "sau")));
  await search(page, "sau");
  await placeCaret(page, 9);
  const client = await page.context().newCDPSession(page);
  for (const text of ["s", "sa", "sau"]) {
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
    expect((await position(page)).count).toMatch(/\/3$/);
  }
  await expect.poll(() => getText(page)).toBe("sau sau sau\nsau");
  expect(await finder(page, "replaceAll", "x")).toBe(0);
  expect(await finder(page, "replaceCurrent", "x")).toBe(0);
  expect(await getText(page)).toBe("sau sau sau\nsau");
  await client.send("Input.insertText", { text: "sau" });
  await expect.poll(async () => (await position(page)).count).toMatch(/\/4$/);
  expect(await finder(page, "replaceAll", "x")).toBe(4);
});

test("P-B74 case 18 typing next to a match and replacing are separate undo steps", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "a-a-a")));
  await search(page, "a");
  await placeCaret(page, 6);
  // Chữ gõ sát chỗ khớp cuối: gõ xa chỗ khớp thì lịch sử tự tách nhóm, không thử được gì.
  await page.keyboard.insertText("!");
  await finder(page, "replaceAll", "aa");
  await page.keyboard.insertText("?");
  expect(await getText(page)).toBe("aa-aa-aa!?");
  await page.keyboard.press("Control+z");
  expect(await getText(page)).toBe("aa-aa-aa!");
  await page.keyboard.press("Control+z");
  expect(await getText(page)).toBe("a-a-a!");
  await page.keyboard.press("Control+z");
  expect(await getText(page)).toBe("a-a-a");
});

test("P-B74 typing right after a replaced match is its own undo step", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "a-a-a")));
  await search(page, "a");
  await placeCaret(page, 6);
  await finder(page, "replaceAll", "aa");
  await page.keyboard.insertText("?");
  expect(await getText(page)).toBe("aa-aa-aa?");
  await page.keyboard.press("Control+z");
  expect(await getText(page)).toBe("aa-aa-aa");
  await page.keyboard.press("Control+z");
  expect(await getText(page)).toBe("a-a-a");
});

// Nghiệm thu P-C34 ca 3: gõ sát chỗ khớp ĐẦU. Lượt thay ghi từ cuối lên, nên lịch sử chỉ coi chữ gõ sát chỗ đầu là
// liền với lượt thay; gõ sát chỗ khớp cuối (ca trên) thì tự tách nhóm dù mã không khép nhóm.
test("P-B74 typing after Replace all takes two undos to get back", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "a-a-a")));
  await search(page, "a");
  await placeCaret(page, 2);
  expect(await finder(page, "replaceAll", "aa")).toBe(3);
  await page.keyboard.insertText("?");
  expect(await getText(page)).toBe("aa?-aa-aa");
  await page.keyboard.press("Control+z");
  expect(await getText(page)).toBe("aa-aa-aa");
  await page.keyboard.press("Control+z");
  expect(await getText(page)).toBe("a-a-a");
});

test("P-B74 case 19 the activity mark follows the replacement, not the last key", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "Ông Sáu gặp Ông Sáu xy")));
  await placeCaret(page, 23);
  await page.keyboard.press("Backspace");
  await placeCaret(page, 1);
  await search(page, "ông sáu");
  await finder(page, "replaceCurrent", "ông Bảy rồi");
  await finder(page, "replaceCurrent", "");
  expect(
    await page.evaluate(() =>
      window.marks.map(({ kind, added, removed }) => [kind, added, removed]),
    ),
  ).toEqual([
    ["delete", 0, 0],
    ["paste", 1, 0],
    ["delete", 0, 2],
  ]);
});

// P-E58 (17 §6.6, bất biến 2): lượt thay không phải chữ gõ, nên dấu là `paste`, thay bằng ô trống là `delete`.
const HANH_300 = docOf(
  ...Array.from({ length: 100 }, (_, i) =>
    block(`h${i}`, "Hạnh gặp Hạnh rồi Hạnh về"),
  ),
);

for (const [name, text, mark] of [
  ["case 1 adding a word gives one paste mark", "Bé Hạnh", ["paste", 300, 0]],
  [
    "case 3 a word for a word still gives a paste mark",
    "Liên",
    ["paste", 0, 0],
  ],
  ["case 4 an empty replacement stays a delete mark", "", ["delete", 0, 300]],
]) {
  test(`P-E58 ${name} for 300 matches`, async ({ page }) => {
    await mountEditor(page, HANH_300);
    await search(page, "hạnh");
    expect(await finder(page, "replaceAll", text)).toBe(300);
    expect(await takeMarks(page)).toEqual([mark]);
  });
}

test("P-E58 case 2 each single replacement gives its own paste mark", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "Hạnh gặp Hạnh rồi Hạnh về")));
  await search(page, "hạnh");
  for (let turn = 0; turn < 3; turn += 1) {
    expect(await finder(page, "replaceCurrent", "Bé Hạnh")).toBe(1);
    expect(await takeMarks(page)).toEqual([["paste", 1, 0]]);
  }
});

test("P-E58 case 5 a replacement between a Backspace and typing keeps its own kind", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "Hạnh về xy")));
  await search(page, "hạnh");
  await placeCaret(page, 11);
  await page.keyboard.press("Backspace");
  expect(await finder(page, "replaceCurrent", "Bé Hạnh")).toBe(1);
  await page.keyboard.type(" a");
  expect(await getText(page)).toBe("Bé Hạnh về x a");
  expect(await takeMarks(page)).toEqual([
    ["delete", 0, 0],
    ["paste", 1, 0],
    ["typing", 0, 0],
    ["typing", 1, 0],
  ]);
});

test("P-E58 case 6 undoing and redoing a replacement give undo marks", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "Hạnh gặp Hạnh")));
  await search(page, "hạnh");
  expect(await finder(page, "replaceAll", "Bé Hạnh")).toBe(2);
  await takeMarks(page);
  await page.keyboard.press("Control+z");
  expect(await getText(page)).toBe("Hạnh gặp Hạnh");
  await page.keyboard.press("Control+y");
  expect(await getText(page)).toBe("Bé Hạnh gặp Bé Hạnh");
  expect(await takeMarks(page)).toEqual([
    ["undo", 0, 2],
    ["undo", 2, 0],
  ]);
});

// Phần dưới chạy trên màn Soạn thảo thật với bộ lệnh mẫu.
const writing = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const bar = (page) => page.getByRole("search");
const findCount = (page) => bar(page).getByRole("status");
const findInput = (page) =>
  page.getByRole("textbox", { name: "Tìm trong tài liệu" });
const replaceInput = (page) => page.getByRole("textbox", { name: "Thay bằng" });
const barButton = (page, name) =>
  bar(page).getByRole("button", { name, exact: true });
const writingText = (page) =>
  writing(page).evaluate((dom) => dom.editor.getText({ blockSeparator: "\n" }));
const writingContent = (page) =>
  writing(page).evaluate((dom) => dom.editor.getJSON());
// Lệnh focus của Tiptap chạy ở khung hình kế: chờ focus rồi mới gõ.
async function select(page, from, to = from) {
  await writing(page).evaluate(
    (dom, range) => dom.editor.chain().focus().setTextSelection(range).run(),
    { from, to },
  );
  await expect(writing(page)).toBeFocused();
}
const saved = (page) =>
  page.locator("[data-status-save]").filter({ hasText: /đã lưu/i });
const GOAL = docOf(
  block("a", "Ông Sáu ra bến."),
  block("b", "Gặp ông Sáu. Ông Sáu cười."),
  block("c", "Ông Sáu về."),
);

async function openChapter(page, content) {
  await page.goto("/");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(writing(page)).toBeFocused();
  await writing(page).evaluate(
    (dom, next) => dom.editor.commands.setContent(next, { emitUpdate: true }),
    content,
  );
  await select(page, 1);
}

test("P-B74 goal: find, step, replace all after confirming, undo once", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await page.keyboard.press("Control+h");
  await expect(findInput(page)).toBeFocused();
  await expect(findCount(page)).toHaveText("Nhập chữ cần tìm");
  await page.keyboard.type("ông tư");
  await expect(findCount(page)).toHaveText(/^Không có kết quả trong .+/);
  await findInput(page).fill("ông sáu");
  await expect(findCount(page)).toHaveText(/^1 \/ 4 kết quả trong .+/);
  await page.keyboard.press("Enter");
  await expect(findCount(page)).toHaveText(/^2 \/ 4 /);
  await expect(page.locator(".find-current")).toHaveText("ông Sáu");
  await page.keyboard.press("Shift+Enter");
  await expect(findCount(page)).toHaveText(/^1 \/ 4 /);

  await replaceInput(page).fill("ông Bảy");
  await barButton(page, "Thay tất cả…").click();
  const dialog = page.getByRole("dialog", { name: "Thay tất cả?" });
  await expect(dialog).toContainText("Thay 4 chỗ «ông sáu»");
  await expect(dialog).toContainText(
    "3 chỗ có chữ cái đầu viết hoa hoặc viết thường",
  );
  await dialog.getByRole("button", { name: "Thay tất cả" }).click();
  await expect(dialog).toBeHidden();
  expect(await writingText(page)).toBe(
    "ông Bảy ra bến.\nGặp ông Bảy. ông Bảy cười.\nông Bảy về.",
  );
  await expect(bar(page)).toBeVisible();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Control+z");
  expect(await writingContent(page)).toEqual(GOAL);
});

test("P-B74 cancelling the confirmation changes nothing and keeps the bar", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await page.keyboard.press("Control+h");
  await findInput(page).fill("sáu");
  await barButton(page, "Thay tất cả…").click();
  await expect(page.getByRole("dialog")).toContainText("Xóa 4 chỗ «sáu»");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(bar(page)).toBeVisible();
  await expect(barButton(page, "Thay tất cả…")).toBeFocused();
  expect(await writingContent(page)).toEqual(GOAL);
});

test("P-B74 case 9 the Enter that commits a composed query does not step", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "sau sau s sau")));
  await page.keyboard.press("Control+h");
  await replaceInput(page).fill("x");
  await findInput(page).focus();
  const client = await page.context().newCDPSession(page);
  for (const text of ["s", "sa", "sau"]) {
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
    await expect(findInput(page)).toHaveValue(text);
    await expect(findCount(page)).toHaveText("Nhập chữ cần tìm");
  }
  // Phím Enter chốt chữ: Chromium báo keyCode 229 khi bộ gõ đang giữ phím.
  await client.send("Input.dispatchKeyEvent", {
    type: "rawKeyDown",
    key: "Enter",
    code: "Enter",
    windowsVirtualKeyCode: 229,
  });
  await client.send("Input.insertText", { text: "sau" });
  await expect(findCount(page)).toHaveText(/^1 \/ 3 /);
  await page.keyboard.press("Enter");
  await expect(findCount(page)).toHaveText(/^2 \/ 3 /);
});

// Phiếu P-E70, phần 2, hàng 6: Enter còn giữ khi nút vừa mờ không được chèn đoạn vào bài.
test("P-E70 holding Enter on the last replacement never reaches the text", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "sau đó")));
  await page.keyboard.press("Control+h");
  await findInput(page).fill("sau");
  await replaceInput(page).fill("x");
  await barButton(page, "Thay").focus();
  await page.keyboard.down("Enter");
  await expect(barButton(page, "Thay")).toBeDisabled();
  await page.waitForTimeout(100);
  for (let i = 0; i < 3; i += 1) await page.keyboard.down("Enter");
  expect(await writingText(page)).toBe("x đó");
  await expect(writing(page)).not.toBeFocused();
  await page.keyboard.up("Enter");
  await expect(writing(page)).toBeFocused();
  expect(await writingText(page)).toBe("x đó");
  await page.keyboard.press("Control+z");
  await expect.poll(() => writingText(page)).toBe("sau đó");
});

test("P-E70 holding Enter to confirm replacing all never reaches the text", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "sau sau")));
  await page.keyboard.press("Control+h");
  await findInput(page).fill("sau");
  // Chữ thay còn chứa chữ tìm: nút mở hộp vẫn sáng sau khi thay.
  await replaceInput(page).fill("sau x");
  await barButton(page, "Thay tất cả…").click();
  const dialog = page.getByRole("dialog", { name: "Thay tất cả?" });
  await dialog.getByRole("button", { name: "Thay tất cả" }).focus();
  await page.keyboard.down("Enter");
  await expect(dialog).toBeHidden();
  await page.waitForTimeout(100);
  for (let i = 0; i < 3; i += 1) await page.keyboard.down("Enter");
  await expect(dialog).toBeHidden();
  expect(await writingText(page)).toBe("sau x sau x");
  await page.keyboard.up("Enter");
  await expect(writing(page)).toBeFocused();
  expect(await writingText(page)).toBe("sau x sau x");
});

test("P-E70 replacing the last match with the mouse focuses the text at once", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "sau đó")));
  await page.keyboard.press("Control+h");
  await findInput(page).fill("sau");
  await replaceInput(page).fill("x");
  await barButton(page, "Thay").click();
  await expect(writing(page)).toBeFocused();
  expect(await writingText(page)).toBe("x đó");
});

for (const name of ["Tìm trong tài liệu", "Thay bằng"]) {
  test(`P-B74 case 9 nothing is replaced while composing in «${name}»`, async ({
    page,
  }) => {
    await openChapter(page, docOf(block("a", "sau sau")));
    await page.keyboard.press("Control+h");
    await findInput(page).fill("sau");
    await replaceInput(page).fill("x");
    const field = page.getByRole("textbox", { name });
    await field.focus();
    const client = await page.context().newCDPSession(page);
    await client.send("Input.imeSetComposition", {
      text: "o",
      selectionStart: 1,
      selectionEnd: 1,
    });
    // Bấm bằng mã để focus ở lại ô, bộ gõ còn đang ghép.
    await barButton(page, "Thay").evaluate((button) => button.click());
    expect(await writingText(page)).toBe("sau sau");
    await client.send("Input.insertText", { text: "" });
    await field.fill(name === "Thay bằng" ? "x" : "sau");
    await barButton(page, "Thay").click();
    expect(await writingText(page)).toBe("x sau");
  });
}

test("P-B74 case 12 a read-only chapter can be searched but offers no replacing", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await expect(saved(page)).toBeVisible();
  // Đặt tên Chương để kiểm tên đích ở ô đếm (ED-04); đặt lúc trang mới mở vì trang cũ còn ghi khi rời.
  await page.addInitScript(() => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    for (const chapter of state.chapters) chapter.title = "Cầu Bến Gió";
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  });
  // Mở lại đúng Chương đó với quyền chỉ đọc do bộ lệnh mẫu trả.
  await page.route("**/sample-commands.ts*", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const editable = "can_edit: options.readOnly !== true";
    expect(body).toContain(editable);
    await route.fulfill({
      response,
      body: body.replace(editable, "can_edit: false"),
    });
  });
  await page.reload();
  await expect(page.getByText("chỉ đọc ở khung này")).toBeVisible();
  // Tìm và thay là lệnh ghi nên không mở ở khung chỉ xem (P-B96); Tìm vẫn mở.
  await page.keyboard.press("Control+h");
  await expect(bar(page)).toHaveCount(0);
  await page.keyboard.press("Control+f");
  await findInput(page).fill("ông sáu");
  await expect(findCount(page)).toHaveText("1 / 4 kết quả trong Cầu Bến Gió");
  await expect(replaceInput(page)).toHaveCount(0);
  await expect(bar(page).getByRole("button", { name: /^Thay/ })).toHaveCount(0);
  await page.keyboard.press("Enter");
  await expect(findCount(page)).toHaveText(/^2 \/ 4 /);
  await page.keyboard.press("Escape");
  await expect(bar(page)).toHaveCount(0);
  expect(await writingContent(page)).toEqual(GOAL);
});

test("P-B74 case 14 autosave keeps the confirmation open and the replacement is saved and reopened", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await page.keyboard.press("Control+h");
  await findInput(page).fill("ông sáu");
  await replaceInput(page).fill("ông Bảy");
  await select(page, 1);
  await page.keyboard.insertText("A ");
  await expect(
    page.locator("[data-status-save]").filter({ hasText: "Đang sửa" }),
  ).toBeVisible();
  await barButton(page, "Thay tất cả…").click();
  const dialog = page.getByRole("dialog", { name: "Thay tất cả?" });
  await expect(dialog).toBeVisible();
  await expect(
    page.locator("[data-status-save]").filter({ hasText: /đã lưu/i }),
  ).toBeAttached();
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Thay tất cả" }).click();
  const expected = docOf(
    block("a", "A ông Bảy ra bến."),
    block("b", "Gặp ông Bảy. ông Bảy cười."),
    block("c", "ông Bảy về."),
  );
  expect(await writingContent(page)).toEqual(expected);
  await expect(
    page.locator("[data-status-save]").filter({ hasText: "Đang sửa" }),
  ).toBeVisible();
  await expect(saved(page)).toBeVisible();
  // Mở lại khi thanh còn đang tô: kho không được giữ dấu vết nào.
  await page.reload();
  await expect(writing(page)).toBeVisible();
  expect(await writingContent(page)).toEqual(expected);
  await expect(page.locator(".find-hit")).toHaveCount(0);
});

test("P-B74 case 18 undo from the page after confirming keeps the letter typed just before", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "a-a-a")));
  await page.keyboard.press("Control+h");
  await findInput(page).fill("a");
  await replaceInput(page).fill("aa");
  await select(page, 6);
  await page.keyboard.insertText("!");
  await barButton(page, "Thay tất cả…").click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Thay tất cả" })
    .click();
  await expect(writing(page)).toBeFocused();
  expect(await writingText(page)).toBe("aa-aa-aa!");
  await page.keyboard.press("Control+z");
  expect(await writingText(page)).toBe("a-a-a!");
});

// P-E58: đi hết đường trên màn thật, đọc lô `cfg_activity_mark` gửi xuống lõi. Lõi chỉ cộng `typing` vào chữ gõ.
test("P-E58 replacing 300 matches then typing 50 words sends 50 typed words", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  const ipc = sampleIpc(page.evaluate.bind(page));
  const sent = async () =>
    (await ipc.calls())
      .filter(({ command }) => command === "cfgActivityMark")
      .flatMap(({ req }) => req.marks);
  await openChapter(page, HANH_300);
  // Lượt nạp Chương của bộ thử cũng thành dấu: chờ nó gửi xong rồi mới đếm.
  await expect.poll(async () => (await sent()).length).toBeGreaterThan(0);
  const before = (await sent()).length;

  await page.keyboard.press("Control+h");
  await findInput(page).fill("hạnh");
  await replaceInput(page).fill("Bé Hạnh");
  // Chữ thay còn chứa «Hạnh», nên lượt «Thay tất cả» sau đó vẫn thay đủ 300 chỗ.
  await barButton(page, "Thay").click();
  await barButton(page, "Thay tất cả…").click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Thay tất cả" })
    .click();
  await expect(writing(page)).toBeFocused();
  const end = await writing(page).evaluate(
    (dom) => dom.editor.state.doc.content.size - 1,
  );
  await select(page, end);
  await page.keyboard.type(" gió".repeat(50));

  const fresh = async () => (await sent()).slice(before);
  await expect
    .poll(async () =>
      (await fresh())
        .filter(({ kind }) => kind === "typing")
        .reduce((sum, { added }) => sum + added, 0),
    )
    .toBe(50);
  const replaced = (await fresh()).filter(({ kind }) => kind !== "typing");
  expect(replaced.map(({ kind, added }) => [kind, added])).toEqual([
    ["paste", 1],
    ["paste", 300],
  ]);
});

test("P-B74 replacing one keeps focus on the button and its Ctrl+Z undoes the text", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await page.keyboard.press("Control+h");
  await findInput(page).fill("ông sáu");
  await replaceInput(page).fill("ông Bảy");
  await barButton(page, "Thay").click();
  await expect(barButton(page, "Thay")).toBeFocused();
  await expect(findCount(page)).toHaveText(/^1 \/ 3 /);
  await page.keyboard.press("Control+z");
  expect(await writingContent(page)).toEqual(GOAL);
  await expect(barButton(page, "Thay")).toBeFocused();
  // Trong ô chữ thì Ctrl+Z là của ô, bản văn giữ nguyên lượt thay.
  await barButton(page, "Thay").click();
  const replaced = await writingContent(page);
  await replaceInput(page).focus();
  await page.keyboard.press("Control+z");
  expect(await writingContent(page)).toEqual(replaced);
});

test("P-B74 case 20 seeds the query from the selection and Esc returns to the match", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  // «Sáu» thứ ba: đoạn b bắt đầu ở 18, «Gặp ông Sáu. Ông » dài 17.
  await select(page, 35, 38);
  await page.keyboard.press("Control+f");
  await expect(findInput(page)).toHaveValue("Sáu");
  await expect(findCount(page)).toHaveText(/^3 \/ 4 /);
  await expect(replaceInput(page)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(bar(page)).toHaveCount(0);
  await expect(page.locator(".find-hit")).toHaveCount(0);
  await expect(writing(page)).toBeFocused();
  expect(
    await writing(page).evaluate((dom) => {
      const { from, to } = dom.editor.state.selection;
      return [from, to];
    }),
  ).toEqual([35, 35]);

  await select(page, 5, 25);
  await page.keyboard.press("Control+f");
  await expect(findInput(page)).toHaveValue("");
  await expect(findCount(page)).toHaveText("Nhập chữ cần tìm");
});

test("P-B74 match case is a checkable menu item and Alt+C", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await page.keyboard.press("Control+f");
  await page.keyboard.type("ông Sáu");
  await expect(findCount(page)).toHaveText(/ \/ 4 /);
  await barButton(page, "Tùy chọn tìm").click();
  const item = page.getByRole("menuitemcheckbox", {
    name: /Phân biệt hoa thường/,
  });
  await expect(item).toBeFocused();
  await expect(item).toHaveAttribute("aria-checked", "false");
  await page.keyboard.press("Enter");
  await expect(findCount(page)).toHaveText(/^1 \/ 1 /);
  await bar(page)
    .getByRole("button", { name: /^Tùy chọn tìm/ })
    .click();
  await expect(item).toHaveAttribute("aria-checked", "true");
  // Esc đóng menu, chưa đóng thanh.
  await page.keyboard.press("Escape");
  await expect(item).toBeHidden();
  await expect(bar(page)).toBeVisible();
  await page.keyboard.press("Alt+c");
  await expect(findCount(page)).toHaveText(/ \/ 4 /);
});

for (const width of [1280, 480]) {
  test(
    `P-B74 the bar keeps its sizes, stays inside and never covers the match at ${width}px`,
    { tag: width === 480 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 600 });
      const lines = Array.from({ length: 60 }, (_, index) =>
        block(`p${index}`, index % 20 === 0 ? "Ông Sáu" : "Gió chướng về."),
      );
      await openChapter(page, docOf(...lines));
      await page.keyboard.press("Control+h");
      await findInput(page).fill("ông sáu");
      const box = async (locator) => await locator.boundingBox();
      expect((await box(findInput(page))).width).toBe(240);
      expect((await box(replaceInput(page))).width).toBe(192);
      for (let step = 0; step < 4; step += 1) {
        const frame = await box(bar(page));
        const hit = await box(page.locator(".find-current"));
        expect(frame.y).toBeGreaterThanOrEqual(0);
        expect(hit.y).toBeGreaterThanOrEqual(frame.y + frame.height);
        expect(hit.y + hit.height).toBeLessThanOrEqual(600);
        await page.keyboard.press("Enter");
      }
      const frame = await box(bar(page));
      const parts = await bar(page)
        .locator("input, button, [role=status]")
        .evaluateAll((nodes) =>
          nodes.map((node) => node.getBoundingClientRect().toJSON()),
        );
      for (const [index, part] of parts.entries()) {
        expect(part.left).toBeGreaterThanOrEqual(frame.x);
        expect(part.right).toBeLessThanOrEqual(frame.x + frame.width);
        for (const other of parts.slice(index + 1))
          expect(
            part.right <= other.left ||
              other.right <= part.left ||
              part.bottom <= other.top ||
              other.bottom <= part.top,
          ).toBe(true);
      }
    },
  );
}

// Phiếu P-B75: thanh định dạng trên màn Soạn thảo thật với bộ lệnh mẫu.
const formatBar = (page) =>
  page.getByRole("toolbar", { name: "Thanh định dạng" });
const tool = (page, name) =>
  formatBar(page).getByRole("button", { name, exact: true });
const styleTool = (page) =>
  formatBar(page).getByRole("button", { name: /^Kiểu đoạn/ });
const chooseItem = async (page, name) =>
  await page
    .getByRole("menu")
    .locator('[role^="menuitem"]')
    .filter({ hasText: name })
    .click();
const insertSymbol = async (page, name) => {
  await tool(page, "Chèn").click();
  await page.getByRole("menuitem", { name, exact: true }).click();
  await expect(page.getByRole("menu")).toHaveCount(0);
};
const setStyle = async (page, name) => {
  await styleTool(page).click();
  await page.getByRole("menuitemradio", { name, exact: true }).click();
};
const THREE = docOf(
  block("a", "Gió bấc về."),
  block("b", "Nghe tiếng tre."),
  block("c", "Đêm xuống."),
);
const marked = (text, ...marks) => ({
  type: "text",
  marks: marks.map((type) => ({ type })),
  text,
});

test("P-B75 goal: italic, heading and ✦ from the bar keep the caret and survive reopening", async ({
  page,
}) => {
  await openChapter(page, THREE);
  // «tiếng tre» ở đoạn thứ hai.
  const from = 13 + 1 + "Nghe ".length;
  await select(page, from, from + "tiếng tre".length);
  await tool(page, "Nghiêng").click();
  await expect(writing(page)).toBeFocused();
  await expect(tool(page, "Nghiêng")).toHaveAttribute("aria-pressed", "true");
  expect(
    await writing(page).evaluate((dom) => {
      const { from, to } = dom.editor.state.selection;
      return dom.editor.state.doc.textBetween(from, to);
    }),
  ).toBe("tiếng tre");

  await select(page, 3);
  await styleTool(page).click();
  await expect(writing(page)).toBeFocused();
  await page
    .getByRole("menuitemradio", { name: "Tiêu đề 1", exact: true })
    .click();
  await expect(writing(page)).toBeFocused();
  await expect(styleTool(page)).toHaveText(/Tiêu đề 1/);
  await insertSymbol(page, "Chèn sao bốn cánh");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("x");
  const expected = {
    type: "doc",
    content: [
      {
        type: "heading",
        attrs: { id: "a", level: 2 },
        content: [{ type: "text", text: "Gi✦xó bấc về." }],
      },
      {
        type: "paragraph",
        attrs: { id: "b" },
        content: [
          { type: "text", text: "Nghe " },
          marked("tiếng tre", "italic"),
          { type: "text", text: "." },
        ],
      },
      THREE.content[2],
    ],
  };
  expect(await writingContent(page)).toEqual(expected);
  expectValidContent(expected);
  await expect(saved(page)).toBeVisible();
  await page.reload();
  await expect(writing(page)).toBeVisible();
  expect(await writingContent(page)).toEqual(expected);
});

for (const [name, key] of [
  ["Đậm", "Control+b"],
  ["Nghiêng", "Control+i"],
]) {
  test(`P-B75 ${name} gives the same content as ${key}, undo and redo match their keys`, async ({
    page,
  }) => {
    await openChapter(page, THREE);
    await select(page, 1, 4);
    await page.keyboard.press(key);
    const formatted = await writingContent(page);
    expect(formatted).not.toEqual(THREE);
    await page.keyboard.press("Control+z");
    expect(await writingContent(page)).toEqual(THREE);
    await page.keyboard.press("Control+y");
    expect(await writingContent(page)).toEqual(formatted);
    await tool(page, "Hoàn tác").click();
    expect(await writingContent(page)).toEqual(THREE);
    await tool(page, "Làm lại").click();
    expect(await writingContent(page)).toEqual(formatted);
    // Lượt hoàn tác thứ hai trả vùng chọn rỗng, bằng phím hay bằng nút đều vậy (lịch sử của ProseMirror).
    await select(page, 1, 4);
    await tool(page, name).click();
    expect(await writingContent(page)).toEqual(THREE);
    await tool(page, name).click();
    expect(await writingContent(page)).toEqual(formatted);
  });
}

test("P-B75 undo and redo dim when there is nothing left", async ({ page }) => {
  await openChapter(page, THREE);
  await page.reload();
  await expect(writing(page)).toBeFocused();
  await expect(tool(page, "Hoàn tác")).toHaveAttribute("aria-disabled", "true");
  await expect(tool(page, "Làm lại")).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.type("x");
  await expect(tool(page, "Hoàn tác")).not.toHaveAttribute("aria-disabled");
  await tool(page, "Hoàn tác").click();
  await expect(tool(page, "Hoàn tác")).toHaveAttribute("aria-disabled", "true");
  await expect(tool(page, "Làm lại")).not.toHaveAttribute("aria-disabled");
});

test("P-B75 changing the style keeps paragraph ids, for one block and across blocks", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 3);
  await setStyle(page, "Tiêu đề 1");
  await setStyle(page, "Đoạn thường");
  expect(await writingContent(page)).toEqual(THREE);
  await select(page, 3, 16);
  await setStyle(page, "Tiêu đề 2");
  expect(blockIds(await writingContent(page))).toEqual(["a", "b", "c"]);
  await expect(styleTool(page)).toHaveText(/Tiêu đề 2/);
  await select(page, 3, 34);
  // Vùng chọn có hai kiểu thì không nhận kiểu nào.
  await expect(styleTool(page)).toHaveText(/Kiểu đoạn/);
  await page.keyboard.press("Control+Alt+2");
  expect(blockIds(await writingContent(page))).toEqual(["a", "b", "c"]);
  await expect(styleTool(page)).toHaveText(/Tiêu đề 1/);
});

test("P-B75 bold over three paragraphs undoes in one step", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await writing(page).evaluate((dom) => dom.editor.commands.selectAll());
  await tool(page, "Đậm").click();
  const bold = await writingContent(page);
  expect(
    bold.content.map((node) => node.content.map((text) => text.marks)),
  ).toEqual(Array(3).fill([[{ type: "bold" }]]));
  await page.keyboard.press("Control+z");
  expect(await writingContent(page)).toEqual(THREE);
});

test("P-B75 a partly bold selection counts as not bold and moving the caret updates the button", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 1, 4);
  await tool(page, "Đậm").click();
  const pressed = (value) =>
    expect(tool(page, "Đậm")).toHaveAttribute("aria-pressed", value);
  await pressed("true");
  await select(page, 1, 8);
  await pressed("false");
  await select(page, 3);
  await pressed("true");
  await select(page, 9);
  await pressed("false");
  // Kiểm vị trí sau từng phím: con trỏ phải tới chỗ mới thì trạng thái nút mới có nghĩa.
  const caretAtPos = (at) =>
    expect
      .poll(() =>
        writing(page).evaluate((dom) => dom.editor.state.selection.head),
      )
      .toBe(at);
  // Trong 200 ms sau khi có focus, ProseMirror coi con trỏ về đầu tài liệu là trình duyệt đặt lại vùng chọn và trả con
  // trỏ về chỗ cũ. Chờ qua khoảng đó rồi mới nhấn Home.
  await page.waitForTimeout(250);
  await page.keyboard.press("Home");
  await caretAtPos(1);
  await page.keyboard.press("ArrowRight");
  await caretAtPos(2);
  await pressed("true");
});

test("P-B75 a symbol is its own undo step between typed letters", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "")));
  await page.keyboard.type("gió");
  await insertSymbol(page, "Chèn mũi tên");
  await page.keyboard.type("về");
  expect(await writingText(page)).toBe("gió→về");
  await page.keyboard.press("Control+z");
  expect(await writingText(page)).toBe("gió→");
  await page.keyboard.press("Control+z");
  expect(await writingText(page)).toBe("gió");
});

test("P-B75 lists ten named symbols in order and replaces the selection", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 1, 4);
  await tool(page, "Chèn").click();
  const cells = page
    .getByRole("group", { name: "Ký hiệu" })
    .getByRole("menuitem");
  expect((await cells.allInnerTexts()).map((text) => text.trim())).toEqual([
    ..."✦…→—«»“”‘’",
  ]);
  for (const cell of await cells.all())
    await expect(cell).toHaveAccessibleName(/^Chèn .+/);
  await page
    .getByRole("menuitem", { name: "Chèn ngoặc góc mở", exact: true })
    .click();
  expect(await writingText(page)).toBe(
    "« bấc về.\nNghe tiếng tre.\nĐêm xuống.",
  );
  await page.keyboard.press("Control+z");
  expect(await writingContent(page)).toEqual(THREE);
});

test("P-B75 inserts beside a selected scene break and keeps the break", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 12);
  await tool(page, "Chèn").click();
  await chooseItem(page, "Dấu phân cảnh");
  await expect(writing(page)).toBeFocused();
  expect(types(await writingContent(page))).toContain("sceneBreak");
  const before = await writingContent(page);
  await writing(page).evaluate((dom) => {
    let at = -1;
    dom.editor.state.doc.descendants((node, pos) => {
      if (node.type.name === "sceneBreak") at = pos;
    });
    dom.editor.commands.setNodeSelection(at);
  });
  await insertSymbol(page, "Chèn sao bốn cánh");
  const after = await writingContent(page);
  expect(types(after)).toEqual(types(before));
  const at = types(after).indexOf("sceneBreak");
  expect(after.content[at + 1].content[0].text).toMatch(/^✦/);
  expectValidContent(after);
  await page.keyboard.press("Control+z");
  expect(await writingContent(page)).toEqual(before);
});

// Quyết định TL 23/12: đang bôi chữ thì dấu nằm sau đoạn chứa cuối vùng chọn, chữ đã bôi còn nguyên.

const [A, B, C] = THREE.content;
const BROKEN = docOf(A, BREAK, B, C);
for (const { name, before = THREE, from, to, blocks, caret } of [
  { name: "inside one paragraph", from: 3, to: 5, blocks: [A, BREAK, B, C] },
  { name: "of a whole paragraph", from: 1, to: 12, blocks: [A, BREAK, B, C] },
  { name: "across two paragraphs", from: 3, to: 20, blocks: [A, B, BREAK, C] },
  {
    name: "dragged backwards across two paragraphs",
    from: 20,
    to: 3,
    blocks: [A, B, BREAK, C],
  },
  {
    name: "across an existing scene break",
    before: BROKEN,
    from: 3,
    to: 20,
    blocks: [A, BREAK, B, BREAK, C],
  },
  {
    name: "in the last paragraph",
    from: 32,
    to: 35,
    blocks: [A, B, C, BREAK, null],
  },
  { name: "of everything", blocks: [A, B, C, BREAK, null] },
  {
    name: "just before an existing scene break",
    before: BROKEN,
    from: 3,
    to: 5,
    blocks: [A, BREAK, BREAK, B, C],
    // Khối kế là dấu có sẵn: dấu đó được chọn, chữ gõ tiếp vào đoạn sau nó.
    caret: 14,
  },
])
  test(`P-B75 a scene break goes after a selection ${name} and keeps the text`, async ({
    page,
  }) => {
    await openChapter(page, before);
    if (from === undefined)
      await writing(page).evaluate((dom) => dom.editor.commands.selectAll());
    else await select(page, from, to);
    await tool(page, "Chèn").click();
    await chooseItem(page, "Dấu phân cảnh");
    await expect(writing(page)).toBeFocused();
    const after = await writingContent(page);
    // `null`: đoạn rỗng mới ở cuối Chương để có chỗ gõ tiếp.
    expect(after.content).toEqual(
      blocks.map(
        (node) =>
          node ?? { type: "paragraph", attrs: { id: expect.any(String) } },
      ),
    );
    expectValidContent(after);
    const state = await writing(page).evaluate((dom) => {
      const { doc, selection } = dom.editor.state;
      let last = 0;
      doc.forEach((node, offset) => {
        if (node.type.name === "sceneBreak") last = offset;
      });
      return { from: selection.from, to: selection.to, last };
    });
    // Đầu đoạn ngay sau dấu vừa chèn, là dấu cuối cùng ở các ca này.
    expect(state.from).toBe(caret ?? state.last + 2);
    if (caret === undefined) expect(state.to).toBe(state.from);
    await page.keyboard.press("Control+z");
    expect(await writingContent(page)).toEqual(before);
  });

test("P-B75 a scene break at a bare caret still splits the paragraph", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 4);
  await tool(page, "Chèn").click();
  await chooseItem(page, "Dấu phân cảnh");
  const after = await writingContent(page);
  expect(types(after).slice(0, 3)).toEqual([
    "paragraph",
    "sceneBreak",
    "paragraph",
  ]);
  expect(getTextOf(after, 0)).toBe("Gió");
  expect(getTextOf(after, 2)).toBe(" bấc về.");
  await page.keyboard.press("Control+z");
  expect(await writingContent(page)).toEqual(THREE);
});

test("P-B75 a locked writing area dims every edit button and unlocking restores them", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 1, 4);
  await tool(page, "Đậm").click();
  const bold = await writingContent(page);
  const place = await formatBar(page).boundingBox();
  await writing(page).evaluate((dom) => dom.editor.setEditable(false));
  const names = ["Hoàn tác", "Làm lại", "Đậm", "Nghiêng", "Chèn"];
  for (const name of names) {
    await expect(tool(page, name)).toHaveAttribute("aria-disabled", "true");
    await tool(page, name).click({ force: true });
  }
  await styleTool(page).click({ force: true });
  await expect(page.getByRole("menu")).toHaveCount(0);
  expect(await writingContent(page)).toEqual(bold);
  expect(await formatBar(page).boundingBox()).toEqual(place);
  await expect(tool(page, "Tìm trong tài liệu")).not.toHaveAttribute(
    "aria-disabled",
  );
  await writing(page).evaluate((dom) => dom.editor.setEditable(true));
  await expect(tool(page, "Đậm")).toHaveAttribute("aria-pressed", "true");
  await expect(tool(page, "Đậm")).not.toHaveAttribute("aria-disabled");
  await tool(page, "Đậm").click();
  expect(await writingContent(page)).toEqual(THREE);
});

test("P-B75 the find button opens the find bar like Ctrl+F", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await select(page, 1, 8);
  await tool(page, "Tìm trong tài liệu").click();
  await expect(findInput(page)).toBeFocused();
  await expect(findInput(page)).toHaveValue("Ông Sáu");
  await expect(findCount(page)).toHaveText(/^1 \/ 4 /);
  const format = await formatBar(page).boundingBox();
  const find = await bar(page).boundingBox();
  expect(find.y).toBeGreaterThanOrEqual(format.y + format.height);
});

// Quyết định TL 28/12 (#834): không khung nào sửa được thì thanh ở nguyên chỗ, mọi nút mờ.
test("P-B75 a read-only chapter keeps the format bar with every button dimmed", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await expect(saved(page)).toBeVisible();
  await page.route("**/sample-commands.ts*", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const editable = "can_edit: options.readOnly !== true";
    expect(body).toContain(editable);
    await route.fulfill({
      response,
      body: body.replace(editable, "can_edit: false"),
    });
  });
  await page.reload();
  await expect(page.getByText("chỉ đọc ở khung này")).toBeVisible();
  await expect(formatBar(page)).toBeVisible();
  const buttons = formatBar(page).locator("button:visible");
  await expect(buttons).toHaveCount(8);
  for (const item of await buttons.all())
    await expect(item).toHaveAttribute("aria-disabled", "true");
  await tool(page, "Tìm trong tài liệu").click({ force: true });
  await expect(page.getByRole("search")).toHaveCount(0);
});

test("P-B75 keyboard: one Tab stop, arrows, focus stays on format buttons and returns after inserting", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 1, 4);
  await expect(formatBar(page).locator('[tabindex="0"]')).toHaveCount(1);
  // Giữa vùng viết và thanh định dạng có tên bài và bút đổi tên trên giấy (phiếu P-F63).
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Shift+Tab");
  await expect(tool(page, "Hoàn tác")).toBeFocused();
  for (let step = 0; step < 3; step += 1)
    await page.keyboard.press("ArrowRight");
  await expect(tool(page, "Đậm")).toBeFocused();
  await page.keyboard.press("Space");
  await expect(tool(page, "Đậm")).toBeFocused();
  await expect(tool(page, "Đậm")).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Enter");
  await expect(tool(page, "Nghiêng")).toBeFocused();
  expect((await writingContent(page)).content[0].content[0]).toEqual(
    marked("Gió", "bold", "italic"),
  );

  // Kiểu đoạn: Enter mở menu, chọn xong focus về nút.
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("menuitemradio", { name: "Đoạn thường" }),
  ).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(styleTool(page)).toBeFocused();
  await expect(styleTool(page)).toHaveText(/Tiêu đề 1/);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toHaveCount(0);
  await expect(styleTool(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(writing(page)).toBeFocused();

  // Chèn: lưới đi theo ô và theo hàng, chèn xong về vùng viết.
  await select(page, 12);
  for (let step = 0; step < 3; step += 1)
    await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");
  await expect(tool(page, "Định dạng khác")).toBeFocused();
  await page.keyboard.press("ArrowLeft");
  await expect(tool(page, "Chèn")).toBeFocused();
  await page.keyboard.press("Enter");
  for (const key of ["ArrowDown", "ArrowRight", "ArrowDown"])
    await page.keyboard.press(key);
  await expect(
    page.getByRole("menuitem", { name: "Chèn ngoặc kép mở" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("x");
  expect((await writingText(page)).split("\n")[0]).toBe("Gió bấc về.“x");
});

test("P-B75 a menu opened by mouse closes on Esc or typing without leaving the text", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 1);
  await tool(page, "Chèn").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toHaveCount(0);
  await tool(page, "Chèn").click();
  await page.keyboard.type("x");
  await expect(page.getByRole("menu")).toHaveCount(0);
  expect(await writingText(page)).toMatch(/^xGió/);
  await styleTool(page).click();
  await page.keyboard.press("ArrowDown");
  await expect(
    page.getByRole("menuitemradio", { name: "Đoạn thường" }),
  ).toBeFocused();
});

// Bộ gõ đang ghép chữ: lệnh chờ chốt.
const compositionOf = (client, text) =>
  client.send("Input.imeSetComposition", {
    text,
    selectionStart: text.length,
    selectionEnd: text.length,
  });

async function pressWhileComposing(page, name) {
  // Trình duyệt thử chốt chữ ngay khi có chuột; phát sự kiện chuột trên nút để giữ lượt ghép như WebView2 với
  // bộ gõ còn mở.
  await tool(page, name).evaluate((node) => {
    node.dispatchEvent(
      new MouseEvent("mousedown", { bubbles: true, cancelable: true }),
    );
    node.dispatchEvent(
      new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1 }),
    );
  });
}

test("P-B75 bold pressed while composing waits and applies to the next letters only", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "")));
  const client = await page.context().newCDPSession(page);
  for (const text of ["t", "ti", "tiê", "tiế"])
    await compositionOf(client, text);
  await pressWhileComposing(page, "Đậm");
  await expect(tool(page, "Đậm")).toHaveAttribute("aria-pressed", "false");
  await compositionOf(client, "tiến");
  await client.send("Input.insertText", { text: "tiếng" });
  await expect(tool(page, "Đậm")).toHaveAttribute("aria-pressed", "true");
  await page.waitForTimeout(60);
  await compose(client, ["t", "tr"], "tre");
  await expect
    .poll(async () => (await writingContent(page)).content[0].content)
    .toEqual([{ type: "text", text: "tiếng" }, marked("tre", "bold")]);
});

// Phím mà bộ gõ đang xử lý: trình duyệt báo keyCode 229.
const imeKey = (client) =>
  client.send("Input.dispatchKeyEvent", {
    type: "rawKeyDown",
    key: "Process",
    windowsVirtualKeyCode: 229,
  });

test("P-B75 a menu opened by mouse closes when a composition begins and the next arrow stays in the text", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a"), block("b", "Đêm xuống.")));
  const client = await page.context().newCDPSession(page);
  await tool(page, "Chèn").click();
  await expect(page.getByRole("menu")).toBeVisible();
  await compositionOf(client, "t");
  await expect(page.getByRole("menu")).toHaveCount(0);
  await compose(client, ["ti", "tiê"], "tiên");
  expect(await writingText(page)).toBe("tiên\nĐêm xuống.");
  await page.keyboard.press("ArrowDown");
  await expect(writing(page)).toBeFocused();
  await expect(page.getByRole("menu")).toHaveCount(0);
});

test("P-B75 a menu opened mid-composition closes on the next IME key and keeps the whole word", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "")));
  const client = await page.context().newCDPSession(page);
  await compositionOf(client, "ti");
  await pressWhileComposing(page, "Chèn");
  await expect(page.getByRole("menu")).toBeVisible();
  await imeKey(client);
  await expect(page.getByRole("menu")).toHaveCount(0);
  await compose(client, ["tiê"], "tiên");
  expect(await writingText(page)).toBe("tiên");
});

test("P-B75 an IME key inside a menu opened by keyboard does not close it", async ({
  page,
}) => {
  await openChapter(page, THREE);
  const client = await page.context().newCDPSession(page);
  await tool(page, "Chèn").focus();
  await page.keyboard.press("Enter");
  const first = page.getByRole("menuitem", { name: /Dấu phân cảnh/ });
  await expect(first).toBeFocused();
  await imeKey(client);
  await expect(first).toBeFocused();
});

test("P-B75 a command waiting for the IME is dropped when the area locks", async ({
  page,
}) => {
  await openChapter(page, docOf(block("a", "")));
  const client = await page.context().newCDPSession(page);
  await compositionOf(client, "tiế");
  await pressWhileComposing(page, "Đậm");
  await writing(page).evaluate((dom) => dom.editor.setEditable(false));
  await writing(page).evaluate((dom) => dom.editor.setEditable(true));
  await select(page, 1);
  await page.keyboard.insertText("x");
  await page.waitForTimeout(60);
  expect(JSON.stringify(await writingContent(page))).not.toContain("bold");
  await expect(tool(page, "Đậm")).toHaveAttribute("aria-pressed", "false");
});

for (const width of [760, 1100, 1440]) {
  test(
    `P-B75 the bar is one row of 40 px buttons above the first line at ${width}px`,
    { tag: width === 760 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 700 });
      const lines = Array.from({ length: 60 }, (_, index) =>
        block(`p${index}`, "Gió chướng về."),
      );
      await openChapter(page, docOf(...lines));
      await scrollPageTo(page, 0);
      const boxes = await formatBar(page)
        .locator("button:visible")
        .evaluateAll((nodes) =>
          nodes.map((node) => node.getBoundingClientRect().toJSON()),
        );
      expect(boxes).toHaveLength(8);
      const frame = await formatBar(page).boundingBox();
      for (const [index, box] of boxes.entries()) {
        expect(box.height).toBeGreaterThanOrEqual(40);
        expect(box.width).toBeGreaterThanOrEqual(40);
        expect(box.top).toBe(boxes[0].top);
        expect(box.right).toBeLessThanOrEqual(frame.x + frame.width);
        if (index > 0)
          expect(box.left).toBeGreaterThanOrEqual(boxes[index - 1].right);
      }
      const first = await writing(page).locator("p").first().boundingBox();
      expect(first.y).toBeGreaterThanOrEqual(frame.y + frame.height);
      // Cuộn xa thì thanh dính dưới dải khung, và con trỏ được cuộn tới không nằm dưới thanh.
      const reveal = async (at) => {
        await select(page, at);
        await writing(page).evaluate((dom) =>
          dom.editor.commands.scrollIntoView(),
        );
      };
      await reveal(900);
      await reveal(500);
      const stuck = await formatBar(page).boundingBox();
      // Bài cuộn trong khung còn thanh đứng trên mọi khung (P-B95, Quyết định TL 25/12 và 28/12), kể cả khi cuộn tới
      // cuối bài.
      const scroller = page.locator("[data-frame-body]");
      const edge = await scroller.boundingBox();
      expect(stuck).toEqual(frame);
      expect(stuck.y + stuck.height).toBe(edge.y);
      const caret = await writing(page).evaluate(
        (dom) => dom.editor.view.coordsAtPos(500).top,
      );
      expect(caret).toBeGreaterThanOrEqual(stuck.y + stuck.height);
      await scroller.evaluate((body) => {
        body.scrollTop = body.scrollHeight;
      });
      expect(await scroller.evaluate((body) => body.scrollTop)).toBeGreaterThan(
        0,
      );
      expect(await formatBar(page).boundingBox()).toEqual(stuck);
      await expect(formatBar(page)).toBeInViewport({ ratio: 1 });
      await tool(page, "Chèn").click();
      for (const cell of await page.getByRole("menuitem").all()) {
        const box = await cell.boundingBox();
        expect(box.height).toBeGreaterThanOrEqual(40);
        expect(box.width).toBeGreaterThanOrEqual(40);
      }
    },
  );
}

test("P-B75 a 360 px container keeps one row and the last buttons work from ⋯ by keyboard", async ({
  page,
}) => {
  await mountEditorComponent(page, THREE);
  await page.evaluate(async () => {
    const { default: Bar } = await import("/src/lib/editor/FormatBar.svelte");
    const host = document.createElement("div");
    host.id = "narrow";
    host.style.width = "360px";
    document.body.prepend(host);
    window.searched = 0;
    window.mountComponent(Bar, {
      target: host,
      props: {
        docEditor: () => window.docEditor,
        onsearch: () => (window.searched += 1),
      },
    });
  });
  const more = tool(page, "Công cụ khác");
  await expect(more).toBeVisible();
  await expect(tool(page, "Chèn")).toBeHidden();
  await expect(tool(page, "Tìm trong tài liệu")).toBeHidden();
  const frame = await formatBar(page).boundingBox();
  expect(frame.width).toBe(360);
  const boxes = await formatBar(page)
    .locator("button:visible")
    .evaluateAll((nodes) =>
      nodes.map((node) => node.getBoundingClientRect().toJSON()),
    );
  for (const box of boxes) {
    expect(box.top).toBe(boxes[0].top);
    expect(box.right).toBeLessThanOrEqual(frame.x + 360);
  }
  await page.getByRole("textbox", { name: "editor" }).click();
  // Lệnh focus của Tiptap chạy ở khung hình kế: chờ xong để nó không lấy lại focus từ ⋯.
  await page.evaluate(
    () =>
      new Promise((resolve) => {
        window.docEditor.editor.commands.focus("start");
        requestAnimationFrame(() => requestAnimationFrame(resolve));
      }),
  );
  await more.focus();
  await page.keyboard.press("Enter");
  await page.getByRole("menuitem", { name: "Chèn dấu ba chấm" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("textbox", { name: "editor" })).toBeFocused();
  expect((await getText(page)).startsWith("…Gió")).toBe(true);
  await more.focus();
  await page.keyboard.press("ArrowUp");
  await expect(
    page.getByRole("menuitem", { name: /Tìm trong tài liệu/ }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  expect(await page.evaluate(() => window.searched)).toBe(1);
  // Chỗ chứa rộng lại thì đủ nút và ⋯ biến mất.
  await page.evaluate(() => {
    document.querySelector("#narrow").style.width = "700px";
  });
  await expect(tool(page, "Tìm trong tài liệu")).toBeVisible();
  await expect(more).toBeHidden();
});

for (const theme of ["sys", "giay_am", "nga", "dong_co", "dark"]) {
  test(
    `P-B75 the bar and its menus keep readable colors in ${theme}`,
    { tag: theme === "sys" ? [] : "@lap" },
    async ({ page }) => {
      await openChapter(page, THREE);
      await page.evaluate((name) => {
        document.documentElement.dataset.chuDe = name;
      }, theme);
      await select(page, 1, 4);
      await tool(page, "Đậm").click();
      await expect(tool(page, "Đậm")).toHaveAttribute("aria-pressed", "true");
      await tool(page, "Chèn").click();
      await page.mouse.move(0, 0);
      const ratios = await page.evaluate(() => {
        const context = document.createElement("canvas").getContext("2d");
        const rgb = (layers) => {
          context.clearRect(0, 0, 1, 1);
          for (const color of layers) {
            context.fillStyle = color;
            context.fillRect(0, 0, 1, 1);
          }
          return [...context.getImageData(0, 0, 1, 1).data].slice(0, 3);
        };
        const luminance = (color) => {
          const [r, g, b] = color.map((part) => {
            const value = part / 255;
            return value <= 0.04045
              ? value / 12.92
              : ((value + 0.055) / 1.055) ** 2.4;
          });
          return 0.2126 * r + 0.7152 * g + 0.0722 * b;
        };
        const selectors = [
          '[data-slot="undo"]',
          '[data-slot="style"]',
          '[data-slot="style"] .caret',
          '[data-slot="bold"]',
          '[data-slot="insert"]',
          '[data-slot="search"]',
          '[role="menu"] .label',
          '[role="menu"] .heading',
          '[role="menu"] .symbols .glyph',
        ];
        return selectors.map((selector) => {
          const node = document.querySelector(selector);
          const layers = [];
          for (let at = node; at; at = at.parentElement)
            layers.unshift(getComputedStyle(at).backgroundColor);
          const back = rgb(layers);
          const front = rgb([...layers, getComputedStyle(node).color]);
          const [light, dark] = [luminance(back), luminance(front)].sort(
            (a, b) => b - a,
          );
          return [selector, (light + 0.05) / (dark + 0.05)];
        });
      });
      for (const [selector, ratio] of ratios)
        expect(ratio, selector).toBeGreaterThanOrEqual(4.5);
    },
  );
}

// Phiếu P-E17: hình của đoạn thường và dấu phân cảnh trên màn Soạn thảo thật (sổ nợ hình, dòng 35 và 36).
const WITH_BREAK = docOf(
  block("a", "Gió bấc về."),
  block("b", "Nghe tiếng tre."),
  { type: "sceneBreak" },
  block("c", "Đêm xuống."),
);

test("P-E17 paragraphs indent 1.4em and sit 8 px apart, headings stay flush", async ({
  page,
}) => {
  await openChapter(page, THREE);
  const paragraphs = writing(page).locator("p");
  const first = await paragraphs.first().evaluate((node) => {
    const style = getComputedStyle(node);
    const range = document.createRange();
    range.setStart(node.firstChild, 0);
    range.setEnd(node.firstChild, 1);
    return {
      indent: parseFloat(style.textIndent) / parseFloat(style.fontSize),
      shift:
        range.getBoundingClientRect().left - node.getBoundingClientRect().left,
      size: parseFloat(style.fontSize),
    };
  });
  expect(first.indent).toBeCloseTo(1.4, 2);
  expect(first.shift).toBeCloseTo(1.4 * first.size, 0);
  const [a, b] = await paragraphs.evaluateAll((nodes) =>
    nodes.map((node) => node.getBoundingClientRect().toJSON()),
  );
  expect(b.top - a.bottom).toBeCloseTo(8, 1);

  await setStyle(page, "Tiêu đề 1");
  await expect(writing(page).locator("h2")).toHaveCSS("text-indent", "0px");
});

test("P-E17 the scene break sits 14 px from the text with three spread, centred marks", async ({
  page,
}) => {
  await openChapter(page, WITH_BREAK);
  const rule = writing(page).locator("hr");
  const measured = await rule.evaluate((node) => {
    const mark = getComputedStyle(node, "::after");
    const box = node.getBoundingClientRect();
    return {
      content: mark.content,
      tracking: parseFloat(mark.letterSpacing) / parseFloat(mark.fontSize),
      lead: parseFloat(mark.marginInlineStart) / parseFloat(mark.fontSize),
      align: getComputedStyle(node).textAlign,
      above:
        box.top - node.previousElementSibling.getBoundingClientRect().bottom,
      below: node.nextElementSibling.getBoundingClientRect().top - box.bottom,
    };
  });
  expect(measured.content).toBe('"✦✦✦"');
  expect(measured.tracking).toBeCloseTo(0.6, 2);
  // Phần giãn thừa sau dấu cuối được bù ở đầu, nên ba dấu vẫn ở giữa.
  expect(measured.lead).toBeCloseTo(measured.tracking, 2);
  expect(measured.align).toBe("center");
  expect(measured.above).toBeCloseTo(14, 1);
  expect(measured.below).toBeCloseTo(14, 1);
});

// Hồi quy, xanh trên mã cũ: thụt đầu dòng chỉ là kiểu hiện, không đổi chữ, con trỏ, vùng chọn hay bản chép.
test("P-E17 typing at an indented start, selecting across paragraphs and copying stay exact", async ({
  page,
}) => {
  await openChapter(page, THREE);
  await select(page, 1);
  const client = await page.context().newCDPSession(page);
  // Telex rồi VNI, ngay tại đầu đoạn thụt.
  await compose(client, ["d", "dd", "đ", "đê", "đêm"], "đêm");
  await page.keyboard.insertText(" ");
  await compose(client, ["n", "nu", "nuo", "nươ", "nước"], "nước");
  await page.keyboard.insertText(" ");
  const caret = await writing(page).evaluate((dom) => {
    const { view, state } = dom.editor;
    const range = document.createRange();
    const text = dom.querySelector("p").firstChild;
    range.setStart(text, 9);
    range.setEnd(text, 10);
    return {
      head: state.selection.head,
      gap: Math.abs(
        view.coordsAtPos(state.selection.head).left -
          range.getBoundingClientRect().left,
      ),
      text: dom.querySelector("p").textContent,
    };
  });
  expect(caret.text).toBe("đêm nước Gió bấc về.");
  expect(caret.head).toBe(10);
  expect(caret.gap).toBeLessThan(1);

  await select(page, 10, 29);
  const copied = await writing(page).evaluate((dom) => {
    const transfer = new DataTransfer();
    dom.dispatchEvent(
      new ClipboardEvent("copy", {
        clipboardData: transfer,
        bubbles: true,
        cancelable: true,
      }),
    );
    return {
      plain: transfer.getData("text/plain"),
      html: transfer.getData("text/html"),
    };
  });
  expect(copied.plain).toMatch(/^Gió bấc về\.\n+Nghe t/);
  expect(copied.html).not.toMatch(/style=|text-indent|&nbsp;/);
});

const ONE_WORD = docOf(block("a", "Ông Sáu ra bến."));

async function openReplace(page, content, query, text) {
  await openChapter(page, content);
  await page.keyboard.press("Control+h");
  await findInput(page).fill(query);
  await replaceInput(page).fill(text);
}

for (const redo of ["Control+y", "Control+Shift+z"])
  test(`P-E56 case 4 ${redo} on the replace button redoes the replacement`, async ({
    page,
  }) => {
    await openReplace(page, GOAL, "ông sáu", "ông Bảy");
    await barButton(page, "Thay").click();
    const replaced = await writingContent(page);
    await page.keyboard.press("Control+z");
    expect(await writingContent(page)).toEqual(GOAL);
    await expect(barButton(page, "Thay")).toBeFocused();
    await page.keyboard.press(redo);
    expect(await writingContent(page)).toEqual(replaced);

    // Trong ô chữ thì phím làm lại là của ô.
    await page.keyboard.press("Control+z");
    await replaceInput(page).focus();
    await page.keyboard.press(redo);
    expect(await writingContent(page)).toEqual(GOAL);
  });

test("P-E56 case 5 replacing is off without a match", async ({ page }) => {
  await openReplace(page, ONE_WORD, "Bà Tư", "Bà Năm");
  await expect(findCount(page)).toHaveText(/^Không/);
  await expect(barButton(page, "Thay")).toBeDisabled();
  await expect(barButton(page, "Thay tất cả…")).toBeDisabled();
  await findInput(page).fill("Sáu");
  await expect(barButton(page, "Thay")).toBeEnabled();
  await expect(barButton(page, "Thay tất cả…")).toBeEnabled();
});

test("P-E56 case 5 undo and redo still work after replacing the last match", async ({
  page,
}) => {
  await openReplace(page, ONE_WORD, "Sáu", "Bảy");
  await barButton(page, "Thay").focus();
  await page.keyboard.press("Enter");
  expect(await writingText(page)).toBe("Ông Bảy ra bến.");
  await expect(barButton(page, "Thay")).toBeDisabled();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Control+z");
  expect(await writingText(page)).toBe("Ông Sáu ra bến.");
  await page.keyboard.press("Control+y");
  expect(await writingText(page)).toBe("Ông Bảy ra bến.");
});

test("P-E56 case 6 selecting a one-paragraph chapter seeds the query", async ({
  page,
}) => {
  await openChapter(page, ONE_WORD);
  await page.keyboard.press("Control+a");
  await page.keyboard.press("Control+f");
  await expect(findInput(page)).toHaveValue("Ông Sáu ra bến.");
  await expect(findCount(page)).toHaveText(/^1 \/ 1 /);
});

// Hồi quy, xanh trên mã cũ: nhiều đoạn thì ô tìm trống.
test("P-E56 case 6 selecting several paragraphs leaves the query empty", async ({
  page,
}) => {
  await openChapter(page, GOAL);
  await page.keyboard.press("Control+a");
  await page.keyboard.press("Control+f");
  await expect(findInput(page)).toHaveValue("");
});

// Nghiệm thu P-G16 ca 6: Ctrl+F nhận cả hai cách đặt dấu; Thay chỉ đổi vùng khớp, chỗ khác giữ nguyên cách đặt dấu.
test("P-G16 case 6 finds both tone placements and replaces only the matches", async ({
  page,
}) => {
  const decomposed = "Hoà".normalize("NFD");
  await mountEditor(
    page,
    docOf(
      block("a", "Hòa gặp Hoà, khỏe khoẻ"),
      block("b", `${decomposed} thủy thuỷ`),
    ),
  );
  await search(page, "Hòa");
  await expect(page.locator(".find-hit")).toHaveText([
    "Hòa",
    "Hoà",
    decomposed,
  ]);
  expect(await finder(page, "replaceAll", "Lan")).toBe(3);
  expect(await getContent(page)).toEqual(
    docOf(block("a", "Lan gặp Lan, khỏe khoẻ"), block("b", "Lan thủy thuỷ")),
  );
});

test("P-G16 case 6 the other tone placement is not counted as a case difference", async ({
  page,
}) => {
  await mountEditor(page, docOf(block("a", "uỷ ban họp, Uỷ ban nghỉ, ủy ban")));
  await search(page, "ủy ban");
  expect(await finder(page, "preview")).toEqual({ total: 3, caseDiffers: 1 });
  await search(page, "ủy ban", true);
  expect(await finder(page, "preview")).toEqual({ total: 2, caseDiffers: 0 });
});

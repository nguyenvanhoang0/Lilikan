import { expect, test } from "@playwright/test";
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
  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  const content = await getContent(page);
  const ids = blockIds(content);
  // Tách ở đầu đoạn: đoạn rỗng mới đứng trước, đoạn chữ giữ ID cũ.
  expect(ids).toContain("p1");
  const kept = content.content.find((node) => node.attrs?.id === "p1");
  expect(kept.content[0].text).toBe("Gió chướng về. Trời chuyển");
  expect(new Set(ids).size).toBe(ids.length);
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
  const reported = await page.evaluate(() =>
    window.changes.map((doc) =>
      (doc.content ?? [])
        .flatMap((block) => block.content ?? [])
        .map((node) => node.text ?? "")
        .join(""),
    ),
  );
  expect(reported.length).toBeGreaterThan(0);
  expect(reported.at(-1)).toBe("tiếng");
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
  await expect(area).toHaveAttribute("spellcheck", "true");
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
      "e\u0302\u0301\u00a0Việt",
      "Cầu Bến Gió",
      "Bến\u202fGió",
      "Gia đình 👩‍👩‍👧\u2007về",
      "Đêm xuống.",
      "Về nhà.",
    ].map((text, index) => ({
      type: "paragraph",
      content: [
        {
          type: "text",
          text,
          ...(index === 0 ? { marks: [{ type: "italic" }] } : {}),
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
  test(`P-B25 R1 fits a pasted scene break between paragraphs at ${width}px`, async ({
    page,
  }) => {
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
        centerOffset: (line.left + line.right - bounds.left - bounds.right) / 2,
        alignment: getComputedStyle(separator, "::after").textAlign,
        beforeGap: line.top - before.getBoundingClientRect().bottom,
        afterGap: after.getBoundingClientRect().top - line.bottom,
        expectedGap: parseFloat(
          getComputedStyle(separator).getPropertyValue("--space-6"),
        ),
      };
    });
    expect(geometry.centerOffset).toBeCloseTo(0);
    expect(geometry.alignment).toBe("center");
    expect(geometry.beforeGap).toBeCloseTo(geometry.expectedGap);
    expect(geometry.afterGap).toBeCloseTo(geometry.expectedGap);
  });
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

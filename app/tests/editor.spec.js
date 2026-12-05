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
// window.changes ghi mọi nội dung editor báo qua onChange.
async function mountEditor(page, content, options = {}) {
  await page.goto("/");
  await page.evaluate(
    async ([initial, extra]) => {
      const { createDocEditor } =
        await import("/src/lib/editor/create-editor.ts");
      const host = document.createElement("div");
      document.body.append(host);
      window.changes = [];
      window.docEditor = createDocEditor({
        element: host,
        content: initial ?? undefined,
        label: "editor",
        lang: "vi",
        onChange: (next) => window.changes.push(next),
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
    for (const [type, value] of Object.entries(entries))
      transfer.setData(type, value);
    window.docEditor.editor.view.dom.dispatchEvent(
      new ClipboardEvent("paste", {
        clipboardData: transfer,
        bubbles: true,
        cancelable: true,
      }),
    );
  }, data);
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

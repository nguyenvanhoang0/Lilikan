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
async function mountEditor(page, content) {
  await page.goto("/");
  await page.evaluate(async (initial) => {
    const { createDocEditor } =
      await import("/src/lib/editor/create-editor.ts");
    const host = document.createElement("div");
    document.body.append(host);
    window.docEditor = createDocEditor({
      element: host,
      content: initial ?? undefined,
      label: "editor",
      lang: "vi",
    });
  }, content ?? null);
  const area = page.getByRole("textbox", { name: "editor" });
  await area.click();
  return area;
}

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
  expect(content).toEqual(expected);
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
        attrs: { level: 3 },
        content: [{ type: "text", text: "Thư gửi Hạnh" }],
      },
      {
        type: "paragraph",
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
      { type: "paragraph" },
    ],
  };
  expectValidContent(source);
  await mountEditor(page, source);
  expect(await getContent(page)).toEqual(source);

  await page.evaluate(() => {
    window.docEditor.setContent({
      type: "doc",
      content: [
        { type: "paragraph", content: [{ type: "text", text: "khác" }] },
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

// Chương mẫu khoảng 20.000 từ: đoạn Việt có dấu, xen tiêu đề, dấu phân cảnh, đậm, nghiêng và đoạn Đông Á.
function longChapter(targetWords) {
  const sentences = [
    "Gió chướng về sớm hơn mọi năm, tre gõ vào nhau khô khốc ngoài hiên.",
    "Hạnh nghe tiếng sóng dồn dưới chân cầu Bến Gió, đếm từng nhịp như đếm điều không muốn nói.",
    "“Ừ, ngủ đi,” bà thì thầm, ánh đèn dầu lay ở khoé mắt.",
    "Đường làng ướt đẫm, những bước chân để lại vệt bùn đỏ quạch.",
  ];
  const content = [];
  let words = 0;
  let index = 0;
  while (words < targetWords) {
    if (index % 40 === 0) {
      content.push({
        type: "heading",
        attrs: { level: 2 },
        content: [{ type: "text", text: `Cảnh ${index / 40 + 1}` }],
      });
    } else if (index % 40 === 20) {
      content.push({ type: "sceneBreak" });
    }
    const plain = sentences
      .map((_, i) => sentences[(index + i) % sentences.length])
      .join(" ");
    const paragraph = [
      { type: "text", text: `${plain} ` },
      { type: "text", marks: [{ type: "bold" }], text: "Bến Gió" },
      { type: "text", text: " và " },
      { type: "text", marks: [{ type: "italic" }], text: "mùa nước nổi" },
      { type: "text", text: index % 10 === 0 ? ". 風が強く吹いた夜。" : "." },
    ];
    content.push({ type: "paragraph", content: paragraph });
    words += paragraph
      .map((node) => node.text.trim().split(/\s+/).filter(Boolean).length)
      .reduce((a, b) => a + b, 0);
    index += 1;
  }
  return { content: { type: "doc", content }, words, blocks: content.length };
}

// Nghiệm thu P-B04: nạp chương 20.000 từ và đo thời gian một giao dịch gõ.
test("loads a 20,000 word chapter and measures one typing transaction", async ({
  page,
}, testInfo) => {
  const chapter = longChapter(20000);
  expect(chapter.words).toBeGreaterThanOrEqual(20000);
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
  for (const key of "giochuong".repeat(4)) await page.keyboard.press(key);
  const samples = await page.evaluate(() =>
    [...window.typingSamples].sort((a, b) => a - b),
  );
  expect(samples).toHaveLength(36);
  const median = samples[Math.floor(samples.length / 2)];
  const max = samples[samples.length - 1];

  const content = await getContent(page);
  expectValidContent(content);

  const report = `words=${chapter.words} blocks=${chapter.blocks} load_ms=${loadMs.toFixed(1)} typing_median_ms=${median.toFixed(2)} typing_max_ms=${max.toFixed(2)} samples=${samples.length}`;
  testInfo.annotations.push({ type: "measurement", description: report });
  console.log(`P-B04 long chapter: ${report}`);
});

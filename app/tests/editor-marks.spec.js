// nhóm: editor
// Gạch chân, gạch ngang, liên kết và xóa định dạng (phiếu P-F07). Số ca theo Bảng ca của phiếu.
import { expect, test } from "@playwright/test";
import Ajv2020 from "ajv/dist/2020.js";
import { readFile } from "node:fs/promises";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const schema = JSON.parse(
  await readFile(
    new URL("../src/lib/editor/content-schema.json", import.meta.url),
    "utf8",
  ),
);
const validate = new Ajv2020({ allErrors: true, strict: false }).compile(
  schema,
);

const HREF = "https://example.com/ben?q=1";
const link = (href = HREF) => ({ type: "link", attrs: { href } });
const mark = (type) => ({ type });
const text = (value, ...marks) => ({
  type: "text",
  ...(marks.length > 0 && { marks }),
  text: value,
});
const block = (id, ...content) => ({
  type: "paragraph",
  attrs: { id },
  content,
});
const docOf = (...content) => ({ type: "doc", content });
const PLAIN = docOf(block("a", text("Nghe gió chướng về.")));

// ---------- trình soạn đứng riêng ----------

async function mount(page, content) {
  await page.goto("/");
  await page.evaluate(async (initial) => {
    const { createDocEditor } =
      await import("/src/lib/editor/create-editor.ts");
    const host = document.createElement("div");
    document.body.append(host);
    window.changes = [];
    window.openedLinks = [];
    window.linkRequests = 0;
    window.docEditor = createDocEditor({
      element: host,
      content: initial,
      label: "editor",
      lang: "vi",
      onChange: (next) => window.changes.push(next),
      onLinkRequest: () => (window.linkRequests += 1),
      onLinkOpen: (href) => window.openedLinks.push(href),
    });
  }, content);
  return page.getByRole("textbox", { name: "editor" });
}

const content = (page) => page.evaluate(() => window.docEditor.getContent());
const pick = (page, from, to = from) =>
  page.evaluate(
    (range) => {
      const { editor } = window.docEditor;
      editor.view.focus();
      editor.commands.setTextSelection(range);
    },
    { from, to },
  );
const run = (page, command) =>
  page.evaluate((item) => window.docEditor.format.run(item, true), command);
const pasteHtml = (page, html) =>
  page.evaluate((data) => {
    const clipboardData = new DataTransfer();
    clipboardData.setData("text/html", data);
    window.docEditor.editor.view.dom.dispatchEvent(
      new ClipboardEvent("paste", {
        clipboardData,
        bubbles: true,
        cancelable: true,
      }),
    );
  }, html);
const inline = async (page) =>
  (await content(page)).content.flatMap((node) => node.content ?? []);

function expectValid(doc) {
  expect(validate(doc), JSON.stringify(validate.errors)).toBe(true);
}

test("P-F07 case 1: Ctrl+U underlines the selection and reloads unchanged", async ({
  page,
}) => {
  await mount(page, PLAIN);
  await pick(page, 6, 16);
  await page.keyboard.press("Control+u");
  const saved = await content(page);
  expect(saved.content[0].content).toEqual([
    text("Nghe "),
    text("gió chướng", mark("underline")),
    text(" về."),
  ]);
  expectValid(saved);
  await page.evaluate((json) => window.docEditor.setContent(json), saved);
  expect(await content(page)).toEqual(saved);
});

test("P-F07 case 1: pasted Word text keeps strike, underline and link", async ({
  page,
}) => {
  await mount(page, docOf(block("a")));
  await pick(page, 1);
  await pasteHtml(
    page,
    `<p class="MsoNormal">Ghe <s>về</s> <a href="${HREF}" target="_top" class="x" title="y"><u>bến</u></a>.</p>`,
  );
  const saved = await content(page);
  expect(saved.content[0].content).toEqual([
    text("Ghe "),
    text("về", mark("strike")),
    text(" "),
    text("bến", link(), mark("underline")),
    text("."),
  ]);
  expectValid(saved);
});

// Bài Word có khối kiểu: gạch chân của liên kết nằm ở luật `a:link`, `MsoHyperlink` chứ không ở chữ.
const wordLink = (inner) => `<html><head><style><!--
a:link, span.MsoHyperlink {mso-style-priority:99; color:#0563C1; text-decoration:underline;}
a:visited, span.MsoHyperlinkFollowed {color:#954F72; text-decoration:underline;}
--></style></head><body><p class="MsoNormal">${inner}</p></body></html>`;

for (const [name, html, expected] of [
  [
    "the style block",
    wordLink(
      `Ra <span class="MsoHyperlink"><a href="${HREF}"><span lang="VI">bến</span></a></span>.`,
    ),
    [text("Ra "), text("bến", link()), text(".")],
  ],
  [
    "an inline link style",
    `<p>Ra <a href="${HREF}" style="color: blue; text-decoration: underline"><span style="text-decoration: underline">bến</span></a>.</p>`,
    [text("Ra "), text("bến", link()), text(".")],
  ],
  [
    "a struck link",
    `<p>Ra <a href="${HREF}"><span style="text-decoration: underline line-through">bến</span></a>.</p>`,
    [text("Ra "), text("bến", link(), mark("strike")), text(".")],
  ],
  [
    "words the author underlined",
    wordLink(
      `<u>Ra</u> <span style="text-decoration: underline">bến</span> <a href="${HREF}"><u>xưa</u></a>.`,
    ),
    [
      text("Ra", mark("underline")),
      text(" "),
      text("bến", mark("underline")),
      text(" "),
      text("xưa", link(), mark("underline")),
      text("."),
    ],
  ],
])
  test(`P-F88 case 12: pasting keeps only the underline of the author: ${name}`, async ({
    page,
  }) => {
    await mount(page, docOf(block("a")));
    await pick(page, 1);
    await pasteHtml(page, html);
    expect((await content(page)).content[0].content).toEqual(expected);
  });

test("P-F07 case 2: clearing removes every mark, keeps the block style and undoes in one step", async ({
  page,
}) => {
  const marked = docOf({
    type: "heading",
    attrs: { id: "h", level: 2 },
    content: [
      text("Bến", link(), mark("bold"), mark("underline")),
      text(" gió", mark("italic"), mark("strike")),
    ],
  });
  await mount(page, marked);
  await pick(page, 1, 8);
  await run(page, { type: "clear" });
  expect(await content(page)).toEqual(
    docOf({
      type: "heading",
      attrs: { id: "h", level: 2 },
      content: [text("Bến gió")],
    }),
  );
  await page.keyboard.press("Control+z");
  expect(await content(page)).toEqual(marked);
});

test("P-F07 case 3: nested marks across a line break save and reload unchanged", async ({
  page,
}) => {
  await mount(
    page,
    docOf(block("a", text("Gió về,"), { type: "hardBreak" }, text("“tre”."))),
  );
  await pick(page, 1, 15);
  for (const type of ["bold", "italic", "underline", "strike"])
    await run(page, { type });
  await page.evaluate((href) => {
    const { format } = window.docEditor;
    format.setLink(format.linkTarget(), href, "");
  }, HREF);
  const all = [
    link(),
    mark("bold"),
    mark("italic"),
    mark("underline"),
    mark("strike"),
  ];
  const saved = await content(page);
  expect(saved).toEqual(
    docOf(
      block(
        "a",
        text("Gió về,", ...all),
        { type: "hardBreak" },
        text("“tre”.", ...all),
      ),
    ),
  );
  expectValid(saved);
  await page.evaluate((json) => window.docEditor.setContent(json), saved);
  expect(await content(page)).toEqual(saved);
});

test("P-F07 case 4: editing and removing act on the whole link around the caret", async ({
  page,
}) => {
  await mount(
    page,
    docOf(block("a", text("Ra "), text("bến", link()), text(" xưa"))),
  );
  await pick(page, 5);
  await page.keyboard.press("Control+k");
  expect(await page.evaluate(() => window.linkRequests)).toBe(1);
  const target = await page.evaluate(() =>
    window.docEditor.format.linkTarget(),
  );
  expect(target).toEqual({ from: 4, to: 7, href: HREF });
  await page.evaluate(
    (item) =>
      window.docEditor.format.setLink(item, "mailto:gio@example.com", ""),
    target,
  );
  expect(await inline(page)).toEqual([
    text("Ra "),
    text("bến", link("mailto:gio@example.com")),
    text(" xưa"),
  ]);
  await page.evaluate(() => {
    const { format } = window.docEditor;
    format.removeLink(format.linkTarget());
  });
  expect(await inline(page)).toEqual([text("Ra bến xưa")]);
});

test("P-F07 case 4: Ctrl+click opens the link; case 11: a plain click only places the caret", async ({
  page,
  context,
}) => {
  await mount(
    page,
    docOf(block("a", text("Ra "), text("bến nước", link()), text(" xưa"))),
  );
  const opened = [];
  context.on("page", (next) => opened.push(next.url()));
  const anchor = page.locator(".ProseMirror a");
  await anchor.click();
  await anchor.click({ button: "middle" });
  expect(await page.evaluate(() => window.openedLinks)).toEqual([]);
  const { from, empty } = await page.evaluate(() => {
    const { selection } = window.docEditor.editor.state;
    return { from: selection.from, empty: selection.empty };
  });
  expect(empty).toBe(true);
  expect(from).toBeGreaterThanOrEqual(4);
  expect(from).toBeLessThanOrEqual(12);
  await anchor.click({ modifiers: ["Control"] });
  expect(await page.evaluate(() => window.openedLinks)).toEqual([HREF]);
  // Ctrl+bấm không chọn cả đoạn: gõ tiếp không xóa đoạn.
  expect(
    await page.evaluate(
      () => window.docEditor.editor.state.selection.constructor.name,
    ),
  ).not.toMatch(/NodeSelection/);
  // Vùng viết khóa: trình duyệt tự theo liên kết nếu không chặn.
  await page.evaluate(() => window.docEditor.editor.setEditable(false));
  const before = page.url();
  await anchor.click();
  await anchor.click({ button: "middle" });
  await anchor.click({ modifiers: ["Control"] });
  expect(await page.evaluate(() => window.openedLinks)).toEqual([HREF, HREF]);
  // Trang mới, nếu có, chỉ báo tới sau vài trăm mili giây (phiếu P-F88, ca 13).
  await page.waitForTimeout(700);
  expect(page.url()).toBe(before);
  expect(opened).toEqual([]);
});

test("P-F07 case 4: inside the app the system opener gets an allowed address only", async ({
  page,
}) => {
  await page.goto("/");
  const sent = await page.evaluate(async () => {
    const calls = [];
    globalThis.isTauri = true;
    window.__TAURI_INTERNALS__ = {
      invoke: (command, args) => {
        calls.push([command, args.url]);
        return Promise.resolve();
      },
    };
    const { openLink } = await import("/src/lib/editor/open-link.ts");
    await openLink("HTTPS://Example.com/a b");
    for (const address of ["file:///C:/a.docx", "javascript:alert(1)", "tel:1"])
      await openLink(address).then(
        () => calls.push(address),
        () => undefined,
      );
    return calls;
  });
  expect(sent).toEqual([
    ["plugin:opener|open_url", "https://example.com/a%20b"],
  ]);
});

test("P-F07 case 5: pasted script and file links keep their text only", async ({
  page,
}) => {
  await mount(page, docOf(block("a")));
  await pick(page, 1);
  await pasteHtml(
    page,
    [
      "javascript:alert(1)",
      "java&#9;script:alert(1)",
      "file:///C:/a.docx",
      "ftp://example.com/",
      "tel:+84123",
      "#dau-trang",
    ]
      .map((href) => `<a href="${href}">chữ</a>`)
      .join(" ") + ` <a href="${HREF}">giữ</a>`,
  );
  expect(await inline(page)).toEqual([
    text("chữ chữ chữ chữ chữ chữ "),
    text("giữ", link()),
  ]);
});

test("P-F07 case 6: find and replace work through the new marks like bold", async ({
  page,
}) => {
  await mount(
    page,
    docOf(
      block("a", text("Ra bến", link()), text(" gió, về.", mark("strike"))),
    ),
  );
  const replaced = await page.evaluate(() => {
    const { find } = window.docEditor;
    find.start();
    find.setQuery("bến gió", false);
    return find.replaceAll("cầu tre");
  });
  expect(replaced).toBe(1);
  // Chỗ khớp đi qua ranh giới dấu lấy dấu của ký tự đầu.
  expect(await inline(page)).toEqual([
    text("Ra cầu tre", link()),
    text(", về.", mark("strike")),
  ]);
});

test("P-F07 case 10: a typed or pasted address stays plain text", async ({
  page,
}) => {
  await mount(page, docOf(block("a")));
  await pick(page, 1);
  await page.keyboard.type("lilikan.vn https://lilikan.vn ");
  await page.evaluate(() => {
    const clipboardData = new DataTransfer();
    clipboardData.setData("text/plain", "https://example.com/");
    window.docEditor.editor.view.dom.dispatchEvent(
      new ClipboardEvent("paste", {
        clipboardData,
        bubbles: true,
        cancelable: true,
      }),
    );
  });
  expect(await inline(page)).toEqual([
    text("lilikan.vn https://lilikan.vn https://example.com/"),
  ]);
});

test("P-F07 case 11: Ctrl+Shift+S does not strike text", async ({ page }) => {
  await mount(page, PLAIN);
  await pick(page, 1, 5);
  await page.keyboard.press("Control+Shift+s");
  expect(await content(page)).toEqual(PLAIN);
  // Lệnh gạch ngang vẫn có, chỉ là không có phím.
  await run(page, { type: "strike" });
  expect((await inline(page))[0]).toEqual(text("Nghe", mark("strike")));
});

test("P-F07 invariant 1: an old doc opens byte for byte and reports nothing", async ({
  page,
}) => {
  const old = docOf(
    block("a", text("Đậm", mark("bold"), mark("italic")), {
      type: "hardBreak",
    }),
    { type: "sceneBreak" },
    { type: "heading", attrs: { id: "b", level: 3 }, content: [text("Hai")] },
  );
  await mount(page, old);
  await page.waitForTimeout(50);
  expect(JSON.stringify(await content(page))).toBe(JSON.stringify(old));
  expect(await page.evaluate(() => window.changes)).toEqual([]);
});

// ---------- nội dung lạ (Bất biến 4) ----------

const FOREIGN = docOf(
  block(
    "a",
    text("Gió", { type: "highlight", attrs: { color: "red" } }),
    text(" về", mark("bold")),
  ),
  {
    type: "bulletList",
    content: [
      { type: "listItem", content: [block("b", text("Cầu"))] },
      {
        type: "listItem",
        content: [
          block("c", { type: "mention", content: [text("Bến")] }, text(" Gió")),
        ],
      },
    ],
  },
  { type: "codeBlock", content: [text("Đêm"), text(" xuống")] },
);
const FOREIGN_TEXT = ["Gió về", "Cầu", "Bến Gió", "Đêm xuống"];

test("P-F07 case 9: unknown marks and blocks open read-only with all text and never report", async ({
  page,
}) => {
  const area = await mount(page, FOREIGN);
  await expect(area).toHaveAttribute("contenteditable", "false");
  await expect(area.locator("p")).toHaveText(FOREIGN_TEXT);
  await page.evaluate(() => {
    const { editor, format } = window.docEditor;
    // Nơi dùng mở sửa nhầm, và lệnh gọi thẳng, đều không đổi được bài.
    editor.setEditable(true);
    editor.commands.insertContentAt(1, "x");
    editor.commands.setTextSelection({ from: 1, to: 4 });
    format.run({ type: "bold" }, true);
    format.run({ type: "clear" }, true);
  });
  await expect(area).toHaveAttribute("contenteditable", "false");
  await expect(area.locator("p")).toHaveText(FOREIGN_TEXT);
  await page.waitForTimeout(50);
  expect(await page.evaluate(() => window.changes)).toEqual([]);
  expect(await content(page)).toEqual(FOREIGN);
});

// ---------- thuộc tính lạ (phiếu P-K36) ----------

const quote = (attrs) => ({
  type: "blockquote",
  attrs,
  content: [block("q", text("Ca dao"))],
});
const withAttrs = (node, attrs) => ({
  ...node,
  attrs: { ...node.attrs, ...attrs },
});
const heading = (id, value) => ({
  type: "heading",
  attrs: { id, level: 2 },
  content: [text(value)],
});
const NEWER_ATTRS = [
  [
    "a paragraph",
    docOf(
      block("a", text("Gió")),
      withAttrs(block("b", text("Bến")), { textAlign: "center" }),
    ),
    ["Gió", "Bến"],
  ],
  [
    "a heading",
    docOf(withAttrs(heading("a", "Đêm"), { textAlign: "center" })),
    ["Đêm"],
  ],
  ["a quote", docOf(quote({ source: "dân gian" })), ["Ca dao"]],
  [
    "a scene break",
    docOf(block("a", text("Gió")), {
      type: "sceneBreak",
      attrs: { sign: "***" },
    }),
    ["Gió"],
  ],
  // `false`, `0` và chuỗi rỗng vẫn là điều bản mới ghi, chỉ `null` mới nghĩa là «như cũ».
  [
    "a falsy value",
    docOf(withAttrs(block("a", text("Gió")), { indent: 0 })),
    ["Gió"],
  ],
  [
    "the doc itself",
    { ...PLAIN, attrs: { columns: 2 } },
    ["Nghe gió chướng về."],
  ],
  [
    "a link",
    docOf(
      block(
        "a",
        text("Gió", { type: "link", attrs: { href: HREF, title: "Bến" } }),
      ),
    ),
    ["Gió"],
  ],
  [
    "a format mark",
    docOf(
      block(
        "a",
        text("Gió "),
        text("về", { type: "bold", attrs: { weight: 900 } }),
      ),
    ),
    ["Gió về"],
  ],
];

for (const [where, doc, lines] of NEWER_ATTRS)
  test(`P-K36 cases 1 and 2: an unknown attribute on ${where} opens read-only and keeps the original`, async ({
    page,
  }) => {
    const area = await mount(page, doc);
    await expect(area).toHaveAttribute("contenteditable", "false");
    await expect(area.locator("p, h2")).toHaveText(lines);
    await page.evaluate(() => {
      const { editor, format } = window.docEditor;
      editor.setEditable(true);
      editor.commands.insertContentAt(1, "x");
      editor.commands.setTextSelection({ from: 1, to: 3 });
      format.run({ type: "italic" }, true);
    });
    await expect(area).toHaveAttribute("contenteditable", "false");
    await page.waitForTimeout(50);
    expect(await page.evaluate(() => window.changes)).toEqual([]);
    expect(await content(page)).toEqual(doc);
  });

test("P-K36 case 1: content of a newer version arriving later locks the editor, and older content unlocks it", async ({
  page,
}) => {
  const area = await mount(page, PLAIN);
  const load = (next) =>
    page.evaluate((json) => window.docEditor.setContent(json), next);
  const [, newer] = NEWER_ATTRS[0];
  await load(newer);
  await expect(area).toHaveAttribute("contenteditable", "false");
  expect(await content(page)).toEqual(newer);
  await load(PLAIN);
  await expect(area).toHaveAttribute("contenteditable", "true");
  expect(await content(page)).toEqual(PLAIN);
  expect(await page.evaluate(() => window.changes)).toEqual([]);
});

const UNSET = { textAlign: null, indent: null };
for (const [where, doc] of [
  [
    "one paragraph",
    docOf(block("a", text("Gió")), withAttrs(block("b", text("Bến")), UNSET)),
  ],
  [
    "every block and mark",
    docOf(
      withAttrs(heading("a", "Gió"), UNSET),
      withAttrs(
        block(
          "b",
          text("Bến", { type: "link", attrs: { href: HREF, title: null } }),
          text(" cũ", { type: "bold", attrs: { weight: null } }),
        ),
        UNSET,
      ),
    ),
  ],
])
  test(`P-K36 case 3: unknown attributes set to null on ${where} stay editable`, async ({
    page,
  }) => {
    const area = await mount(page, doc);
    await expect(area).toHaveAttribute("contenteditable", "true");
    await page.waitForTimeout(50);
    expect(await page.evaluate(() => window.changes)).toEqual([]);
    await page.evaluate(() => {
      window.docEditor.editor.commands.insertContentAt(1, "x");
    });
    await expect(area).toContainText("xGió");
    const saved = await content(page);
    expect(validate(saved), JSON.stringify(validate.errors)).toBe(true);
  });

// Mọi cây `doc` nằm trong một tệp mẫu.
function docsIn(value) {
  if (value === null || typeof value !== "object") return [];
  if (value.type === "doc") return [value];
  return Object.values(value).flatMap(docsIn);
}

test("P-K36 case 4: sample, imported and older docs stay editable", async ({
  page,
}) => {
  const samples = docsIn(
    JSON.parse(
      await readFile(
        new URL("../src/lib/samples/workspace.json", import.meta.url),
        "utf8",
      ),
    ),
  );
  expect(samples.length).toBeGreaterThan(0);
  // Bài nhập từ Word, Markdown chỉ có các nút, dấu và thuộc tính này.
  const imported = docOf(
    heading("a", "Một"),
    block("b", text("Gió", link(), mark("bold")), { type: "hardBreak" }),
    { type: "sceneBreak" },
  );
  // Bài cũ: đoạn chưa có ID, `attrs` rỗng hoặc vắng.
  const older = docOf(
    { type: "paragraph", content: [text("Bến")] },
    { type: "paragraph", attrs: {} },
  );
  await mount(page, PLAIN);
  const foreign = await page.evaluate(
    (docs) =>
      docs.filter((doc) => {
        window.docEditor.setContent(doc);
        return window.docEditor.isForeign();
      }),
    [...samples, imported, older],
  );
  expect(foreign).toEqual([]);
});

test("P-K36 case 4: every published attribute is declared, and new ones default to null", async ({
  page,
}) => {
  const published = Object.values(schema.$defs).flatMap(({ properties }) =>
    properties?.attrs
      ? [[properties.type.const, Object.keys(properties.attrs.properties)]]
      : [],
  );
  expect(published.length).toBeGreaterThan(0);
  await mount(page, PLAIN);
  const declared = await page.evaluate(() => {
    const { nodes, marks } = window.docEditor.editor.schema;
    return [...Object.values(nodes), ...Object.values(marks)].flatMap(
      ({ name, spec }) =>
        Object.entries(spec.attrs ?? {}).map(([attr, { default: value }]) => [
          `${name}.${attr}`,
          value ?? null,
        ]),
    );
  });
  const names = declared.map(([name]) => name);
  expect(names).toEqual(
    expect.arrayContaining(
      published.flatMap(([type, attrs]) =>
        attrs.map((attr) => `${type}.${attr}`),
      ),
    ),
  );
  // Mặc định khác `null` thì bản app cũ mở mọi bài ở chế độ chỉ đọc. `level` có từ bản đầu nên bản nào cũng biết.
  expect(
    declared.filter(
      ([name, value]) => value !== null && name !== "heading.level",
    ),
  ).toEqual([]);
});

test("P-K36 case 5: a wiki body with an unknown attribute opens read-only", async ({
  page,
}) => {
  await page.goto("/");
  await page.evaluate(async (initial) => {
    const [{ mount: render }, { default: BodyEditor }] = await Promise.all([
      import("/@id/svelte"),
      import("/src/lib/features/wiki-edit/BodyEditor.svelte"),
    ]);
    const target = document.createElement("div");
    document.body.replaceChildren(target);
    window.changes = [];
    render(BodyEditor, {
      target,
      props: {
        content: initial,
        label: "Bài viết",
        lang: "vi",
        readOnly: false,
        onchange: (next) => window.changes.push(next),
      },
    });
  }, NEWER_ATTRS[0][1]);
  await expect(page.getByRole("status")).toHaveText(
    "Bài này được viết bằng bản Lilikan mới hơn nên ở đây chỉ đọc được. Cập nhật Lilikan để sửa.",
  );
  const area = page.getByRole("textbox", { name: "Bài viết" });
  await expect(area).toHaveAttribute("contenteditable", "false");
  await area.click();
  await page.keyboard.type("x");
  await expect(area.locator("p")).toHaveText(["Gió", "Bến"]);
  expect(await page.evaluate(() => window.changes)).toEqual([]);
});

test("P-K36 case 6: looking for unknown attributes adds at most 5 ms to a 20,000-word chapter", async ({
  page,
}, testInfo) => {
  // 1.000 đoạn, mỗi đoạn 20 từ, ba lượt định dạng.
  const sentence = "gió chướng về sớm hơn mọi năm tre gõ vào".split(" ");
  const chapter = docOf(
    ...Array.from({ length: 1000 }, (_, index) =>
      block(
        `p${index}`,
        text(`${sentence.join(" ")} `),
        text(`${sentence.slice(0, 5).join(" ")} `, mark("bold")),
        text(sentence.slice(5).join(" "), link(), mark("italic")),
      ),
    ),
  );
  await mount(page, PLAIN);
  const added = await page.evaluate(async (doc) => {
    const { readDoc } = await import("/src/lib/editor/foreign-content.ts");
    const { schema: known } = window.docEditor.editor;
    const spent = (run) => {
      const start = performance.now();
      run();
      return performance.now() - start;
    };
    const gaps = Array.from({ length: 21 }, () => {
      const plain = spent(() => known.nodeFromJSON(doc));
      return spent(() => readDoc(known, doc)) - plain;
    });
    // Số giữa của 21 lượt: một lượt dọn rác không làm lệch.
    return gaps.sort((a, b) => a - b)[10];
  }, chapter);
  testInfo.annotations.push({
    type: "added",
    description: `${added.toFixed(2)} ms`,
  });
  expect(added).toBeLessThanOrEqual(5);
});

// ---------- trong Soạn thảo ----------

const writing = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const bar = (page) => page.getByRole("toolbar", { name: "Thanh định dạng" });
const extra = (page) =>
  bar(page).getByRole("button", { name: "Định dạng khác", exact: true });
const box = (page) => page.getByRole("dialog", { name: "Liên kết" });
const item = (page, name) =>
  page
    .getByRole("menu")
    .locator('[role^="menuitem"]')
    .filter({ hasText: name });
const written = (page) =>
  writing(page).evaluate((dom) => dom.editor.getJSON().content);

async function openChapter(page, next = PLAIN) {
  await page.addInitScript(installSampleHook);
  await page.goto("/");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(writing(page)).toBeFocused();
  await writing(page).evaluate(
    (dom, json) => dom.editor.commands.setContent(json, { emitUpdate: true }),
    next,
  );
}
const choose = (page, from, to = from) =>
  writing(page).evaluate(
    (dom, range) => {
      dom.editor.view.focus();
      dom.editor.commands.setTextSelection(range);
    },
    { from, to },
  );

test("P-F07 the «Thêm» menu holds the four commands and saves what they do", async ({
  page,
}) => {
  await openChapter(page);
  await choose(page, 1, 5);
  await extra(page).click();
  await expect(page.getByRole("menu").locator('[role^="menuitem"]')).toHaveText(
    [
      /Gạch chân\s*Ctrl\+U/,
      /^\s*Gạch ngang\s*$/,
      /Liên kết…\s*Ctrl\+K/,
      /^\s*Xóa định dạng\s*$/,
    ],
  );
  await item(page, "Gạch ngang").click();
  await expect(writing(page)).toBeFocused();
  await extra(page).click();
  await expect(item(page, "Gạch ngang")).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await page.keyboard.press("Escape");
  await expect
    .poll(async () =>
      (await sampleIpc((fn, arg) => page.evaluate(fn, arg)).calls())
        .filter(({ command }) => command === "edDocSave")
        .some(({ req }) => JSON.stringify(req).includes('"strike"')),
    )
    .toBe(true);
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  const kept = await written(page);
  await page.reload();
  await expect(writing(page).locator("s")).toHaveText("Nghe");
  expect(await written(page)).toEqual(kept);
});

test("P-F07 case 8: Ctrl+K adds, edits and removes a link from the keyboard", async ({
  page,
}) => {
  await openChapter(page);
  await choose(page, 1, 5);
  await page.keyboard.press("Control+k");
  const address = box(page).getByRole("textbox", { name: "Địa chỉ" });
  await expect(address).toBeFocused();
  await expect(box(page).getByRole("textbox")).toHaveCount(1);
  await expect(
    box(page).getByRole("button", { name: "Gỡ liên kết" }),
  ).toHaveCount(0);
  // Địa chỉ không được phép: báo sát trường, hộp còn mở, bài không đổi.
  await page.keyboard.type("javascript:alert(1)");
  await page.keyboard.press("Enter");
  await expect(address).toHaveAttribute("aria-invalid", "true");
  expect(JSON.stringify(await written(page))).not.toContain("link");
  await address.fill(HREF);
  await page.keyboard.press("Enter");
  await expect(box(page)).toHaveCount(0);
  await expect(writing(page)).toBeFocused();
  expect((await written(page))[0].content[0]).toEqual(text("Nghe", link()));
  // Vùng chọn còn nguyên, và phím tới đúng bài.
  await page.keyboard.press("ArrowRight");
  await page.keyboard.type("?");
  await expect(writing(page)).toHaveText("Nghe? gió chướng về.");
  await page.keyboard.press("Backspace");
  // Sửa từ một chỗ trong liên kết, rồi Esc: không đổi gì.
  await choose(page, 3);
  await page.keyboard.press("Control+k");
  await expect(address).toHaveValue(HREF);
  await page.keyboard.press("Escape");
  await expect(box(page)).toHaveCount(0);
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Control+k");
  await box(page).getByRole("button", { name: "Gỡ liên kết" }).click();
  await expect(box(page)).toHaveCount(0);
  await expect(writing(page)).toBeFocused();
  expect(await written(page)).toEqual(PLAIN.content);
  await page.keyboard.type("x");
  await expect(writing(page)).toHaveText("Ngxhe gió chướng về.");
});

test("P-F88 case 15: a bare web address gets its scheme, shown before it is saved", async ({
  page,
}) => {
  await openChapter(page);
  await choose(page, 1, 5);
  await page.keyboard.press("Control+k");
  const address = box(page).getByRole("textbox", { name: "Địa chỉ" });
  const refusals = [
    "javascript:alert(1.5)",
    "file:///C:/a.docx",
    "lilikan",
    "lilikan .vn",
    "hanh@lilikan.vn",
  ];
  for (const typed of refusals) {
    await address.fill(typed);
    await page.keyboard.press("Enter");
    await expect(address).toHaveAttribute("aria-invalid", "true");
    await expect(address).toHaveValue(typed);
  }
  await address.fill(" lilikan.vn/tai-ve ");
  await page.keyboard.press("Tab");
  await expect(address).toHaveValue("https://lilikan.vn/tai-ve");
  await address.fill("lilikan.vn");
  await page.keyboard.press("Enter");
  await expect(box(page)).toHaveCount(0);
  expect((await written(page))[0].content[0]).toEqual(
    text("Nghe", link("https://lilikan.vn")),
  );
});

test("P-F07 case 8: Escape closes the box while text is selected", async ({
  page,
}) => {
  await openChapter(page);
  await choose(page, 1, 5);
  await extra(page).click();
  await item(page, "Liên kết…").click();
  await expect(box(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(box(page)).toHaveCount(0);
  await expect(writing(page)).toBeFocused();
  expect(await written(page)).toEqual(PLAIN.content);
  await page.keyboard.type("Ừ");
  await expect(writing(page)).toHaveText("Ừ gió chướng về.");
});

test("P-F07 case 4: without a selection the box asks for the text to insert", async ({
  page,
}) => {
  await openChapter(page);
  await choose(page, 5);
  await page.keyboard.press("Control+k");
  await box(page).getByRole("textbox", { name: "Địa chỉ" }).fill(HREF);
  await box(page).getByRole("textbox", { name: "Chữ hiện ra" }).fill(" bến");
  await box(page).getByRole("button", { name: "Lưu" }).click();
  await expect(writing(page)).toBeFocused();
  // Chữ gõ ngay sau liên kết không dính vào liên kết.
  await page.keyboard.type("!");
  expect((await written(page))[0].content).toEqual([
    text("Nghe"),
    text(" bến", link()),
    text("! gió chướng về."),
  ]);
});

test("P-K36 case 1: a chapter with an unknown attribute is never saved in Studio", async ({
  page,
}) => {
  await openChapter(page);
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  await page.addInitScript(
    (patch) => {
      for (let callNumber = 1; callNumber <= 6; callNumber += 1)
        globalThis.lilikanSample.faults.push({
          command: "edDocOpen",
          callNumber,
          patch,
        });
    },
    { content: NEWER_ATTRS[0][1] },
  );
  await page.reload();
  await expect(page.locator("p.foreign")).toHaveText(
    "Bài này được viết bằng bản Lilikan mới hơn nên ở đây chỉ đọc được. Cập nhật Lilikan để sửa.",
  );
  const area = writing(page);
  await expect(area).toHaveAttribute("contenteditable", "false");
  await area.click();
  await page.keyboard.type("ghi đè");
  // Lâu hơn nhịp tự lưu.
  await page.waitForTimeout(1500);
  await expect(area.locator("p")).toHaveText(["Gió", "Bến"]);
  const calls = await sampleIpc((fn, arg) => page.evaluate(fn, arg)).calls();
  expect(calls.filter(({ command }) => command === "edDocSave")).toEqual([]);
});

test("P-F07 case 9: a newer chapter opens read-only in Studio and is never saved", async ({
  page,
}) => {
  await openChapter(page);
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  // Lượt tải lại nhận nội dung của bản app mới hơn.
  await page.addInitScript(
    (patch) => {
      for (let callNumber = 1; callNumber <= 6; callNumber += 1)
        globalThis.lilikanSample.faults.push({
          command: "edDocOpen",
          callNumber,
          patch,
        });
    },
    { content: FOREIGN },
  );
  await page.reload();
  const ipc = sampleIpc((fn, arg) => page.evaluate(fn, arg));
  await expect(
    page.getByText(
      "Bài này được viết bằng bản Lilikan mới hơn nên ở đây chỉ đọc được. Cập nhật Lilikan để sửa.",
    ),
  ).toBeVisible();
  const area = writing(page);
  await expect(area).toHaveAttribute("contenteditable", "false");
  await expect(area.locator("p")).toHaveText(FOREIGN_TEXT);
  const bold = bar(page).getByRole("button", { name: "Đậm" });
  await expect(bold).toHaveAttribute("aria-disabled", "true");
  // P-F88, ca 14: nút mờ nêu lý do, câu báo thẳng cột với chữ.
  await expect(bold).toHaveAccessibleDescription(
    "Đậm (Ctrl+B) · Viết bằng bản Lilikan mới hơn",
  );
  const textEdge = (locator) =>
    locator.evaluate((node) => {
      const style = getComputedStyle(node);
      return (
        node.getBoundingClientRect().left + Number.parseFloat(style.paddingLeft)
      );
    });
  const notice = page.locator("p.foreign");
  for (const width of [1100, 1440]) {
    await page.setViewportSize({ width, height: 800 });
    await expect
      .poll(async () => (await textEdge(notice)) - (await textEdge(area)))
      .toBeCloseTo(0, 0);
  }
  const saves = async () =>
    (await ipc.calls()).filter(({ command }) => command === "edDocSave").length;
  await area.click();
  await page.keyboard.type("ghi đè");
  // Lâu hơn nhịp tự lưu.
  await page.waitForTimeout(1500);
  expect(await saves()).toBe(0);
});

for (const width of [1100, 1440]) {
  test(
    `P-F07 the link box and the «Thêm» menu stay inside the window at ${width}px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 700 });
      await openChapter(page);
      await choose(page, 5);
      await extra(page).click();
      const inside = async (locator) => {
        const bounds = await locator.boundingBox();
        expect(bounds.x).toBeGreaterThanOrEqual(0);
        expect(bounds.y).toBeGreaterThanOrEqual(0);
        expect(bounds.x + bounds.width).toBeLessThanOrEqual(width);
        expect(bounds.y + bounds.height).toBeLessThanOrEqual(700);
      };
      await inside(page.getByRole("menu"));
      await item(page, "Liên kết…").click();
      await inside(box(page));
    },
  );
}

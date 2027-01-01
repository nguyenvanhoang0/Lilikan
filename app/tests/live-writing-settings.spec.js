// nhóm: settings-writing, settings-general, editor
// Nhóm Soạn thảo của Cài đặt nối tới vùng viết thật (phiếu P-E57), trên bộ lệnh mẫu.
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name";
import { installSampleHook, sampleIpc } from "./support/sample-ipc";

const row = (page, id) => page.locator(`[data-setting="${id}"]`);
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const writing = (page) => page.locator(".ProseMirror");
const toast = (page) => page.locator("[data-toast]");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const callsOf = async (page, name) =>
  (await ipcOf(page).calls()).filter(({ command }) => command === name);
const writesOf = async (page, key) =>
  (await callsOf(page, "cfgLocalSet"))
    .filter(({ req }) => req.key === key)
    .map(({ req }) => req.value);
const textStyle = (locator) =>
  locator.evaluate((node) => {
    const { fontFamily, fontSize, lineHeight } = getComputedStyle(node);
    return {
      family: fontFamily,
      size: Number.parseFloat(fontSize),
      line: Number.parseFloat(lineHeight),
    };
  });
// Như `live.ts` làm khi thiết lập đổi, không đi qua trang Cài đặt vì trang đó gỡ Soạn thảo.
const applyText = (page, font, size) =>
  page.evaluate(
    async ([nextFont, nextSize]) => {
      const { applyEditorText } =
        await import("/src/lib/ui/token/appearance.ts");
      applyEditorText(nextFont, nextSize);
    },
    [font, size],
  );

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
});

async function openWriting(page) {
  await page.goto("/#/settings");
  await page
    .locator("[data-settings-general] nav button")
    .filter({ hasText: "Soạn thảo" })
    .click();
  await expect(row(page, "font")).toBeVisible();
}
async function chooseSize(page, name) {
  await row(page, "font_size").getByRole("combobox").click();
  await page.getByRole("option", { name, exact: true }).click();
}
async function openChapter(page, text) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.insertText(text);
}

test("font, size and chapter length reach the open chapter and stay after a restart", async ({
  page,
}) => {
  await openChapter(page, "chữ ".repeat(1500).trim());
  await expect
    .poll(async () => (await callsOf(page, "edDocSave")).length)
    .toBeGreaterThan(0);
  const chapter = await page.evaluate(() => location.hash);
  await page.goto("/#/settings");
  await row(page, "status_items").getByText("Độ dài Chương dự kiến").click();
  await openWriting(page);
  await row(page, "font").getByRole("radio", { name: "Segoe UI" }).click();
  await chooseSize(page, "Lớn");
  const length = row(page, "chapter_length").getByRole("textbox");
  await length.fill("3000");
  await length.press("Enter");
  await expect.poll(() => writesOf(page, "ed.chapter_length")).toEqual([3000]);

  const check = async () => {
    await expect(page.getByText("50 % độ dài dự kiến")).toBeVisible();
    const body = await textStyle(writing(page));
    expect(body.size).toBeCloseTo(21, 1);
    expect(body.line).toBeCloseTo((21 * 32) / 18.5, 1);
    expect(body.family).toMatch(/^"?Segoe UI Variable Text/);
    await expect(writing(page)).toHaveAttribute("spellcheck", "false");
  };
  await page.evaluate((hash) => (location.hash = hash), chapter);
  await check();

  await page.addInitScript(() => {
    new MutationObserver((_, observer) => {
      if (document.querySelector("#app > *")) {
        const { edFont, edFontSize } = document.documentElement.dataset;
        globalThis.firstText = [edFont, edFontSize];
        observer.disconnect();
      }
    }).observe(document, { childList: true, subtree: true });
  });
  await page.reload();
  await check();
  expect(await page.evaluate(() => globalThis.firstText)).toEqual([
    "segoe",
    "large",
  ]);
});

test("the spellcheck choice reaches the editor and is off by default", async ({
  page,
}) => {
  await openChapter(page, "Nguyễn");
  await expect(writing(page)).toHaveAttribute("spellcheck", "false");
  const chapter = await page.evaluate(() => location.hash);
  await openWriting(page);
  const choices = row(page, "spellcheck").getByRole("radio");
  await expect(choices).toHaveCount(3);
  await expect(
    row(page, "spellcheck").getByRole("radio", { name: "Tắt" }),
  ).toBeChecked();
  await row(page, "spellcheck").getByRole("radio", { name: "Mọi bản" }).click();
  await expect.poll(() => writesOf(page, "ed.spellcheck")).toEqual(["all"]);
  await page.evaluate((hash) => (location.hash = hash), chapter);
  await expect(writing(page)).toHaveAttribute("spellcheck", "true");
});

test("bracket and quote choices reach the open chapter", async ({ page }) => {
  await openChapter(page, "A ");
  await page.keyboard.type('"');
  await expect(writing(page)).toHaveText("A “”");
  const chapter = await page.evaluate(() => location.hash);
  await openWriting(page);
  await row(page, "auto_pair").getByRole("switch").click();
  await row(page, "quote_style").getByRole("radio", { name: "Thẳng" }).click();
  await expect.poll(() => writesOf(page, "ed.auto_pair")).toEqual([false]);
  await expect
    .poll(() => writesOf(page, "ed.quote_style"))
    .toEqual(["straight"]);
  await page.evaluate((hash) => (location.hash = hash), chapter);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  // Truyện giữ kiểu ngoặc đã nhận lúc tạo (phiếu P-G69); tự đóng ngoặc vẫn theo máy.
  await page.keyboard.type(' "');
  await expect(writing(page)).toHaveText("A “” “");
  // Bản thảo ở Thư viện theo máy.
  await page.keyboard.press("Control+n");
  await expect(writing(page)).toHaveText("");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type('A "');
  await expect(writing(page)).toHaveText('A "');
});

test("toggling spellcheck while composing keeps text, caret and undo", async ({
  page,
}) => {
  await page.goto("/");
  await page.evaluate(async () => {
    const { createDocEditor } =
      await import("/src/lib/editor/create-editor.ts");
    const host = document.createElement("div");
    document.body.append(host);
    globalThis.docEditor = createDocEditor({
      element: host,
      label: "editor",
      lang: "vi",
    });
    globalThis.docEditor.focus();
  });
  const client = await page.context().newCDPSession(page);
  const area = page.getByRole("textbox", { name: "editor" });
  // Lệnh focus của editor chạy ở khung hình sau; gõ sớm hơn thì chữ rơi ra ngoài editor.
  await expect(area).toBeFocused();
  await page.keyboard.insertText("Trước ");
  await expect(area).toContainText("Trước");
  await client.send("Input.imeSetComposition", {
    text: "tiê",
    selectionStart: 3,
    selectionEnd: 3,
  });
  await page.evaluate(() => globalThis.docEditor.setSpellcheck(true));
  await expect(area).toHaveAttribute("spellcheck", "true");
  await client.send("Input.imeSetComposition", {
    text: "tiến",
    selectionStart: 4,
    selectionEnd: 4,
  });
  await page.evaluate(() => globalThis.docEditor.setSpellcheck(false));
  await client.send("Input.insertText", { text: "tiếng" });
  await page.keyboard.insertText(" sau");
  await expect(area).toHaveText("Trước tiếng sau");
  await expect(area).toHaveAttribute("spellcheck", "false");
  await page.evaluate(() => globalThis.docEditor.undo());
  await expect(area).not.toHaveText("Trước tiếng sau");
});

test("two open frames change together without losing caret, text or undo", async ({
  page,
}) => {
  await openChapter(page, "Chữ ở khung bên.");
  await paperName(page).click();
  await page.keyboard.type("Mười một");
  await page.keyboard.press("Enter");
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await button(page, "Chương mới").click();
  await expect(page.locator(".ProseMirror")).toHaveText("");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.insertText("Ậm ừ. Ỗng ẹo.");
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", {
      hasText: "Mười một",
    })
    .first()
    .click();
  await expect(writing(page)).toHaveCount(2);
  const area = page.locator('.ProseMirror[contenteditable="true"]');
  await area.click();
  await page.keyboard.press("Control+End");
  await page.keyboard.press("ArrowLeft");
  await expect
    .poll(async () => (await callsOf(page, "edDocSave")).length)
    .toBeGreaterThan(0);
  // Lượt lưu đang chờ của chữ mở đầu phải xong trước khi đếm.
  await page.waitForTimeout(1500);
  const before = (await callsOf(page, "edDocSave")).length;
  for (const [font, size] of [
    ["segoe", "small"],
    ["system", "xlarge"],
    ["segoe", "large"],
  ])
    await applyText(page, font, size);
  for (const editor of await writing(page).all())
    expect((await textStyle(editor)).size).toBeCloseTo(21, 1);
  // Tên bài ở khung phụ là `h2`, ở khung Chính là ô đổi tên (P-F63): cùng phông, cùng cỡ.
  const title = await textStyle(page.locator("[data-frame] .paper h2").first());
  expect(title.family).toMatch(/^"?Segoe UI Variable Text/);
  expect(await textStyle(paperName(page))).toEqual(title);
  await page.waitForTimeout(1500);
  expect((await callsOf(page, "edDocSave")).length).toBe(before);
  await page.keyboard.insertText("X");
  await expect(area).toHaveText("Ậm ừ. Ỗng ẹoX.");
  await page.keyboard.press("Control+z");
  await expect(area).toHaveText("Ậm ừ. Ỗng ẹo.");
});

test("four sizes keep the line ratio and never clip stacked marks", async ({
  page,
}) => {
  await openWriting(page);
  const sample = page.locator("[data-writing-sample]");
  const heading = page.locator("[data-settings-sidebar] h1");
  const fixed = await textStyle(heading);
  for (const font of ["serif", "segoe", "system"])
    for (const [size, px] of [
      ["small", 16.5],
      ["medium", 18.5],
      ["large", 21],
      ["xlarge", 26],
    ]) {
      await applyText(page, font, size);
      const style = await textStyle(sample);
      expect(style.size).toBeCloseTo(px, 1);
      expect(style.line).toBeCloseTo((px * 32) / 18.5, 1);
      const ink = await sample.evaluate(async (node) => {
        const { fontFamily, fontSize } = getComputedStyle(node);
        const font = `${fontSize} ${fontFamily}`;
        await document.fonts.load(font, "ẬỖỆgy");
        const context = document.createElement("canvas").getContext("2d");
        context.font = font;
        const box = context.measureText("ẬỖỆỰgyp");
        return box.actualBoundingBoxAscent + box.actualBoundingBoxDescent;
      });
      expect(ink).toBeLessThan(style.line);
    }
  // Tiêu đề ngoài vùng viết giữ phông và cỡ.
  expect(await textStyle(heading)).toEqual(fixed);
});

test("a failed write restores the choice and Thử lại sends it again", async ({
  page,
}) => {
  await openWriting(page);
  await ipcOf(page).fail("cfgLocalSet", 1, "db.disk_full");
  await chooseSize(page, "Rất lớn");
  await expect(toast(page)).toContainText(
    "Không xác nhận được việc lưu thiết lập.",
  );
  const html = page.locator("html");
  await expect(html).toHaveAttribute("data-ed-font-size", "medium");
  await expect(row(page, "font_size").getByRole("combobox")).toContainText(
    "Vừa",
  );
  await button(toast(page), "Thử lại").click();
  await expect(html).toHaveAttribute("data-ed-font-size", "xlarge");
  await expect
    .poll(() => writesOf(page, "ed.font_size"))
    .toEqual(["xlarge", "xlarge"]);
});

test("the last of three quick choices wins", async ({ page }) => {
  await openWriting(page);
  await ipcOf(page).hold("cfgLocalSet", 1);
  for (const name of ["Segoe UI", "Phông hệ thống", "Source Serif 4"])
    await row(page, "font").getByRole("radio", { name }).click();
  await ipcOf(page).release("cfgLocalSet", 1);
  await expect
    .poll(() => writesOf(page, "ed.font"))
    .toEqual(["segoe", "system", "serif"]);
  await expect(page.locator("html")).toHaveAttribute("data-ed-font", "serif");
});

test("the chapter length accepts 100 to 50,000 only", async ({ page }) => {
  await openWriting(page);
  const field = row(page, "chapter_length").getByRole("textbox");
  await expect(field).toHaveValue("2000");
  for (const wrong of ["99", "50001", "50.001", "", "ba nghìn", "12.5"]) {
    await field.fill(wrong);
    await field.press("Tab");
    await expect(field).toHaveAttribute("aria-invalid", "true");
    await expect(row(page, "chapter_length")).toContainText(
      "Nhập số từ 100 đến 50.000",
    );
    await expect(field).toHaveValue(wrong);
  }
  expect(await writesOf(page, "ed.chapter_length")).toEqual([]);
  for (const right of ["100", "50000", "3.000"]) {
    await field.fill(right);
    await field.press("Tab");
    await expect(field).not.toHaveAttribute("aria-invalid", "true");
  }
  await expect(field).toHaveValue("3000");
  await expect
    .poll(() => writesOf(page, "ed.chapter_length"))
    .toEqual([100, 50000, 3000]);
  await ipcOf(page).fail("cfgLocalSet", 4, "db.disk_full");
  await field.fill("4000");
  await field.press("Enter");
  await expect(toast(page)).toBeVisible();
  await expect(field).toHaveValue("3000");
});

test("search finds the six writing settings and focuses the control", async ({
  page,
}) => {
  await page.goto("/#/settings");
  const search = page.getByLabel("Tìm trong Cài đặt");
  for (const [query, id] of [
    ["phong vung viet", "font"],
    ["co chu", "font_size"],
    ["chinh ta", "spellcheck"],
    ["tu dong ngoac", "auto_pair"],
    ["ngoac kep", "quote_style"],
    ["do dai chuong", "chapter_length"],
  ]) {
    await search.fill(query);
    await page.locator(".results button").first().click();
    await expect(row(page, id).locator("[data-control] :focus")).toHaveCount(1);
  }
});

for (const width of [1440, 1100])
  test(
    `the writing group fits ${width} px and locks when read-only`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await openWriting(page);
      await applyText(page, "serif", "xlarge");
      expect(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
      ).toBe(true);
      await page.goto("/?vault=read-only#/settings");
      await openWritingGroup(page);
      await expect(row(page, "font_size").getByRole("combobox")).toBeDisabled();
      for (const radio of await row(page, "spellcheck")
        .getByRole("radio")
        .all())
        await expect(radio).toBeDisabled();
      await expect(
        row(page, "chapter_length").getByRole("textbox"),
      ).toBeDisabled();
      for (const radio of await row(page, "font").getByRole("radio").all())
        await expect(radio).toBeDisabled();
    },
  );
const openWritingGroup = (page) =>
  page
    .locator("[data-settings-general] nav button")
    .filter({ hasText: "Soạn thảo" })
    .click();

test("library and story headings keep their font", async ({ page }) => {
  const headings = () =>
    page
      .locator(":is(h1, h2, h3):visible")
      .evaluateAll((nodes) =>
        nodes.map((node) => [
          node.textContent,
          getComputedStyle(node).fontFamily,
          getComputedStyle(node).fontSize,
        ]),
      );
  const unchanged = async () => {
    await applyText(page, "serif", "medium");
    const before = await headings();
    expect(before.length).toBeGreaterThan(0);
    await applyText(page, "segoe", "xlarge");
    expect(await headings()).toEqual(before);
  };
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await expect(button(page, "+ Tạo Truyện")).toBeVisible();
  await unchanged();
  await button(page, "+ Tạo Truyện").click();
  await expect(button(page, "Chương mới")).toBeVisible();
  await unchanged();
});

test("idea text follows the writing font and size", async ({ page }) => {
  await page.goto("/#/p/ideas");
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Nội dung").fill("Hạnh giấu lá thư");
  await button(dialog, "Ghi ý").click();
  await applyText(page, "segoe", "large");
  const style = await textStyle(
    page.locator("[data-idea-detail]").getByLabel("Nội dung"),
  );
  expect(style.size).toBeCloseTo(21, 1);
  expect(style.family).toMatch(/^"?Segoe UI Variable Text/);
});

const STEPS = JSON.parse(
  readFileSync("tests/fixtures/p-e57/local-settings.json", "utf8"),
);
test("the sample bridge answers local settings like the real core", async ({
  page,
}) => {
  await page.goto("/");
  const answers = await page.evaluate(async (steps) => {
    const { sampleCommands } =
      await import("/src/lib/bridge/sample-commands.ts");
    const commands = sampleCommands(sessionStorage, {});
    const results = [];
    for (const { command, key, value } of steps)
      if (command === "cfg_local_set")
        await commands.cfgLocalSet({
          op_id: crypto.randomUUID(),
          key,
          target: null,
          value,
        });
      else results.push(await commands.cfgLocalGet({ key, target: null }));
    return results;
  }, STEPS);
  expect(answers).toEqual(
    STEPS.filter(({ result }) => result).map(({ result }) => result),
  );
});

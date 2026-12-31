// Tờ giấy trong Soạn thảo (phiếu P-F01, Bảng ca): bấm chỗ trống là viết được, cuối bài có khoảng trống, một khung là
// một tờ giấy đứng giữa, chỉ có viền. Đo trên màn Soạn thảo thật với bộ lệnh mẫu.
import { expect, test } from "@playwright/test";

const STORY = "#/story/00000000-0000-0000-0000-000000000010";
const THEMES = ["sys", "sang", "giay_am", "nga", "dong_co", "dark"];

const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const body = (page) => page.locator("[data-cell] [data-frame-body]").first();
const paragraphs = (page) => editor(page).locator(":scope > p");

async function openNewChapter(page, { width = 1440, height = 900 } = {}) {
  await page.setViewportSize({ width, height });
  await page.goto(`/${STORY}`);
  await page.getByRole("button", { name: "Chương mới", exact: true }).click();
  await expect(editor(page)).toBeFocused();
}

async function typeParagraphs(page, count) {
  for (let line = 1; line <= count; line += 1) {
    await page.keyboard.insertText(`Đoạn ${line} bên bến sông`);
    if (line < count) await page.keyboard.press("Enter");
  }
}

const blur = (page) => page.evaluate(() => document.activeElement?.blur());

// Khoảng từ đáy dòng có con trỏ tới đáy khung cuộn, và chiều cao khung.
const roomBelowCaret = (page) =>
  body(page).evaluate((area) => {
    const range = getSelection().getRangeAt(0).cloneRange();
    const rect =
      range.getClientRects()[0] ??
      range.startContainer.parentElement.getBoundingClientRect();
    const box = area.getBoundingClientRect();
    return {
      room: box.top + area.clientHeight - rect.bottom,
      above: rect.top - box.top,
      height: area.clientHeight,
    };
  });

const selectedText = (page) => page.evaluate(() => getSelection().toString());

for (const width of [1440, 1100, 760]) {
  test(`click on the blank paper below the text writes there at ${width}`, async ({
    page,
  }) => {
    await openNewChapter(page, { width });
    for (const at of [0.7, 0.995]) {
      await blur(page);
      const box = await body(page).boundingBox();
      await page.mouse.click(box.x + box.width / 2, box.y + box.height * at);
      await expect(editor(page)).toBeFocused();
      await page.keyboard.type("Hạnh");
    }
    await expect(editor(page)).toHaveText("HạnhHạnh");
  });
}

test("click below the text puts the caret at its end", async ({ page }) => {
  await openNewChapter(page);
  await typeParagraphs(page, 3);
  await page.keyboard.press("Control+Home");
  await blur(page);
  const box = await body(page).boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height * 0.8);
  await page.keyboard.type("X");
  await expect(paragraphs(page).last()).toHaveText("Đoạn 3 bên bến sôngX");
});

test("click beside a line puts the caret on that line, desk included", async ({
  page,
}) => {
  await openNewChapter(page);
  await typeParagraphs(page, 4);
  const area = await body(page).boundingBox();
  const line = await paragraphs(page).nth(1).boundingBox();
  const y = line.y + line.height / 2;
  for (const [x, words] of [
    [line.x - 30, "XĐoạn 2 bên bến sông"],
    [area.x + 6, "XXĐoạn 2 bên bến sông"],
    [line.x + line.width + 30, "XXĐoạn 2 bên bến sôngX"],
    [area.x + area.width - 20, "XXĐoạn 2 bên bến sôngXX"],
  ]) {
    await blur(page);
    await page.mouse.click(x, y);
    await expect(editor(page)).toBeFocused();
    await page.keyboard.type("X");
    await expect(paragraphs(page).nth(1)).toHaveText(words);
  }
});

test("dragging from the margin into the text selects it", async ({ page }) => {
  await openNewChapter(page);
  await typeParagraphs(page, 3);
  await blur(page);
  const line = await paragraphs(page).nth(1).boundingBox();
  const y = line.y + line.height / 2;
  await page.mouse.move(line.x - 40, y);
  await page.mouse.down();
  await page.mouse.move(line.x + 60, y, { steps: 5 });
  await page.mouse.move(line.x + 120, y, { steps: 5 });
  await page.mouse.up();
  expect(await selectedText(page)).toMatch(/^Đoạn 2/);
  await expect(editor(page)).toBeFocused();
});

test("click below a closing scene break adds one paragraph after it", async ({
  page,
}) => {
  await openNewChapter(page);
  // Dán để bài kết bằng dấu: chèn bằng nút luôn kèm một đoạn trống phía sau.
  await editor(page).evaluate((node) => {
    const clipboardData = new DataTransfer();
    clipboardData.setData("text/html", "<p>Hết cảnh</p><hr>");
    node.dispatchEvent(
      new ClipboardEvent("paste", { clipboardData, bubbles: true }),
    );
  });
  const breaks = editor(page).locator(":scope > hr:last-child");
  await expect(breaks).toHaveCount(1);
  const before = await editor(page).evaluate((node) => node.children.length);
  await blur(page);
  const box = await body(page).boundingBox();
  // Hai lần bấm ở hai chỗ, để lần sau không thành bấm đúp.
  const clickBlank = (at) =>
    page.mouse.click(box.x + box.width / 2, box.y + box.height * at);
  await clickBlank(0.8);
  await expect(editor(page).locator(":scope > *")).toHaveCount(before + 1);
  await page.keyboard.press("Control+z");
  await expect(editor(page).locator(":scope > *")).toHaveCount(before);
  await expect(breaks).toHaveCount(1);

  await clickBlank(0.6);
  const client = await page.context().newCDPSession(page);
  for (const text of ["H", "Ha", "Hạ", "Hạn"])
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await client.send("Input.insertText", { text: "Hạnh" });
  await expect(editor(page).locator(":scope > hr + p")).toHaveText("Hạnh");
  await expect(paragraphs(page).first()).toHaveText("Hết cảnh");
});

test("telex right after the click keeps every letter", async ({ page }) => {
  await openNewChapter(page);
  await blur(page);
  const box = await body(page).boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height * 0.6);
  const client = await page.context().newCDPSession(page);
  for (const text of ["H", "Ha", "Hạ", "Hạn"])
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await client.send("Input.insertText", { text: "Hạnh" });
  await page.keyboard.type(" đi");
  await expect(editor(page)).toHaveText("Hạnh đi");
});

test("the find bar keeps focus when clicked", async ({ page }) => {
  await openNewChapter(page);
  await page.keyboard.type("Bến sông");
  await page.keyboard.press("Control+f");
  const input = page.locator(".find-bar input").first();
  await input.click();
  await expect(input).toBeFocused();
});

for (const width of [1440, 1100, 760]) {
  test(`typing at the end keeps a third of the frame below at ${width}`, async ({
    page,
  }) => {
    await openNewChapter(page, { width });
    await typeParagraphs(page, 30);
    const { room, height } = await roomBelowCaret(page);
    expect(Math.abs(room - height / 3)).toBeLessThan(40);
  });
}

test("typing in the middle near the bottom edge does not jump", async ({
  page,
}) => {
  await openNewChapter(page);
  await typeParagraphs(page, 30);
  await body(page).evaluate((area) => (area.scrollTop = 0));
  const box = await body(page).boundingBox();
  // Dòng cuối còn thấy trọn trong khung.
  const y = await editor(page).evaluate((node, bottom) => {
    const shown = [...node.children].filter(
      (item) => item.getBoundingClientRect().bottom < bottom - 6,
    );
    const rect = shown.at(-1).getBoundingClientRect();
    return rect.top + rect.height / 2;
  }, box.y + box.height);
  await page.mouse.click(box.x + box.width / 2, y);
  await page.keyboard.type("X");
  expect(await body(page).evaluate((area) => area.scrollTop)).toBe(0);
  expect((await roomBelowCaret(page)).room).toBeGreaterThanOrEqual(0);
});

for (const width of [1440, 1100, 760]) {
  test(`one frame is one centred sheet at ${width}`, async ({ page }) => {
    await openNewChapter(page, { width });
    await page.keyboard.type("Hạnh");
    const cell = await page.locator("[data-cell]").boundingBox();
    const sheet = page.locator("[data-cell] [data-sheet]");
    const paper = await sheet.boundingBox();
    const text = await paragraphs(page).first().boundingBox();
    if (cell.width > 830) {
      expect(Math.abs(paper.width - 827)).toBeLessThan(6);
      expect(Math.abs(text.width - 685)).toBeLessThan(3);
    } else expect(Math.abs(paper.width - cell.width)).toBeLessThan(1);
    const centre = (box) => box.x + box.width / 2;
    expect(Math.abs(centre(paper) - centre(cell))).toBeLessThan(1);
    // Giấy chiếm hết chỗ thì thanh cuộn (8 px) nằm trong giấy.
    expect(Math.abs(centre(text) - centre(paper))).toBeLessThan(
      cell.width > 830 ? 1 : 5,
    );
    // Tên bài thẳng mép với chữ.
    const title = await page.locator("[data-paper-name]").boundingBox();
    expect(Math.abs(title.x - text.x)).toBeLessThan(1);
    await expect(sheet).toHaveCSS("border-top-width", "1px");
    await expect(sheet).toHaveCSS("border-left-width", "1px");
  });
}

test("no ring around the text, ring back in high contrast", async ({
  page,
}) => {
  await openNewChapter(page);
  await page.keyboard.type("Hạnh");
  await expect(editor(page)).toHaveCSS("outline-style", "none");
  await expect(page.locator("[data-frame] > section")).toHaveCSS(
    "outline-style",
    "none",
  );
  await page.emulateMedia({ forcedColors: "active" });
  await expect(editor(page)).toHaveCSS("outline-style", "solid");
  await expect(editor(page)).toHaveCSS("outline-width", "2px");
});

test("sheet, frames and bar have borders but no shadow in every theme", async ({
  page,
}) => {
  await openNewChapter(page);
  for (const theme of THEMES)
    for (const style of ["paper", "flat"]) {
      const shadows = await page.evaluate(
        ([name, kind]) => {
          document.documentElement.dataset.chuDe = name;
          document.documentElement.dataset.kieu = kind;
          return [
            "[data-frame] > section",
            "[data-sheet]",
            "[data-status-bar]",
          ].map(
            (selector) =>
              getComputedStyle(document.querySelector(selector)).boxShadow,
          );
        },
        [theme, style],
      );
      expect(shadows, `${theme} ${style}`).toEqual(["none", "none", "none"]);
    }
});

for (const [width, height] of [
  [1440, 900],
  [760, 900],
])
  test(`the status bar touches the page edges and the frames at ${width}`, async ({
    page,
  }) => {
    await openNewChapter(page, { width, height });
    const bar = await page.locator("[data-status-bar]").boundingBox();
    const cell = await page.locator("[data-cell]").boundingBox();
    const area = await page.locator(".content.studio").boundingBox();
    expect(Math.abs(bar.x - area.x)).toBeLessThan(1);
    expect(Math.abs(bar.width - area.width)).toBeLessThan(1);
    expect(Math.abs(bar.y - (cell.y + cell.height))).toBeLessThan(1);
  });

test("quick open does not move the frames", async ({ page }) => {
  await openNewChapter(page);
  const box = () => page.locator("[data-cell]").first().boundingBox();
  const before = await box();
  await page.keyboard.press("Control+p");
  await expect(page.locator("dialog[open]")).toBeVisible();
  expect(await box()).toEqual(before);
});

// Mở «Cầu Bến Gió» ở khung phụ, cạnh Chương vừa tạo.
async function openBeside(page) {
  await page.keyboard.press("Control+p");
  await expect(page.locator("dialog[open]")).not.toContainText("Đang tải…");
  await page.keyboard.type("Cầu Bến");
  await expect(page.getByRole("option").first()).toContainText("Cầu Bến Gió");
  await page.keyboard.press("Control+Enter");
  await expect(page.locator("[data-cell][data-frame]")).toHaveCount(2);
}

test("two frames keep their frames, and a click does not write in the read-only one", async ({
  page,
}) => {
  await openNewChapter(page);
  await page.keyboard.type("Hạnh");
  await openBeside(page);
  await expect(page.locator("[data-sheet]")).toHaveCount(0);
  const [main, side] = [0, 1].map((at) => page.locator(`[data-cell="${at}"]`));
  for (const cell of [main, side]) {
    await expect(cell.locator("section")).toHaveCSS("border-top-width", "1px");
    await expect(cell.locator("section")).toHaveCSS("box-shadow", "none");
    // Tên bài ở khung Chính và khung phụ giống nhau.
    const title = cell.locator("[data-paper-name], .head > h2");
    await expect(title).toHaveCSS("font-weight", "500");
    await expect(title).toHaveCSS("margin-bottom", "18px");
    await expect(cell.locator(".kicker")).toHaveCSS("font-size", "11px");
  }
  const text = side.locator(".ProseMirror");
  const before = await text.textContent();
  const box = await side.locator("[data-frame-body]").boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height * 0.8);
  await page.keyboard.type("X");
  await expect(text).toHaveText(before);
  await expect(text).toHaveAttribute("contenteditable", "false");

  // Khung Chính đang sửa còn viền nhấn của khung, và bấm chỗ trống viết được.
  const blank = await main.locator("[data-frame-body]").boundingBox();
  await page.mouse.click(blank.x + 6, blank.y + blank.height * 0.8);
  await page.keyboard.type("X");
  await expect(main.locator(".ProseMirror")).toHaveText("HạnhX");
  await expect(main.locator("section")).toHaveCSS("outline-width", "2px");
});

test("going from one frame to two and back keeps the caret and its line in view", async ({
  page,
}) => {
  await openNewChapter(page);
  await typeParagraphs(page, 40);
  for (let step = 0; step < 15; step += 1) await page.keyboard.press("ArrowUp");
  const line = page.locator('[data-cell="0"] .ProseMirror > p').nth(24);
  const inView = async () => {
    const row = await line.boundingBox();
    const area = await body(page).boundingBox();
    // Dòng này nằm sát mép trên, được khuất tối đa phần giãn dòng.
    return row.y >= area.y - 8 && row.y + row.height <= area.y + area.height;
  };
  expect(await inView()).toBe(true);
  await openBeside(page);
  await expect.poll(inView).toBe(true);
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page.getByRole("menuitemradio", { name: "Một khung" }).click();
  await expect(page.locator("[data-sheet]:visible")).toHaveCount(1);
  await expect.poll(inView).toBe(true);
  // Về vùng viết bằng phím như tác giả: `focus()` thẳng vào phần tử làm trình duyệt cuộn về đầu bài.
  const text = page.locator('[data-cell="0"] .ProseMirror');
  await expect(async () => {
    await page.keyboard.press("F6");
    await expect(text).toBeFocused({ timeout: 200 });
  }).toPass();
  await page.keyboard.type("X");
  await expect(line).toHaveText("Đoạn 25 bên bến sôngX");
  expect(await inView()).toBe(true);
});

// Soạn thảo sát mép, chỗ đang viết ghi ở dải khung cửa sổ (phiếu P-F63, Bảng ca).
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { installSampleHook } from "./support/sample-ipc.js";

const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const STORY = workspace.stories[0];
const VOLUME = workspace.volumes[0];
const VOLUME_CHAPTER = workspace.chapters.find(
  (item) => item.volume_id === VOLUME.volume_id && item.doc_id !== null,
);
const DRAFT = workspace.docs.find((doc) => doc.title === "Ghi chép về Bến Gió");

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const strip = (page) => page.locator("[data-tab-strip]");
const windowTitle = (page) => page.locator("header.frame .title");
const back = (page) => strip(page).locator("a.back");
const more = (page) => button(strip(page), "Lệnh của tài liệu");
const nameButton = (page) =>
  page.locator("[data-paper-name] .title").getByRole("button");
const nameField = (page) => page.getByRole("textbox", { name: /^Đổi tên / });
const titleReads = async (page, ...parts) =>
  expect
    .poll(async () =>
      (await windowTitle(page).innerText()).replace(/\s+/g, " ").trim(),
    )
    .toBe(parts.join(" · "));
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const paper = (scope) => scope.locator(".ProseMirror");

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
});

async function rename(page, title) {
  await nameButton(page).click();
  await page.keyboard.type(title);
  await page.keyboard.press("Enter");
  await expect(nameButton(page)).toHaveText(title);
}

// Một Truyện có các Chương mang tên cho trước, tạo bằng thao tác thật; dừng ở Chương cuối.
async function openStory(page, ...titles) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  for (const title of titles) {
    await button(page, "Chương mới").click();
    await expect(editor(page)).toBeFocused();
    await page.keyboard.type(`Chữ của ${title}.`);
    await rename(page, title);
    if (title !== titles.at(-1)) await back(page).click();
  }
}

async function openBeside(page, title) {
  await button(strip(page), /^Bố cục của tab/).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: title })
    .first()
    .click();
}

const box = (locator) => locator.boundingBox();

test("cases 1, 8: the studio touches the frame, the rail and the right edge", async ({
  page,
}) => {
  await openStory(page, "Bến");
  for (const width of [1440, 1100, 840]) {
    await page.setViewportSize({ width, height: 800 });
    const [bar, tabs, rail, tools, status] = await Promise.all([
      box(page.locator("header.frame")),
      box(strip(page)),
      box(page.locator("nav[data-position]")),
      box(page.locator("[data-studio-body] > aside")),
      box(page.locator("[data-status-bar]")),
    ]);
    expect(tabs.y, `${width}`).toBeCloseTo(bar.y + bar.height, 0);
    expect(tabs.x, `${width}`).toBeCloseTo(rail.x + rail.width, 0);
    expect(tools.x + tools.width, `${width}`).toBeCloseTo(width, 0);
    expect(status.x + status.width, `${width}`).toBeCloseTo(width, 0);
    expect(status.y + status.height, `${width}`).toBeCloseTo(800, 0);
    for (const item of [back(page), more(page)]) {
      const at = await box(item);
      expect(at.x).toBeGreaterThanOrEqual(tabs.x);
      expect(at.x + at.width).toBeLessThanOrEqual(width);
    }
  }
});

test("the paper starts at least 70 px higher than before at 1440 px", async ({
  page,
}) => {
  await openStory(page, "Bến");
  const { y } = await box(page.locator("[data-toolbar]"));
  // Mã cũ đo được 158 px: lề 32, hàng đầu trang 30, khe 16, rồi dải tab 44 dưới dải khung 36.
  expect(158 - y).toBeGreaterThanOrEqual(70);
  await expect(page.locator("[data-studio-notices]")).toHaveCount(0);
});

test("cases 2, 3: one way back and one ⋯ with two named groups", async ({
  page,
}) => {
  await openStory(page, "Bến");
  await expect(back(page)).toHaveAccessibleName("Về Truyện");
  await expect(button(page, "Lệnh của tab")).toHaveCount(0);
  await more(page).click();
  await expect(page.getByRole("menu").locator(".heading")).toHaveText([
    "Tài liệu · Bến",
    "Tab",
  ]);
  // Hai lệnh chung đứng cuối; «Tập trung» của phiếu P-E87.
  await expect(page.getByRole("menuitem").nth(-2)).toContainText("Ghi ý");
  await expect(page.getByRole("menuitem").last()).toContainText("Tập trung");
  await page.keyboard.press("Escape");
  await strip(page).getByRole("tab").click({ button: "right" });
  await expect(page.getByRole("menuitem")).toHaveText([/Đổi tên/, /Đóng tab/]);
  await page.keyboard.press("Escape");
  await back(page).click();
  await expect(page).toHaveURL(/#\/library\/story\/|#\/story\//);
});

test("cases 4, 5: the frame names story, volume, chapter and follows a rename", async ({
  page,
}) => {
  await openStory(page, "Bến");
  await titleReads(page, "Truyện chưa đặt tên", "Chương 1", "Bến");
  await rename(page, "Bến Gió");
  await titleReads(page, "Truyện chưa đặt tên", "Chương 1", "Bến Gió");
  await back(page).click();
  await titleReads(page, "Truyện chưa đặt tên");
});

test("case 4: a 200 character name is cut at its end and the window buttons stay", async ({
  page,
}) => {
  const long = "Đêm dài bên cầu ".repeat(13).slice(0, 199) + "!";
  await openStory(page, long);
  await page.setViewportSize({ width: 840, height: 700 });
  const tail = windowTitle(page).locator(".tail");
  expect(
    await tail.evaluate((element) => element.scrollWidth > element.clientWidth),
  ).toBe(true);
  const controls = page.getByRole("group", { name: "Điều khiển cửa sổ" });
  const at = await box(page.locator("header.frame .controls"));
  expect(at.x + at.width).toBeCloseTo(840, 0);
  expect(at.width).toBeCloseTo(3 * 46, 0);
  const text = await box(tail);
  expect(text.x + text.width).toBeLessThanOrEqual(at.x);
  await expect(controls.or(page.locator(".controls")).first()).toBeVisible();
});

test("case 6: the mouse, F2 and the palette all rename on the paper", async ({
  page,
}) => {
  await openStory(page, "Bến");
  await rename(page, "Bằng chuột");
  await nameButton(page).focus();
  await page.keyboard.press("F2");
  await expect(nameField(page)).toBeFocused();
  await page.keyboard.type("Bằng F2");
  await page.keyboard.press("Enter");
  await expect(nameButton(page)).toHaveText("Bằng F2");
  await editor(page).click();
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type("Đổi tên");
  await page
    .getByRole("option", { name: /^Đổi tên/ })
    .first()
    .click();
  await expect(nameField(page)).toBeFocused();
  await page.keyboard.type("Bằng Bảng lệnh");
  await page.keyboard.press("Enter");
  await expect(nameButton(page)).toHaveText("Bằng Bảng lệnh");
  await titleReads(page, "Truyện chưa đặt tên", "Chương 1", "Bằng Bảng lệnh");
  await expect(page.locator("h1")).toHaveCount(1);
});

test("cases 5, 6b: the frame and ⋯ follow the pane being written", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await openStory(page, "Mười một", "Mười hai");
  await openBeside(page, "Mười một");
  await titleReads(page, "Truyện chưa đặt tên", "Chương 2", "Mười hai");
  await button(frame(page, "Mười một"), "Sửa ở đây").click();
  await expect(paper(frame(page, "Mười một"))).toHaveAttribute(
    "contenteditable",
    "true",
  );
  await titleReads(page, "Truyện chưa đặt tên", "Chương 1", "Mười một");
  await more(page).click();
  await expect(page.getByRole("menu").locator(".heading").first()).toHaveText(
    "Tài liệu · Mười một",
  );
  await page.getByRole("menuitem", { name: "Sao chép văn bản thuần" }).click();
  await expect
    .poll(() => page.evaluate(() => navigator.clipboard.readText()))
    .toBe("Chữ của Mười một.");
  // Dải báo đứng giữa thanh trên và khung viết, có lề 16 px.
  const notice = page.locator("[data-studio-notices]");
  await expect(notice).toBeVisible();
  const [at, tabs, area] = await Promise.all([
    box(notice),
    box(strip(page)),
    box(page.locator("[data-panel]:not([inert])")),
  ]);
  expect(at.y).toBeGreaterThanOrEqual(tabs.y + tabs.height - 1);
  expect(at.y + at.height).toBeCloseTo(area.y, 0);
  expect(
    await notice.evaluate((element) => getComputedStyle(element).padding),
  ).toBe("16px");
});

test("the name on the paper looks the same in the main and the side pane", async ({
  page,
}) => {
  await openStory(page, "Mười một", "Mười hai");
  await openBeside(page, "Mười một");
  const look = (locator) =>
    locator.evaluate((element) => {
      const style = getComputedStyle(element);
      return [
        style.fontFamily,
        style.fontSize,
        style.fontWeight,
        style.letterSpacing,
        style.lineHeight,
      ];
    });
  // Từ đáy dòng nhỏ tới đỉnh tên, và từ đáy tên tới vùng viết.
  const gaps = (scope, name) =>
    scope.evaluate((element, selector) => {
      const at = (query) =>
        element.querySelector(query).getBoundingClientRect();
      const title = at(selector);
      return [
        title.top - at(".kicker").bottom,
        at(".ProseMirror").top - title.bottom,
      ].map(Math.round);
    }, name);
  const side = frame(page, "Mười một");
  const main = frame(page, "Mười hai");
  const expected = await look(side.locator("h2.title"));
  expect(await look(nameButton(page))).toEqual(expected);
  expect(await gaps(main, "[data-paper-name] .title")).toEqual(
    await gaps(side, "h2.title"),
  );
  await nameButton(page).click();
  expect(await look(nameField(page))).toEqual(expected);
});

test("the tabs of a story keep Thư viện before its name", async ({ page }) => {
  await page.goto(`/#/story/${STORY.story_id}`);
  await titleReads(page, STORY.title);
  for (const tab of ["review-queue", "progress"]) {
    await page.goto(`/#/story/${STORY.story_id}?tab=${tab}`);
    await titleReads(page, "Thư viện", STORY.title);
  }
  await page.goto(`/#/story/${STORY.story_id}`);
  await titleReads(page, STORY.title);
});

test("case 9: a tab without a document names its screen", async ({ page }) => {
  await openStory(page, "Bến");
  await page.keyboard.press("Control+t");
  await titleReads(page, "Soạn thảo");
  await expect(back(page)).toHaveAccessibleName("Về Truyện");
  await button(strip(page), "Lệnh của tab").click();
  await expect(page.getByRole("menu").locator(".heading")).toHaveText(["Tab"]);
  await page.keyboard.press("Escape");
  await strip(page).getByRole("tab", { name: /Bến/ }).click();
  await titleReads(page, "Truyện chưa đặt tên", "Chương 1", "Bến");
});

test("case 8: twelve tabs leave the way back, the layout and ⋯ in sight", async ({
  page,
}) => {
  await openStory(page, "Tên Chương dài để chật dải tab");
  for (let count = 1; count < 12; count += 1)
    await page.keyboard.press("Control+t");
  for (const width of [1100, 840]) {
    await page.setViewportSize({ width, height: 700 });
    await expect(
      button(strip(page), "10 tab khác")
        .or(strip(page).getByRole("button", { name: /tab khác/ }))
        .first(),
    ).toBeVisible();
    for (const item of [
      back(page),
      strip(page).getByRole("button", { name: /^Bố cục của tab/ }),
      strip(page).getByRole("button", { name: /^Lệnh của/ }),
    ]) {
      await expect(item).toBeVisible();
      const at = await box(item);
      expect(at.x + at.width).toBeLessThanOrEqual(width);
    }
  }
});

test("case 10: with gaps the outer edges stay flush and the caret stays", async ({
  page,
}) => {
  await openStory(page, "Mười một", "Mười hai");
  await openBeside(page, "Mười một");
  const flush = async () => {
    const area = await box(page.locator("[data-panel]:not([inert])"));
    const cells = await page
      .locator("[data-panel]:not([inert]) [data-frame]")
      .evaluateAll((items) =>
        items.map((item) => item.getBoundingClientRect().toJSON()),
      );
    expect(Math.min(...cells.map(({ left }) => left))).toBeCloseTo(area.x, 0);
    expect(Math.min(...cells.map(({ top }) => top))).toBeCloseTo(area.y, 0);
    expect(Math.max(...cells.map(({ right }) => right))).toBeCloseTo(
      area.x + area.width,
      0,
    );
  };
  await flush();
  await paper(frame(page, "Mười hai")).click();
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowRight");
  await button(strip(page), /^Bố cục của tab/).click();
  await page.getByRole("menuitemcheckbox").click();
  await flush();
  await paper(frame(page, "Mười hai")).focus();
  await page.keyboard.type("|");
  await expect(paper(frame(page, "Mười hai"))).toHaveText("C|hữ của Mười hai.");
});

test("case 4: a volume chapter and drafts write the right path", async ({
  page,
}) => {
  await page.goto(`/#/story/${STORY.story_id}/volume/${VOLUME.volume_id}`);
  await titleReads(page, STORY.title, VOLUME.title);
  await page
    .getByRole("main")
    .locator(`a[href$="${VOLUME_CHAPTER.doc_id}"]`)
    .click();
  await expect(editor(page)).toBeFocused();
  await titleReads(
    page,
    STORY.title,
    VOLUME.title,
    `Chương ${VOLUME_CHAPTER.chapter_no}`,
    VOLUME_CHAPTER.title,
  );
  await expect(back(page)).toHaveAccessibleName("Về Quyển");
  await page.goto(`/#/studio/${DRAFT.context_id}/${DRAFT.doc_id}`);
  await titleReads(page, "Bản thảo", DRAFT.title);
});

test("case 6: renaming from another tab brings the main pane forward", async ({
  page,
}) => {
  await openStory(page, "Bến");
  await page.keyboard.press("Control+t");
  await titleReads(page, "Soạn thảo");
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type("Đổi tên");
  await page
    .getByRole("option", { name: /^Đổi tên/ })
    .first()
    .click();
  await expect(nameField(page)).toBeFocused();
  await titleReads(page, "Truyện chưa đặt tên", "Chương 1", "Bến");
});

test("case 9: with no main copy left the frame names the screen", async ({
  page,
}) => {
  await openStory(page, "Mười một", "Mười hai");
  await openBeside(page, "Mười một");
  await frame(page, "Mười hai")
    .getByRole("button", { name: /^Đóng khung/ })
    .click();
  await titleReads(page, "Soạn thảo");
  await expect(back(page)).toBeVisible();
});

test("case 10: the place in a long chapter survives a tab switch", async ({
  page,
}) => {
  await openStory(page, "Dài");
  await editor(page).click();
  await page.keyboard.press("Control+End");
  for (let line = 0; line < 40; line += 1) {
    await page.keyboard.press("Enter");
    await page.keyboard.type(`Dòng ${line}`);
  }
  for (let line = 0; line < 20; line += 1) await page.keyboard.press("ArrowUp");
  const body = page.locator("[data-panel]:not([inert]) [data-frame-body]");
  const top = await body.evaluate((element) => element.scrollTop);
  expect(top).toBeGreaterThan(0);
  await page.keyboard.press("Control+t");
  await strip(page).getByRole("tab", { name: /Dài/ }).click();
  expect(await body.evaluate((element) => element.scrollTop)).toBe(top);
  await editor(page).focus();
  await page.keyboard.type("|");
  await expect(editor(page).locator("p", { hasText: "|" })).toContainText(
    "Dòng 19",
  );
});

test("case 6b: a frame of an old version only copies and exports, from its own text", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await openStory(page, "Bến");
  await page.locator('[data-tool-button="versions"]').click();
  const column = page.locator("[data-studio-body] > aside");
  await button(column, "Tạo phiên bản…").click();
  await button(page.getByRole("dialog"), "Lưu phiên bản").click();
  await editor(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Thêm.");
  // 1.440 px không đủ chỗ cho ba cột chữ nên hai cột so sánh sang tab riêng.
  await button(column, "So sánh").last().click();
  await expect(strip(page).getByRole("tab")).toHaveCount(2);
  await more(page).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    /Sao chép Markdown/,
    /Sao chép văn bản thuần/,
    /Xuất Markdown/,
    /Đổi tên/,
    /Đóng tab/,
    /Tập trung/,
  ]);
  await page.getByRole("menuitem", { name: "Sao chép văn bản thuần" }).click();
  await expect
    .poll(() => page.evaluate(() => navigator.clipboard.readText()))
    .toBe("Chữ của Bến.");
});

test("case 6: F2 while writing opens the name of the main pane only", async ({
  page,
}) => {
  await openStory(page, "Mười một", "Mười hai");
  await editor(page).click();
  await page.keyboard.press("F2");
  await expect(nameField(page)).toBeFocused();
  await expect(nameField(page)).toHaveValue("Mười hai");
  await page.keyboard.press("Escape");
  // Đang viết ở khung phụ thì F2 không đổi tên bài khác.
  await openBeside(page, "Mười một");
  await button(frame(page, "Mười một"), "Sửa ở đây").click();
  await expect(paper(frame(page, "Mười một"))).toBeFocused();
  await page.keyboard.press("F2");
  await expect(nameField(page)).toHaveCount(0);
});

// P-F88, ca 6 và 16. Hai ca đầu và ca tên cửa sổ là hồi quy: mã cũ đã chạy đúng.
const openMenu = async (page, name) => {
  await more(page).click();
  await page.getByRole("menuitem", { name }).click();
};
const sampleCalls = (page, command) =>
  page.evaluate(
    (name) =>
      globalThis.lilikanSample.calls
        .filter((call) => call.command === name)
        .map(({ req }) => req),
    command,
  );

test("P-F88 case 6: exporting from the side pane exports its own chapter", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await openStory(page, "Mười một", "Mười hai");
  const chapterOf = (title) =>
    page.evaluate(
      (name) =>
        JSON.parse(sessionStorage.getItem("lilikan.sample")).chapters.find(
          (chapter) => chapter.title === name,
        ).chapter_id,
      title,
    );
  await openBeside(page, "Mười một");
  await button(frame(page, "Mười một"), "Sửa ở đây").click();
  await titleReads(page, "Truyện chưa đặt tên", "Chương 1", "Mười một");
  await openMenu(page, "Xuất Markdown…");
  await expect.poll(() => sampleCalls(page, "vaultExport")).toHaveLength(1);
  const [sent] = await sampleCalls(page, "vaultExport");
  expect(JSON.stringify(sent)).toContain(await chapterOf("Mười một"));
  expect(JSON.stringify(sent)).not.toContain(await chapterOf("Mười hai"));
});

test("P-F88 case 6: a tab holding a screen is named after it and has no document commands", async ({
  page,
}) => {
  await openStory(page, "Bến");
  await button(strip(page), "Tab mới").click();
  await page.getByRole("menuitem", { name: "Hành trình viết" }).click();
  await titleReads(page, "Hành trình viết");
  await expect(back(page)).toHaveAccessibleName("Về Truyện");
  await button(strip(page), "Lệnh của tab").click();
  await expect(page.getByRole("menu").locator(".heading")).toHaveText(["Tab"]);
});

test("P-F88 case 6: the window title keeps a 191 character name whole", async ({
  page,
}) => {
  const long = "Đêm dài bên cầu ".repeat(12).slice(0, 190) + "!";
  await openStory(page, long);
  await expect(page).toHaveTitle(new RegExp(`${long}`));
});

test("P-F88 case 16: copying an old version with unknown blocks gives the readable text", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.addInitScript(installSampleHook);
  await openStory(page, "Bến");
  await page.locator('[data-tool-button="versions"]').click();
  const column = page.locator("[data-studio-body] > aside");
  await button(column, "Tạo phiên bản…").click();
  await button(page.getByRole("dialog"), "Lưu phiên bản").click();
  await editor(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Thêm.");
  await button(column, "So sánh").last().click();
  await expect(strip(page).getByRole("tab")).toHaveCount(2);
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.push({
      command: "verRevisionGet",
      patch: {
        content: {
          type: "doc",
          content: [
            {
              type: "paragraph",
              content: [
                {
                  type: "text",
                  text: "Chữ cũ",
                  marks: [{ type: "future_mark" }],
                },
              ],
            },
            { type: "future", content: [{ type: "text", text: "Bảng mới" }] },
          ],
        },
      },
    });
  });
  await openMenu(page, "Sao chép văn bản thuần");
  await expect
    .poll(() => page.evaluate(() => navigator.clipboard.readText()))
    .toBe("Chữ cũ\nBảng mới");
  await expect(page.locator(".copy-error")).toHaveCount(0);
});

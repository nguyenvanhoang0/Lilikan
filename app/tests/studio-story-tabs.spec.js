// nhóm: studio-tabs, journey, translation-terms
// Hành trình viết và Thuật ngữ bản dịch là tab trong Soạn thảo (phiếu P-E99).
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const JOURNEY = "Hành trình viết";
const TERMS = "Thuật ngữ bản dịch";
const TOOLSET = "Mở Bộ công cụ của Truyện này";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const strip = (page) => page.locator("[data-tab-strip]");
const tabs = (page) => strip(page).getByRole("tab");
const activeTab = (page) => strip(page).getByRole("tab", { selected: true });
const panel = (page) => page.locator("[data-panel]:not([inert])");
const writing = (page) =>
  page.locator('.ProseMirror[contenteditable="true"]').first();
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const count = async (page, name) =>
  (await ipc(page).calls()).filter(({ command }) => command === name).length;
const storiesRead = async (page) =>
  new Set(
    (await ipc(page).calls())
      .filter(({ command }) => command === "jourMilestoneList")
      .flatMap(({ req }) => req.filter.story ?? []),
  ).size;

async function plusMenu(page) {
  await button(strip(page), "Tab mới").click();
  return page.getByRole("menu");
}
async function openFromPlus(page, name) {
  const menu = await plusMenu(page);
  await menu.getByRole("menuitem", { name, exact: true }).click();
}
async function openPalette(page, typed) {
  await page.keyboard.press("Control+Shift+P");
  await expect(page.getByRole("dialog", { name: "Bảng lệnh" })).toBeVisible();
  await page.keyboard.type(`>${typed}`);
}
const journeyScope = (page) =>
  panel(page).getByRole("combobox", { name: "Phạm vi" });
const viewEntry = (menu, name) =>
  menu.getByRole("menuitem", { name, exact: true });
// Đổi một công cụ ở Bộ công cụ rồi về Soạn thảo. `scope` trống là ở Truyện.
async function changeTool(page, tool, scope) {
  await openPalette(page, "bo cong cu");
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText(TOOLSET);
  await page.keyboard.press("Enter");
  if (scope)
    await page
      .getByRole("radiogroup", { name: "Phạm vi" })
      .getByRole("radio", { name: scope })
      .click();
  await page.getByRole("switch", { name: tool, exact: true }).click();
  await button(page.locator("dialog[open]"), "Áp thay đổi").click();
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await page.goBack();
  await expect(strip(page)).toBeVisible();
}
async function openChapter(page, search = "?terms=design") {
  await page.goto(`/${search}#/story/${STORY}`);
  await page
    .getByRole("link", { name: /Cầu Bến Gió/ })
    .first()
    .click();
  await expect(writing(page)).toBeVisible();
}
// Bản chính là Chương của một Truyện mới, khung phụ là «Cầu Bến Gió».
async function openTwoStories(page) {
  await openChapter(page);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Sửa.");
  await expect(page.locator("[data-status-save]")).toContainText(
    "Đã lưu trên máy",
  );
  await page.evaluate(() => (window.location.hash = "#/library"));
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Truyện kia.");
  await page.keyboard.press("Control+p");
  const row = page
    .locator("dialog[open] [role=option]")
    .filter({ hasText: "Cầu Bến Gió" })
    .first();
  await expect(row).toBeVisible();
  while ((await row.getAttribute("aria-selected")) !== "true")
    await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Control+Enter");
  await expect(page.locator("[data-frame]")).toHaveCount(2);
}

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
});

for (const width of [1100, 1440])
  test(
    `case 1: ＋ and the palette open one tab for the story at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await openChapter(page);
      const address = page.url();
      await openFromPlus(page, JOURNEY);
      await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
      await expect(
        panel(page).getByRole("tab", { name: "Phiên" }),
      ).toBeVisible();
      await expect(panel(page).getByRole("heading", { level: 1 })).toHaveCount(
        0,
      );
      await expect(
        panel(page).getByRole("button", { name: /^Quay lại( Truyện)?$/ }),
      ).toHaveCount(0);
      await expect(button(panel(page), "Mục tiêu viết…").first()).toBeVisible();

      await openPalette(page, "thuat ngu");
      await page.keyboard.press("Enter");
      await expect(activeTab(page)).toHaveAccessibleName(TERMS);
      await expect(panel(page).locator("[data-item]").first()).toBeVisible();
      await expect(panel(page).getByRole("heading", { level: 1 })).toHaveCount(
        0,
      );
      expect(
        await panel(page)
          .locator(".view")
          .evaluate((view) => view.scrollWidth <= view.clientWidth),
      ).toBe(true);

      await openPalette(page, "hanh trinh");
      await page.keyboard.press("Enter");
      await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
      await expect(tabs(page)).toHaveCount(3);
      expect(page.url()).toBe(address);
    },
  );

test("cases 2 and 3: one tab per story, named by story, kept when the frames are hidden", async ({
  page,
}) => {
  await openTwoStories(page);
  await openFromPlus(page, JOURNEY);
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await page.keyboard.press("Control+1");
  await page
    .getByRole("button", { name: /Sửa ở đây|Nhận quyền sửa/ })
    .first()
    .click();
  await expect(
    page.locator("[data-frame]").filter({ hasText: "Đang sửa" }),
  ).toContainText("Cầu Bến Gió");
  await openFromPlus(page, JOURNEY);
  await expect(tabs(page)).toHaveCount(3);
  await expect(activeTab(page)).toHaveAccessibleName(
    `${JOURNEY} · Mùa gió chướng`,
  );
  await expect(tabs(page).nth(1)).toHaveAccessibleName(
    new RegExp(`^${JOURNEY} · (?!Mùa gió chướng)`),
  );
  expect(await storiesRead(page)).toBe(2);
  // Mọi khung viết đang ẩn: mở lại vẫn là Truyện của khung vừa viết, không phải của bản chính.
  await openFromPlus(page, JOURNEY);
  await expect(tabs(page)).toHaveCount(3);
  await expect(activeTab(page)).toHaveAccessibleName(
    `${JOURNEY} · Mùa gió chướng`,
  );
  // Khung vừa viết nay là của «Mùa gió chướng», nhưng tab mở trước vẫn hiện Truyện của chính nó.
  await expect(journeyScope(page)).toContainText("Mùa gió chướng");
  await tabs(page).nth(1).click();
  await expect(activeTab(page)).not.toHaveAccessibleName(/Mùa gió chướng/);
  await expect(journeyScope(page)).toBeVisible();
  await expect(journeyScope(page)).not.toContainText("Mùa gió chướng");
  await tabs(page).nth(2).click();
  await expect(journeyScope(page)).toContainText("Mùa gió chướng");
});

test("case 4: text not saved yet stays, saves by itself, and no session is closed", async ({
  page,
}) => {
  await openChapter(page);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await ipc(page).hold("edDocSave");
  await page.keyboard.type(" Chưa lưu.");
  const ended = await count(page, "actSessionEnd");
  await openPalette(page, "hanh trinh");
  await page.keyboard.press("Enter");
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await expect.poll(async () => (await ipc(page).held()).length).toBe(1);
  await ipc(page).release("edDocSave", (await ipc(page).held())[0].callNumber);
  await expect(page.locator("[data-status-save]")).toContainText(
    "Đã lưu trên máy",
  );
  expect(await count(page, "actSessionEnd")).toBe(ended);
  await page.keyboard.press("Control+1");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("X");
  await expect(writing(page)).toContainText("Chưa lưu.X");
  await page.keyboard.press("Control+z");
  await expect(writing(page)).not.toContainText("Chưa lưu.X");
});

test("case 5: Ctrl+W does nothing while a dialog of the view is open", async ({
  page,
}) => {
  await openChapter(page);
  for (const [name, opener] of [
    [JOURNEY, "Mục tiêu viết…"],
    [TERMS, "Thêm thuật ngữ…"],
  ]) {
    await openFromPlus(page, name);
    await button(panel(page), opener).first().click();
    await expect(page.locator("dialog[open]")).toBeVisible();
    await page.keyboard.press("Control+w");
    await page.evaluate(() => document.activeElement?.blur());
    await page.keyboard.press("Control+w");
    await expect(page.locator("dialog[open]")).toBeVisible();
    await expect(activeTab(page)).toHaveAccessibleName(name);
    await page.locator("dialog[open]").press("Escape");
    await expect(page.locator("dialog[open]")).toHaveCount(0);
    // Esc đóng hộp không đi tiếp tới dải tab.
    await expect(activeTab(page)).not.toBeFocused();
  }
  await expect(tabs(page)).toHaveCount(3);
});

test("case 6: Escape stays in the chapter, and goes to the tab from the view", async ({
  page,
}) => {
  await openChapter(page);
  const address = page.url();
  for (const name of [JOURNEY, TERMS]) {
    await openFromPlus(page, name);
    await expect(activeTab(page)).toHaveAccessibleName(name);
    await panel(page).getByRole("button").first().focus();
    await page.keyboard.press("Escape");
    await expect(activeTab(page)).toBeFocused();
    await expect(activeTab(page)).toHaveAccessibleName(name);
  }
  await page.keyboard.press("Control+1");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await page.evaluate(() => document.activeElement?.blur());
  await page.keyboard.press("Escape");
  await expect(writing(page)).toBeVisible();
  expect(page.url()).toBe(address);
  await expect(tabs(page)).toHaveCount(3);
});

test("case 7: no way in when translation is off", async ({ page }) => {
  await openChapter(page, "");
  const menu = await plusMenu(page);
  await expect(
    menu.getByRole("menuitem", { name: JOURNEY, exact: true }),
  ).toBeVisible();
  await expect(
    menu.getByRole("menuitem", { name: TERMS, exact: true }),
  ).toHaveCount(0);
  await page.keyboard.press("Escape");
  await openPalette(page, "thuat ngu");
  await expect(page.locator("dialog[open] [role=option]")).toHaveCount(0);
});

test("cases 7 and 8: Back returns to the open tab, which says it is off and leads to the tools", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, TERMS);
  await expect(panel(page).locator("[data-item]").first()).toBeVisible();
  await openPalette(page, "bo cong cu");
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText(TOOLSET);
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(`#/p/toolset\\?story=${STORY}$`));
  // Đổi một công cụ thì Truyện mẫu theo cấu hình của nó, trong đó Đối chiếu bản dịch tắt.
  await page.getByRole("switch", { name: "Timeline", exact: true }).click();
  await button(page.locator("dialog[open]"), "Áp thay đổi").click();
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  // Bảng thuật ngữ mẫu không theo Bộ công cụ mẫu, nên báo tắt riêng cho nó.
  await page.evaluate(() =>
    globalThis.lilikanSample.faults.push({
      command: "trTermList",
      patch: { enabled: false },
    }),
  );
  await page.goBack();
  await expect(activeTab(page)).toHaveAccessibleName(TERMS);
  await expect(panel(page).locator("[data-terms-off]")).toBeVisible();
  const menu = await plusMenu(page);
  // Hành trình viết xét ở Thư viện nên vẫn còn; chỉ Thuật ngữ mất.
  await expect(viewEntry(menu, JOURNEY)).toBeVisible();
  await expect(viewEntry(menu, TERMS)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await button(panel(page), TOOLSET).click();
  await expect(page).toHaveURL(new RegExp(`#/p/toolset\\?story=${STORY}$`));
});

test("P-F76 case 3b: in a narrow tab Escape goes to the list, then to the tab", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1000, height: 800 });
  await openChapter(page);
  await openFromPlus(page, TERMS);
  const rows = panel(page).locator("[data-item]");
  await rows.first().click();
  await expect(rows).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(rows.first()).toBeFocused();
  await expect(activeTab(page)).not.toBeFocused();
  await page.keyboard.press("Escape");
  await expect(activeTab(page)).toBeFocused();
  await expect(activeTab(page)).toHaveAccessibleName(TERMS);
});

test("P-F76 in a wide tab the two halves end above the status bar", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, TERMS);
  const frame = await panel(page).locator("[data-list-reader]").boundingBox();
  const status = await page.locator("[data-status-save]").boundingBox();
  expect(frame.y + frame.height).toBeLessThanOrEqual(status.y);
});

test("case 7: writing journey off in the story only keeps its way in", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  const off = panel(page).getByText("Tính năng này đang tắt ở đây.");
  await expect(journeyScope(page)).toBeVisible();

  // Tắt ở Truyện, bật ở Thư viện: lõi vẫn nhận, nên tab dùng được và còn lối mở.
  await changeTool(page, "Timeline");
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await expect(journeyScope(page)).toBeVisible();
  await expect(off).toHaveCount(0);
  const menu = await plusMenu(page);
  await expect(viewEntry(menu, JOURNEY)).toBeVisible();
  await expect(viewEntry(menu, TERMS)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await openPalette(page, "hanh trinh");
  await expect(
    page.locator("dialog[open] [role=option]").filter({ hasText: JOURNEY }),
  ).toHaveCount(1);
});

test("case 7: writing journey off in the library has no way in, though the story has it on", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  const off = panel(page).getByText("Tính năng này đang tắt ở đây.");
  await expect(journeyScope(page)).toBeVisible();

  // Bật ở Truyện, tắt ở Thư viện: lõi từ chối, nên tab báo tắt và không còn lối mở.
  await changeTool(page, "Timeline", "Mặc định cho Truyện mới");
  await expect(off).toBeVisible();
  const menu = await plusMenu(page);
  // Thuật ngữ xét ở Truyện nên vẫn còn: danh sách đã đọc xong, chỉ Hành trình viết mất.
  await expect(viewEntry(menu, TERMS)).toBeVisible();
  await expect(viewEntry(menu, JOURNEY)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await openPalette(page, "hanh trinh");
  await expect(
    page.locator("dialog[open] [role=option]").filter({ hasText: JOURNEY }),
  ).toHaveCount(0);
  await page.keyboard.press("Escape");

  // Bật lại ở Thư viện thì lối mở và tab cùng trở lại.
  await changeTool(page, JOURNEY, "Mặc định cho Truyện mới");
  await expect(off).toHaveCount(0);
  await expect(viewEntry(await plusMenu(page), JOURNEY)).toBeVisible();
});

test("case 8: Forward returns to the tab open on leaving, a new visit goes to the text", async ({
  page,
}) => {
  await openChapter(page);
  await openFromPlus(page, JOURNEY);
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await page.goBack();
  await expect(page).toHaveURL(new RegExp(`#/story/${STORY}$`));
  await page.goForward();
  await expect(activeTab(page)).toHaveAccessibleName(JOURNEY);
  await page.goBack();
  await page
    .getByRole("link", { name: /Cầu Bến Gió/ })
    .first()
    .click();
  await expect(writing(page)).toBeVisible();
  await expect(activeTab(page)).not.toHaveAccessibleName(JOURNEY);
  await expect(tabs(page)).toHaveCount(2);
});

test("case 9: back to writing shows the frame being edited and keeps the tab", async ({
  page,
}) => {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await openFromPlus(page, JOURNEY);
  await button(panel(page), "Quay lại vùng viết").click();
  await expect(writing(page)).toBeFocused();
  await expect(tabs(page)).toHaveCount(2);
});

test("P-F79 a read-only vault says so once, above the tabs, for both pages", async ({
  page,
}) => {
  await page.goto(`/?terms=design&vault=read-only#/story/${STORY}`);
  await page
    .getByRole("link", { name: /Cầu Bến Gió/ })
    .first()
    .click();
  await expect(strip(page)).toBeVisible();
  const notice = page.getByText("Kho đang mở chỉ đọc.");
  await expect(notice).toHaveCount(1);
  for (const name of [JOURNEY, TERMS]) {
    await openFromPlus(page, name);
    await expect(
      page.getByRole("tab", { name, exact: true, selected: true }),
    ).toBeVisible();
    await expect(panel(page).getByRole("button").first()).toBeVisible();
    await expect(notice, name).toHaveCount(1);
  }
});

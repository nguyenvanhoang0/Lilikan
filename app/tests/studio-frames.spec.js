// Soạn thảo thật chạy trong tab và khung (phiếu P-B95, Bảng ca), trên bộ lệnh mẫu. Thứ tự lệnh với khung giả ở
// `edit-handover.test.js`; ở đây kiểm cùng các ca trên màn.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";
const FAULTS_KEY = "lilikan.sample.faults";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript((key) => {
    globalThis.lilikanSample = {
      faults: JSON.parse(sessionStorage.getItem(key) ?? "[]"),
      held: [],
      calls: [],
    };
    sessionStorage.removeItem(key);
  }, FAULTS_KEY);
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
// Khung theo tên Doc: tên vùng là «Bản chính, đang sửa: Chương 2 · Bến» hoặc tương tự.
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const writing = (scope) => scope.getByRole("textbox", { name: "Vùng viết" });
const text = (page, title) => frame(page, title).locator(".ProseMirror");
const editable = (page, title, value) =>
  expect(text(page, title)).toHaveAttribute("contenteditable", String(value));
const chapterUrl = (page) => page.evaluate(() => location.hash);
const state = (page) =>
  page.evaluate((key) => JSON.parse(sessionStorage.getItem(key)), SAMPLE_KEY);
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const stream = async (page) =>
  (await ipcOf(page).calls()).filter(
    ({ command, req }) =>
      command === "edDocOpen" ||
      (command === "edDocSave" && req.reason === "session_end"),
  );

// Một Truyện có các Chương mang tên cho trước, mỗi Chương một đoạn chữ; mở Chương cuối.
async function openStory(page, ...titles) {
  await page.goto("/");
  await button(page, "Truyện mới").click();
  const docs = {};
  for (const title of titles) {
    await button(page, "Chương mới").click();
    await expect(writing(page)).toBeFocused();
    await page.keyboard.type(`Chữ của ${title}.`);
    await page.getByRole("heading", { level: 1 }).getByRole("button").click();
    await page.keyboard.type(title);
    await page.keyboard.press("Enter");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
    docs[title] = await chapterUrl(page);
    if (title !== titles.at(-1))
      await page.getByRole("link", { name: /^← / }).click();
  }
  await expect(writing(page)).toBeVisible();
  return docs;
}

const twoColumns = async (page) => {
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page.getByRole("menuitemradio", { name: "Hai cột", exact: true }).click();
};
const openBeside = (page, title) =>
  page.locator(".openers button", { hasText: title }).click();
const takeEdit = (page, title) =>
  button(frame(page, title), "Sửa ở đây").click();

// Bản chính là Chương cuối, Chương trước ở khung bên, chưa đổi quyền.
async function openPair(page, ...before) {
  const docs = await openStory(page, ...before, "Mười một", "Mười hai");
  await twoColumns(page);
  await openBeside(page, "Mười một");
  await expect(text(page, "Mười một")).toHaveText("Chữ của Mười một.");
  return docs;
}

test("case 1: taking the edit right saves the old chapter once before the new one opens", async ({
  page,
}) => {
  await openPair(page);
  await editable(page, "Mười hai", true);
  await editable(page, "Mười một", false);
  const before = (await stream(page)).length;
  await text(page, "Mười hai").click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Vừa gõ.");
  await takeEdit(page, "Mười một");
  await editable(page, "Mười một", true);
  await editable(page, "Mười hai", false);
  const steps = (await stream(page)).slice(before);
  expect(steps.map(({ command }) => command)).toEqual([
    "edDocSave",
    "edDocOpen",
  ]);
  expect(JSON.stringify(steps[0].req.content)).toContain("Vừa gõ.");
  expect(steps[1].req).toMatchObject({ is_main_pane: true });
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Sang đây.");
  await expect(text(page, "Mười một")).toContainText("Sang đây.");

  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.goBack();
  await editable(page, "Mười một", true);
  await editable(page, "Mười hai", false);
  await expect(text(page, "Mười hai")).toContainText("Vừa gõ.");
  await expect(text(page, "Mười một")).toContainText("Sang đây.");
});

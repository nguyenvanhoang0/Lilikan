// nhóm: journey, studio-tabs
// Nghiệm thu P-U13 phần 1: «Mục tiêu viết…» đặt đúng Truyện đang viết khi hai Truyện cùng có tab Hành trình viết.
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const workspace = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
// Nháp rời ở Thư viện.
const LOOSE = {
  context_id: workspace.library_context_id,
  ...workspace.docs.find(({ title }) => title === "Ghi chép về Bến Gió"),
};
const STORY = "00000000-0000-0000-0000-000000000010";
const JOURNEY = "Hành trình viết";
const UNTITLED = "Truyện chưa đặt tên";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const strip = (page) => page.locator("[data-tab-strip]");
const tabs = (page) => strip(page).getByRole("tab");
const activeTab = (page) => strip(page).getByRole("tab", { selected: true });
const panel = (page) => page.locator("[data-panel]:not([inert])");
const writing = (page) =>
  page.locator('.ProseMirror[contenteditable="true"]').first();
const dialog = (page) => page.getByRole("dialog", { name: "Mục tiêu viết" });
const field = (page) => dialog(page).getByLabel("Số tiếng mỗi ngày");
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const sent = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const stored = (page) =>
  page.evaluate(
    () => JSON.parse(sessionStorage.getItem("lilikan.sample")).goals ?? [],
  );
// Số đã đổi nằm ở `waiting` tới lượt ghi kế của cầu mẫu, kể cả khi đã áp từ hôm nay.
const targets = async (page) =>
  Object.fromEntries(
    (await stored(page))
      .filter(({ state }) => state !== "archived")
      .map(({ scope, target, waiting }) => [
        scope.story === STORY,
        waiting?.target ?? target,
      ]),
  );

// Bản chính là Chương của một Truyện mới, chưa đặt tên; khung phụ là «Cầu Bến Gió» của «Mùa gió chướng».
async function openTwoStories(page) {
  await page.goto(`/#/story/${STORY}`);
  await page
    .getByRole("link", { name: /Cầu Bến Gió/ })
    .first()
    .click();
  await expect(writing(page)).toBeVisible();
  // Viết một chút để Mở nhanh xếp Chương này vào các bài vừa viết.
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
async function openJourney(page) {
  await button(strip(page), "Tab mới").click();
  await page
    .getByRole("menu")
    .getByRole("menuitem", { name: JOURNEY, exact: true })
    .click();
  await expect(button(panel(page), "Mục tiêu viết…")).toBeEnabled();
}
// Về tab viết và chuyển quyền sửa sang khung còn lại.
async function writeIn(page, chapter) {
  await page.keyboard.press("Control+1");
  await page
    .getByRole("button", { name: /Sửa ở đây|Nhận quyền sửa/ })
    .first()
    .click();
  await expect(
    page.locator("[data-frame]").filter({ hasText: "Đang sửa" }),
  ).toContainText(chapter);
}
async function askGoal(page, way) {
  await page.keyboard.press("Control+1");
  if (way === "menu") {
    await button(page, "Lệnh của tài liệu").click();
    await page
      .getByRole("menuitem", { name: "Mục tiêu viết…", exact: true })
      .click();
  } else {
    await page.keyboard.press("Control+Shift+P");
    await expect(page.getByRole("dialog", { name: "Bảng lệnh" })).toBeVisible();
    await page.keyboard.type(">muc tieu");
    await expect(
      page.locator("dialog[open] [role=option]").first(),
    ).toContainText("Mục tiêu viết…");
    await page.keyboard.press("Enter");
  }
}
// Gõ như tác giả: số có sẵn đang được bôi chọn. Hộp của tab phía sau cũng nhận phím, nên đặt nhầm Truyện thì lộ ra ở lệnh.
const save = async (page, text) => {
  await expect(dialog(page)).toBeVisible();
  await page.waitForFunction(
    () => globalThis.document.activeElement?.tagName === "INPUT",
  );
  await page.keyboard.type(text);
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toHaveCount(0);
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
});

for (const way of ["menu", "palette"]) {
  test(`cases 1 and 2: the goal belongs to the story being written, by ${way}`, async ({
    page,
  }) => {
    await openTwoStories(page);
    // Tab của Truyện kia mở trước và đang chạy phía sau.
    await openJourney(page);
    await writeIn(page, "Cầu Bến Gió");
    await openJourney(page);
    await expect(tabs(page)).toHaveCount(3);
    await askGoal(page, way);
    await expect(activeTab(page)).toHaveAccessibleName(
      `${JOURNEY} · Mùa gió chướng`,
    );
    await save(page, "300");
    await expect
      .poll(() => sent(page, "jourGoalCreate"))
      .toMatchObject([{ scope: { story: STORY }, target: 300 }]);
    // Sang tab của Truyện kia thì không có hộp nào tự bật.
    await tabs(page).nth(1).click();
    await expect(button(panel(page), "Mục tiêu viết…")).toBeEnabled();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });

  test(`case 3: changing and removing leave the other story's goal alone, by ${way}`, async ({
    page,
  }) => {
    await openTwoStories(page);
    await openJourney(page);
    await button(panel(page), "Mục tiêu viết…").click();
    await save(page, "1.500");
    await expect.poll(() => targets(page)).toEqual({ false: 1500 });
    await writeIn(page, "Cầu Bến Gió");
    await askGoal(page, way);
    await save(page, "300");
    await expect.poll(() => targets(page)).toEqual({ false: 1500, true: 300 });
    await askGoal(page, way);
    await expect(field(page)).toHaveValue("300");
    await save(page, "400");
    await expect.poll(() => targets(page)).toEqual({ false: 1500, true: 400 });
    await askGoal(page, way);
    await button(dialog(page), "Bỏ mục tiêu").click();
    await expect.poll(() => targets(page)).toEqual({ false: 1500 });
    const own = (await sent(page, "jourGoalCreate")).at(-1).op_id;
    for (const name of ["jourGoalTargetSet", "jourGoalArchive"])
      expect((await sent(page, name)).map(({ goal_id }) => goal_id)).toEqual([
        own,
      ]);
  });
}

test("cases 4 and 5: the dialog follows the frame being edited and names its story", async ({
  page,
}) => {
  await openTwoStories(page);
  const first = dialog(page).locator("p").first();
  await askGoal(page, "palette");
  await expect(first).toHaveText(UNTITLED);
  await save(page, "500");
  await writeIn(page, "Cầu Bến Gió");
  await askGoal(page, "palette");
  await expect(first).toHaveText("Mùa gió chướng");
  await save(page, "300");
  await expect.poll(() => targets(page)).toEqual({ false: 500, true: 300 });
});

test("case 6: closing the tab before the dialog opens drops the request", async ({
  page,
}) => {
  await openTwoStories(page);
  const reads = (await sent(page, "jourGoalList")).length;
  await ipc(page).hold("jourGoalList", reads + 1);
  await askGoal(page, "menu");
  await expect.poll(async () => (await ipc(page).held()).length).toBe(1);
  await strip(page)
    .getByRole("button", { name: `Đóng tab ${JOURNEY}`, exact: true })
    .click();
  await expect(tabs(page)).toHaveCount(1);
  await ipc(page).release("jourGoalList", reads + 1);
  await openJourney(page);
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("case 4b: a loose draft has no goal dialog of any story, and the entries say why", async ({
  page,
}) => {
  await openTwoStories(page);
  // Một tab Hành trình viết chạy phía sau, rồi viết một nháp rời ở khung bên.
  await openJourney(page);
  await page.keyboard.press("Control+1");
  await page.evaluate(
    (hash) => (window.location.hash = hash),
    `#/studio/${LOOSE.context_id}/${LOOSE.doc_id}`,
  );
  await expect(
    page.getByRole("heading", { level: 1, name: LOOSE.title }),
  ).toBeVisible();
  await expect(writing(page)).toBeVisible();
  await expect(strip(page).getByRole("tab", { name: JOURNEY })).toHaveCount(1);
  await button(page, "Lệnh của tài liệu").click();
  const item = page.getByRole("menuitem", { name: "Mục tiêu viết…" });
  await expect(item).toBeDisabled();
  await expect(item).toContainText("Mục tiêu đặt theo Truyện");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">muc tieu");
  const row = page
    .locator("dialog[open] [role=option]")
    .filter({ hasText: "Mục tiêu viết…" });
  await expect(row).toContainText("Mục tiêu đặt theo Truyện");
  await expect(row).toBeDisabled();
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  expect(await sent(page, "jourGoalCreate")).toEqual([]);
});

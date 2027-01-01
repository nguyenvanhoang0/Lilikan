// nhóm: scene-forms, tool-rail
// Cột Timeline khi đọc lỗi, khi tô và khi kho chỉ đọc (phiếu P-F79, Phần 2). Số trong tên ca là hàng của Bảng ca.
import { expect, test } from "@playwright/test";
import { borderContrast, SURFACES, THEMES } from "./support/border-contrast.js";
import { paperName } from "./support/paper-name.js";
import { sampleIpc } from "./support/sample-ipc.js";

const LINES = ["Đoạn một.", "Hạnh bước lên cầu.", "Gió thổi.", "Trời mưa."];
const READ_ONLY = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(() => {
    globalThis.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const column = (page) => page.locator("[data-tool-body]");
const scenes = (page) => column(page).locator("[data-scene]");
const marks = (page) => page.locator("[data-scene-passage]");
const counts = (page) => column(page).locator("[data-scene-counts]");
const trouble = (page) => column(page).getByText(/^Chưa đọc được cảnh/);
const text = (page) => page.locator(".ProseMirror").first();
const dialog = (page) => page.getByRole("dialog");
const tool = (page) => page.locator('[data-tool-button="scene-panel"]');
const addPlan = (page) => button(column(page), "Cảnh dự kiến");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const sent = async (page, name) =>
  (await ipcOf(page).calls()).filter(({ command }) => command === name);
const nextRead = async (page) =>
  (await sent(page, "tlChapterScenesGet")).length + 1;

async function newChapter(page, title, lines) {
  await button(page, "Chương mới").click();
  await expect(text(page)).toBeFocused();
  for (const [index, line] of lines.entries()) {
    if (index > 0) await page.keyboard.press("Enter");
    if (line) await page.keyboard.insertText(line);
  }
  await paperName(page).click();
  await page.keyboard.type(title);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
}

async function openChapter(page, lines = LINES) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Cầu", lines);
}

// Chương 1 «Thư» rồi Chương 2 «Cầu» đang mở.
async function openTwo(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Thư", ["Lá thư cũ.", "Mực đã phai."]);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Cầu", LINES);
}

async function selectLines(page, first, last) {
  await text(page).focus();
  await text(page).evaluate(
    (root, [a, b]) => {
      const blocks = root.querySelectorAll("p");
      const end = blocks[b - 1].firstChild;
      document
        .getSelection()
        .setBaseAndExtent(blocks[a - 1].firstChild, 0, end, end.length);
    },
    [first, last],
  );
}

async function makeScene(page, first, last, name) {
  await selectLines(page, first, last);
  await button(
    page.locator("[data-selection-bar]"),
    "Tạo cảnh từ vùng chọn…",
  ).click();
  if (name) await dialog(page).getByRole("textbox").fill(name);
  await button(dialog(page), "Tạo cảnh").click();
  await expect(dialog(page)).toBeHidden();
}

// Bấm hai lần ngay tại một điểm, không tìm lại phần tử giữa hai lần.
async function pressTwice(page, scene, at) {
  const box = await scene.boundingBox();
  const point = [box.x + box.width / 2, box.y + box.height * at];
  await page.mouse.click(...point);
  await expect(scene).toHaveAttribute("aria-pressed", "true");
  const moved = await scene.boundingBox();
  await page.mouse.click(...point);
  await expect(scene).toHaveAttribute("aria-pressed", "false");
  expect(moved).toEqual(box);
}

test("1 a failed read of another Chapter keeps the steps, the way back and the focus", async ({
  page,
}) => {
  await openTwo(page);
  await tool(page).click();
  await expect(addPlan(page)).toBeEnabled();
  const at = await nextRead(page);
  await ipcOf(page).fail("tlChapterScenesGet", at, "db.busy");
  await ipcOf(page).fail("tlChapterScenesGet", at + 1, "db.busy");
  await button(column(page), "Chương trước").focus();
  await page.keyboard.press("Enter");
  await expect(trouble(page)).toContainText(
    "Chưa đọc được cảnh của Chương 1. Kho đang bận.",
  );
  await expect(column(page)).toContainText("Đang xem cột Chương 1");
  await expect(addPlan(page)).toBeDisabled();
  // Chương 1 là Chương đầu nên ‹ mờ đi: focus sang nút còn lại của hàng.
  await expect(button(column(page), "Chương sau")).toBeFocused();
  await button(column(page), "Thử lại").click();
  await expect.poll(() => nextRead(page)).toBe(at + 2);
  await expect(button(column(page), "Thử lại")).toBeVisible();
  await button(column(page), "Về chương đang viết").click();
  await expect(trouble(page)).toHaveCount(0);
  await expect(column(page)).toContainText("Chương 2");
  await expect(addPlan(page)).toBeEnabled();
});

for (const [code, message] of [
  ["notfound.archived", "Chương này đang ở Lưu trữ nên không xem được cảnh."],
  ["notfound.object", "Không tìm thấy Chương này. Có thể Chương đã bị xóa."],
])
  test(`1b a Chapter that answers ${code} keeps the way back`, async ({
    page,
  }) => {
    await openTwo(page);
    await tool(page).click();
    await expect(addPlan(page)).toBeEnabled();
    await ipcOf(page).fail("tlChapterScenesGet", await nextRead(page), code);
    await button(column(page), "Chương trước").click();
    await expect(column(page)).toContainText(message);
    await expect(addPlan(page)).toBeDisabled();
    await button(column(page), "Về chương đang viết").click();
    await expect(addPlan(page)).toBeEnabled();
  });

test("2 pressing a scene twice in place marks and clears it, and nothing moves", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page, 2, 3, "Hiên nhà");
  await tool(page).click();
  await pressTwice(page, scenes(page), 0.25);
  await expect(dialog(page)).toHaveCount(0);
  await expect(marks(page)).toHaveCount(0);
  await scenes(page).click();
  await expect(column(page)).toContainText("Đang tô đoạn 2–3 · Hiên nhà");
  await button(column(page), "Bỏ tô").click();
  await expect(scenes(page)).toBeFocused();
  await expect(marks(page)).toHaveCount(0);
});

test("2 the last scene at the foot of a long list, scrolled to the end", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 560 });
  await openChapter(page, [
    ...LINES,
    ...Array.from({ length: 8 }, (_, index) => `Đoạn thêm ${index + 1}.`),
  ]);
  for (let line = 1; line <= 12; line += 1)
    await makeScene(page, line, line, `Cảnh ${line}`);
  await tool(page).click();
  await expect(scenes(page)).toHaveCount(12);
  const last = scenes(page).last();
  await last.evaluate((element) => {
    let area = element.parentElement;
    while (area.scrollHeight <= area.clientHeight) area = area.parentElement;
    area.dataset.testArea = "";
    area.scrollTop = area.scrollHeight;
  });
  const area = page.locator("[data-test-area]");
  const size = () =>
    area.evaluate((element) => [
      element.scrollTop,
      element.scrollHeight,
      element.clientHeight,
    ]);
  const before = await size();
  expect(before[0]).toBeGreaterThan(0);
  await pressTwice(page, last, 0.25);
  await pressTwice(page, last, 0.9);
  await last.click();
  const clear = button(column(page), "Bỏ tô");
  await expect(clear).toBeInViewport({ ratio: 1 });
  expect(await size()).toEqual(before);
  // Cuộn lên đầu thì «Bỏ tô» vẫn thấy, và bỏ tô không kéo danh sách về cảnh vừa tô.
  await area.evaluate((element) => (element.scrollTop = 0));
  await expect(clear).toBeInViewport({ ratio: 1 });
  await clear.click();
  await expect(clear).toHaveCount(0);
  expect((await size())[0]).toBe(0);
});

test("3 a scene picked in the large window leaves the focus on its card", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page, 2, 3, "Hiên nhà");
  await tool(page).click();
  await page.getByRole("button", { name: "Lệnh của bảng Timeline" }).click();
  await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
  await dialog(page).locator("[data-scene]").focus();
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  await expect(marks(page)).toHaveCount(2);
  await expect(scenes(page)).toBeFocused();
  await expect(scenes(page)).toHaveAttribute("aria-pressed", "true");
});

test("4 nothing is said about scenes before they are read", async ({
  page,
}) => {
  await openTwo(page);
  await makeScene(page, 2, 3, "Hiên nhà");
  await tool(page).click();
  await expect(counts(page)).toHaveText("Cầu · 1 cảnh · 4 đoạn");
  const at = await nextRead(page);
  await ipcOf(page).hold("tlChapterScenesGet", at);
  await button(column(page), "Chương trước").click();
  await expect.poll(() => nextRead(page)).toBe(at + 1);
  await expect(counts(page)).toHaveText("Thư");
  await ipcOf(page).release("tlChapterScenesGet", at);
  await expect(counts(page)).toHaveText("Thư · 0 cảnh · 2 đoạn");
  await expect(column(page)).toContainText("Chương này chưa có cảnh.");
  await expect(column(page)).not.toContainText("Timeline này chưa có cảnh");
});

test("5 the read-only sentence shows once in every column and its large window", async ({
  page,
}) => {
  await openChapter(page);
  const { hash } = new URL(page.url());
  await page.goto(`/?vault=read-only${hash}`);
  await expect(text(page)).toBeVisible();
  const notice = page.getByText(READ_ONLY);
  await expect(notice).toHaveCount(1);
  for (const id of ["scene-panel", "idea-panel", "versions"]) {
    const rail = page.locator(`[data-tool-button="${id}"]`);
    await rail.click();
    await expect(column(page)).toBeVisible();
    await expect(column(page).getByText("Đang tải")).toHaveCount(0);
    await expect(notice, id).toHaveCount(1);
    await page.locator("aside header [aria-haspopup=menu]").click();
    await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
    await expect(dialog(page)).toBeVisible();
    await expect(notice, `${id} in the window`).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toBeHidden();
  }
});

test("6 the dashed border of a planned scene reaches 3 : 1 in every theme", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await addPlan(page).click();
  await expect(scenes(page)).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(scenes(page)).toHaveCSS("border-top-style", "dashed");
  for (const { theme, colorScheme } of THEMES) {
    await page.emulateMedia({ colorScheme, forcedColors: "none" });
    await page.locator("html").evaluate((root, value) => {
      root.dataset.chuDe = value;
    }, theme);
    const measured = await borderContrast(scenes(page), SURFACES.slice(0, 1));
    for (const ratio of Object.values(measured))
      expect(ratio, `${theme}/${colorScheme}`).toBeGreaterThanOrEqual(3);
  }
});

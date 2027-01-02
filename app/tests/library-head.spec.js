// nhóm: library
// Đầu trang và khu Truyện của Thư viện (phiếu P-F97, Bảng ca 9 đến 14).
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const button = (root, name) => root.getByRole("button", { name, exact: true });
const line = (page) => page.locator("[data-resume-line]");
const writing = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const heading = (page) => page.getByRole("heading", { level: 1 });
const shelf = (page) => page.locator("section:has(> .shelf-head)");
const shelfTitle = (page) => page.locator("#library-stories");
const cards = (page) => shelf(page).getByRole("listitem");
const search = (page) => page.getByRole("textbox", { name: "Tìm Truyện" });
const strip = (page) =>
  page.getByRole("tablist", { name: "Mục khác trong Thư viện" });
const ipcOf = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const box = (locator) => locator.boundingBox();
const NOTE = "Bản viết gần nhất · chỗ viết lần trước không còn mở được";

test.describe.configure({ mode: "parallel" });
test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
});

async function rename(page, name) {
  await paperName(page).click();
  await page.keyboard.insertText(name);
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText(name);
}

// Một Truyện mới có một Chương vừa viết, rồi về Thư viện. Cầu mẫu chưa đặt tên Truyện ở đây nên trả tên qua móc.
async function writeThenReturn(page, { story, chapter, note = false }) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await rename(page, chapter);
  await writing(page).click();
  await page.keyboard.type("Nước lên chậm.");
  await expect(page.locator("[data-status-save]")).toContainText(
    "Đã lưu trên máy",
  );
  await page.evaluate(
    ({ story, note }) => {
      const { faults } = globalThis.lilikanSample;
      for (let count = 0; count < 4; count += 1)
        faults.push({
          command: "libDocPlaceGet",
          patch: { story_title: story },
        });
      if (note)
        faults.push({
          command: "edResumeGet",
          patch: {
            point_source: "main_pane",
            reason: {
              code: "notfound.object",
              retry: false,
              detail: null,
              fields: null,
            },
          },
        });
    },
    { story, note },
  );
  await page
    .getByRole("navigation")
    .getByRole("link", { name: "Thư viện", exact: true })
    .click();
  await expect(line(page)).toBeVisible();
}

// Chữ có bị cắt bởi chính nó hay khối chứa nó không.
const isCut = (locator) =>
  locator.evaluate((node) => {
    const own = node.getBoundingClientRect();
    for (let at = node; at && at.tagName !== "SECTION"; at = at.parentElement) {
      const { overflowX } = getComputedStyle(at);
      const frame = at.getBoundingClientRect();
      if (overflowX === "visible") continue;
      if (
        at === node
          ? at.scrollWidth > at.clientWidth
          : own.right > frame.right + 1
      )
        return true;
    }
    return false;
  });

test.describe("case 9: the resume line", () => {
  test("names the story before the chapter", async ({ page }) => {
    await writeThenReturn(page, {
      story: "Mùa gió chướng",
      chapter: "Cầu Bến Gió",
    });
    await expect(line(page)).toHaveText(
      "Viết tiếp · Mùa gió chướng · Chương 1 · Cầu Bến Gió",
    );
    await expect(line(page)).toHaveAttribute(
      "title",
      /^Viết tiếp · Mùa gió chướng · Chương 1 · Cầu Bến Gió\nv1/,
    );
  });

  for (const width of [1440, 1100])
    test(`a long chapter name gives way, the note never does, at ${width} px`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: 900 });
      const chapter = "Đêm nước rong cuối mùa gió chướng ".repeat(4).trim();
      await writeThenReturn(page, {
        story: "Mùa gió chướng",
        chapter,
        note: true,
      });
      const note = line(page).getByText(NOTE);
      await expect(note).toBeVisible();
      expect(await isCut(note)).toBe(false);
      const lead = line(page).getByText(
        "Viết tiếp · Mùa gió chướng · Chương 1",
      );
      expect(await isCut(lead)).toBe(false);
      await expect(line(page)).toHaveAttribute("title", new RegExp(chapter));
      const { right } = await line(page).evaluate((node) =>
        node.getBoundingClientRect().toJSON(),
      );
      expect((await box(note)).x + (await box(note)).width).toBeLessThanOrEqual(
        right + 1,
      );
    });
});

test("case 10: turning the shelf page brings its head to the top, focus stays", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 600 });
  await page.goto("/");
  await page.getByRole("combobox", { name: "Mỗi trang" }).click();
  await page.getByRole("option", { name: "12 mục" }).click();
  await expect(page.getByText("Trang 1 / 3")).toBeVisible();
  const next = button(page, "Trang sau");
  await next.click();
  await expect(page.getByText("Trang 2 / 3")).toBeVisible();
  await expect(next).toBeFocused();
  const top = () =>
    page.evaluate(
      () =>
        document.querySelector(".shelf-head").getBoundingClientRect().top -
        document.querySelector(".scroll-pane").getBoundingClientRect().top,
    );
  await expect.poll(async () => Math.abs(await top())).toBeLessThan(2);
  // Trang cuối: nút vừa bấm bị khóa, focus sang nút kia mà trang không cuộn ngược xuống.
  await next.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByText("Trang 3 / 3")).toBeVisible();
  await expect(button(page, "Trang trước")).toBeFocused();
  await expect(shelfTitle(page)).toBeInViewport();
});

test("case 11: a failed new story reports under the buttons, with a retry", async ({
  page,
}) => {
  await page.goto("/");
  await expect(cards(page)).toHaveCount(24);
  const create = button(page, "+ Tạo Truyện");
  const before = await box(create);
  const ipc = ipcOf(page);
  await ipc.fail("libStoryCreate", 1, "db.busy");
  await create.click();
  const problem = shelf(page).locator("[data-presentation]");
  await expect(problem).toContainText("Kho đang bận.");
  expect(await box(create)).toEqual(before);
  expect((await box(problem)).y).toBeGreaterThanOrEqual(
    before.y + before.height,
  );
  await search(page).fill("gio chuong");
  await expect(cards(page)).toHaveCount(1);
  await expect(problem).toHaveCount(0);

  await ipc.fail("libStoryCreate", 2, "db.busy");
  await create.click();
  await button(problem, "Thử lại").click();
  await expect(page).toHaveURL(/#\/story\//);
  const calls = (await ipc.calls()).filter(
    ({ command }) => command === "libStoryCreate",
  );
  expect(calls).toHaveLength(3);
  expect(calls[2].req.op_id).toBe(calls[1].req.op_id);
});

test("case 12: the cover touches three edges, and keeps a frame in forced colours", async ({
  page,
}) => {
  await page.goto("/");
  const card = cards(page).first().getByRole("link");
  const measured = await card.evaluate((node) => {
    const outer = node.getBoundingClientRect();
    const cover = node.querySelector(".cover").getBoundingClientRect();
    const text = node.querySelector(".card-title").getBoundingClientRect();
    return {
      left: cover.left - outer.left,
      right: outer.right - cover.right,
      top: cover.top - outer.top,
      text: text.left - outer.left,
    };
  });
  for (const edge of ["left", "right", "top"])
    expect(measured[edge]).toBeLessThanOrEqual(1.01);
  expect(measured.text).toBeGreaterThanOrEqual(12);
  await page.emulateMedia({ forcedColors: "active" });
  const border = await card
    .locator(".cover")
    .evaluate((node) => getComputedStyle(node).borderBlockEndWidth);
  expect(border).toBe("1px");
});

test.describe("case 13: heights and icons follow B1", () => {
  test("the shelf head is as tall while waiting as with real cards", async ({
    page,
  }) => {
    await page.addInitScript(() =>
      globalThis.lilikanSample.faults.push({
        command: "libShelfList",
        hold: true,
      }),
    );
    await page.goto("/");
    const head = page.locator(".shelf-head");
    await expect(shelf(page)).toHaveAttribute("aria-busy", "true");
    const waiting = await box(head);
    const firstWaiting = await box(
      shelf(page).locator("ul.cards > li").first(),
    );
    const ipc = ipcOf(page);
    await expect.poll(() => ipc.held()).not.toHaveLength(0);
    await ipc.release("libShelfList", (await ipc.held())[0].callNumber);
    await expect(search(page)).toBeVisible();
    expect((await box(head)).height).toBe(waiting.height);
    expect((await box(cards(page).first())).y).toBeCloseTo(firstWaiting.y, 0);
    // Nhãn nằm trong ô: tên đọc còn, không có hàng nhãn phía trên.
    await expect(search(page)).toHaveAttribute("placeholder", "Tìm Truyện");
    expect((await box(head)).height).toBeLessThanOrEqual(36);
  });

  test("the draft hint keeps its gap, each tab has an icon and a quiet count", async ({
    page,
  }) => {
    await page.goto("/");
    await button(page, "+ Tạo nháp").click();
    await expect(writing(page)).toBeFocused();
    await page
      .getByRole("navigation")
      .getByRole("link", { name: "Thư viện", exact: true })
      .click();
    const about = page.getByText(/^Bản thảo độc lập, chưa thuộc Truyện nào/);
    await expect(about).toBeVisible();
    const gap = await about.evaluate(
      (node) =>
        node.nextElementSibling.getBoundingClientRect().top -
        node.getBoundingClientRect().bottom,
    );
    expect(gap).toBe(12);

    const tabs = strip(page).getByRole("tab");
    await expect(tabs).toHaveCount(5);
    await expect(strip(page).locator('[role="tab"] svg')).toHaveCount(5);
    const wiki = strip(page).getByRole("tab", { name: "Wiki 9", exact: true });
    const look = await wiki.locator("small").evaluate((node) => {
      const own = getComputedStyle(node);
      return {
        size: own.fontSize,
        color: own.color,
        muted: getComputedStyle(document.querySelector(".card small")).color,
      };
    });
    expect(look.size).toBe("12px");
    expect(look.color).toBe(look.muted);
  });
});

test("case 14: searching keeps the title and reads out how many match", async ({
  page,
}) => {
  await page.goto("/");
  await expect(shelfTitle(page)).toHaveText("Truyện · 25");
  const result = page.locator(".shelf-head [role=status]");
  // Vùng đọc phải có sẵn trước khi chữ đổi thì trình đọc màn hình mới đọc.
  await expect(result).toHaveCount(1);
  await expect(result).toHaveText("");
  await search(page).fill("gio chuong");
  await expect(result).toHaveText("1 Truyện khớp");
  await expect(shelfTitle(page)).toHaveText("Truyện");
  await search(page).fill("zzzz");
  await expect(result).toHaveText("0 Truyện khớp");
  await expect(
    page.getByText("Không có Truyện nào khớp «zzzz»."),
  ).toBeVisible();
  await button(page, "Xóa chữ đang tìm").click();
  await expect(result).toHaveText("");
  await expect(shelfTitle(page)).toHaveText("Truyện · 25");
});

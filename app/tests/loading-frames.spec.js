// nhóm: journey, library, progress, timeline, toolset, transfer
// Sáu màn giữ khung khi đang tải hay đọc lỗi (phiếu P-F78). Lệnh đọc được giữ lại rồi mới trả, nên ca đo đúng lúc chờ.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const combobox = (scope, name) =>
  scope.getByRole("combobox", { name, exact: true });
const tab = (scope, name) => scope.getByRole("tab", { name, exact: true });
const pane = (page) => page.locator("[data-scroll-pane]");
const busy = (page) => pane(page).locator('[aria-busy="true"]');
const retry = (page) => button(pane(page), "Thử lại");

const SCREENS = [
  {
    name: "Timeline",
    url: `/?chapters=3#/p/timeline?story=${STORY}`,
    command: "tlViewGet",
    frame: (page) => [
      page.getByRole("heading", { name: "Timeline", exact: true }),
      button(page, "Thêm lệnh của Timeline"),
      page.locator("[data-timeline-main] > header"),
    ],
    dimmed: (page) => [
      page.locator("[data-add-scene] button"),
      button(page, "Thêm lệnh của Timeline"),
    ],
    ready: (page) => page.locator("[data-chapter]").first(),
    focused: (page) => page.locator("[data-timeline-title]"),
  },
  {
    name: "Hành trình viết",
    url: `/#/p/journey?story=${STORY}`,
    command: "jourPinList",
    frame: (page) => [
      page.getByRole("heading", { name: "Hành trình viết", exact: true }),
      tab(page, "Phiên"),
      tab(page, "Sản lượng"),
      combobox(page, "Phạm vi"),
      page.getByRole("group", { name: "Kỳ" }),
    ],
    dimmed: (page) => [combobox(page, "Phạm vi")],
    ready: (page) =>
      page.getByRole("button", { name: "Mục tiêu viết…", disabled: false }),
    focused: (page) =>
      page.getByRole("heading", { name: "Hành trình viết", exact: true }),
  },
  {
    name: "Tiến độ",
    url: `/#/story/${STORY}?tab=progress`,
    command: "pubStoryProgressGet",
    frame: (page) => [
      tab(page, "Theo Chương"),
      tab(page, "Lần đăng"),
      page.getByRole("radiogroup", { name: "Tình trạng" }),
    ],
    dimmed: (page) => [
      page.getByRole("radio", { name: "Đã sửa sau khi đăng" }),
      button(page, "Ghi lần đăng…"),
    ],
    ready: (page) => pane(page).locator("[data-list-reader]"),
    focused: (page) =>
      page.getByRole("heading", { name: "Tiến độ", exact: true }),
    // Truyện đã có nơi đăng, nên đầu màn có nút «Ghi lần đăng…».
    prepare: async (page) => {
      await button(page, "Thêm nơi đăng").click();
      await page.getByRole("dialog").getByRole("textbox").fill("Blog");
      await button(page.getByRole("dialog"), "Thêm").click();
      await expect(button(page, "Ghi lần đăng…")).toBeEnabled();
    },
    unchanged: true,
  },
  {
    name: "Cần xử lý",
    url: `/#/story/${STORY}?tab=review-queue`,
    command: "libReviewList",
    frame: (page) => [combobox(page, "Nguồn"), combobox(page, "Tình trạng")],
    dimmed: (page) => [combobox(page, "Nguồn")],
    ready: (page) => page.locator("[data-count]"),
    focused: (page) =>
      page.getByRole("heading", { name: "Cần xử lý", exact: true }),
    unchanged: true,
  },
  {
    name: "Xuất Markdown",
    url: "/#/p/export-markdown",
    command: "libShelfList",
    frame: (page) => [
      page.getByRole("heading", { level: 1 }),
      page.getByRole("radiogroup", { name: /Phạm vi/ }),
      button(page, "Hủy"),
    ],
    dimmed: (page) => [button(page, "Xuất")],
    ready: (page) => combobox(page, "Truyện"),
    focused: (page) => combobox(page, "Truyện"),
  },
  {
    name: "Bộ công cụ, đọc Truyện",
    url: `/#/p/toolset?story=${STORY}`,
    command: "libStoryGet",
    frame: (page) => [
      page.getByRole("heading", { name: "Bộ công cụ", exact: true }),
      page.locator("header:has(> .back)"),
    ],
    dimmed: () => [],
    ready: (page) => page.locator("[data-module]").first(),
    focused: (page) =>
      page.getByRole("heading", { name: "Bộ công cụ", exact: true }),
  },
  {
    name: "Bộ công cụ, đọc cấu hình",
    url: `/#/p/toolset?story=${STORY}`,
    command: "cfgToolsGet",
    frame: (page) => [
      page.getByRole("heading", { name: "Bộ công cụ", exact: true }),
      page.locator("header:has(> .back)"),
    ],
    dimmed: () => [],
    ready: (page) => page.locator("[data-module]").first(),
    focused: (page) =>
      page.getByRole("heading", { name: "Bộ công cụ", exact: true }),
  },
];

async function open(page, url, faults, prepare) {
  if (prepare) {
    await page.goto(url);
    await prepare(page);
  }
  await page.addInitScript((items) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: items };
  }, faults);
  if (prepare) await page.reload();
  else await page.goto(url);
}

// Lệnh có thể được gọi ở chỗ khác của vỏ: mọi lượt đọc trước khi thử lại đều bị giữ hay báo lỗi.
const each = (command, extra) =>
  [1, 2, 3].map((callNumber) => ({ command, callNumber, ...extra }));

const places = async (locators) =>
  Promise.all(
    locators.map(async (item) => {
      const box = await item.boundingBox();
      return { y: box.y, height: box.height };
    }),
  );

async function release(page) {
  const { held, release: free } = ipc(page);
  // Chỉ giữ lượt đầu của mỗi chỗ đọc: bỏ các lượt giữ còn lại trước khi thả.
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.length = 0;
  });
  for (const { command, callNumber } of await held())
    await free(command, callNumber);
}

for (const width of [1100, 1440])
  for (const screen of SCREENS) {
    test(
      `P-F78 cases 1 to 8: ${screen.name} keeps its frame while loading at ${width} px`,
      { tag: width === 1100 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 800 });
        await open(
          page,
          screen.url,
          each(screen.command, { hold: true }),
          screen.prepare,
        );
        for (const item of screen.frame(page)) await expect(item).toBeVisible();
        await expect(busy(page)).toContainText("Đang tải…");
        for (const item of screen.dimmed(page))
          await expect(item).toBeDisabled();
        // Ô lọc đứng sẵn thì phải có chữ của lựa chọn đang áp.
        for (const box of await pane(page).getByRole("combobox").all())
          await expect(box.locator(".value")).toHaveText(/\S/);
        await expect(page.locator("[data-count]")).toHaveCount(0);
        const before = await places(screen.frame(page));
        await release(page);
        await expect(screen.ready(page)).toBeVisible();
        await expect(busy(page)).toHaveCount(0);
        expect(await places(screen.frame(page))).toEqual(before);
      },
    );
  }

for (const screen of SCREENS)
  test(`P-F78 cases 1 to 7: ${screen.name} keeps its frame when the read fails, and retries in place`, async ({
    page,
  }) => {
    await open(
      page,
      screen.url,
      each(screen.command, { code: "db.busy" }),
      screen.prepare,
    );
    await expect(retry(page)).toHaveCount(1);
    for (const item of screen.frame(page)) await expect(item).toBeVisible();
    await expect(busy(page)).toHaveCount(0);
    const last = screen.frame(page).at(-1);
    if (screen.name !== "Xuất Markdown" && screen.name !== "Hành trình viết") {
      const [{ y, height }] = await places([last]);
      const [error] = await places([retry(page)]);
      expect(error.y).toBeGreaterThan(y + height - 1);
    }
    await expect(pane(page).getByText(/chưa có gì bị đổi\./i)).toHaveCount(
      screen.unchanged ? 1 : 0,
    );
    await page.evaluate(() => {
      globalThis.lilikanSample.faults.length = 0;
    });
    await retry(page).focus();
    await page.keyboard.press("Enter");
    await expect(screen.ready(page)).toBeVisible();
    await expect(retry(page)).toHaveCount(0);
    await expect(screen.focused(page)).toBeFocused();
  });

test("P-F78 case 7: tabs and filters still change while Hành trình viết shows an error", async ({
  page,
}) => {
  await open(
    page,
    `/#/p/journey?story=${STORY}`,
    each("jourPinList", { code: "db.busy" }),
  );
  await expect(retry(page)).toBeVisible();
  await page.getByRole("button", { name: "Bảy ngày trước" }).click();
  await tab(page, "Cột mốc").click();
  await expect(tab(page, "Cột mốc")).toHaveAttribute("aria-selected", "true");
  await expect(retry(page)).toBeVisible();
  const reads = async () =>
    (await ipc(page).calls()).filter(
      ({ command }) => command === "jourSessionList",
    );
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.length = 0;
  });
  await retry(page).click();
  await expect(retry(page)).toHaveCount(0);
  // «Thử lại» đọc đúng kỳ vừa chọn.
  const weekAgo = await page.evaluate(() => {
    const day = new Date();
    day.setDate(day.getDate() - 7);
    return day.toLocaleDateString("sv");
  });
  await tab(page, "Phiên").click();
  await expect.poll(async () => (await reads()).length).toBe(1);
  expect((await reads())[0].req.through_day).toBe(weekAgo);
});

test("P-F78 case 7: tabs and filters still change while Tiến độ shows an error", async ({
  page,
}) => {
  await open(
    page,
    `/#/story/${STORY}?tab=progress`,
    each("pubStoryProgressGet", { code: "db.busy" }),
  );
  await expect(retry(page)).toBeVisible();
  const edited = page.getByRole("radio", { name: "Đã sửa sau khi đăng" });
  await edited.click();
  await expect(edited).toBeChecked();
  await tab(page, "Lần đăng").click();
  await expect(tab(page, "Lần đăng")).toHaveAttribute("aria-selected", "true");
  await expect(retry(page)).toBeVisible();
});

test("P-F78 case 7: filters still change while Cần xử lý shows an error", async ({
  page,
}) => {
  await open(
    page,
    `/#/story/${STORY}?tab=review-queue`,
    each("libReviewList", { code: "db.busy" }),
  );
  await expect(retry(page)).toBeVisible();
  const state = combobox(page, "Tình trạng");
  await state.click();
  await page.getByRole("option", { name: "Đã xong", exact: true }).click();
  await expect(state.locator(".value")).toHaveText("Đã xong");
  await expect(retry(page)).toBeVisible();
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.length = 0;
  });
  await retry(page).click();
  await expect(page.locator("[data-count]")).toBeVisible();
  // «Thử lại» đọc đúng tình trạng vừa chọn.
  const reads = (await ipc(page).calls()).filter(
    ({ command }) => command === "libReviewList",
  );
  expect(reads[0].req.state).toBe("open");
  expect(reads.at(-1).req.state).toBe("done");
});

test("P-F78 case 7: choices still change while Xuất Markdown shows an error", async ({
  page,
}) => {
  await open(
    page,
    "/#/p/export-markdown",
    each("libShelfList", { code: "db.busy" }),
  );
  await expect(retry(page)).toBeVisible();
  const scope = page.getByRole("radiogroup", { name: /Phạm vi/ });
  const volume = scope.getByRole("radio", { name: "Quyển", exact: true });
  const archived = pane(page).getByRole("checkbox");
  await volume.check({ force: true });
  await archived.check({ force: true });
  await expect(retry(page)).toBeVisible();
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.length = 0;
  });
  await retry(page).click();
  await expect(combobox(page, "Truyện")).toBeVisible();
  // Đọc xong vẫn giữ lựa chọn lúc lỗi.
  await expect(volume).toBeChecked();
  await expect(archived).toBeChecked();
});

test("P-F78 case 5: the export error sits in the right column, 12 px below the row above", async ({
  page,
}) => {
  await open(
    page,
    "/#/p/export-markdown",
    each("libChapterList", { code: "db.busy" }),
  );
  await expect(retry(page)).toBeVisible();
  const [scope, box, label] = await Promise.all([
    page.getByRole("radiogroup", { name: /Phạm vi/ }).boundingBox(),
    pane(page)
      .locator(".control")
      .filter({ has: button(page, "Thử lại") })
      .boundingBox(),
    page.getByText("Truyện", { exact: true }).first().boundingBox(),
  ]);
  expect(Math.abs(box.x - scope.x)).toBeLessThanOrEqual(1);
  expect(box.x).toBeGreaterThan(label.x + label.width);
  expect(box.y - (scope.y + scope.height)).toBeGreaterThanOrEqual(12);
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.length = 0;
  });
  await retry(page).click();
  await expect(retry(page)).toHaveCount(0);
  await expect(combobox(page, "Truyện")).toBeFocused();
});

test("P-F78 case 6: a lost story still leaves a way back and the title", async ({
  page,
}) => {
  await open(
    page,
    `/#/p/toolset?story=${STORY}`,
    each("libStoryGet", { code: "notfound.object" }),
  );
  await expect(
    page.getByRole("heading", { name: "Bộ công cụ", exact: true }),
  ).toBeVisible();
  await expect(button(page, "Quay lại")).toBeEnabled();
  await expect(retry(page)).toHaveCount(0);
});

test("P-F78 case 1: an open chapter map keeps its place until the board is read", async ({
  page,
}) => {
  await open(
    page,
    `/?chapters=3#/p/timeline?story=${STORY}&row=none&top=0&map=1&map_height=90`,
    each("tlViewGet", { hold: true }),
  );
  await expect(page.locator("[data-map-place]")).toHaveCSS(
    "height",
    /^1[2-9]\d(\.\d+)?px$/,
  );
  await release(page);
  await expect(page.locator("[data-chapter-map]")).toBeVisible();
  await expect(page.locator("[data-map-place]")).toHaveCount(0);
});

test("P-F78 case 1: a failed read drops the place kept for the chapter map", async ({
  page,
}) => {
  await open(
    page,
    `/?chapters=3#/p/timeline?story=${STORY}&row=none&top=0&map=1&map_height=300`,
    each("tlViewGet", { code: "db.busy" }),
  );
  await expect(retry(page)).toBeVisible();
  await expect(page.locator("[data-map-place]")).toHaveCount(0);
  const [bar, error] = await places([
    page.locator("[data-timeline-main] > header"),
    retry(page),
  ]);
  expect(error.y - (bar.y + bar.height)).toBeLessThan(60);
});

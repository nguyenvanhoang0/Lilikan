// Trợ giúp, Thư viện chức năng và các câu của phiếu P-F70 trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";
import { installSampleHook } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const setting = (page, id) => page.locator(`[data-setting="${id}"]`);
const entry = (page, id) => page.locator(`[data-feature-entry="${id}"]`);
const hash = (page) => page.evaluate(() => location.hash);

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
});

test("the guide names no missing feature and says when backups run (case 5)", async ({
  page,
}) => {
  await page.goto("/#/settings/help");
  await button(setting(page, "guide"), "Đọc…").click();
  const guide = page.getByRole("dialog");
  await expect(guide).toContainText("Wiki, Timeline và Ý tưởng.");
  await expect(guide).not.toContainText("Ảnh");
  await expect(guide).toContainText("chọn nơi lưu khác, app mới tự sao lưu");
});

for (const [id, name, address] of [
  ["backup_place", "Mở Kho và sao lưu", null],
  ["recover_text", "Mở Lưu trữ", "#/p/archive"],
  ["other_machine", "Mở Kho và sao lưu", null],
  ["more_tools", "Xem công cụ", "#/p/feature-library"],
  ["your_data", "Xem Kho và sao lưu", null],
])
  test(`the help topic ${id} opens its page without a network (case 6)`, async ({
    page,
    context,
  }) => {
    await page.goto("/#/settings/help");
    await expect(setting(page, id)).toBeVisible();
    await context.setOffline(true);
    await button(setting(page, id), name).click();
    if (address) await expect.poll(() => hash(page)).toBe(address);
    else
      await expect(
        page.locator("[data-settings-sidebar] [aria-current=page]"),
      ).toContainText("Dữ liệu");
  });

test("reporting a problem copies the version line (part 2)", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/?commit=0123456789abcdef#/settings/help");
  await expect(page.locator("[data-app-version]")).toHaveText(
    "Lilikan 0.1.0 · 0123456",
  );
  await button(setting(page, "report_problem"), "Sao chép phiên bản").click();
  await expect(page.getByText("Đã sao chép.")).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(
    "Lilikan 0.1.0 · 0123456",
  );
  await page.goto("about:blank");
  await page.goto("/#/settings/help");
  await expect(page.locator("[data-app-version]")).toHaveText(
    "Lilikan 0.1.0 · bản thử trên máy",
  );
});

test("the feature library finds with or without accents and opens each place (case 11)", async ({
  page,
}) => {
  await page.goto("/#/settings/help");
  await button(page, "Mở Thư viện chức năng").click();
  const search = page.getByRole("searchbox", { name: "Tìm chức năng" });
  await search.fill("lịch");
  await expect(entry(page, "versions")).toBeVisible();
  const found = await page.locator("[data-feature-entry]").count();
  await search.fill("lich");
  await expect(page.locator("[data-feature-entry]")).toHaveCount(found);
  await search.fill("đèn kéo quân");
  await expect(page.getByRole("status")).toHaveText(
    "Không có chức năng nào khớp.",
  );
  await search.fill("");
  for (const [id, name, address] of [
    ["archive", "Mở Lưu trữ", /^#\/p\/archive$/],
    ["review", "Mở Cần xử lý", /^#\/story\/.+\?tab=review-queue$/],
    ["backup", "Mở Kho và sao lưu", /^#\/settings\/data$/],
    ["library", "Mở Thư viện", /^#\/library$/],
  ]) {
    await button(entry(page, id), name).click();
    await expect.poll(() => hash(page)).toMatch(address);
    await page.goBack();
    await expect(entry(page, id)).toBeVisible();
  }
  await button(page, "Quay lại").click();
  await expect.poll(() => hash(page)).toMatch(/^#\/settings/);
});

test("a tool that is off says so and leads to its switch (case 11)", async ({
  page,
}) => {
  await page.goto(`/?wiki=off#/p/feature-library?story=${STORY}`);
  const wiki = entry(page, "wiki");
  await expect(wiki).toContainText("Đang tắt");
  await expect(entry(page, "timeline")).not.toContainText("Đang tắt");
  await wiki.getByRole("button", { name: /^Bật / }).click();
  await expect
    .poll(() => hash(page))
    .toBe(`#/p/toolset?story=${STORY}&focus=m02_wiki`);
  await expect(
    page.getByRole("listitem", { name: "Wiki", exact: true }),
  ).toBeVisible();
});

for (const width of [1100, 1440])
  test(`Help and the feature library fit at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    for (const path of ["settings/help", "p/feature-library"]) {
      await page.goto(`/#/${path}`);
      await expect(
        page.getByRole("heading", { level: 1 }).first(),
      ).toBeVisible();
      expect(await pageWidth(page)).toBe(width);
    }
  });

test("the search page and the empty Timeline tab say what they cover (cases 9, 10)", async ({
  page,
}) => {
  await page.goto("/?sample=empty#/search");
  await expect(
    page.getByPlaceholder("Tìm trong Chương và bản thảo"),
  ).toBeVisible();
  await page.goto("/?sample=empty#/p/timelines");
  await expect(
    page.getByText(
      "Xếp cảnh theo thứ tự kể, hoặc ghi lịch sử của thế giới trước khi có Chương.",
    ),
  ).toBeVisible();
});

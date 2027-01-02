// Trợ giúp, Thư viện chức năng và các câu của phiếu P-F70 trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { clipboardText } from "./support/clipboard.js";
import { pageWidth } from "./support/page-scroll.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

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

// TL 31/12, MD-290: tệp báo lỗi không có chữ của truyện, còn bản chụp bộ nhớ lúc giao diện sập thì có thể có.
test("«Dữ liệu của bạn» says a crash snapshot may hold lines being written", async ({
  page,
}) => {
  await page.goto("/#/settings/help");
  await expect(setting(page, "your_data")).toContainText(
    "bản chụp bộ nhớ, có thể lẫn vài dòng đang viết",
  );
});

// Quyết định TL 1/1 20:08, MD-380: nhật ký đi theo bản sao lưu theo mặc định.
test("«Dữ liệu của bạn» says the writing journal goes with the library backup", async ({
  page,
}) => {
  await page.goto("/#/settings/help");
  await expect(setting(page, "your_data")).toContainText(
    "nhật ký này đi theo bản sao lưu Toàn Thư viện, không muốn vậy thì tắt «Đưa nhật ký vào bản sao lưu kho» ở Kho và sao lưu",
  );
});

test("reporting a problem copies the version line (part 2)", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.setViewportSize({ width: 1100, height: 700 });
  await page.goto("/?commit=0123456789abcdef#/settings/help");
  await expect(page.locator("[data-app-version]")).toHaveText(
    "Lilikan 0.1.0 · 0123456",
  );
  await button(setting(page, "report_problem"), "Sao chép báo lỗi").click();
  // Nút ở xa dòng phiên bản đầu trang: kết quả hiện ngay ở mục vừa bấm, chỉ một chỗ.
  await expect(page.getByText("Đã sao chép")).toHaveCount(1);
  await expect(
    setting(page, "report_problem").getByText(
      "Đã sao chép số phiên bản. Chưa có lần lưu, sao lưu, phục hồi nào lỗi, và app chưa lần nào sập, trong 14 ngày qua.",
    ),
  ).toBeInViewport();
  expect(await clipboardText(page)).toBe(
    "Lilikan 0.1.0 · 0123456\nChưa có lần lưu, sao lưu, phục hồi nào lỗi, và app chưa lần nào sập, trong 14 ngày qua.",
  );
  await page.goto("about:blank");
  await page.goto("/#/settings/help");
  await expect(page.locator("[data-app-version]")).toHaveText(
    "Lilikan 0.1.0 · bản thử trên máy",
  );
});

test("P-F88 the error report carries the recorded failures (20)", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/?commit=0123456789abcdef&failures=1#/settings/help");
  const topic = setting(page, "report_problem");
  const copied = () => clipboardText(page);
  await button(topic, "Sao chép báo lỗi").click();
  await expect(topic.getByRole("status")).toHaveText("Đã sao chép.");
  expect((await copied()).split("\n")).toEqual([
    "Lilikan 0.1.0 · 0123456",
    "30/12 21:40 · chưa lưu được 40 giây rồi hết · db.disk_full",
    "30/12 21:45 · giao diện không phản hồi, đã mở lại",
    "30/12 · lượt mở lúc 22:10: app đóng không bình thường, chưa rõ vì sao",
    "31/12 08:00 · phục hồi lỗi sau 2 giây · io.unreadable",
  ]);
  // Không đọc được sổ lỗi thì vẫn chép số phiên bản, và không nói máy chưa có lỗi.
  await sampleIpc(page.evaluate.bind(page)).fail(
    "cfgDiagReportGet",
    2,
    "io.unreadable",
  );
  await button(topic, "Sao chép báo lỗi").click();
  await expect(topic.getByRole("status")).toHaveText(
    "Đã sao chép số phiên bản. Không đọc được các lần lỗi đã ghi.",
  );
  expect((await copied()).split("\n")).toEqual([
    "Lilikan 0.1.0 · 0123456",
    "Không đọc được các lần lỗi đã ghi trên máy.",
  ]);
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
    "Không thấy trong danh mục. Thử từ khác, hoặc tìm trong Bảng lệnh.",
  );
  await search.fill("");
  for (const [id, name, address] of [
    ["archive", "Mở Lưu trữ", /^#\/p\/archive$/],
    ["review", "Mở Cần xử lý", /^#\/story\/.+\?tab=review-queue$/],
    ["backup", "Mở Kho và sao lưu", /^#\/settings\/data$/],
    ["library", "Mở Thư viện", /^#\/library$/],
    ["look", "Mở Giao diện", /^#\/settings\/look$/],
  ]) {
    await button(entry(page, id), name).click();
    await expect.poll(() => hash(page)).toMatch(address);
    await page.goBack();
    await expect(entry(page, id)).toBeVisible();
  }
  await button(page, "Quay lại").click();
  await expect.poll(() => hash(page)).toMatch(/^#\/settings/);
});

// Đi đúng từng nút mà mục «Đổi sang máy khác» nêu, trên máy đã tự có kho (Quyết định TL 31/12, MD-286).
test("moving to another machine works by the steps the topic names", async ({
  page,
}) => {
  const dialog = page.getByRole("dialog");
  const press = (scope, name) => button(scope, name).click();
  const restore = async () => {
    await press(dialog, "Phục hồi từ bản này…");
    await press(dialog, "Tiếp");
    await press(dialog, "Phục hồi");
    await press(dialog, "Mở kho mới");
    await expect(
      page.getByRole("heading", { level: 1, name: "Thư viện", exact: true }),
    ).toBeVisible();
  };
  // Cầu mẫu chỉ nhận ra bản sao lưu khi máy đã có một kho mở được: dựng kho đó trước.
  await page.goto("/?backup-found=library");
  await press(page, "Mở kho…");
  await restore();
  await page.goto("/?backup-found=library#/settings/help");
  const topic = setting(page, "other_machine");
  for (const name of [
    "Cài đặt › Dữ liệu › Kho",
    "Mở kho khác…",
    "Phục hồi từ bản này…",
    "Mở kho mới",
  ])
    await expect(topic).toContainText(name);
  await press(topic, "Mở Kho và sao lưu");
  await expect(
    page.getByRole("heading", { name: "Kho", exact: true }),
  ).toBeVisible();
  await press(page, "Mở kho khác…");
  await expect(dialog).toContainText("Thư mục này có bản sao lưu Lilikan");
  await restore();
});

// ---------- nơi đang viết kèm cột hay bảng (Quyết định TL 31/12, MD-285) ----------

const AIDED = [
  "find_replace",
  "quick_open",
  "two_panes",
  "focus",
  "versions",
  "checks",
  "palette",
];

async function writeChapter(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(page.locator(".ProseMirror").first()).toBeFocused();
  await page.keyboard.type("Chữ đầu.");
  await expect(page.locator("[data-status-save]")).toContainText(
    "Đã lưu trên máy",
  );
  return hash(page);
}

test("«Mở» goes to the text being written, with the column or panel it names", async ({
  page,
}) => {
  const studio = await writeChapter(page);
  const tool = (id) => page.locator(`[data-tool-button="${id}"]`);
  const writing = page.locator(".ProseMirror").first();
  const shown = {
    versions: () =>
      expect(tool("versions")).toHaveAttribute("aria-pressed", "true"),
    checks: () =>
      expect(tool("writing-checks")).toHaveAttribute("aria-pressed", "true"),
    palette: async () => {
      await expect(
        page.getByRole("dialog", { name: "Bảng lệnh", exact: true }),
      ).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(writing).toBeFocused();
    },
    quick_open: async () => {
      await expect(
        page.getByRole("dialog", { name: "Mở nhanh", exact: true }),
      ).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(writing).toBeFocused();
    },
    find_replace: async () => {
      await expect(
        page.getByRole("textbox", { name: "Tìm trong tài liệu" }),
      ).toBeFocused();
      await expect(
        page.getByRole("textbox", { name: "Thay bằng" }),
      ).toBeVisible();
    },
    focus: async () => {
      const exit = page.locator("[data-focus-exit]");
      await expect(exit).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(exit).toHaveCount(0);
    },
    two_panes: () =>
      expect(page.locator("[data-panel]:not([inert]) [data-cell]")).toHaveCount(
        2,
      ),
  };
  expect(Object.keys(shown).sort()).toEqual([...AIDED].sort());
  for (const [id, check] of Object.entries(shown)) {
    await page.evaluate(() => (location.hash = "#/p/feature-library"));
    await entry(page, id).getByRole("button").click();
    await expect.poll(() => hash(page), id).toBe(studio);
    await check();
  }
  // Đã có hai khung thì lượt sau giữ nguyên; chỉ về bài thì không mở thêm gì.
  await page.evaluate(() => (location.hash = "#/p/feature-library"));
  await button(entry(page, "writing"), "Mở Soạn thảo").click();
  await expect.poll(() => hash(page)).toBe(studio);
  await expect(writing).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("with nothing being written those buttons are dimmed and say why", async ({
  page,
}) => {
  await page.goto("/?sample=empty#/p/feature-library");
  for (const id of AIDED) {
    const open = entry(page, id).getByRole("button");
    await expect(open).toHaveAttribute("aria-disabled", "true");
    await expect(open).toHaveAccessibleDescription("Mở một Chương trước");
  }
  await entry(page, "versions").getByRole("button").click({ force: true });
  expect(await hash(page)).toBe("#/p/feature-library");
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

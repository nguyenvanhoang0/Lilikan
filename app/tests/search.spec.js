import { expect, test } from "@playwright/test";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc.js";

async function search(page, options = "", query = "ông Sáu") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${options}#/search`);
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill(query);
}

const results = (page) =>
  page.getByRole("region", { name: "Kết quả tìm", exact: true });
const preview = (page) =>
  page.getByRole("region", { name: "Xem nhanh", exact: true });

test("lists Wiki before chapters and groups aliases by profile id", async ({
  page,
}) => {
  await search(page);
  const rows = results(page).locator("[data-search-result]");
  await expect(rows.first()).toContainText("Hồ sơ");
  await expect(rows.nth(1)).toContainText("14 đoạn");
  await expect(rows.nth(2)).toContainText("2 đoạn");
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill("chú Sáu");
  const wikiRows = rows.filter({ hasText: "Hồ sơ Wiki" });
  await expect(wikiRows).toHaveCount(1);
  await expect(wikiRows.first()).toContainText("khớp bí danh");
});

test("marks the half-open UTF-16 range after astral and CJK characters and merges overlapping hits", async ({
  page,
}) => {
  await search(page);
  const current = preview(page).locator("[data-current-segment]");
  await expect(current).toContainText("🧑‍🚀 山 Ông Sáu");
  await expect(current.locator("mark")).toHaveText("Ông Sáu");
  await page.getByRole("button", { name: "Đoạn khớp sau" }).click();
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill("ông ông");
  await expect(current.locator("mark")).toHaveText("ông ông ông");
  await expect(current.locator("mark")).toHaveCount(1);
});

test("switches accent matching in one action and explains folded matches", async ({
  page,
}) => {
  await search(page);
  await page.getByRole("button", { name: /Tìm không dấu/ }).click();
  await expect(page.getByText(/Khớp không dấu · theo lựa chọn/)).toBeVisible();
  await expect(preview(page)).toContainText("Khớp không dấu");
  await page.getByRole("button", { name: /Tìm có dấu/ }).click();
  await expect(page.getByText(/Khớp có dấu · theo lựa chọn/)).toBeVisible();
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill("ong sau");
  await expect(page.getByText(/Khớp không dấu · vì truy vấn/)).toBeVisible();
  await expect(preview(page).locator("mark").first()).toHaveText("Ông Sáu");
});

const targets = [
  ["normal", "Đã mở đoạn trong kết quả", "Đã mở bản chính hiện tại"],
  ["changed", "Đang mở mốc cũ", "Đoạn này đã đổi trong bản chính"],
  ["deleted", "Chương đã bị xóa", "Chương đã bị xóa"],
  [
    "pruned",
    "Mốc trong kết quả đã được dọn",
    "Đoạn này đã đổi trong bản chính",
  ],
  [
    "moved",
    "Không mở được mốc của đoạn này",
    "Đoạn này đã đổi trong bản chính",
  ],
];

for (const [scenario, hit, tip] of targets) {
  for (const [version, label, message] of [
    ["hit_revision", "Mở ở đoạn này", hit],
    ["main_tip", "Mở bản chính hiện tại", tip],
  ]) {
    test(`resolves ${scenario} using ${version}`, async ({ page }) => {
      await search(page, `?search_target=${scenario}`);
      await preview(page)
        .getByRole("button", { name: label, exact: true })
        .click();
      const notice = preview(page).getByRole("status");
      await expect(notice).toContainText(message);
      await expect(notice.getByRole("button").first()).toBeEnabled();
      const ipc = sampleIpc(page.evaluate.bind(page));
      const calls = await ipc.calls();
      expect(
        calls
          .filter(({ command }) => command === "searchTargetResolve")
          .map(({ req }) => req.version),
      ).toEqual([version]);
    });
  }
}

for (const [state, text] of [
  ["ready", "Chỉ mục đã cập nhật"],
  ["updating", "Đang cập nhật chỉ mục"],
  ["rebuilding", "Đang dựng lại chỉ mục sau khi phục hồi"],
  ["missing", "Chưa có chỉ mục tìm kiếm"],
]) {
  test(`renders the ${state} index state`, async ({ page }) => {
    if (state === "updating") await freezePageClock(page);
    await search(page, `?search_index=${state}`);
    await expect(
      page
        .locator("[data-index-status], [data-search-empty]")
        .filter({ hasText: text })
        .first(),
    ).toBeVisible();
    const ipc = sampleIpc(page.evaluate.bind(page));
    if (state === "rebuilding") {
      await expect(results(page)).toHaveCount(0);
      await expect(page.getByRole("progressbar")).toBeVisible();
    } else if (state === "missing") {
      await expect(results(page)).toHaveCount(0);
      const rebuild = page.getByRole("button", {
        name: "Dựng chỉ mục",
        exact: true,
      });
      await ipc.hold("searchIndexRebuild", 1);
      await rebuild.click();
      await expect
        .poll(() => ipc.held())
        .toEqual([{ command: "searchIndexRebuild", callNumber: 1 }]);
      await rebuild.press("Enter");
      const calls = await ipc.calls();
      expect(
        calls.filter(({ command }) => command === "searchIndexRebuild"),
      ).toHaveLength(1);
      await ipc.release("searchIndexRebuild", 1);
      await expect(page.getByRole("progressbar")).toBeVisible();
    } else if (state === "updating") {
      await expect(
        preview(page).locator("[data-current-segment]"),
      ).toBeVisible();
      const before = (await ipc.calls()).filter(
        ({ command }) => command === "searchQuery",
      ).length;
      await page.clock.runFor(1750);
      await expect(
        page.getByText("Chỉ mục đã cập nhật", { exact: true }).first(),
      ).toBeVisible();
      await expect
        .poll(
          async () =>
            (await ipc.calls()).filter(
              ({ command }) => command === "searchQuery",
            ).length,
        )
        .toBeGreaterThan(before);
    }
  });
}

test("returns to Studio and keeps the query through the button and Escape", async ({
  page,
}) => {
  await page.goto(
    "/#/studio/00000000-0000-0000-0000-000000000011/00000000-0000-0000-0000-000000000014",
  );
  const nav = page.getByRole("link", { name: "Tìm kiếm", exact: true });
  await nav.click();
  const input = page.getByRole("searchbox", { name: "Truy vấn" });
  await input.fill("ông Sáu");
  await page
    .locator("[data-search-header]")
    .getByRole("button", { name: /Trở lại vùng viết/ })
    .click();
  await expect(page).toHaveURL(/#\/studio\//);
  await nav.click();
  await expect(input).toHaveValue("ông Sáu");
  await input.press("Escape");
  await expect(page).toHaveURL(/#\/studio\//);
  await nav.click();
  await expect(input).toHaveValue("ông Sáu");
});

test("keeps advanced filters and result level but suspends them in basic mode", async ({
  page,
}) => {
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await page.getByRole("button", { name: /Thêm điều kiện/ }).click();
  await expect(
    page.getByText(/^(Trạng thái Chương|Bản|Thẻ|Toàn kho)$/),
  ).toHaveCount(0);
  await page.getByRole("menuitem", { name: "Nguồn" }).click();
  const draftSource = page.getByRole("checkbox", {
    name: "Bản thảo",
    exact: true,
  });
  await draftSource.check();
  await draftSource.press("Escape");
  await page.getByRole("radio", { name: "Đoạn", exact: true }).check();
  await expect(
    results(page).locator("[data-search-result]").first(),
  ).toContainText("Đoạn");
  await page.getByRole("radio", { name: "Quyển", exact: true }).check();
  await expect(
    results(page).locator("[data-search-result]").first(),
  ).toContainText("Quyển");
  await page.getByRole("radio", { name: "Cơ bản" }).check();
  await expect(page.getByText("Đang có 1 điều kiện Nâng cao")).toBeVisible();
  await expect(
    results(page).locator("[data-search-result]").first(),
  ).toContainText("Hồ sơ");
  await page.getByRole("button", { name: "Về Nâng cao" }).click();
  await expect(
    page.getByRole("radio", { name: "Quyển", exact: true }),
  ).toBeChecked();
  await expect(
    results(page).locator("[data-search-result]").first(),
  ).toContainText("Quyển");
});

test("uses actual key presses to move between results, excerpts and controls", async ({
  page,
}) => {
  await search(page);
  const rows = results(page).locator("[data-search-result]");
  await rows.nth(1).focus();
  await page.keyboard.press("ArrowRight");
  await expect(preview(page).getByText("Đoạn 2 / 14")).toBeVisible();
  await page.keyboard.press("ArrowLeft");
  await expect(preview(page).getByText("Đoạn 1 / 14")).toBeVisible();
  await page.keyboard.press("ArrowDown");
  await expect(rows.nth(2)).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(rows.nth(1)).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(
    results(page).locator("[data-search-segment]").first(),
  ).toBeFocused();
});

test("keeps labels and highlighted text readable in all five themes", async ({
  page,
}) => {
  await search(page);
  for (const theme of ["sys", "giay_am", "nga", "dong_co", "dark"]) {
    await page.locator("html").evaluate((node, value) => {
      node.dataset.chuDe = value;
    }, theme);
    await expect(preview(page).locator("mark").first()).toBeVisible();
    expect(
      await preview(page)
        .locator("mark")
        .first()
        .evaluate((node) => {
          const { color, backgroundColor } = getComputedStyle(node);
          const luminance = (rgb) => {
            const values = rgb.match(/\d+/g).slice(0, 3).map(Number);
            const linear = values.map((value) => {
              const channel = value / 255;
              return channel <= 0.04045
                ? channel / 12.92
                : ((channel + 0.055) / 1.055) ** 2.4;
            });
            return linear[0] * 0.2126 + linear[1] * 0.7152 + linear[2] * 0.0722;
          };
          const levels = [luminance(color), luminance(backgroundColor)];
          return (Math.max(...levels) + 0.05) / (Math.min(...levels) + 0.05);
        }),
    ).toBeGreaterThanOrEqual(4.5);
  }
});

test("matches B5 desktop insets, search controls and preview columns", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await search(page);
  const box = (id) => page.locator(`[data-${id}]`).boundingBox();
  await expect(preview(page)).toBeVisible();
  const shell = await box("search-page");
  const header = await box("search-header");
  const input = await page
    .getByRole("searchbox", { name: "Truy vấn" })
    .boundingBox();
  const clear = await page
    .getByRole("button", { name: "Xóa truy vấn" })
    .boundingBox();
  const grid = await box("search-grid");
  const list = await box("search-column");
  const quick = await preview(page).boundingBox();
  const previewHeader = await box("preview-header");
  expect(header.x - shell.x).toBe(28);
  expect(header.y - shell.y).toBe(20);
  expect(input.y - header.y - header.height).toBe(12);
  expect(input.height).toBe(46);
  expect(input.x + input.width - clear.x - clear.width).toBe(8);
  expect(clear.width).toBe(32);
  expect(clear.height).toBe(32);
  expect(list.y).toBe(quick.y);
  expect(quick.x - list.x - list.width).toBe(18);
  expect(Math.abs(list.width / quick.width - 1.08)).toBeLessThan(0.01);
  expect(previewHeader.height).toBe(44);
  expect(quick.x + quick.width).toBeCloseTo(grid.x + grid.width);
});

test("stacks results and preview without overflow at 360 pixels", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await search(page);
  const list = await page.locator("[data-search-column]").boundingBox();
  const quick = await preview(page).boundingBox();
  expect(quick.y).toBeGreaterThanOrEqual(list.y + list.height);
  expect(quick.x).toBeCloseTo(list.x);
  expect(quick.width).toBeCloseTo(list.width);
  expect(await page.locator("html").evaluate((node) => node.scrollWidth)).toBe(
    360,
  );
});

test("keeps exact aggregate counts separate from paged rows", async ({
  page,
}) => {
  await search(page);
  await expect(
    page.getByText(/đoạn trong \d+ Chương \(trên \d+\)/),
  ).toBeVisible();
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await page.getByRole("radio", { name: "Đoạn", exact: true }).check();
  await expect(results(page).locator("[data-search-result]")).toHaveCount(26);
  await page.getByRole("button", { name: "Trang sau" }).click();
  await expect(
    page.getByRole("button", { name: "2", exact: true }),
  ).toHaveAttribute("aria-current", "page");
  await expect(
    page.getByText(/đoạn trong \d+ Chương \(trên \d+\)/),
  ).toBeVisible();
});

test("ignores a late query response after a newer result has rendered", async ({
  page,
}) => {
  await search(page, "", "chú Sáu");
  await expect(results(page)).toContainText("khớp bí danh");
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.hold("searchQuery", undefined, { query: "ông Sáu" });
  const input = page.getByRole("searchbox", { name: "Truy vấn" });
  await input.fill("ông Sáu");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  const [{ callNumber }] = await ipc.held();
  await input.fill("không tồn tại");
  await expect(results(page)).toContainText("Không có kết quả");
  await ipc.release("searchQuery", callNumber);
  await expect(results(page)).toContainText("Không có kết quả");
});

test("scopes results to a chapter or the library and filters draft kinds before counting", async ({
  page,
}) => {
  await search(page);
  const scope = page.getByRole("combobox", { name: "Trong", exact: true });
  await scope.selectOption("doc");
  await expect(
    page.getByText("Bản thảo · 14 đoạn trong 1 Chương (trên 1)"),
  ).toBeVisible();
  await expect(results(page).locator("[data-search-result]")).toHaveCount(1);
  await scope.selectOption("library");
  await expect(results(page)).toContainText("Ghi chép về Bến Gió");
  await expect(results(page)).not.toContainText("Cầu Bến Gió");
  await scope.selectOption("volume");
  await expect(
    page.getByText("Bản thảo · 30 đoạn trong 9 Chương (trên 9)"),
  ).toBeVisible();
  await scope.selectOption("story");
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await page.getByRole("button", { name: /Thêm điều kiện/ }).click();
  await page.getByRole("menuitem", { name: "Loại bản thảo" }).click();
  await page.getByRole("checkbox", { name: "Nháp", exact: true }).check();
  await expect(
    page.getByText("Bản thảo · 1 đoạn trong 0 Chương (trên 0) và 1 nháp"),
  ).toBeVisible();
  await expect(results(page)).toContainText("Nháp ở bến");
  await expect(results(page)).not.toContainText("Cầu Bến Gió");
});

test("filters the dynamic Wiki catalog and finds confirmed alias mentions as text", async ({
  page,
}) => {
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await page.getByRole("button", { name: /Thêm điều kiện/ }).click();
  await page.getByRole("menuitem", { name: "Nhãn hồ sơ" }).click();
  const filter = page.getByRole("searchbox", { name: "Lọc lựa chọn" });
  await filter.fill("cong phap");
  await expect(page.getByRole("checkbox", { name: "Công pháp" })).toBeVisible();
  await filter.press("Escape");
  await page.getByRole("button", { name: "Bỏ điều kiện Nhãn hồ sơ" }).click();
  await results(page).locator("[data-search-result]").first().click();
  await preview(page)
    .getByRole("button", { name: "Tìm chỗ nhắc tên và bí danh" })
    .click();
  await expect(
    page.getByText("Khớp chữ tên và bí danh · chưa xác nhận"),
  ).toBeVisible();
  await expect(
    results(page).getByText("Đoạn 3", { exact: true }),
  ).toBeVisible();
  await results(page).getByText("Đoạn 3", { exact: true }).click();
  await expect(preview(page)).toContainText(
    "Khớp chữ theo bí danh · chưa xác nhận",
  );
});

test("measures the advanced toolbar, density and empty panel", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  const density = page.locator("[data-search-density]");
  await expect(density).toBeVisible();
  const bar = await density.getByRole("button").first().boundingBox();
  expect(bar.height).toBe(30);
  expect(await density.getByRole("button").count()).toBe(20);
  await density.getByRole("button").first().click();
  await expect(preview(page)).toContainText("Cầu Bến Gió");
  await page.getByRole("button", { name: "Xóa truy vấn" }).click();
  const empty = page.locator("[data-search-empty]");
  await expect(empty).toBeVisible();
  const emptyBox = await empty.boundingBox();
  const gridBox = await page.locator("[data-search-grid]").boundingBox();
  expect(emptyBox.y - gridBox.y).toBe(32);
  // Hai mép có thể lệch dưới một điểm ảnh do làm tròn hình học CSS.
  const left = emptyBox.x - gridBox.x;
  const right = gridBox.x + gridBox.width - emptyBox.x - emptyBox.width;
  expect(Math.abs(left - right)).toBeLessThan(1);
  expect(emptyBox.width).toBeLessThan(gridBox.width);
});

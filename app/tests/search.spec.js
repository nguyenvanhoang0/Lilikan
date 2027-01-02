import { expect, test } from "@playwright/test";
import workspace from "../src/lib/samples/workspace.json" with { type: "json" };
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

// Ô «Trong» là Dropdown từ P-E13: mở bằng nút, chọn theo phần đầu của tên mục.
async function pickScope(page, name) {
  await page.getByRole("combobox", { name: "Trong", exact: true }).click();
  await page
    .getByRole("listbox", { name: "Trong" })
    .getByRole("option", { name })
    .first()
    .click();
}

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
  await expect(page.getByRole("button", { name: /Tìm có dấu/ })).toHaveCount(0);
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
    .getByRole("button", { name: /^← / })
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
  await page.getByRole("checkbox", { name: "Hồ sơ Wiki", exact: true }).click();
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

test("keeps labels and highlighted text readable in all six themes", async ({
  page,
}) => {
  await search(page);
  for (const theme of ["sys", "sang", "nga", "dong_co", "giay_am", "dark"]) {
    // `sang` không theo Windows: thử khi máy tối, vì ở máy sáng nó luôn trùng `sys` (P-B90).
    await page.emulateMedia({
      colorScheme: theme === "sang" ? "dark" : "light",
    });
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
  await expect(results(page)).toContainText("Không có đoạn hay hồ sơ nào");
  await ipc.release("searchQuery", callNumber);
  await expect(results(page)).toContainText("Không có đoạn hay hồ sơ nào");
});

test("scopes results to a chapter or the library and filters draft kinds before counting", async ({
  page,
}) => {
  // «Chương» chỉ có khi vào Tìm kiếm từ một Chương đang mở (phiếu P-F43).
  const { stories, docs } = workspace;
  await page.goto(`/#/studio/${stories[0].context_id}/${docs[0].doc_id}`);
  await expect(page.locator(".tiptap")).toBeVisible();
  await page.getByRole("link", { name: "Tìm kiếm", exact: true }).click();
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill("ông Sáu");
  await pickScope(page, /^Chương 7 · Cầu Bến Gió/);
  await expect(
    page.getByText("Chương và bản thảo · 14 đoạn trong 1 Chương (trên 1)"),
  ).toBeVisible();
  await expect(results(page).locator("[data-search-result]")).toHaveCount(1);
  await pickScope(page, /^Thư viện ·/);
  await expect(results(page)).toContainText("Ghi chép về Bến Gió");
  await expect(results(page)).not.toContainText("Cầu Bến Gió");
  await pickScope(page, /^Truyện · Mùa gió chướng/);
  await pickScope(page, /^Quyển ·/);
  await expect(
    page.getByText("Chương và bản thảo · 30 đoạn trong 9 Chương (trên 9)"),
  ).toBeVisible();
  await pickScope(page, /^Truyện · Mùa gió chướng/);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await page.getByRole("button", { name: /Thêm điều kiện/ }).click();
  await page.getByRole("menuitem", { name: "Loại bản thảo" }).click();
  await page.getByRole("checkbox", { name: "Chương", exact: true }).click();
  await expect(
    page.getByText("Chương và bản thảo · 1 đoạn trong 1 nháp"),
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
  const filter = page.getByRole("searchbox", { name: "Lọc theo tên" });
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
  // Một điều khiển cho cả dải: 20 Chương khớp trong 21 Chương của phạm vi (P-F32).
  const bars = density.locator(".density-bar");
  expect((await bars.first().boundingBox()).height).toBe(30);
  await expect(density.getByRole("slider")).toHaveCount(1);
  await expect(bars).toHaveCount(21);
  await expect(density.locator("[data-chapter]")).toHaveCount(20);
  await bars.first().click();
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

async function addCondition(page, label) {
  await page.getByRole("button", { name: /Thêm điều kiện/ }).click();
  await page.getByRole("menuitem", { name: label, exact: true }).click();
  return page.getByRole("dialog", { name: label, exact: true });
}

for (const [name, inspected, kept] of [
  ["Nguồn", null, null],
  ["Loại bản thảo", "Cầu Bến Gió", "Ông Sáu"],
  ["Nhãn hồ sơ", "khớp tên", "Cầu Bến Gió"],
]) {
  test(`R1 filters ${name} starts selected and keeps an empty choice until removed`, async ({
    page,
  }) => {
    await search(page);
    await page.getByRole("radio", { name: "Nâng cao" }).check();
    const dialog = await addCondition(page, name);
    const choices = dialog.getByRole("checkbox");
    await expect(choices.first()).toBeVisible();
    for (const choice of await choices.all()) {
      expect.soft(await choice.isChecked()).toBe(true);
      if (await choice.isChecked()) await choice.click();
    }
    if (inspected) {
      await expect(results(page)).toContainText(kept);
      await expect(results(page)).not.toContainText(inspected);
    } else {
      await expect(results(page)).toContainText("Không có đoạn hay hồ sơ nào");
      await expect(results(page).locator("[data-search-result]")).toHaveCount(
        0,
      );
    }
    await choices.last().press("Escape");
    await page.getByRole("radio", { name: "Cơ bản" }).check();
    await expect(page.getByText("Đang có 1 điều kiện Nâng cao")).toBeVisible();
    await expect(results(page)).toContainText("khớp tên");
    await expect(results(page)).toContainText("Cầu Bến Gió");
    await page.getByRole("button", { name: "Về Nâng cao" }).click();
    await page.getByRole("button", { name: `Bỏ điều kiện ${name}` }).click();
    await expect(results(page)).toContainText("khớp tên");
    await expect(results(page)).toContainText("Cầu Bến Gió");
  });
}

test("R1 density arrows select adjacent chapters and activation reveals the focused result", async ({
  page,
}) => {
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  const strip = page.locator("[data-search-density]").getByRole("slider");
  await strip.focus();
  await strip.press("ArrowRight");
  await expect
    .soft(
      preview(page).getByRole("heading", {
        name: "Chương 8 · Chương chưa đặt tên",
      }),
    )
    .toBeVisible();
  await expect.soft(strip).toBeFocused();
  await expect.soft(strip).toHaveAttribute("aria-valuenow", "2");
  await page.keyboard.press("End");
  await expect
    .soft(
      preview(page).getByRole("heading", {
        name: "Chương 26 · Chương chưa đặt tên",
      }),
    )
    .toBeVisible();
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowLeft");
  await expect(
    preview(page).getByRole("heading", { name: "Chương 7 · Cầu Bến Gió" }),
  ).toBeVisible();
  const manuscript = results(page).getByRole("button", {
    name: "Bản thảo",
    exact: true,
  });
  const volume = results(page).getByRole("button", {
    name: "Quyển 2",
    exact: true,
  });
  await volume.click();
  await manuscript.click();
  await strip.press("Enter");
  const row = results(page)
    .locator("[data-search-result]")
    .filter({ hasText: "Cầu Bến Gió" });
  await expect(row).toBeFocused();
  await expect(row).toHaveAttribute("aria-pressed", "true");
});

test("R1 alias mode summarizes unconfirmed text and returns to plain text in one action", async ({
  page,
}) => {
  await search(page);
  const summary = page.getByLabel("Bốn cấp của truy vấn");
  const wikiResult = results(page)
    .locator("[data-search-result]")
    .filter({ hasText: "khớp tên" });
  await wikiResult.click();
  await preview(page)
    .getByRole("button", { name: "Tìm chỗ nhắc tên và bí danh" })
    .click();
  await expect.soft(summary).toContainText("chưa xác nhận");
  await expect.soft(summary).not.toContainText("Hồ sơ Wiki");
  await expect(
    results(page).getByText("Đoạn 3", { exact: true }),
  ).toBeVisible();
  await page.getByRole("button", { name: /Về tìm chữ/ }).click();
  await expect(wikiResult).toBeVisible();
  await expect(summary).toContainText("Có dấu, cả cụm");
  await expect(results(page).getByText("Đoạn 3", { exact: true })).toHaveCount(
    0,
  );
});

test("R1 counts omit the chapter denominator in the Library and for draft-only filtering", async ({
  page,
}) => {
  await search(page);
  const counts = page
    .locator("[data-search-column] p")
    .filter({ hasText: /Chương và bản thảo · .* đoạn/ });
  await pickScope(page, /^Thư viện ·/);
  await expect.soft(counts).toContainText("1 đoạn trong 1 nháp");
  await expect.soft(counts).not.toContainText(/trong \d+ Chương/);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await expect(page.locator("[data-search-density]")).toHaveCount(0);
  await pickScope(page, /^Truyện · Mùa gió chướng/);
  const dialog = await addCondition(page, "Loại bản thảo");
  const chapter = dialog.getByRole("checkbox", { name: "Chương", exact: true });
  const draft = dialog.getByRole("checkbox", { name: "Nháp", exact: true });
  if (await chapter.isChecked()) await chapter.click();
  if (!(await draft.isChecked())) await draft.click();
  await expect.soft(counts).toContainText("1 đoạn trong 1 nháp");
  await expect.soft(counts).not.toContainText(/trong \d+ Chương/);
  await chapter.click();
  await draft.click();
  await expect(counts).toContainText("52 đoạn trong 20 Chương (trên 21)");
  await expect(counts).not.toContainText("nháp");

  const sampleCounts = await page.evaluate(async () => {
    const { sampleSearchCommands } =
      await import("/src/lib/bridge/sample-search.ts");
    const commands = sampleSearchCommands(new URLSearchParams());
    const [story] = await commands.searchScopes({});
    const { counts } = await commands.searchQuery({
      query: "ông Sáu",
      scope: story.scope,
      limit: 1,
      doc_kinds: ["draft"],
      matchMode: "accented",
    });
    return counts;
  });
  expect(sampleCounts).toEqual({
    segments: 1,
    chapters_matched: 0,
    chapters_in_scope: 21,
    drafts_matched: 1,
  });
});

test("R1 single-page results omit pagination", async ({ page }) => {
  await search(page);
  await expect(
    results(page).locator("[data-search-result]").first(),
  ).toBeVisible();
  await expect(
    page.getByRole("navigation", { name: "Phân trang kết quả Bản thảo" }),
  ).toHaveCount(0);
});

test("R1 volume chapter disclosure shows the first five and reveals the remaining links", async ({
  page,
}) => {
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await page.getByRole("radio", { name: "Quyển", exact: true }).check();
  await results(page)
    .locator("[data-search-result]")
    .filter({ hasText: /^Quyển 1 / })
    .click();
  const chapters = results(page).getByRole("group", {
    name: "Chương có kết quả",
  });
  const links = chapters.getByRole("button", { name: /^Chương \d+/ });
  await expect(links).toHaveCount(5);
  await chapters
    .getByRole("button", { name: "Hiện thêm 6 Chương · còn 6" })
    .click();
  await expect(links).toHaveCount(11);
  await links.last().click();
  await expect(
    preview(page).getByRole("heading", {
      name: "Chương 26 · Chương chưa đặt tên",
    }),
  ).toBeVisible();
});

// Phiếu P-E13: hình của màn theo sổ nợ hình dòng 18–28.
const THEMES = ["sys", "sang", "nga", "dong_co", "giay_am", "dark"];
const styles = (locator, ...names) =>
  locator.evaluate(
    (node, keys) =>
      Object.fromEntries(keys.map((key) => [key, getComputedStyle(node)[key]])),
    names,
  );
// Màu thật của một token hay màu hệ thống, đọc qua phần tử thử để không ghi mã màu ở đây.
const color = (page, value) =>
  page.evaluate((background) => {
    const probe = document.body.appendChild(document.createElement("i"));
    probe.style.cssText = `forced-color-adjust: none; background: ${background}`;
    const { backgroundColor } = getComputedStyle(probe);
    probe.remove();
    return backgroundColor;
  }, value);
const contrast = (first, second) => {
  const [a, b] = [first, second].map((value) => {
    const [red, green, blue] = value
      .match(/[\d.]+/g)
      .slice(0, 3)
      .map((part) => {
        const channel = Number(part) / 255;
        return channel <= 0.04045
          ? channel / 12.92
          : ((channel + 0.055) / 1.055) ** 2.4;
      });
    return red * 0.2126 + green * 0.7152 + blue * 0.0722;
  });
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
};
async function advanced(page) {
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await expect(page.locator("[data-search-density]")).toBeVisible();
}

test("P-E13 row 18: every control shows the 2 px focus ring", async ({
  page,
}) => {
  await advanced(page);
  await page.getByRole("searchbox", { name: "Truy vấn" }).focus();
  const seen = [];
  for (let step = 0; step < 80; step += 1) {
    const ring = await page.evaluate(() => {
      const node = document.activeElement;
      if (!node?.closest("[data-search-page]")) return null;
      // Nút đoạn: ô chọn trong suốt, vòng vẽ ở nhãn ngay sau nó.
      const drawn = node.type === "radio" ? node.nextElementSibling : node;
      const { outlineWidth, outlineStyle, outlineColor } =
        getComputedStyle(drawn);
      return {
        name: node.ariaLabel ?? node.textContent.trim().slice(0, 40),
        ring: `${outlineWidth} ${outlineStyle} ${outlineColor}`,
      };
    });
    if (!ring) break;
    seen.push(ring);
    await page.keyboard.press("Tab");
  }
  expect(seen.length).toBeGreaterThan(20);
  const expected = `2px solid ${await color(page, "var(--color-focus)")}`;
  expect(seen.filter(({ ring }) => ring !== expected)).toEqual([]);
});

test("P-E13 row 18: the ring follows arrow keys through the results", async ({
  page,
}) => {
  await search(page);
  const rows = results(page).locator("[data-search-result]");
  await rows.first().focus();
  await page.keyboard.press("ArrowDown");
  await expect(rows.nth(1)).toBeFocused();
  expect(await styles(rows.nth(1), "outlineWidth", "outlineStyle")).toEqual({
    outlineWidth: "2px",
    outlineStyle: "solid",
  });
});

test("P-E13 row 19: matches stay visible on the selected row in six themes", async ({
  page,
}) => {
  await search(page);
  const row = results(page).locator('[aria-pressed="true"]').first();
  const excerpt = row.locator("mark");
  const viewed = preview(page).locator("[data-current-segment] mark");
  const other = preview(page).locator("p:not([data-current-segment]) mark");
  const chosen = results(page).locator('[aria-current="true"] mark');
  await expect(chosen).toBeVisible();
  for (const theme of THEMES) {
    await page
      .locator("html")
      .evaluate((node, value) => (node.dataset.chuDe = value), theme);
    const find = await color(page, "var(--color-find)");
    const current = await color(page, "var(--color-find-current)");
    const seen = {};
    for (const [name, mark] of Object.entries({
      excerpt,
      viewed: viewed.first(),
      other: other.first(),
      chosen,
    }))
      seen[name] = await styles(
        mark,
        "backgroundColor",
        "color",
        "borderTopLeftRadius",
        "textDecorationLine",
      );
    expect(seen.excerpt.backgroundColor, theme).toBe(find);
    expect(seen.other.backgroundColor, theme).toBe(find);
    expect(seen.viewed.backgroundColor, theme).toBe(current);
    expect(seen.chosen.backgroundColor, theme).toBe(current);
    expect(find).not.toBe(
      (await styles(row, "backgroundColor")).backgroundColor,
    );
    for (const mark of Object.values(seen)) {
      expect(contrast(mark.color, mark.backgroundColor)).toBeGreaterThan(4.5);
      expect(mark.borderTopLeftRadius).toBe("3px");
      expect(mark.textDecorationLine).toBe("none");
    }
  }
});

test("P-E13 row 19: high contrast uses the system highlight colors", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  await search(page);
  const row = results(page).locator('[aria-pressed="true"]').first();
  const { backgroundColor } = await styles(
    row.locator("mark"),
    "backgroundColor",
  );
  expect(backgroundColor).toBe(await color(page, "Mark"));
  expect(backgroundColor).not.toBe(
    (await styles(row, "backgroundColor")).backgroundColor,
  );
  expect(
    await styles(
      preview(page).locator("[data-current-segment] mark"),
      "backgroundColor",
    ),
  ).toEqual({ backgroundColor: await color(page, "Highlight") });
});

test("P-E13 row 20: the scope dropdown works from the keyboard and returns focus", async ({
  page,
}) => {
  await search(page);
  const scope = page.getByRole("combobox", { name: "Trong", exact: true });
  expect((await scope.boundingBox()).height).toBe(32);
  expect(await styles(scope, "borderTopColor")).toEqual({
    borderTopColor: await color(page, "var(--color-control-line)"),
  });
  await scope.focus();
  await page.keyboard.press("Enter");
  const list = page.getByRole("listbox", { name: "Trong" });
  await expect(list).toBeVisible();
  await expect(list.getByRole("option").first()).toHaveText(
    /^\s*Truyện · Mùa gió chướng\s*$/,
  );
  // Esc chỉ đóng danh sách, không rời trang.
  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();
  await expect(scope).toBeFocused();
  await expect(page.locator("[data-search-page]")).toBeVisible();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(scope).toBeFocused();
  await expect(scope).toHaveText(/^\s*Quyển ·/);
  await expect(
    page.getByText("Chương và bản thảo · 30 đoạn trong 9 Chương (trên 9)"),
  ).toBeVisible();
});

test("P-E13 row 21: the density strip names the story, volumes and viewed chapter", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await advanced(page);
  const density = page.locator("[data-search-density]");
  await expect(density.locator(".density-head")).toHaveText(
    /^\s*Mùa gió chướng\s+Đoạn khớp theo Chương · 20 \/ 21 Chương có khớp · nhiều nhất 14 đoạn\s*$/,
  );
  await expect(density.locator(".viewed")).toHaveText(
    "Đang xem: Chương 7 · Cầu Bến Gió",
  );
  const bars = density.locator("[data-chapter]");
  const paint = (bar) =>
    bar.evaluate((node) => {
      const { backgroundColor, opacity } = getComputedStyle(node, "::after");
      return { backgroundColor, opacity };
    });
  expect(await paint(density.locator(".viewed-bar"))).toEqual({
    backgroundColor: await color(page, "var(--color-find-current)"),
    opacity: "1",
  });
  expect(await paint(bars.last())).toEqual({
    backgroundColor: await color(page, "var(--color-accent)"),
    opacity: "0.55",
  });
  await bars.last().click();
  await page.mouse.move(10, 10);
  await expect(density.locator(".viewed")).toHaveText(
    "Đang xem: Chương 26 · Chương chưa đặt tên",
  );
  // Chọn hồ sơ: không còn Chương đang xem nhưng dải giữ nguyên chiều cao, danh sách không nhảy.
  const { height } = await density.boundingBox();
  await results(page).locator("[data-search-result]").first().click();
  await page.mouse.move(10, 10);
  await expect(density.locator(".viewed")).toHaveText(/^Bấm vào cột/);
  expect((await density.boundingBox()).height).toBe(height);
});

test("P-E13 rows 22 and 23: preview type, path and result rows", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await search(page);
  const view = preview(page);
  const viewed = view.locator("[data-current-segment]");
  expect(
    await styles(view.getByRole("heading"), "fontSize", "fontWeight"),
  ).toEqual({ fontSize: "22px", fontWeight: "500" });
  expect(
    await styles(viewed, "fontSize", "lineHeight", "backgroundColor"),
  ).toEqual({
    fontSize: "16px",
    lineHeight: "27.2px",
    backgroundColor: await color(page, "var(--color-selected)"),
  });
  const paper = { backgroundColor: await color(page, "var(--color-paper)") };
  expect(
    await styles(view.locator("[data-preview-header]"), "backgroundColor"),
  ).toEqual(paper);
  expect(await styles(view.locator(".footer"), "backgroundColor")).toEqual(
    paper,
  );
  await expect(view.locator(".path").first()).toHaveText(
    /^Mùa gió chướng › Quyển \d+.* · Đoạn \d+$/,
  );

  const wiki = results(page).locator("[data-search-result]").first();
  const chip = wiki.getByText("khớp tên", { exact: true });
  const name = await wiki.locator("strong").boundingBox();
  const label = await chip.boundingBox();
  expect(label.x - name.x - name.width).toBe(8);
  expect(await styles(chip, "backgroundColor", "fontWeight")).toEqual({
    backgroundColor: await color(page, "var(--color-chip)"),
    fontWeight: "600",
  });
  await expect(wiki.locator("strong mark")).toHaveText("Ông Sáu");
  const excerpt = results(page).locator(".excerpt").last();
  expect((await styles(excerpt, "color")).color).toBe(
    await color(page, "var(--color-text-soft)"),
  );
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill("chú Sáu");
  await expect(wiki).toContainText("khớp bí danh");
  await expect(wiki.locator("strong mark")).toHaveCount(0);
});

test("P-E13 row 24: only numbers are bold, groups carry counts, page size sits with paging", async ({
  page,
}) => {
  await advanced(page);
  const counts = page.locator("[data-search-column] .counts");
  await expect(counts.locator("strong")).toHaveText(
    ["52", "20", "1"].map((value, index) => (index === 0 ? /^\d+$/ : value)),
  );
  await expect(
    results(page).getByRole("button", { name: "Hồ sơ Wiki", exact: true }),
  ).toContainText(/\d+ hồ sơ/);
  await expect(
    results(page).getByRole("button", { name: "Bản thảo", exact: true }),
  ).toContainText(/\d+ đoạn/);
  await expect(
    results(page).getByRole("button", { name: "Quyển 2", exact: true }),
  ).toContainText(/\d+ mục · \d+ đoạn/);
  const size = page.getByRole("radiogroup", { name: "Mỗi trang" });
  // 21 Chương: không quá 25 nên chưa cần đổi cỡ trang.
  await expect(size).toHaveCount(0);
  await page.getByRole("radio", { name: "Đoạn", exact: true }).check();
  const list = await results(page).boundingBox();
  expect((await size.boundingBox()).y).toBeGreaterThanOrEqual(
    list.y + list.height,
  );
  await size.getByRole("radio", { name: "100" }).check();
  await expect(
    page.getByRole("navigation", { name: "Phân trang kết quả Bản thảo" }),
  ).toHaveCount(0);
  await expect(size).toBeVisible();
});

test("P-E13 rows 25 and 28: header controls, status bar and empty frames", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await search(page);
  const line = await color(page, "var(--color-control-line)");
  const chip = await color(page, "var(--color-chip)");
  const input = page.getByRole("searchbox", { name: "Truy vấn" });
  expect(
    await styles(input, "fontSize", "borderTopLeftRadius", "borderTopColor"),
  ).toEqual({
    fontSize: "16px",
    borderTopLeftRadius: "12px",
    borderTopColor: line,
  });
  const mode = page.getByText("Khớp có dấu · vì truy vấn có dấu");
  expect((await mode.boundingBox()).height).toBe(28);
  expect(await styles(mode, "backgroundColor", "color")).toEqual({
    backgroundColor: chip,
    color: await color(page, "var(--color-accent)"),
  });
  const level = page.getByRole("radiogroup", { name: "Mức" });
  expect((await styles(level, "borderTopColor")).borderTopColor).toBe(line);
  expect(
    await styles(level.locator("label").last(), "borderLeftWidth"),
  ).toEqual({ borderLeftWidth: "1px" });
  expect(
    await styles(
      page.getByRole("button", { name: "← Thư viện" }),
      "textDecorationLine",
      "borderTopWidth",
    ),
  ).toEqual({ textDecorationLine: "none", borderTopWidth: "0px" });

  const bar = page.locator(".status-bar");
  const shell = await page.locator("[data-search-page]").boundingBox();
  const box = await bar.boundingBox();
  expect(box.height).toBe(30);
  expect(box.x).toBe(shell.x);
  expect(box.width).toBe(shell.width);
  expect((await styles(bar, "backgroundColor")).backgroundColor).toBe(
    await color(page, "var(--color-bg-side)"),
  );
  await expect(bar.locator("i")).toHaveCount(1);
  await expect(bar).not.toContainText("Mọi thay đổi đã lưu");
  await input.fill("khongcogi");
  expect(
    await styles(page.locator(".no-hits"), "borderTopStyle", "borderTopColor"),
  ).toEqual({ borderTopStyle: "dashed", borderTopColor: line });
  await input.fill("");
  expect(
    (await styles(page.locator("[data-search-empty]"), "borderTopColor"))
      .borderTopColor,
  ).toBe(line);
});

test("P-E13 row 26: grouped condition menu and the short label for a full choice", async ({
  page,
}) => {
  await advanced(page);
  const add = page.getByRole("button", { name: /Thêm điều kiện/ });
  expect((await styles(add, "borderTopColor")).borderTopColor).toBe(
    "rgba(0, 0, 0, 0)",
  );
  await add.click();
  const menu = page.getByRole("menu");
  await expect(menu.locator(".heading")).toHaveText(["Bản thảo", "Hồ sơ Wiki"]);
  const type = menu.getByRole("menuitem", { name: "Nhãn hồ sơ", exact: true });
  await expect(type).toHaveAccessibleDescription(
    "Nhân vật, Địa điểm, Vật phẩm… và nhãn tự tạo",
  );
  await expect(
    menu.getByRole("menuitem", { name: "Loại bản thảo", exact: true }),
  ).toHaveAccessibleDescription("Chương, Nháp");
  await page.keyboard.press("Escape");
  const dialog = await addCondition(page, "Nhãn hồ sơ");
  const trigger = page.getByRole("button", { name: /^Nhãn hồ sơ/ });
  await expect(trigger).toContainText("tất cả");
  expect(
    await trigger
      .locator(".label")
      .evaluate((node) => node.scrollWidth - node.clientWidth),
  ).toBe(0);
  const first = dialog.getByRole("checkbox").first();
  await page.mouse.move(0, 0);
  expect((await styles(first, "backgroundColor")).backgroundColor).toBe(
    "rgba(0, 0, 0, 0)",
  );
  await first.click();
  await expect(trigger).not.toContainText("tất cả");
});

test("P-E13 row 27: a volume previews as figures with a way to its chapters", async ({
  page,
}) => {
  await advanced(page);
  await page.getByRole("radio", { name: "Quyển", exact: true }).check();
  await results(page)
    .locator("[data-search-result]")
    .filter({ hasText: /^Quyển 1 / })
    .click();
  const view = preview(page);
  await expect(view.locator("dt")).toHaveText([
    "Chương có khớp",
    "Đoạn khớp",
    "Nhiều nhất",
  ]);
  await expect(view.locator("dd").first()).toHaveText(/^11 \/ \d+$/);
  await expect(view.locator("li")).toHaveCount(0);
  await view.getByRole("button", { name: "Xem các Chương" }).click();
  await expect(
    page.getByRole("radio", { name: "Chương", exact: true }),
  ).toBeChecked();
  await expect(
    results(page).locator('[data-search-result][aria-pressed="true"]'),
  ).toBeFocused();
});

test("P-E13 row 28: the preview header keeps its padding at 360 pixels", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await search(page);
  const header = preview(page).locator("[data-preview-header]");
  const top = (await header.boundingBox()).y;
  const text = await header.locator("strong").boundingBox();
  expect(text.y - top).toBeGreaterThanOrEqual(5);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await expect(page.locator("[data-search-density]")).toBeVisible();
  expect(await page.locator("html").evaluate((node) => node.scrollWidth)).toBe(
    360,
  );
});

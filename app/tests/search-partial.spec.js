// nhóm: search
// Phiếu P-F32: Tìm kiếm nói thật khi mới hiện một phần, dấu đang tìm, phím không mất chỗ.
import { expect, test } from "@playwright/test";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc.js";

const queryBox = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const list = (page) =>
  page.getByRole("region", { name: "Kết quả tìm", exact: true });
const rows = (page) => list(page).locator("[data-search-result]");
const preview = (page) =>
  page.getByRole("region", { name: "Xem nhanh", exact: true });
const button = (scope, name) => scope.getByRole("button", { name });
const strip = (page) => page.getByRole("slider", { name: /Đoạn khớp theo/ });
const choose = (page, name) =>
  page.getByRole("radio", { name, exact: true }).check();

async function open(page, options = "", query = "ông Sáu") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${options}#/search`);
  if (query) await queryBox(page).fill(query);
}
async function large(page) {
  await open(page, "?search_size=large", "Hạnh");
  await expect(page.getByText(/361 đoạn trong 96 Chương/)).toBeVisible();
}
async function addKinds(page) {
  await button(page, /Thêm điều kiện/).click();
  await page.getByRole("menuitem", { name: "Loại bản thảo" }).click();
  await page.keyboard.press("Escape");
}

test("row 1: 361 hits in 96 chapters say how many are shown and hide partial numbers", async ({
  page,
}) => {
  await large(page);
  await expect(
    page.getByText(
      "Đang hiện 100 trên 361 đoạn. Gõ thêm chữ hoặc chọn phạm vi hẹp hơn để xem hết.",
    ),
  ).toBeVisible();
  await expect(rows(page).first()).toContainText("Chương 1");
  await expect(rows(page).first()).not.toContainText("đoạn");
  await expect(page.locator(".pager .summary")).toHaveText("1–25");
  // Chương 1 mới đọc được một trong năm đoạn: không có cụm chuyển đoạn, không có số.
  await expect(preview(page)).not.toContainText(/Đoạn \d+ \/ \d+/);
  await expect(button(preview(page), "Đoạn khớp sau")).toHaveCount(0);
  await rows(page).nth(1).click();
  await expect(button(preview(page), "Đoạn khớp sau")).toBeVisible();
  await expect(preview(page)).not.toContainText(/Đoạn \d+ \/ \d+/);

  await choose(page, "Nâng cao");
  await expect(
    page.getByRole("radio", { name: "Nhiều đoạn nhất" }),
  ).toHaveCount(0);
  const heights = await page
    .locator(".density-bar")
    .evaluateAll((bars) =>
      bars.map((bar) => getComputedStyle(bar, "::after").blockSize),
    );
  expect(heights).toHaveLength(85);
  expect(new Set(heights).size).toBe(1);

  await choose(page, "Quyển");
  await rows(page).first().click();
  await expect(rows(page).first()).not.toContainText(/đoạn|\/|có khớp/);
  const chapters = list(page).getByRole("group", { name: "Chương có kết quả" });
  await expect(chapters).toContainText("Chương 1");
  await expect(chapters).not.toContainText(/\d+ đoạn|còn \d+/);
  await expect(button(chapters, "Hiện thêm Chương")).toBeVisible();
});

test("row 1: title rows do not count as read segments", async ({ page }) => {
  await open(page, "?search_size=titles", "Hạnh");
  await expect(
    page.getByText(/^\s*Đang hiện 90 trên 95 đoạn\. Gõ thêm chữ/),
  ).toBeVisible();
  await expect(rows(page).first()).not.toContainText("đoạn");
});

test("row 1: a complete read keeps every number (regression)", async ({
  page,
}) => {
  await open(page);
  await expect(rows(page).nth(1)).toContainText("14 đoạn");
  await expect(page.getByText(/^\s*Đang hiện/)).toHaveCount(0);
  await expect(preview(page)).toContainText("Đoạn 1 / 14");
});

test("row 2: a new query locks opening at once and dims the old list after 200 ms", async ({
  page,
}) => {
  await freezePageClock(page);
  await open(page);
  await expect(rows(page).first()).toBeVisible();
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.hold("searchQuery", undefined, { query: "Bến Gió" });
  await rows(page).nth(1).click();
  await queryBox(page).fill("Bến Gió");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  const openHit = button(preview(page), "Mở ở đoạn này");
  await expect(openHit).toHaveAttribute("aria-disabled", "true");
  await expect(list(page)).toHaveAttribute("aria-busy", "true");
  await openHit.focus();
  await page.keyboard.press("Enter");
  await button(preview(page), "Mở bản chính hiện tại").focus();
  await page.keyboard.press("Enter");
  const resolved = () =>
    ipc
      .calls()
      .then((calls) =>
        calls.filter(({ command }) => command === "searchTargetResolve"),
      );
  expect(await resolved()).toHaveLength(0);
  const note = page.getByText("Đang tìm «Bến Gió»…", { exact: true });
  const opacity = () =>
    list(page).evaluate((node) => Number(getComputedStyle(node).opacity));
  await page.clock.runFor(199);
  await expect(note).toHaveCount(0);
  expect(await opacity()).toBe(1);
  await page.clock.runFor(1);
  await expect(note).toBeVisible();
  expect(await opacity()).toBeLessThan(1);
  await expect(page.getByText(/đoạn trong \d+ Chương/)).toHaveCount(0);
  const [{ callNumber }] = await ipc.held();
  await ipc.release("searchQuery", callNumber);
  await expect(note).toHaveCount(0);
  await expect(list(page)).toHaveAttribute("aria-busy", "false");
  expect(await opacity()).toBe(1);
});

test("row 2: the first query also says it is searching, without a false empty answer", async ({
  page,
}) => {
  await open(page, "", "");
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.hold("searchQuery", 1);
  await queryBox(page).fill("ông Sáu");
  await expect(
    page.getByText("Đang tìm «ông Sáu»…", { exact: true }),
  ).toBeVisible();
  await expect(page.getByText(/^\s*Không có đoạn/)).toHaveCount(0);
  await ipc.release("searchQuery", 1);
  await expect(rows(page).first()).toBeVisible();
});

test("row 2: an index update searches the same query again without dimming", async ({
  page,
}) => {
  await freezePageClock(page);
  await open(page, "?search_index=updating");
  await expect(rows(page).first()).toBeVisible();
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.hold("searchQuery");
  await page.clock.runFor(1750);
  await expect.poll(() => ipc.held()).not.toHaveLength(0);
  await page.clock.runFor(500);
  await expect(page.getByText(/Đang tìm «/)).toHaveCount(0);
  await expect(button(preview(page), "Mở ở đoạn này")).toBeEnabled();
});

test("row 3: the first build shows progress, then searches by itself", async ({
  page,
}) => {
  await freezePageClock(page);
  await open(page, "?search_index=building");
  const empty = page.locator("[data-search-empty]");
  await expect(
    empty.getByRole("heading", { name: "Đang dựng chỉ mục lần đầu" }),
  ).toBeVisible();
  await expect(empty.getByRole("progressbar")).toBeVisible();
  await expect(empty.getByRole("button", { name: "Thử lại" })).toHaveCount(0);
  await page.clock.runFor(1750);
  await expect(rows(page).first()).toBeVisible();
});

test("row 3: without a build command the page says when the index comes", async ({
  page,
}) => {
  await open(page, "?search_index=waiting");
  const empty = page.locator("[data-search-empty]");
  await expect(empty).toContainText("Chưa có chỉ mục");
  await expect(empty).toContainText(
    "Chỉ mục sẽ tự dựng khi app chạy. Trong lúc chờ, dùng Ctrl+F trong tài liệu.",
  );
  await expect(empty.getByRole("progressbar")).toHaveCount(0);
  await expect(button(empty, "Dựng chỉ mục")).toHaveCount(0);
  await button(empty, "Thử lại").press("Enter");
  await expect(button(empty, "Thử lại")).toBeFocused();
});

test("row 4: the density strip is one control over the matching chapters", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page);
  await choose(page, "Nâng cao");
  const slider = strip(page);
  await expect(slider).toHaveCount(1);
  const density = page.locator("[data-search-density]");
  await expect(density.getByRole("button")).toHaveCount(0);
  // 21 Chương, một Chương không khớp: vạch thấp.
  const bars = density.locator(".density-bar");
  await expect(bars).toHaveCount(21);
  await expect(density.locator(".density-bar.unmatched")).toHaveCount(1);
  await slider.focus();
  await page.keyboard.press("ArrowRight");
  await expect(slider).toBeFocused();
  await expect(slider).toHaveAttribute("aria-valuetext", "Chương 8 · 2 đoạn");
  await page.keyboard.press("End");
  await expect(slider).toHaveAttribute("aria-valuetext", /^Chương 26 /);
  await page.keyboard.press("ArrowRight");
  await expect(slider).toHaveAttribute("aria-valuetext", /^Chương 26 /);
  await page.keyboard.press("Home");
  await expect(slider).toHaveAttribute("aria-valuenow", "1");
  // Bấm vào Chương không khớp thì tới Chương khớp gần nhất.
  const box = await density.locator(".density-bar.unmatched").boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + 2);
  await page.mouse.move(10, 10);
  await expect(density.locator(".viewed")).toHaveText("Đang xem: Chương 26");
});

test("row 4: a strip of 110 chapters stays inside its frame", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await large(page);
  await choose(page, "Nâng cao");
  const inside = await strip(page).evaluate((node) => {
    const { right } = node.getBoundingClientRect();
    return [...node.querySelectorAll(".density-bar")].every(
      (bar) => bar.getBoundingClientRect().right <= right + 0.5,
    );
  });
  expect(inside).toBe(true);
});

test("row 5: Ctrl+Shift+F opens Search from any page with the old query selected", async ({
  page,
}) => {
  await open(page);
  const selection = () =>
    queryBox(page).evaluate((input) =>
      input.value.slice(input.selectionStart, input.selectionEnd),
    );
  for (const hash of ["#/", "#/settings"]) {
    await page.evaluate((next) => (window.location.hash = next), hash);
    await expect(queryBox(page)).toHaveCount(0);
    await page.keyboard.press("Control+Shift+F");
    await expect(queryBox(page)).toBeFocused();
    expect(await selection()).toBe("ông Sáu");
  }
  // Đang ở Tìm kiếm: từ chỗ khác về ô tìm.
  await rows(page).first().focus();
  await page.keyboard.press("Control+Shift+F");
  await expect(queryBox(page)).toBeFocused();
  expect(await selection()).toBe("ông Sáu");
});

test("row 5: the shortcut leaves Studio after the composed word is kept, and not under a dialog", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/");
  await page.keyboard.press("Control+n");
  const editor = page.locator('.ProseMirror[contenteditable="true"]').first();
  await expect(editor).toBeVisible();
  await page.keyboard.press("Control+Shift+P");
  await expect(page.locator("dialog[open]")).toBeVisible();
  await page.keyboard.press("Control+Shift+F");
  await expect(page.locator("dialog[open]")).toBeVisible();
  await expect(queryBox(page)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await editor.click();
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.imeSetComposition", {
    text: "bến",
    selectionStart: 3,
    selectionEnd: 3,
  });
  // Windows gửi phím trong lúc ghép chữ với `key` là «Process».
  await page.evaluate(() =>
    document.activeElement.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "Process",
        code: "KeyF",
        ctrlKey: true,
        shiftKey: true,
        isComposing: true,
        bubbles: true,
        cancelable: true,
      }),
    ),
  );
  await expect(queryBox(page)).toBeFocused();
  await button(page, /^← /).click();
  await expect(editor).toContainText("bến");
});

test("row 6: the accent switch hands focus to the query box", async ({
  page,
}) => {
  await open(page);
  await button(page, /^Tìm không dấu/).press("Enter");
  await expect(queryBox(page)).toBeFocused();
  await queryBox(page).fill("không tồn tại");
  await button(list(page), /^Tìm không dấu/).press("Enter");
  await expect(queryBox(page)).toBeFocused();
});

test("row 6: removing or resuming filters hands focus to «Thêm điều kiện»", async ({
  page,
}) => {
  await open(page);
  await choose(page, "Nâng cao");
  const add = button(page, /Thêm điều kiện/);
  await addKinds(page);
  await button(page, /^Bỏ điều kiện Loại/).press("Enter");
  await expect(add).toBeFocused();
  await addKinds(page);
  await button(page, "Bỏ hết điều kiện").press("Enter");
  await expect(add).toBeFocused();
  await addKinds(page);
  await choose(page, "Cơ bản");
  await button(page, "Về Nâng cao").press("Enter");
  await expect(add).toBeFocused();
});

test("row 6: showing the last excerpts focuses the first new one", async ({
  page,
}) => {
  await open(page);
  await rows(page).nth(1).click();
  const excerpts = list(page).locator("[data-search-segment]");
  await expect(excerpts).toHaveCount(5);
  await button(list(page), /^Hiện thêm/).press("Enter");
  await expect(excerpts).toHaveCount(14);
  await expect(excerpts.nth(5)).toBeFocused();
});

test("row 6: «Ở lại kết quả» returns to the selected row", async ({ page }) => {
  await open(page, "?search_target=deleted");
  await rows(page).nth(1).click();
  await button(preview(page), "Mở ở đoạn này").click();
  await button(preview(page), "Ở lại kết quả").press("Enter");
  await expect(rows(page).nth(1)).toBeFocused();
});

test("row 6: building the index and retrying hand focus to the query box", async ({
  page,
}) => {
  await open(page, "?search_index=missing");
  await button(page, "Dựng chỉ mục").press("Enter");
  await expect(page.getByRole("progressbar")).toBeVisible();
  await expect(queryBox(page)).toBeFocused();
  await expect(rows(page).first()).toBeVisible();
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.fail("searchQuery", undefined, "db.busy", {
    match: { query: "Bến Gió" },
  });
  await queryBox(page).fill("Bến Gió");
  await button(page, "Thử lại").press("Enter");
  await expect(queryBox(page)).toBeFocused();
});

test("row 6: buttons at their limit keep focus and do nothing", async ({
  page,
}) => {
  await open(page);
  await rows(page).nth(2).click();
  const next = button(preview(page), "Đoạn khớp sau");
  await next.press("Enter");
  await expect(preview(page)).toContainText("Đoạn 2 / 2");
  await expect(next).toBeFocused();
  await expect(next).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Enter");
  await expect(preview(page)).toContainText("Đoạn 2 / 2");

  await choose(page, "Nâng cao");
  await choose(page, "Đoạn");
  const nextPage = button(page, "Trang sau");
  await nextPage.press("Enter");
  await nextPage.press("Enter");
  await nextPage.press("Enter");
  await expect(nextPage).toBeFocused();
  await expect(nextPage).toHaveAttribute("aria-disabled", "true");
});

test("row 7: segment results step through their chapter across pages", async ({
  page,
}) => {
  await open(page);
  await choose(page, "Nâng cao");
  await choose(page, "Đoạn");
  const next = button(preview(page), "Đoạn khớp sau");
  // Hồ sơ Wiki đứng trước, rồi 14 đoạn của Chương đầu, rồi mỗi Chương hai đoạn.
  await rows(page).nth(1).click();
  await expect(preview(page)).toContainText("Đoạn 1 / 14");
  await next.click();
  await expect(preview(page)).toContainText("Đoạn 2 / 14");
  await expect(rows(page).nth(2)).toHaveAttribute("aria-pressed", "true");
  await rows(page).nth(2).press("ArrowRight");
  await expect(preview(page)).toContainText("Đoạn 3 / 14");
  await expect(rows(page).nth(3)).toBeFocused();
  // Dòng cuối trang 1 là đoạn 1 / 2 của một Chương: → sang trang 2.
  await rows(page).last().click();
  await expect(preview(page)).toContainText("Đoạn 1 / 2");
  await next.click();
  await expect(preview(page)).toContainText("Đoạn 2 / 2");
  await expect(page.locator('.pager [aria-current="page"]')).toHaveText("2");
  await expect(next).toHaveAttribute("aria-disabled", "true");
  await queryBox(page).fill("chú Sáu");
  await rows(page).last().click();
  await expect(preview(page)).toContainText("chú Sáu mới quay lại");
  await expect(next).toHaveCount(0);
});

test("row 8: result arrows dim at both ends of the list", async ({ page }) => {
  await open(page);
  const up = button(preview(page), "Kết quả trước");
  const down = button(preview(page), "Kết quả sau");
  await rows(page).first().click();
  await expect(up).toHaveAttribute("aria-disabled", "true");
  await expect(down).not.toHaveAttribute("aria-disabled", "true");
  await rows(page).last().click();
  await expect(down).toHaveAttribute("aria-disabled", "true");
  await expect(up).not.toHaveAttribute("aria-disabled", "true");
  await down.press("Enter");
  await expect(down).toBeFocused();
});

for (const width of [1100, 1440])
  test(
    `row 9: button groups stay on one line at ${width} pixels`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await open(page);
      await choose(page, "Nâng cao");
      await choose(page, "Đoạn");
      await rows(page).nth(2).click();
      const centers = async (scope, names) => {
        const boxes = await Promise.all(
          names.map((name) => button(scope, name).boundingBox()),
        );
        return boxes.map(({ y, height }) => Math.round(y + height / 2));
      };
      for (const [scope, names] of [
        [preview(page), ["Đoạn khớp trước", "Đoạn khớp sau"]],
        [page.locator(".pager"), ["Trang trước", "Trang sau"]],
      ]) {
        const [first, last] = await centers(scope, names);
        expect(last).toBe(first);
      }
      expect(
        await page
          .locator("[data-search-page]")
          .evaluate((node) => node.scrollWidth - node.clientWidth),
      ).toBe(0);
    },
  );

test("row 10: wording for no hits, the accent switch and volume groups", async ({
  page,
}) => {
  await open(page);
  await expect(button(page, "Tìm không dấu «ong Sau»")).toBeVisible();
  await expect(button(list(page), "Quyển 2").first()).toBeVisible();
  await expect(rows(page).nth(1).locator(".path")).toHaveCount(0);
  await queryBox(page).fill("không tồn tại");
  await expect(list(page)).toContainText(
    /Không có đoạn hay hồ sơ nào khớp «không tồn tại» trong Truyện · [^.]*\./,
  );
  await expect(list(page)).not.toContainText("điều kiện");
  await choose(page, "Nâng cao");
  await addKinds(page);
  await expect(list(page)).toContainText("với 1 điều kiện.");
});

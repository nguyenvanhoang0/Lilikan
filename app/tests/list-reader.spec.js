// nhóm: ui
import { expect, test } from "@playwright/test";

// Khung «danh sách và trang đọc» trên dữ liệu mẫu của catalog (phiếu P-F73): 90 Chương trong ba Quyển.

const frame = (page) => page.locator("[data-list-reader]");
const list = (page) => frame(page).getByRole("listbox");
const item = (page, number) => list(page).locator(`[data-item="c${number}"]`);
const chosen = (page) => list(page).locator('[aria-selected="true"]');
const head = (page, name) => list(page).getByRole("button", { name });
const reader = (page) => page.locator("[data-list-reader-page]");
const title = (page) => reader(page).getByRole("heading", { level: 3 });
const number = (page) => reader(page).locator(".about");
const opened = (page) => page.getByTestId("reader-opened");
const search = (page) => frame(page).getByRole("searchbox");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const box = (locator) =>
  locator.evaluate((node) => node.getBoundingClientRect().toJSON());

const WIDE = { width: 1280, height: 800 };
const NARROW = { width: 880, height: 800 };

// Đổi tình huống thì khung được dựng lại, như khi rời màn rồi quay lại.
async function choose(page, situation) {
  await page.getByRole("combobox", { name: /Tình huống/ }).click();
  await page.getByRole("option", { name: situation }).click();
}

const scrollTo = (page, top) =>
  list(page).evaluate((node, value) => (node.scrollTop = value), top);

async function open(page, situation = null, size = WIDE) {
  await page.setViewportSize(size);
  await page.goto("/#/catalog");
  await expect(frame(page)).toBeVisible();
  if (situation) await choose(page, situation);
  await frame(page).evaluate((node) =>
    node.scrollIntoView({ block: "center" }),
  );
}

// `install` một mình vẫn để giờ chạy theo giờ thật, máy chậm là hết 150 ms; dừng hẳn thì chỉ `runFor` mới đẩy giờ.
async function openPaused(page) {
  const start = new Date("2026-12-30T08:00:00Z");
  await page.clock.install({ time: start });
  await open(page);
  await page.clock.pauseAt(start.getTime() + 3_600_000);
}

test.describe("choosing", () => {
  test("case 1 a click reads, a double click opens", async ({ page }) => {
    await open(page);
    await expect(reader(page)).toContainText("Chưa chọn mục nào");
    await item(page, 3).click();
    await expect(title(page)).toHaveText("Con nước ròng");
    await expect(opened(page)).toBeEmpty();
    await item(page, 4).dblclick();
    await expect(opened(page)).toHaveText("Đã mở: 4");
  });

  test("case 1 the keyboard alone reads, then opens with Enter", async ({
    page,
  }) => {
    await open(page);
    await button(frame(page), "Thêm").focus();
    await page.keyboard.press("Tab");
    await expect(item(page, 1)).toBeFocused();
    await expect(number(page)).toHaveText("1");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    await expect(item(page, 3)).toBeFocused();
    await expect(number(page)).toHaveText("3");
    await page.keyboard.press("Enter");
    await expect(opened(page)).toHaveText("Đã mở: 3");
    // Cả danh sách chỉ có một điểm dừng Tab.
    await page.keyboard.press("Shift+Tab");
    await expect(button(frame(page), "Thêm")).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(item(page, 3)).toBeFocused();
  });

  test("case 2 the page follows only after the arrow keys rest", async ({
    page,
  }) => {
    await openPaused(page);
    await item(page, 1).click();
    await page.clock.runFor(100);
    await expect(number(page)).toHaveText("1");
    // Ghi lại mọi lần trang đọc đổi trong lúc giữ phím.
    await reader(page).evaluate((node) => {
      globalThis.seenPages = [];
      new MutationObserver(() => {
        const text = node.querySelector(".about")?.textContent ?? "";
        if (globalThis.seenPages.at(-1) !== text)
          globalThis.seenPages.push(text);
      }).observe(node, { childList: true, characterData: true, subtree: true });
    });
    for (let step = 0; step < 50; step += 1) {
      await page.keyboard.press("ArrowDown");
      await expect(chosen(page)).toHaveAttribute("data-item", `c${step + 2}`);
      await page.clock.runFor(30);
    }
    await expect(item(page, 51)).toBeFocused();
    await expect(number(page)).toHaveText("1");
    await page.clock.runFor(149 - 30);
    await expect(number(page)).toHaveText("1");
    await page.clock.runFor(31);
    await expect(number(page)).toHaveText("51");
    expect(await page.evaluate(() => globalThis.seenPages)).toEqual(["51"]);
    await page.keyboard.press("End");
    await expect(item(page, 90)).toBeFocused();
    await page.keyboard.press("Home");
    await expect(item(page, 1)).toBeFocused();
    await expect(head(page, /Con nước lớn/)).toBeInViewport();
  });

  test("case 2 a late answer for an earlier item is dropped", async ({
    page,
  }) => {
    await openPaused(page);
    // Chương 2 trả sau 1.000 ms.
    await item(page, 2).click();
    // Khung chờ một nhịp trước khi đọc, rồi chữ chờ hiện muộn thêm `hien_dang_tai` (phiếu P-E79).
    await page.clock.runFor(500);
    await expect(reader(page).getByRole("status")).toBeVisible();
    await item(page, 3).click();
    await page.clock.runFor(50);
    await expect(reader(page)).toContainText("1274 tiếng");
    await page.clock.runFor(2000);
    await expect(number(page)).toHaveText("3");
    await expect(reader(page)).toContainText("1274 tiếng");
  });

  test("case 3 Space only reads", async ({ page }) => {
    await open(page);
    await item(page, 3).click();
    await item(page, 3).press(" ");
    await expect(number(page)).toHaveText("3");
    await expect(opened(page)).toBeEmpty();
  });
});

test.describe("groups", () => {
  test("case 4 a group folds with the mouse and with the arrow keys", async ({
    page,
  }) => {
    await open(page);
    const first = head(page, /Con nước lớn/);
    await expect(first).toHaveAttribute("aria-expanded", "true");
    await item(page, 2).click();
    await page.keyboard.press("ArrowLeft");
    await expect(first).toHaveAttribute("aria-expanded", "false");
    await expect(first).toBeFocused();
    await expect(item(page, 2)).toHaveCount(0);
    // Gập nhóm không bỏ chọn, trang đọc còn nguyên.
    await expect(number(page)).toHaveText("2");
    await page.keyboard.press("ArrowDown");
    await expect(item(page, 31)).toBeFocused();
    await page.keyboard.press("ArrowUp");
    await expect(first).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await expect(first).toHaveAttribute("aria-expanded", "true");
    await page.keyboard.press("ArrowRight");
    await expect(item(page, 1)).toBeFocused();
    await first.click();
    await expect(first).toBeFocused();
    await expect(first).toHaveAttribute("aria-expanded", "false");
  });

  test("case 4 folded groups stay folded for the session", async ({ page }) => {
    await open(page);
    await head(page, /Con nước lớn/).click();
    await scrollTo(page, 0);
    await head(page, /Bến Gió/).click();
    await choose(page, "Trống");
    await expect(list(page)).toHaveCount(0);
    await choose(page, "Thường");
    await expect(head(page, /Con nước lớn/)).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    await expect(head(page, /Mùa khô/)).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    await expect(list(page).getByRole("option").first()).toHaveAttribute(
      "aria-setsize",
      "30",
    );
  });
});

test.describe("narrow frame", () => {
  test("case 5 the page takes the place of the list and gives it back", async ({
    page,
  }) => {
    await open(page, null, NARROW);
    expect((await box(frame(page))).width).toBeLessThan(860);
    await expect(reader(page)).toHaveCount(0);
    await scrollTo(page, 900);
    const scrolled = await list(page).evaluate((node) => node.scrollTop);
    await item(page, 30).click();
    await expect(list(page)).toHaveCount(0);
    await expect(number(page)).toHaveText("30");
    for (const back of ["button", "Escape"]) {
      if (back === "button") await button(reader(page), "Danh sách").click();
      else await page.keyboard.press("Escape");
      await expect(reader(page)).toHaveCount(0);
      await expect(item(page, 30)).toBeFocused();
      expect(await list(page).evaluate((node) => node.scrollTop)).toBe(
        scrolled,
      );
      await page.keyboard.press(" ");
      await expect(number(page)).toHaveText("30");
    }
  });

  test("case 5 a double click still opens the item", async ({ page }) => {
    await open(page, null, NARROW);
    await item(page, 5).dblclick();
    await expect(opened(page)).toHaveText("Đã mở: 5");
  });

  test("case 5 the threshold follows the frame, not the window", async ({
    page,
  }) => {
    await open(page);
    await item(page, 3).click();
    for (const [width, lists] of [
      [859, 1],
      [861, 1],
    ]) {
      await frame(page).evaluate((node, size) => {
        node.style.boxSizing = "content-box";
        node.style.inlineSize = `${size}px`;
      }, width);
      await expect(reader(page)).toHaveCount(width < 860 ? 0 : 1);
      await expect(list(page)).toHaveCount(lists);
    }
  });

  test("the left column stays between 380 and 520 px", async ({ page }) => {
    await open(page);
    for (const [width, column] of [
      [900, 380],
      [1200, 432],
      [1600, 520],
    ]) {
      await frame(page).evaluate((node, size) => {
        node.style.boxSizing = "content-box";
        node.style.inlineSize = `${size}px`;
      }, width);
      const { left } = await box(frame(page));
      const page_ = await box(reader(page));
      expect(Math.abs(page_.left - left - 1 - column)).toBeLessThanOrEqual(1);
    }
  });
});

test.describe("3,000 items", () => {
  test("case 6 opens under 200 ms and draws only what is seen", async ({
    page,
  }) => {
    await open(page);
    await page.getByRole("combobox", { name: /Tình huống/ }).click();
    const option = page.getByRole("option", { name: "3.000 mục" });
    // Lấy lượt nhanh nhất trong ba lượt: máy chạy chung với bộ thử khác nên lượt lẻ có thể bị giành CPU.
    const times = [];
    for (let run = 0; run < 3; run += 1) {
      if (run > 0) {
        await page.getByRole("combobox", { name: /Tình huống/ }).click();
        await page.getByRole("option", { name: "Thường" }).click();
        await page.getByRole("combobox", { name: /Tình huống/ }).click();
      }
      await expect(option).toBeVisible();
      times.push(
        await option.evaluate(
          (node) =>
            new Promise((resolve) => {
              const start = performance.now();
              const look = () => {
                const row = document.querySelector('[aria-setsize="3000"]');
                if (row) resolve(performance.now() - start);
                else requestAnimationFrame(look);
              };
              node.click();
              look();
            }),
        ),
      );
    }
    test.info().annotations.push({
      type: "measure",
      description: `open ${times.map(Math.round).join(", ")} ms`,
    });
    expect(Math.min(...times)).toBeLessThan(200);
    expect(await list(page).getByRole("option").count()).toBeLessThan(60);
  });

  test("case 6 Ctrl+End reaches the last item and positions are read whole", async ({
    page,
  }) => {
    await open(page, "3.000 mục");
    await item(page, 5).click();
    await expect(item(page, 5)).toHaveAttribute("aria-posinset", "5");
    await expect(item(page, 5)).toHaveAttribute("aria-setsize", "3000");
    await page.keyboard.press("Control+End");
    await expect(item(page, 3000)).toBeFocused();
    await expect(item(page, 3000)).toBeInViewport();
    await expect(item(page, 3000)).toHaveAttribute("aria-posinset", "3000");
    // Cuộn chuột đi xa thì dòng giữ focus vẫn còn, phím tiếp tục từ đó.
    await scrollTo(page, 0);
    await expect(item(page, 1)).toBeVisible();
    await expect(item(page, 3000)).toBeFocused();
    await page.keyboard.press("ArrowUp");
    await expect(item(page, 2999)).toBeFocused();
    await expect(item(page, 2999)).toBeInViewport();
  });

  test("case 6 scrolling never shows an empty list", async ({ page }) => {
    await open(page, "3.000 mục");
    const gaps = await list(page).evaluate(async (node) => {
      let empty = 0;
      for (let step = 1; step <= 40; step += 1) {
        node.scrollTop += 240;
        await new Promise((resolve) => requestAnimationFrame(resolve));
        await new Promise((resolve) => requestAnimationFrame(resolve));
        const { left, top, height, width } = node.getBoundingClientRect();
        for (const part of [0.2, 0.5, 0.8]) {
          const hit = document.elementFromPoint(
            left + width / 2,
            top + height * part,
          );
          if (!hit?.closest("[data-item], [data-group]")) empty += 1;
        }
      }
      return empty;
    });
    // Khe 10 px trên mỗi đầu nhóm là chỗ duy nhất không có dòng.
    expect(gaps).toBeLessThanOrEqual(1);
  });
});

test.describe("search", () => {
  test("case 7 filters, hides empty groups and keeps the chosen item", async ({
    page,
  }) => {
    await open(page);
    await item(page, 3).click();
    await search(page).fill("cau ben gio");
    await expect(item(page, 3)).toHaveCount(0);
    await expect(item(page, 2)).toHaveAttribute("aria-setsize", "23");
    await search(page).fill("75");
    await expect(list(page).getByRole("group")).toHaveCount(1);
    await expect(list(page).getByRole("group")).toHaveAccessibleName("Mùa khô");
    await expect(number(page)).toHaveText("3");
    await search(page).fill("bến đò");
    await expect(frame(page)).toContainText("Không có mục nào khớp «bến đò».");
    await button(frame(page), "Xóa chữ đang tìm").click();
    await expect(search(page)).toHaveValue("");
    await expect(search(page)).toBeFocused();
    await expect(chosen(page)).toHaveAttribute("data-item", "c3");
    await expect(item(page, 3)).toBeInViewport();
  });

  test("case 7 a folded group opens while searching and folds back", async ({
    page,
  }) => {
    await open(page);
    await scrollTo(page, 9999);
    await head(page, /Mùa khô/).click();
    await search(page).fill("75");
    await expect(item(page, 75)).toBeVisible();
    await search(page).fill("");
    await scrollTo(page, 9999);
    await expect(head(page, /Mùa khô/)).toHaveAttribute(
      "aria-expanded",
      "false",
    );
  });
});

test.describe("states of each half", () => {
  test("case 8 loading and empty", async ({ page }) => {
    await open(page, "Đang đọc");
    await expect(frame(page).getByRole("status")).toBeVisible();
    await expect(reader(page)).not.toContainText("Chưa chọn mục nào");
    await open(page, "Trống");
    await expect(frame(page)).toContainText("Chưa có Chương nào.");
    await expect(reader(page)).not.toContainText("Chưa chọn mục nào");
  });

  test("case 8 a failed list is retried in place", async ({ page }) => {
    await open(page, "Danh sách lỗi");
    await expect(frame(page).getByRole("alert")).toBeVisible();
    await button(frame(page), "Thử lại").click();
    await expect(item(page, 1)).toBeVisible();
  });

  test("case 8 a failed page keeps the list and is retried in place", async ({
    page,
  }) => {
    await open(page, "Trang đọc lỗi");
    await item(page, 3).click();
    await expect(reader(page).getByRole("alert")).toBeVisible();
    await expect(title(page)).toHaveText("Con nước ròng");
    await expect(item(page, 3)).toBeVisible();
    await button(reader(page), "Thử lại").focus();
    await page.keyboard.press("Enter");
    // Lượt thử lại gỡ nút vừa bấm; focus ở lại trang đọc.
    await expect(reader(page)).toBeFocused();
    await expect(reader(page).getByRole("alert")).toBeVisible();
    await item(page, 4).click();
    await expect(title(page)).toHaveText("Nhà ngoại");
  });
});

test.describe("an item goes away", () => {
  const drop = (page) => button(reader(page), "Cất mục này");

  test("case 9 the next item takes over and focus stays in the frame", async ({
    page,
  }) => {
    await open(page);
    await item(page, 3).click();
    await expect(number(page)).toHaveText("3");
    await drop(page).focus();
    await page.keyboard.press("Enter");
    await expect(chosen(page)).toHaveAttribute("data-item", "c4");
    await expect(number(page)).toHaveText("4");
    await expect(item(page, 4)).toBeFocused();
  });

  test("case 9 the last item gives way to the one before it", async ({
    page,
  }) => {
    await open(page);
    await item(page, 1).click();
    await page.keyboard.press("End");
    await expect(number(page)).toHaveText("90");
    await drop(page).click();
    await expect(chosen(page)).toHaveAttribute("data-item", "c89");
    await expect(item(page, 89)).toBeFocused();
  });

  test("case 9 the next item is a visible one", async ({ page }) => {
    await open(page);
    await scrollTo(page, 900);
    await head(page, /Bến Gió/).click();
    await item(page, 30).click();
    await expect(number(page)).toHaveText("30");
    await drop(page).click();
    await expect(chosen(page)).toHaveAttribute("data-item", "c61");
  });

  test("case 9 a narrow frame goes on reading", async ({ page }) => {
    await open(page, null, NARROW);
    await item(page, 3).click();
    await drop(page).focus();
    await page.keyboard.press("Enter");
    await expect(number(page)).toHaveText("4");
    await expect(reader(page)).toBeFocused();
  });
});

test("case 10 coming back restores the item, the scroll and the search", async ({
  page,
}) => {
  await open(page);
  await search(page).fill("nha");
  await scrollTo(page, 300);
  await item(page, 44).click();
  await expect(number(page)).toHaveText("44");
  const scrolled = await list(page).evaluate((node) => node.scrollTop);
  expect(scrolled).toBeGreaterThan(0);
  await choose(page, "Trống");
  await expect(list(page)).toHaveCount(0);
  await choose(page, "Thường");
  await expect(chosen(page)).toHaveAttribute("data-item", "c44");
  await expect(search(page)).toHaveValue("nha");
  await expect(number(page)).toHaveText("44");
  expect(await list(page).evaluate((node) => node.scrollTop)).toBe(scrolled);
});

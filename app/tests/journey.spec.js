// nhóm: journey
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";

// Hành trình viết và hộp Mục tiêu viết, trên dữ liệu mẫu (phiếu P-B72).

const LIFE = PARAMS.cua_so.thong_bao_tu_an;
const FIRST_DRAFT = "Xong bản thô Quyển 1";

const frame = (page) => page.locator("[data-feature-frame]");
const tab = (page, name) => page.getByRole("tab", { name, exact: true });
const panel = (page) => page.getByRole("tabpanel");
const rows = (page) => panel(page).getByRole("listitem");
const row = (page, text) => rows(page).filter({ hasText: text });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const scopeBox = (page) => page.getByRole("combobox", { name: "Phạm vi" });
const dialog = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const undo = (page) => button(toast(page), "Hoàn tác");
const commands = (page, name) =>
  page.getByRole("button", { name: `Lệnh cho cột mốc ${name}` });
const nameField = (page) => page.getByLabel("Tên cột mốc");

async function open(page, query = "") {
  await page.goto(`/#/p/journey-sample${query}`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Hành trình viết",
  );
}

async function chooseScope(page, name) {
  await scopeBox(page).click();
  await page.getByRole("option", { name, exact: true }).click();
  await expect(scopeBox(page)).toContainText(name);
}

async function command(page, name, item) {
  await commands(page, name).click();
  await expect(page.getByRole("menuitem").first()).toBeFocused();
  await page.getByRole("menuitem", { name: item, exact: true }).click();
}

async function createMilestone(page, name) {
  await button(page, "Tạo cột mốc…").click();
  await nameField(page).fill(name);
  await button(page, "Lưu cột mốc").click();
}

// Phím nhấn khi bộ gõ đang ghép chữ.
const pressComposing = (locator, key) =>
  locator.evaluate((node, pressed) => {
    node.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: pressed,
        bubbles: true,
        cancelable: true,
        isComposing: true,
      }),
    );
  }, key);

test("the seven days show unmeasured days apart from zero", async ({
  page,
}) => {
  await open(page);
  await expect(tab(page, "Phiên")).toHaveAttribute("aria-selected", "true");
  await expect(panel(page)).toContainText(
    "Thời gian viết tích cực từ 17 đến 23/11",
  );
  await expect(rows(page)).toHaveCount(4);
  await expect(rows(page).nth(0)).toContainText("21/11 · 09:58");
  await expect(rows(page).nth(0)).toContainText("38 phút");
  await expect(rows(page).nth(1)).toContainText("19–20/11");
  await expect(rows(page).nth(1)).toContainText("Chưa đo");
  await expect(rows(page).nth(1)).not.toContainText("0 tiếng");
  await expect(rows(page).nth(2)).toContainText("0 phút");
  await expect(rows(page).nth(3)).toContainText("Mốc v1.4");

  await tab(page, "Sản lượng").click();
  const days = page.getByRole("list", { name: "Sản lượng theo ngày" });
  await expect(days.getByRole("listitem")).toHaveText([
    /17\/11\s+1\.240 tiếng/,
    /18\/11\s+0 tiếng/,
    /19\/11\s+Chưa đo/,
    /20\/11\s+Chưa đo/,
    /21\/11\s+412 tiếng/,
    /22\/11\s+0 tiếng/,
    /23\/11\s+0 tiếng/,
  ]);
  await expect(panel(page)).toContainText("1.652");
  await expect(panel(page)).toContainText(
    "19–20/11 chưa đo vì đã tắt ghi. Số tổng chỉ gồm phần đã đo.",
  );
});

test("a milestone is created, renamed and pinned, each with undo", async ({
  page,
}) => {
  await open(page);
  await tab(page, "Cột mốc").click();
  await createMilestone(page, "Xong Quyển 1");
  await expect(rows(page).first()).toContainText("Xong Quyển 1");
  await expect(rows(page).first()).toContainText("23/11");
  await expect(toast(page)).toContainText("Đã tạo cột mốc «Xong Quyển 1».");
  await expect(button(page, "Tạo cột mốc…")).toBeFocused();
  await undo(page).click();
  await expect(row(page, "Xong Quyển 1")).toHaveCount(0);
  await createMilestone(page, "Xong Quyển 1");

  await command(page, "Xong Quyển 1", "Đổi tên…");
  await expect(dialog(page).getByLabel("Tên")).toHaveValue("Xong Quyển 1");
  await dialog(page).getByLabel("Tên").fill("Xong Quyển một");
  await page.keyboard.press("Enter");
  await expect(row(page, "Xong Quyển một")).toHaveCount(1);
  await expect(commands(page, "Xong Quyển một")).toBeFocused();
  await undo(page).click();
  await expect(row(page, "Xong Quyển 1")).toHaveCount(1);

  await command(page, "Xong Quyển 1", "Ghim ở Thư viện");
  await expect(row(page, "Xong Quyển 1")).toContainText(
    "Mùa gió chướng · Đã ghim ở Thư viện",
  );
  await undo(page).click();
  await expect(row(page, "Xong Quyển 1")).not.toContainText("Đã ghim");
});

test("a blank milestone name is reported at the field", async ({ page }) => {
  await open(page);
  await tab(page, "Cột mốc").click();
  await button(page, "Tạo cột mốc…").click();
  await expect(nameField(page)).toBeFocused();
  await nameField(page).fill("   ");
  await button(page, "Lưu cột mốc").click();
  await expect(panel(page)).toContainText("Nhập tên cột mốc.");
  await expect(nameField(page)).toBeFocused();
  await expect(toast(page)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(nameField(page)).toHaveCount(0);
  await expect(button(page, "Tạo cột mốc…")).toBeFocused();
});

test("a personal milestone made under a story stays visible", async ({
  page,
}) => {
  await open(page);
  await tab(page, "Cột mốc").click();
  await expect(row(page, "Bắt đầu Quyển 2")).toHaveCount(0);
  await button(page, "Tạo cột mốc…").click();
  await nameField(page).fill("Viết đủ một tháng");
  await page.getByRole("radio", { name: "Cá nhân" }).check();
  await button(page, "Lưu cột mốc").click();
  await expect(scopeBox(page)).toContainText("Tất cả");
  await expect(row(page, "Viết đủ một tháng")).toContainText("Cá nhân");
  await expect(row(page, "Bắt đầu Quyển 2")).toHaveCount(1);
});

test("a day reached is shown instead of the day created", async ({ page }) => {
  await open(page);
  await tab(page, "Cột mốc").click();
  await expect(row(page, FIRST_DRAFT)).toContainText("14/11");
});

test("hiding a pinned milestone keeps the pin", async ({ page }) => {
  await page.clock.install();
  await open(page);
  await tab(page, "Cột mốc").click();
  const hiddenToggle = page.getByRole("button", { name: "Đã ẩn 1 cột mốc" });

  await command(page, FIRST_DRAFT, "Ẩn cột mốc");
  await expect(commands(page, FIRST_DRAFT)).toHaveCount(0);
  await expect(hiddenToggle).toBeFocused();
  await undo(page).click();
  await expect(row(page, FIRST_DRAFT)).toContainText("Đã ghim ở Thư viện");
  await expect(hiddenToggle).toHaveCount(0);
  await expect(commands(page, FIRST_DRAFT)).toBeFocused();

  await command(page, FIRST_DRAFT, "Ẩn cột mốc");
  await page.clock.runFor(LIFE + 1000);
  await expect(toast(page)).toHaveCount(0);
  await hiddenToggle.click();
  await button(page, "Hiện lại").click();
  await expect(hiddenToggle).toHaveCount(0);
  await expect(row(page, FIRST_DRAFT)).toContainText("Đã ghim ở Thư viện");
  await expect(commands(page, FIRST_DRAFT)).toBeFocused();
});

test("standalone drafts follow the scope table in every section", async ({
  page,
}) => {
  await open(page);
  const period = page.getByRole("radiogroup", { name: "Kỳ" });
  await chooseScope(page, "Bản thảo độc lập");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("Bản thảo · Một chiều ven sông");
  await expect(panel(page)).not.toContainText("Chưa đo");

  await tab(page, "Sản lượng").click();
  await expect(panel(page)).toContainText("150 tiếng");
  await expect(panel(page)).not.toContainText("chưa đo vì đã tắt ghi");
  await expect(period).toBeVisible();

  await tab(page, "Cột mốc").click();
  await expect(panel(page)).toContainText("Chưa có cột mốc trong phạm vi này.");
  await expect(period).toHaveCount(0);
  await tab(page, "Tiến độ").click();
  await expect(panel(page)).toContainText(
    "Bản thảo độc lập không có tiến độ Chương.",
  );
  await expect(period).toHaveCount(0);

  await chooseScope(page, "Tất cả");
  await tab(page, "Sản lượng").click();
  await expect(panel(page)).toContainText("1.802");
  await chooseScope(page, "Mùa gió chướng");
  await expect(panel(page)).toContainText("1.652");
});

test("progress counts chapters of the story or one volume", async ({
  page,
}) => {
  await open(page);
  await tab(page, "Tiến độ").click();
  await expect(rows(page)).toHaveText([
    /12\s+Chương Xong nháp/,
    /8\s+Chương Đã biên tập/,
    /2\s+Chương Sẵn sàng đăng/,
    /5\s+Chương Đã đăng/,
  ]);
  await expect(button(page, "Mở Chương 12")).toBeVisible();
  await chooseScope(page, "Quyển 2 · Gió chướng");
  await expect(rows(page).first()).toHaveText(/5\s+Chương Xong nháp/);
});

test("a session across midnight is one row with words on two days", async ({
  page,
}) => {
  await open(page);
  await page.getByRole("radio", { name: "10–16/11" }).check();
  await expect(rows(page)).toHaveCount(2);
  await expect(rows(page).first()).toContainText("14/11 · 23:48");
  await expect(rows(page).first()).toContainText("Không còn mốc để mở lại");
  await button(page, "Về Chương 9").click();
  // Quyển 2 không có phiên của Chương 9.
  await chooseScope(page, "Quyển 2 · Gió chướng");
  await expect(rows(page)).toHaveCount(1);
  await chooseScope(page, "Mùa gió chướng");
  await tab(page, "Sản lượng").click();
  const days = page.getByRole("list", { name: "Sản lượng theo ngày" });
  await expect(days.getByRole("listitem")).toHaveCount(7);
  await expect(days.getByRole("listitem").nth(4)).toHaveText(
    /14\/11\s+980 tiếng/,
  );
  await expect(days.getByRole("listitem").nth(5)).toHaveText(
    /15\/11\s+130 tiếng/,
  );
});

test("rows ask the app to open the recorded version or the chapter", async ({
  page,
}) => {
  await open(page);
  await button(page, "Chương 11 · Lá thư gấp tư").click();
  await page.getByRole("radio", { name: "10–16/11" }).check();
  await button(page, "Về Chương 9").click();
  const opened = await page.evaluate(async () => {
    const module = await import("/src/lib/features/journey/sample.ts");
    return module.sampleStore("normal").opened.map((link) => link.kind);
  });
  expect(opened).toEqual(["revision", "doc"]);
});

test.describe("situations", () => {
  test("first", async ({ page }) => {
    await open(page, "?state=first");
    await expect(panel(page)).toContainText("Chưa có phiên được ghi.");
    await expect(button(panel(page), "Quay lại vùng viết")).toBeVisible();
    await tab(page, "Cột mốc").click();
    await expect(button(page, "Tạo cột mốc…")).toBeEnabled();
  });

  test("loading", async ({ page }) => {
    await open(page, "?state=loading");
    await expect(panel(page).locator("[aria-busy=true]")).toContainText(
      "Đang tải…",
    );
    await expect(rows(page)).toHaveCount(0);
  });

  test("read only dims every write and keeps reading", async ({ page }) => {
    await open(page, "?state=read_only");
    await expect(panel(page)).toContainText("Kho đang mở chỉ đọc.");
    await expect(button(page, "Chương 12 · Cầu Bến Gió").first()).toBeEnabled();
    await tab(page, "Cột mốc").click();
    await expect(button(page, "Tạo cột mốc…")).toBeDisabled();
    await commands(page, FIRST_DRAFT).click();
    const items = page.getByRole("menuitem");
    await expect(items).toHaveCount(3);
    for (const item of await items.all())
      await expect(item).toHaveAttribute("aria-disabled", "true");
    // Menu toàn mục mờ không nhận focus; Esc lúc đó không được rời trang.
    await page.keyboard.press("Escape");
    await expect(frame(page)).toBeVisible();
    await expect(tab(page, "Cột mốc")).toBeVisible();
    await page.goto("/#/p/journey-goal-sample?goals=1&state=read_only");
    await button(page, "Mục tiêu viết…").click();
    await expect(button(dialog(page), "Lưu")).toBeDisabled();
    await expect(button(dialog(page), "Bỏ mục tiêu")).toBeDisabled();
  });

  for (const [state, text, action] of [
    ["busy", "Kho đang bận. Thử lại sau giây lát.", "Thử lại"],
    ["locked", "Kho đang bị một chương trình khác giữ.", "Mở lại"],
  ])
    test(state, async ({ page }) => {
      await open(page, `?state=${state}`);
      await expect(panel(page)).toContainText(text);
      await expect(rows(page)).toHaveCount(0);
      await panel(page).getByRole("button", { name: action }).click();
      await expect(rows(page)).toHaveCount(4);
    });

  test("off says where to turn it on and that history stays", async ({
    page,
  }) => {
    await open(page, "?state=off");
    await expect(panel(page)).toContainText(
      "Hành trình viết đang tắt ở Truyện này.",
    );
    await expect(panel(page)).toContainText(
      "Lịch sử vẫn đọc được ở Cài đặt › Dữ liệu › Ghi hoạt động.",
    );
    await expect(button(page, "Công cụ và kiểm tra")).toBeVisible();
  });

  test("no match can be reset", async ({ page }) => {
    await open(page, "?state=no_match");
    await expect(scopeBox(page)).toContainText("Bản thảo độc lập");
    await expect(panel(page)).toContainText(
      "Chưa có dữ liệu cho phạm vi và kỳ này.",
    );
    await button(page, "Đặt lại bộ lọc").click();
    await expect(rows(page)).toHaveCount(4);
    await expect(scopeBox(page)).toContainText("Mùa gió chướng");
  });
});

test("500 sessions load on scroll without losing the focused row", async ({
  page,
}) => {
  await open(page, "?state=many");
  await expect(panel(page)).toContainText("500 phiên");
  const loaded = await rows(page).count();
  expect(loaded).toBeLessThan(100);
  const link = rows(page).nth(10).getByRole("button");
  await link.focus();
  await link.evaluate((node) => (node.dataset.probe = "kept"));
  const end = panel(page).getByText(/^500 phiên/);
  // 500 phiên và một khoảng tắt ghi.
  await expect(async () => {
    await end.evaluate((node) => node.scrollIntoView());
    expect(await rows(page).count()).toBe(501);
  }).toPass({ intervals: [50] });
  await expect(page.locator("[data-probe=kept]")).toBeFocused();
  await expect(row(page, "Chưa có dữ liệu").first()).toBeVisible();
  // Cột số căn phải thẳng nhau ở mọi hàng.
  const edges = await rows(page).evaluateAll((nodes) => {
    // Đo mép chữ, không đo mép ô.
    const right = (node) => {
      const range = document.createRange();
      range.selectNodeContents(node);
      return Math.round(range.getBoundingClientRect().right);
    };
    return [...new Set(nodes.map((node) => right(node.lastElementChild)))];
  });
  expect(edges).toHaveLength(1);
});

test.describe("layout", () => {
  for (const width of [1440, 1100])
    test(
      `no sideways scroll or tiny target at ${width} px`,
      { tag: width === 1100 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await open(page);
        await page.getByRole("radio", { name: "10–16/11" }).check();
        const check = async () => {
          const result = await page.evaluate(() => {
            const root = document.querySelector("[data-scroll-pane]");
            const small = [
              ...document.querySelectorAll(
                "[data-feature-frame] :is(button, label:has(input), input[type=text]), dialog[open] :is(button, input)",
              ),
            ]
              .filter((node) => node.getClientRects().length > 0)
              .map((node) => ({
                text: node.textContent.trim() || node.ariaLabel,
                box: node.getBoundingClientRect(),
              }))
              .filter(({ box }) => box.width < 24 || box.height < 24)
              .map(({ text }) => text);
            return { extra: root.scrollWidth - root.clientWidth, small };
          });
          expect(result).toEqual({ extra: 0, small: [] });
        };
        for (const name of ["Phiên", "Cột mốc", "Tiến độ", "Sản lượng"]) {
          await tab(page, name).click();
          if (name === "Cột mốc") await button(page, "Tạo cột mốc…").click();
          await check();
        }
        await page.goto("/#/p/journey-goal-sample?goals=1");
        await button(page, "Mục tiêu viết…").click();
        await check();
      },
    );
});

test("Escape closes the layer first, then leaves the page", async ({
  page,
}) => {
  await page.goto("/#/p");
  await open(page);
  await tab(page, "Cột mốc").click();
  await commands(page, FIRST_DRAFT).click();
  await expect(page.getByRole("menuitem").first()).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(commands(page, FIRST_DRAFT)).toBeFocused();
  await command(page, FIRST_DRAFT, "Đổi tên…");
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(commands(page, FIRST_DRAFT)).toBeFocused();
  await expect(frame(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(frame(page)).toHaveCount(0);
});

test("Enter and Escape belong to the input method while composing", async ({
  page,
}) => {
  await open(page);
  await tab(page, "Cột mốc").click();
  await button(page, "Tạo cột mốc…").click();
  await nameField(page).fill("Xong");
  await pressComposing(nameField(page), "Enter");
  await pressComposing(nameField(page), "Escape");
  await expect(nameField(page)).toHaveValue("Xong");
  await expect(toast(page)).toHaveCount(0);
  await nameField(page).press("Enter");
  await expect(row(page, "Xong").first()).toContainText("23/11");

  await page.goto("/#/p/journey-goal-sample?goals=1");
  await button(page, "Mục tiêu viết…").click();
  const field = dialog(page).getByLabel("Số tiếng mỗi ngày");
  await field.fill("900");
  await pressComposing(field, "Enter");
  await expect(dialog(page)).toBeVisible();
  await field.press("Enter");
  await expect(toast(page)).toContainText("Đã hẹn 900 tiếng");
});

test.describe("goal dialog", () => {
  const opener = (page) => button(page, "Mục tiêu viết…");
  const field = (page) => dialog(page).getByLabel("Số tiếng mỗi ngày");
  const openGoals = async (page, count) => {
    await page.goto(`/#/p/journey-goal-sample?goals=${count}`);
    await opener(page).click();
    await expect(dialog(page)).toBeVisible();
  };

  test("with no daily goal it creates one", async ({ page }) => {
    await openGoals(page, 0);
    await expect(button(dialog(page), "Bỏ mục tiêu")).toHaveCount(0);
    await field(page).fill("1.000");
    await button(dialog(page), "Lưu").click();
    await expect(toast(page)).toContainText(
      "Đã đặt mục tiêu 1.000 tiếng mỗi ngày.",
    );
    await expect(opener(page)).toBeFocused();
    await expect(frame(page)).toContainText("1.000 tiếng");
    await undo(page).click();
    await expect(frame(page)).toContainText("chưa có mục tiêu ngày");
  });

  test("with one it schedules the change for tomorrow", async ({ page }) => {
    await openGoals(page, 1);
    await expect(field(page)).toHaveValue("800");
    await field(page).fill("1.000");
    await button(dialog(page), "Lưu").click();
    await expect(toast(page)).toContainText(
      "Đã hẹn 1.000 tiếng mỗi ngày từ 24/11.",
    );
    await opener(page).click();
    await expect(field(page)).toHaveValue("1.000");
    await expect(dialog(page)).toContainText(
      "Hôm nay vẫn 800. Đã hẹn 1.000 từ 24/11.",
    );
    await field(page).fill("1200");
    await button(dialog(page), "Lưu").click();
    await opener(page).click();
    await expect(dialog(page)).toContainText("Đã hẹn 1.200 từ 24/11.");

    await button(dialog(page), "Bỏ mục tiêu").click();
    await expect(frame(page)).toContainText("chưa có mục tiêu ngày");
    await undo(page).click();
    await opener(page).click();
    await expect(field(page)).toHaveValue("1.200");
  });

  test("with two it only leads to the list", async ({ page }) => {
    await openGoals(page, 2);
    await expect(field(page)).toHaveCount(0);
    await button(dialog(page), "Mở Hành trình viết › Mục tiêu").click();
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toBeVisible();
  });

  test("a wrong number is reported at the field and not saved", async ({
    page,
  }) => {
    await openGoals(page, 1);
    for (const text of ["0", "−5", "-5", "12a", "1,5", "1.00", "1 000", ""]) {
      await field(page).fill(text);
      await expect(dialog(page)).not.toContainText("Nhập số tiếng lớn hơn 0.");
      await button(dialog(page), "Lưu").click();
      await expect(dialog(page)).toContainText("Nhập số tiếng lớn hơn 0.");
      await expect(field(page)).toHaveAttribute("aria-invalid", "true");
      await expect(field(page)).toBeFocused();
    }
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toHaveCount(0);
    await expect(opener(page)).toBeFocused();
    await expect(frame(page)).toContainText("800 tiếng");
    await expect(toast(page)).toHaveCount(0);
  });
});

test("P-E56 case 7 resetting the filter by keyboard focuses the title", async ({
  page,
}) => {
  await open(page, "?state=no_match");
  await button(page, "Đặt lại bộ lọc").focus();
  await page.keyboard.press("Enter");
  await expect(rows(page)).toHaveCount(4);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
});

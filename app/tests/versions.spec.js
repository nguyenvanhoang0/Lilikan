// nhóm: versions
import { expect, test } from "@playwright/test";

// Cột Phiên bản, trang so sánh và đặt bản chính (phiếu P-B82), trên màn mẫu `#/p/versions-sample`.

const PAGE = "/#/p/versions-sample";
const BRIDGE_V1 = "00000000-0000-0000-0000-000000000015";
const row = (scope, name) =>
  scope.locator("[data-version]").filter({
    has: scope.page().locator("b", { hasText: new RegExp(`^${name}( ·|$)`) }),
  });
const column = (page) => page.locator("[data-feature-frame]");
const button = (scope, name) => scope.getByRole("button", { name });
const dialog = (page, name) => page.getByRole("dialog", { name });
const pane = (page, index) => page.locator("[data-pane-text]").nth(index);
const here = (page, index) =>
  pane(page, index).locator("[aria-current='true']");
const toast = (page) => page.locator("[data-toast]");
const box = async (locator) => {
  const result = await locator.boundingBox();
  expect(result).not.toBeNull();
  return result;
};

// Đổi địa chỉ mà không tải lại trang, nên phiên bản vừa tạo còn nguyên.
const go = (page, hash) =>
  page.evaluate((next) => {
    location.hash = next;
  }, hash);

const createVersion = async (page, name = "") => {
  await button(column(page), "Tạo phiên bản…").click();
  const box = dialog(page, "Tạo phiên bản");
  await box
    .getByRole("textbox", { name: /^Tên cho v\d+ \(bản sẽ viết\)$/ })
    .fill(name);
  await button(box, "Tạo phiên bản").click();
  await expect(box).toHaveCount(0);
};

const setMain = async (page, name) => {
  await button(row(column(page), name), "Đặt làm bản chính…").click();
  await button(
    dialog(page, `Đặt ${name} làm bản chính`),
    "Đặt làm bản chính",
  ).click();
  // Đang viết bản khác thì câu báo nói cả hai bản (P-F46).
  await expect(toast(page)).toContainText(
    new RegExp(`Đã đặt ${name} làm bản chính\\.|Bản chính là ${name}\\.`),
  );
};

const position = (page) => page.locator("output");
const next = (page) => button(page, "Chỗ kế tiếp →");
const previous = (page) => button(page, "← Chỗ trước");

test("the goal: create, write, walk the differences, set as main, undo", async ({
  page,
}) => {
  await page.goto(PAGE);
  const list = column(page);
  await expect(
    row(list, "v1").getByText("Bản chính", { exact: true }),
  ).toBeVisible();
  await createVersion(page, "Viết lại cảnh cầu");
  const second = row(list, "v2");
  await expect(second).toContainText("v2 · Viết lại cảnh cầu");
  await expect(second).toContainText("Đang viết");
  await expect(row(list, "v1")).not.toContainText("Đang viết");
  await expect(
    row(list, "v1").getByText("Bản chính", { exact: true }),
  ).toBeVisible();

  await go(page, "#/p/versions-sample?case=written");
  await button(row(list, "v1"), "So sánh").click();
  await expect(position(page)).toHaveText("1 / 6");
  await expect(previous(page)).toBeDisabled();
  await expect(here(page, 0)).toHaveCount(0);
  await expect(here(page, 1)).toContainText("Thêm");
  await expect(here(page, 1)).toContainText("Gió chướng về từ nửa đêm");
  const labels = [];
  for (let step = 2; step <= 6; step += 1) {
    await page.keyboard.press("ArrowRight");
    await expect(position(page)).toHaveText(`${step} / 6`);
    labels.push(await here(page, 0).locator(".kind").allInnerTexts());
  }
  expect(
    labels.map((kinds) =>
      kinds.map((text) => text.split(" ").slice(1).join(" ")),
    ),
  ).toEqual([["Dời", "Sửa"], ["Sửa"], ["Dời"], ["Đổi định dạng"], ["Bớt"]]);
  await expect(next(page)).toBeDisabled();
  await page.keyboard.press("ArrowRight");
  await expect(position(page)).toHaveText("6 / 6");
  await page.keyboard.press("ArrowLeft");
  await expect(position(page)).toHaveText("5 / 6");

  await button(page, "Đóng so sánh").click();
  await expect(button(row(list, "v1"), "So sánh")).toBeFocused();
  await button(row(list, "v2"), "Đặt làm bản chính…").click();
  const preview = dialog(page, "Đặt v2 làm bản chính");
  await expect(preview.locator("dt")).toHaveText(["Đổi", "Giữ", "Dò lại"]);
  await expect(preview).toContainText("3 ghi chú và 1 cảnh");
  await button(preview, "Đặt làm bản chính").click();
  await expect(toast(page)).toContainText("Đã đặt v2 làm bản chính.");
  await expect(row(list, "v2")).toContainText("Bản chính");
  await expect(row(list, "v1")).not.toContainText("Bản chính");
  await expect(button(row(list, "v2"), "Đặt làm bản chính…")).toHaveCount(0);

  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Bản chính đã về v1.");
  await expect(row(list, "v1")).toContainText("Bản chính");
  await expect(row(list, "v1")).not.toContainText("(tự động)");
  await expect(row(list, "v2")).toContainText("Đang viết");
  await expect(row(list, "v1")).not.toContainText("Đang viết");
});

test("undo returns to automatic: v1 without new text, v2 once v2 has some", async ({
  page,
}) => {
  await page.goto(`${PAGE}?state=first`);
  const list = column(page);
  await createVersion(page);
  await expect(row(list, "v1")).toContainText("Bản chính (tự động)");
  await setMain(page, "v2");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("đã về v1.");
  await expect(row(list, "v1")).toContainText("Bản chính (tự động)");
  await expect(row(list, "v2")).toContainText("Đang viết");

  await createVersion(page);
  await go(page, "#/p/versions-sample?state=first&case=written");
  await expect(row(list, "v3")).toContainText("Bản chính (tự động)");
  await setMain(page, "v3");
  await expect(row(list, "v3")).not.toContainText("(tự động)");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(
    "Bản chính theo bản viết gần nhất: v3.",
  );
  await expect(row(list, "v3")).toContainText("Bản chính (tự động)");
});

test("undo goes back to the version that was main when setting", async ({
  page,
}) => {
  await page.goto(PAGE);
  await createVersion(page);
  await createVersion(page);
  await setMain(page, "v2");
  await setMain(page, "v3");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("đã về v2.");
  await expect(row(column(page), "v2")).toContainText("Bản chính");
});

test("an automatic main version can be pinned and stays pinnable no more", async ({
  page,
}) => {
  await page.goto(`${PAGE}?state=first`);
  await setMain(page, "v1");
  const only = row(column(page), "v1");
  await expect(only).not.toContainText("(tự động)");
  await expect(button(only, "Đặt làm bản chính…")).toHaveCount(0);
});

test("the lower number is always on the left", async ({ page }) => {
  await page.goto(PAGE);
  await createVersion(page);
  await createVersion(page);
  await go(page, "#/p/versions-sample?case=written");
  await button(row(column(page), "v2"), "Viết bản này").click();
  const headings = page.locator("[data-feature-frame] h2");

  await button(row(column(page), "v3"), "So sánh").click();
  await expect(headings).toHaveText(["v2", "v3"]);
  await expect(here(page, 1)).toContainText("Thêm");
  await expect(here(page, 0)).toHaveCount(0);
  await button(page, "Đóng so sánh").click();
  await expect(button(row(column(page), "v3"), "So sánh")).toBeFocused();

  await button(row(column(page), "v1"), "So sánh").click();
  await expect(headings).toHaveText(["v1", "v2"]);
  await expect(page.getByText("Hai bản giống nhau")).toBeVisible();
  await expect(next(page)).toHaveCount(0);
  await expect(previous(page)).toHaveCount(0);
});

test("compare from the row of the version being written is off", async ({
  page,
}) => {
  await page.goto(PAGE);
  const only = row(column(page), "v1");
  await expect(button(only, "So sánh")).toBeDisabled();
  await expect(only.locator("b")).toHaveText("v1");
});

const openWritten = async (page) => {
  await page.goto(PAGE);
  await createVersion(page);
  await go(page, "#/p/versions-sample?case=written");
  await button(row(column(page), "v1"), "So sánh").click();
  await expect(position(page)).toHaveText("1 / 6");
  await page.evaluate(() => document.fonts.ready);
};

for (const width of [1440, 1100]) {
  test(
    `the two panes are equal, scroll to the same paragraph and fit at ${width}px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 600 });
      await openWritten(page);
      const left = await box(pane(page, 0));
      const right = await box(pane(page, 1));
      expect(Math.abs(left.width - right.width)).toBeLessThan(1);
      expect(left.y).toBe(right.y);
      const overflow = () =>
        page.evaluate(() => {
          const { scrollWidth, clientWidth, scrollHeight, clientHeight } =
            document.querySelector("[data-scroll-pane]");
          return [scrollWidth - clientWidth, scrollHeight - clientHeight];
        });
      expect(await overflow()).toEqual([0, 0]);

      // Chỗ 4: đoạn dời, có ở cả hai khung, giữa bản văn nên cả hai cùng cuộn được tới.
      for (let step = 1; step < 4; step += 1) await next(page).click();
      await expect(here(page, 0)).toContainText("Gió lặng đi một chút");
      await expect(here(page, 1)).toContainText("Gió lặng đi một chút");
      const tops = await Promise.all(
        [0, 1].map(async (index) => (await box(here(page, index))).y),
      );
      expect(Math.abs(tops[0] - tops[1])).toBeLessThan(2);
      expect(tops[0]).toBeGreaterThanOrEqual(left.y);
      expect(tops[0]).toBeLessThan(left.y + left.height);
    },
  );
}

test("a pane without the paragraph does not jump to the top", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 600 });
  await openWritten(page);
  const scroll = (index) =>
    pane(page, index).evaluate((element) => element.scrollTop);
  await pane(page, 0).evaluate((element) => {
    element.scrollTop = 200;
  });
  await next(page).click();
  await previous(page).click();
  // Chỗ đầu là đoạn thêm ở đầu bản sau: khung trái không có đoạn nào đứng trước nên đứng yên ở chỗ 2.
  const stayed = await scroll(0);
  expect(stayed).toBeGreaterThan(0);
  for (let step = 1; step < 6; step += 1) await next(page).click();
  await expect(here(page, 0)).toContainText("Bớt");
  await expect(here(page, 1)).toHaveCount(0);
  expect(await scroll(1)).toBeGreaterThan(0);
  const nearest = await box(pane(page, 1).locator("[data-position]").last());
  const frame = await box(pane(page, 1));
  expect(nearest.y).toBeLessThan(frame.y + frame.height);
});

test("each step scrolls again, also when two places share a paragraph", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 600 });
  await page.goto(PAGE);
  // Hai đoạn thêm liền nhau ở cuối bản sau: ở khung trái, cả hai chỗ cùng trỏ về đoạn khớp cuối cùng.
  await page.evaluate(async () => {
    const { WRITTEN_CONTENT } =
      await import("/src/lib/features/versions/sample.ts");
    for (const id of ["end-1", "end-2"])
      WRITTEN_CONTENT.content.push({
        type: "paragraph",
        attrs: { id },
        content: [{ type: "text", text: id }],
      });
  });
  await createVersion(page);
  await go(page, "#/p/versions-sample?case=written");
  await button(row(column(page), "v1"), "So sánh").click();
  for (let step = 1; step < 7; step += 1) await next(page).click();
  await expect(position(page)).toHaveText("7 / 8");
  const scroll = () => pane(page, 0).evaluate((element) => element.scrollTop);
  await expect.poll(scroll).toBeGreaterThan(0);
  const first = await scroll();
  await pane(page, 0).evaluate((element) => {
    element.scrollTop = 0;
  });
  await next(page).click();
  await expect(position(page)).toHaveText("8 / 8");
  await expect.poll(scroll).toBe(first);
});

test("the step buttons hand focus over at both ends", async ({ page }) => {
  await openWritten(page);
  await next(page).focus();
  for (let step = 2; step <= 6; step += 1) {
    await page.keyboard.press("Enter");
    await expect(position(page)).toHaveText(`${step} / 6`);
  }
  await expect(previous(page)).toBeFocused();
});

test("a version that is gone is reported on its own row", async ({ page }) => {
  await page.goto(`${PAGE}?case=missing`);
  const list = column(page);
  await expect(list.getByText("Không còn mốc này.")).toHaveCount(0);
  await button(row(list, "v2"), "So sánh").click();
  await expect(row(list, "v2")).toContainText("Không còn mốc này.");
  await expect(row(list, "v2").locator("[data-gone]")).toBeFocused();
  await expect(list.getByText("Không còn mốc này.")).toHaveCount(1);
  await expect(button(row(list, "v2"), "Mở ở khung Phụ")).toBeDisabled();
  await button(row(list, "v1"), "So sánh").click();
  await expect(page.getByText("Hai bản giống nhau")).toBeVisible();
});

test("setting a version that is gone as main changes nothing", async ({
  page,
}) => {
  await page.goto(`${PAGE}?case=missing`);
  const list = column(page);
  await button(row(list, "v2"), "Đặt làm bản chính…").click();
  await button(page.getByRole("dialog"), "Đặt làm bản chính").click();
  await expect(row(list, "v2").locator("[data-gone]")).toBeFocused();
  await expect(row(list, "v1")).toContainText("Bản chính");
  await expect(row(list, "v3")).toContainText("Đang viết");
  await expect(toast(page)).toHaveCount(0);
});

test("an unknown version in the address is reported and can be closed", async ({
  page,
}) => {
  await page.goto("/#/p/version-compare-sample?before=none&after=none");
  await expect(page.getByText("Không còn mốc này.")).toBeVisible();
  await button(page, "Đóng so sánh").click();
  await expect(page).toHaveURL(/#\/library$/);
});

test("one version opens in a read-only pane and closing returns to its row", async ({
  page,
}) => {
  await page.goto(PAGE);
  await createVersion(page);
  await button(row(column(page), "v1"), "Mở ở khung Phụ").click();
  await expect(page).toHaveURL(new RegExp(`version=${BRIDGE_V1}`));
  await expect(page.locator("[data-pane-text]")).toHaveCount(1);
  await expect(page.getByText("Khung Phụ · v1")).toBeVisible();
  await expect(page.getByText("Chỉ đọc", { exact: true }).last()).toBeVisible();
  await button(page, "Đóng khung Phụ").click();
  await expect(button(row(column(page), "v1"), "Mở ở khung Phụ")).toBeFocused();
});

test("leaving the comparison for another page does not pull focus later", async ({
  page,
}) => {
  await openWritten(page);
  await go(page, "#/library");
  await expect(position(page)).toHaveCount(0);
  await go(page, "#/p/versions-sample");
  await expect(row(column(page), "v2")).toBeVisible();
  await expect(button(row(column(page), "v1"), "So sánh")).not.toBeFocused();
});

test("each situation says its own sentence", async ({ page }) => {
  await page.goto(`${PAGE}?state=first`);
  await expect(column(page)).toContainText(
    "Tạo phiên bản mới để giữ nguyên bản này rồi viết tiếp ở bản chép.",
  );
  // Kho chỉ đọc thì không lưu được, nên không khuyên lưu.
  await page.goto("about:blank");
  await page.goto(`${PAGE}?state=read_only`);
  await expect(column(page)).toContainText("Chưa có mốc để so sánh.");
  await expect(column(page)).not.toContainText("Lưu một phiên bản");
  await go(page, "#/p/versions-sample?state=loading");
  await expect(column(page).getByRole("status")).toContainText("Đang tải");
  await expect(column(page).locator("[data-version]")).toHaveCount(0);
  await go(page, "#/p/versions-sample?state=many");
  await expect(column(page).locator("[data-version]")).toHaveCount(60);
  await expect(column(page).locator("[data-version] b").first()).toHaveText(
    "v60",
  );
});

for (const [state, sentence] of [
  ["read_only", /chỉ/i],
  ["busy", /bận/i],
]) {
  test(`writing is off but reading works when ${state}`, async ({ page }) => {
    await page.goto(PAGE);
    await createVersion(page);
    await setMain(page, "v2");
    await expect(button(toast(page), "Hoàn tác")).toBeVisible();
    await go(page, `#/p/versions-sample?state=${state}`);
    const list = column(page);
    await expect(list.getByRole("status").first()).toContainText(sentence);
    await expect(toast(page)).toHaveCount(0);
    await expect(button(list, "Tạo phiên bản…")).toBeDisabled();
    await expect(button(row(list, "v1"), "Đặt làm bản chính…")).toBeDisabled();
    await button(row(list, "v1"), "So sánh").click();
    await expect(page.getByText("Hai bản giống nhau")).toBeVisible();
  });
}

for (const state of ["read_only", "busy"]) {
  test(`a dialog left open does not write once ${state}`, async ({ page }) => {
    await page.goto(PAGE);
    const list = column(page);
    await createVersion(page);
    await button(list, "Tạo phiên bản…").click();
    const create = dialog(page, "Tạo phiên bản");
    const field = create.getByRole("textbox", {
      name: /^Tên cho v\d+ \(bản sẽ viết\)$/,
    });
    // Màn mẫu đổi trạng thái bằng địa chỉ, mà rời địa chỉ khi còn chữ ghi được thì app hỏi (P-F25): đổi trước, gõ sau.
    await go(page, `#/p/versions-sample?state=${state}`);
    await expect(button(create, "Tạo phiên bản")).toBeDisabled();
    await field.fill("Viết lại");
    await field.press("Enter");
    // Hộp còn mở và giữ tên đã gõ: kho ghi lại được thì lưu tiếp.
    await expect(field).toHaveValue("Viết lại");
    await expect(list.locator("[data-version]")).toHaveCount(2);
    await go(page, "#/p/versions-sample");
    await field.press("Enter");
    await expect(row(list, "v3")).toContainText("Viết lại");

    await button(row(list, "v2"), "Đặt làm bản chính…").click();
    const set = dialog(page, "Đặt v2 làm bản chính");
    await go(page, `#/p/versions-sample?state=${state}`);
    await expect(button(set, "Đặt làm bản chính")).toBeDisabled();
    await page.keyboard.press("Escape");
    await expect(set).toHaveCount(0);
    await expect(row(list, "v1")).toContainText("Bản chính");
  });
}

test("Escape closes both dialogs and returns focus to the button", async ({
  page,
}) => {
  await page.goto(PAGE);
  const create = button(column(page), "Tạo phiên bản…");
  await create.click();
  await expect(
    page.getByRole("textbox", { name: /^Tên cho v\d+ \(bản sẽ viết\)$/ }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(create).toBeFocused();
  await createVersion(page);
  const set = button(row(column(page), "v2"), "Đặt làm bản chính…");
  await set.click();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(set).toBeFocused();
});

test("after setting, focus stays on the row, and comes back there after undo", async ({
  page,
}) => {
  await page.goto(PAGE);
  await createVersion(page);
  await setMain(page, "v2");
  await expect(row(column(page), "v2")).toBeFocused();
  await button(toast(page), "Hoàn tác").focus();
  await page.keyboard.press("Enter");
  await expect(toast(page)).toContainText("đã về v1.");
  await expect(row(column(page), "v2")).toBeFocused();
});

test("Enter while composing Telex does not submit, a plain Enter does", async ({
  page,
}) => {
  await page.goto(PAGE);
  await button(column(page), "Tạo phiên bản…").click();
  const field = page.getByRole("textbox", {
    name: /^Tên cho v\d+ \(bản sẽ viết\)$/,
  });
  await field.fill("Viết lại");
  await field.dispatchEvent("keydown", {
    key: "Enter",
    isComposing: true,
    bubbles: true,
  });
  await expect(field).toBeVisible();
  await field.press("Enter");
  await expect(row(column(page), "v2")).toContainText("Viết lại");
});

test("the arrow keys are left alone while composing", async ({ page }) => {
  await openWritten(page);
  await page.locator("section.compare").dispatchEvent("keydown", {
    key: "ArrowRight",
    isComposing: true,
    bubbles: true,
  });
  await expect(position(page)).toHaveText("1 / 6");
});

const openRail = async (page) => {
  await page.goto("/#/p/tool-rail");
  await page
    .getByRole("navigation", { name: "Công cụ viết" })
    .getByRole("button", { name: "Phiên bản", exact: true })
    .click();
  return page.getByRole("region", { name: "Phiên bản", exact: true });
};

test("the column fits at 240px without cutting a button", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  const panel = await openRail(page);
  await button(panel, "Tạo phiên bản…").click();
  await page
    .getByRole("textbox", { name: /^Tên cho v\d+ \(bản sẽ viết\)$/ })
    .press("Enter");
  const grip = page.getByRole("separator");
  // Hộp trả focus trong sự kiện `close`, có thể tới sau `grip.focus()`: mỗi phím nhắm lại vào tay kéo. Bốn phím là đủ.
  for (let step = 0; step < 6; step += 1) await grip.press("ArrowRight");
  await expect.poll(async () => (await box(panel)).width).toBe(240);
  const problems = await panel.evaluate((element) => {
    const edge = element.getBoundingClientRect();
    return [...element.querySelectorAll("[data-tool-body] button")]
      .filter((item) => item.getClientRects().length > 0)
      .flatMap((item) => {
        const { left, right, width, height } = item.getBoundingClientRect();
        // Nút ⋯ không có nhãn riêng.
        const label = item.querySelector(".label") ?? item;
        const bad =
          left < edge.left ||
          right > edge.right ||
          width < 24 ||
          height < 24 ||
          label.scrollWidth > label.clientWidth;
        return bad ? [item.textContent] : [];
      });
  });
  expect(problems).toEqual([]);
  expect(
    await panel
      .locator("[data-tool-body]")
      .evaluate((element) => element.scrollWidth - element.clientWidth),
  ).toBe(0);
});

test("a version created in the large window is in the column too", async ({
  page,
}) => {
  const panel = await openRail(page);
  await button(panel, /^Lệnh của bảng/).click();
  await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
  const big = dialog(page, "Phiên bản");
  await button(big, "Tạo phiên bản…").click();
  const field = page.getByRole("textbox", {
    name: /^Tên cho v\d+ \(bản sẽ viết\)$/,
  });
  await field.fill("Từ cửa sổ lớn");
  await field.press("Enter");
  await expect(big).toContainText("Từ cửa sổ lớn");
  await button(big, "Về bảng bên cạnh").click();
  await expect(panel).toContainText("Từ cửa sổ lớn");
});

test("the close buttons are flat and read-only text is off the paper", async ({
  page,
}) => {
  await openWritten(page);
  const style = (locator, name) =>
    locator.evaluate(
      (element, property) => getComputedStyle(element)[property],
      name,
    );
  const clear = "rgba(0, 0, 0, 0)";
  const closing = button(page, "Đóng so sánh");
  expect(await style(closing, "borderTopColor")).toBe(clear);
  expect(await style(closing, "backgroundColor")).toBe(clear);
  await closing.hover();
  expect(await style(closing, "backgroundColor")).not.toBe(clear);
  expect(await style(next(page), "borderTopColor")).not.toBe(clear);
  const paper = await style(
    page.getByRole("region", { name: "So sánh", exact: true }),
    "backgroundColor",
  );
  for (const index of [0, 1])
    expect(await style(pane(page, index), "backgroundColor")).not.toBe(paper);

  await closing.click();
  await button(row(column(page), "v1"), "Mở ở khung Phụ").click();
  const single = button(page, "Đóng khung Phụ");
  await page.mouse.move(0, 0);
  expect(await style(single, "borderTopColor")).toBe(clear);
  expect(await style(single, "backgroundColor")).toBe(clear);
});

test("no target is under 24px on both screens", async ({ page }) => {
  await openWritten(page);
  const small = () =>
    page.locator("[data-feature-frame]").evaluate(
      (element) =>
        [...element.querySelectorAll("button, a, input")]
          .filter((item) => item.getClientRects().length > 0)
          .map((item) => item.getBoundingClientRect())
          .filter(({ width, height }) => width < 24 || height < 24).length,
    );
  expect(await small()).toBe(0);
  await button(page, "Đóng so sánh").click();
  await expect(row(column(page), "v1")).toBeVisible();
  expect(await small()).toBe(0);
});

// HD-415 (phiếu P-F42): Tương phản cao tô viền trong suốt thành vạch, đoạn nào cũng trông như đã sửa.
test("in high contrast only changed paragraphs have a bar, at the same indent", async ({
  page,
}) => {
  await openWritten(page);
  const blocks = pane(page, 0).locator(".block");
  // Ở chủ đề thường, vạch của đoạn không đổi trong suốt.
  const changed = await blocks.evaluateAll((items) =>
    items.map(
      (item) =>
        getComputedStyle(item).borderInlineStartColor !== "rgba(0, 0, 0, 0)",
    ),
  );
  expect(new Set(changed).size).toBe(2);
  await page.emulateMedia({ forcedColors: "active" });
  const bars = await blocks.evaluateAll((items) =>
    items.map((item) => {
      const style = getComputedStyle(item);
      const bar = parseFloat(style.borderInlineStartWidth);
      const { left } = item.getBoundingClientRect();
      return { bar, text: left + bar + parseFloat(style.paddingInlineStart) };
    }),
  );
  expect(bars.map(({ bar }) => bar > 0)).toEqual(changed);
  expect(new Set(bars.map(({ text }) => text)).size).toBe(1);
});

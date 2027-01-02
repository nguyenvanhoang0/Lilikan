// nhóm: facts-timeline
import { expect, test } from "@playwright/test";
import { pageTop } from "./support/page-scroll.js";

// Bảng ca của phiếu P-F68: khung Tại mốc cạnh lưới, kéo lưới, phạm vi Quyển, ô nhảy Chương, Enter và focus.

const SAU = "00000000-0000-0000-0000-000000000022";
const LAMP = "6555a091-c9f6-5541-bbf7-19b165bbb147";
const MANY = "state=many";
const FIRST_ROW = "sample-profile-1/nghe";

const screen = (page) => page.locator("[data-facts-timeline]");
const grid = (page) => page.getByRole("grid", { name: "Hồ sơ theo Chương" });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const cell = (page, key, chapter) =>
  page.locator(`[data-line="${key}"] [data-cell="${chapter}"]`);
const bands = (page, key) =>
  page.locator(`[data-line="${key}"]`).locator("[data-band]");
const head = (page, chapter) => page.locator(`[data-chapter="${chapter}"]`);
const panel = (page) => page.locator("[data-at-panel]");
const field = (page, code) => panel(page).locator(`[data-field="${code}"]`);
const dialog = (page) => page.getByRole("dialog", { name: /^(Ghi|Sửa)/ });
const toast = (page) => page.locator("[data-toast]");
const valueField = (page) =>
  dialog(page).getByRole("textbox", { name: "Giá trị" });
const scope = (page) => page.getByRole("combobox", { name: "Phạm vi" });
const notice = (page) => page.locator("[data-scope-notice]");
const jumpField = (page) => page.getByLabel("Tới Chương");
const scrolled = (page) =>
  grid(page).evaluate((node) => [node.scrollLeft, node.scrollTop]);

async function open(page, query = "", width = 1440) {
  await page.setViewportSize({ width, height: 900 });
  await page.goto(`/#/p/facts-timeline${query && `?${query}`}`);
  await expect(screen(page)).toBeVisible();
}

async function openPanel(page) {
  await button(screen(page), "Xem tại mốc").click();
  await expect(panel(page)).toBeVisible();
}

async function pickScope(page, name) {
  await scope(page).click();
  await page.getByRole("option", { name, exact: true }).click();
}

async function jumpTo(page, text) {
  await jumpField(page).fill(text);
  await jumpField(page).press("Enter");
}

async function drag(page, from, dx, dy) {
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x + dx / 2, from.y + dy / 2);
  await page.mouse.move(from.x + dx, from.y + dy);
  await page.mouse.up();
}

const center = (box) => ({
  x: box.x + box.width / 2,
  y: box.y + box.height / 2,
});

// Ô nằm trọn trong phần thấy được: sau cột tên, dưới hàng đầu, không bị khung Tại mốc che.
async function expectClear(page, target) {
  await expect
    .poll(async () => {
      const [box, frame, side] = await Promise.all([
        target.boundingBox(),
        grid(page).boundingBox(),
        (await panel(page).count()) ? panel(page).boundingBox() : null,
      ]);
      const right = side
        ? Math.min(frame.x + frame.width, side.x)
        : frame.x + frame.width;
      return {
        left: box.x >= frame.x + 224,
        right: box.x + box.width <= right + 1,
        inWindow: box.y >= 0 && box.y + box.height <= 900,
      };
    })
    .toEqual({ left: true, right: true, inWindow: true });
}

test("case 1: the panel stands beside the grid and the page stays still", async ({
  page,
}) => {
  await open(page, MANY);
  await openPanel(page);
  const [side, frame] = await Promise.all([
    panel(page).boundingBox(),
    grid(page).boundingBox(),
  ]);
  expect(side.width).toBe(370);
  expect(side.x).toBeGreaterThanOrEqual(frame.x + frame.width);
  expect(Math.abs(side.y - frame.y)).toBeLessThanOrEqual(1);
  expect(frame.width).toBeGreaterThanOrEqual(700);
  expect(side.y + side.height).toBeLessThanOrEqual(900);
  await expect(panel(page)).toHaveCSS("overflow-y", "auto");
  expect(await pageTop(page)).toBe(0);
  await expect(head(page, 0)).toBeInViewport({ ratio: 1 });
});

test("case 2: a narrow window puts the panel over the grid, never over the chosen cell", async ({
  page,
}) => {
  await open(page, MANY, 1100);
  await jumpTo(page, "300");
  await openPanel(page);
  const [side, frame] = await Promise.all([
    panel(page).boundingBox(),
    grid(page).boundingBox(),
  ]);
  expect(side.width).toBe(370);
  expect(
    Math.abs(side.x + side.width - frame.x - frame.width),
  ).toBeLessThanOrEqual(1);
  await expectClear(page, cell(page, "sample-profile-1/nghe", 299));
  await expectClear(page, head(page, 299));
  await cell(page, FIRST_ROW, 298).click();
  await expectClear(page, cell(page, FIRST_ROW, 298));
  await button(panel(page), "Đóng").click();
  await expect(panel(page)).toBeHidden();
  await expect(cell(page, FIRST_ROW, 298)).toBeFocused();
});

for (const width of [1100, 1440])
  test(
    `case 3: stepping between changes keeps the column and the cell in sight at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await open(page, MANY, width);
      await cell(page, FIRST_ROW, 0).click();
      await openPanel(page);
      // Đoạn đầu của hồ sơ này dài 17 Chương.
      for (const chapter of [17, 34, 51]) {
        await button(panel(page), "Biến chuyển sau ›").click();
        await expect(cell(page, FIRST_ROW, chapter)).toHaveAttribute(
          "aria-selected",
          "true",
        );
        await expectClear(page, cell(page, FIRST_ROW, chapter));
        await expectClear(page, head(page, chapter));
      }
      await button(panel(page), "‹ Biến chuyển trước").click();
      await expectClear(page, cell(page, FIRST_ROW, 34));
      await expectClear(page, head(page, 34));
      expect(await pageTop(page)).toBe(0);
    },
  );

test("case 4: dragging any part of the grid moves it, a click still selects", async ({
  page,
}) => {
  await open(page, MANY);
  await cell(page, FIRST_ROW, 0).click();
  const frame = await grid(page).boundingBox();
  const startCell = await cell(page, FIRST_ROW, 4).boundingBox();
  // Băng giá trị.
  await drag(page, center(startCell), -400, -150);
  expect(await scrolled(page)).toEqual([400, 150]);
  // Ô trống ở hàng đầu của một hồ sơ.
  const blank = await page
    .locator('[data-line="sample-profile-4"] [data-cell="6"]')
    .boundingBox();
  await drag(page, center(blank), 100, 50);
  expect(await scrolled(page)).toEqual([300, 100]);
  // Hàng đầu.
  await drag(page, { x: frame.x + 500, y: frame.y + 50 }, -200, 0);
  expect(await scrolled(page)).toEqual([500, 100]);
  // Ô đang chọn và focus không đổi, chữ không bị bôi đen.
  await expect(page.locator("[data-active]")).toHaveAttribute("data-cell", "0");
  await expect(page.locator("[data-active]")).toBeFocused();
  expect(await page.evaluate(() => getSelection().toString())).toBe("");

  // Kéo thật xa cũng không mất focus dù các ô dưới chuột không còn được vẽ.
  for (let step = 0; step < 6; step += 1)
    await drag(page, { x: frame.x + 1000, y: frame.y + 300 }, -700, 0);
  await expect(page.locator("[data-active]")).toBeFocused();

  // Rê đúng 4 px vẫn là bấm.
  await grid(page).evaluate((node) => node.scrollTo(0, 0));
  const target = cell(page, FIRST_ROW, 2);
  await drag(page, center(await target.boundingBox()), 4, 0);
  await expect(target).toHaveAttribute("aria-selected", "true");
  await expect(target).toBeFocused();
  expect(await scrolled(page)).toEqual([0, 0]);
});

test("case 5: the scope shows one volume, marks what began earlier and is kept", async ({
  page,
}) => {
  await open(page, MANY);
  await expect(bands(page, FIRST_ROW).first()).toHaveText("chài lưới");
  await pickScope(page, "Quyển 2");
  await expect(page.locator("[data-group]")).toHaveText(["Quyển 2"]);
  await expect(grid(page)).toHaveAttribute("aria-colcount", "31");
  // Chương 18 đến 34 là «lái đò», nên Quyển 2 (từ Chương 31) nối tiếp giá trị đó.
  await expect(bands(page, FIRST_ROW).first()).toHaveText("◂ lái đò");
  await expect(bands(page, FIRST_ROW).nth(1)).not.toContainText("◂");
  await expect(head(page, 30)).toHaveAttribute("aria-selected", "true");
  await expect(head(page, 29)).toHaveCount(0);
  await page.locator("[data-active]").focus();
  await page.keyboard.press("End");
  await expect(cell(page, "sample-profile-1/nghe", 59)).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(cell(page, "sample-profile-1/nghe", 59)).toBeFocused();

  // Rời màn rồi quay lại trong cùng phiên.
  await page.evaluate(() => (location.hash = "#/p"));
  await expect(screen(page)).toHaveCount(0);
  await page.evaluate(() => (location.hash = "#/p/facts-timeline?state=many"));
  await expect(scope(page)).toContainText("Quyển 2");
  await expect(page.locator("[data-group]")).toHaveText(["Quyển 2"]);
  // Địa chỉ chỉ thẳng một Chương thì phạm vi theo Chương đó.
  await page.evaluate(
    () =>
      (location.hash =
        "#/p/facts-timeline?state=many&chapter=sample-chapter-100"),
  );
  await expect(scope(page)).toContainText("Quyển 4");
  await expect(head(page, 99)).toHaveAttribute("aria-selected", "true");
});

test("case 5: chapters outside volumes are a scope of their own", async ({
  page,
}) => {
  await open(page);
  await scope(page).click();
  await expect(page.getByRole("option")).toHaveText([
    "Cả Truyện",
    "Quyển 2",
    "Chương ngoài Quyển",
  ]);
  await page.getByRole("option", { name: "Chương ngoài Quyển" }).click();
  await expect(page.locator("[data-group]")).toHaveText(["Chương ngoài Quyển"]);
  await open(page, MANY);
  await scope(page).click();
  await expect(
    page.getByRole("option", { name: "Chương ngoài Quyển" }),
  ).toHaveCount(0);
});

test("case 5b: a change or a typed chapter in another volume brings the scope along", async ({
  page,
}) => {
  await open(page, MANY);
  await pickScope(page, "Quyển 2");
  await expect(notice(page)).toHaveText("");
  await jumpTo(page, "52");
  await expect(notice(page)).toHaveText("");
  await openPanel(page);
  await button(panel(page), "Biến chuyển sau ›").click();
  await expect(scope(page)).toContainText("Quyển 3");
  await expect(notice(page)).toHaveText("Đã sang Quyển 3");
  await expectClear(page, cell(page, FIRST_ROW, 68));
  await cell(page, FIRST_ROW, 67).click();
  await expect(notice(page)).toHaveText("");
  await jumpTo(page, "150");
  await expect(scope(page)).toContainText("Quyển 5");
  await expect(notice(page)).toHaveText("Đã sang Quyển 5");
  await expect(cell(page, FIRST_ROW, 149)).toHaveAttribute(
    "aria-selected",
    "true",
  );
  // Ghi từ một Chương ngoài phạm vi cũng đi theo.
  await button(screen(page), "Ghi từ Chương này").click();
  await dialog(page).getByRole("combobox", { name: "Hiệu lực từ" }).click();
  await page.keyboard.type("chặng 200");
  await page.keyboard.press("Enter");
  await valueField(page).fill("thợ rèn");
  await button(dialog(page), "Ghi").click();
  await expect(notice(page)).toHaveText("Đã sang Quyển 7");
  await expectClear(page, cell(page, FIRST_ROW, 199));
});

test("case 6: the jump field takes a number or a name and keeps the profile", async ({
  page,
}) => {
  await open(page, MANY);
  const row = "sample-profile-3/dang_o";
  await cell(page, row, 1).click();
  await jumpTo(page, "150");
  await expect(cell(page, row, 149)).toBeFocused();
  await expectClear(page, cell(page, row, 149));
  await expect(jumpField(page)).toHaveValue("");
  await expect(notice(page)).toHaveText("");
  await jumpTo(page, "chuong 20");
  await expect(cell(page, row, 19)).toBeFocused();
  await jumpTo(page, "999");
  await expect(screen(page).getByRole("alert")).toHaveText(
    "Không có Chương nào khớp «999».",
  );
  await expect(jumpField(page)).toBeFocused();
  await expect(cell(page, row, 19)).toHaveAttribute("aria-selected", "true");

  await open(page);
  await jumpTo(page, "ben kia");
  await expect(head(page, 0)).toHaveAttribute("aria-selected", "true");
  await jumpTo(page, "Cầu Bến");
  await expect(head(page, 1)).toHaveAttribute("aria-selected", "true");
});

// Kéo lưới sang trái ba lượt để ô đang chọn ra khỏi khung nhìn.
async function dragAway(page) {
  const frame = await grid(page).boundingBox();
  for (let step = 0; step < 3; step += 1)
    await drag(page, { x: frame.x + 1000, y: frame.y + 300 }, -700, 0);
}

test("case 6: typing the chosen chapter again after dragging away brings it back", async ({
  page,
}) => {
  await open(page, MANY);
  await cell(page, FIRST_ROW, 0).click();
  await jumpTo(page, "150");
  await expectClear(page, cell(page, FIRST_ROW, 149));
  const [reached] = await scrolled(page);
  await dragAway(page);
  expect((await scrolled(page))[0]).toBe(reached + 2100);
  await jumpTo(page, "150");
  await expect(cell(page, FIRST_ROW, 149)).toBeFocused();
  await expectClear(page, cell(page, FIRST_ROW, 149));
  await expectClear(page, head(page, 149));
});

test("case 5b: the same column of another volume comes into view after dragging away", async ({
  page,
}) => {
  await open(page, MANY);
  await pickScope(page, "Quyển 2");
  await cell(page, FIRST_ROW, 30).click();
  await dragAway(page);
  expect((await scrolled(page))[0]).toBe(2100);
  await jumpTo(page, "61");
  await expect(scope(page)).toContainText("Quyển 3");
  await expect(cell(page, FIRST_ROW, 60)).toBeFocused();
  await expectClear(page, cell(page, FIRST_ROW, 60));
  await expectClear(page, head(page, 60));
});

for (const [name, chapter] of [
  // Quyển 1 giữ nguyên Chương và cột đang chọn, Quyển 2 chỉ giữ cột.
  ["Quyển 1", 0],
  ["Quyển 2", 30],
])
  test(`case 5: choosing ${name} after dragging away shows the chosen cell`, async ({
    page,
  }) => {
    await open(page, MANY);
    await cell(page, FIRST_ROW, 0).click();
    await dragAway(page);
    await pickScope(page, name);
    await expect(head(page, chapter)).toHaveAttribute("aria-selected", "true");
    await expectClear(page, cell(page, FIRST_ROW, chapter));
  });

test("case 4: a key that stays on the chosen column still brings it back", async ({
  page,
}) => {
  await open(page, MANY);
  await cell(page, FIRST_ROW, 0).click();
  await dragAway(page);
  await page.keyboard.press("Home");
  await expect(cell(page, FIRST_ROW, 0)).toBeFocused();
  await expectClear(page, cell(page, FIRST_ROW, 0));
});

test("case 7: a plain Enter in the value field records", async ({ page }) => {
  await open(page);
  await cell(page, `${SAU}/nghe`, 1).click();
  await button(screen(page), "Ghi từ Chương này").click();
  await valueField(page).fill("thủ kho");
  await valueField(page).press("Enter");
  await expect(dialog(page)).toBeHidden();
  await expect(bands(page, `${SAU}/nghe`)).toHaveText([
    "chài lưới",
    "thủ kho ▸",
  ]);
  await expect(toast(page)).toHaveCount(1);
});

test("case 7: Enter in the profile filter picks a profile and does not record", async ({
  page,
}) => {
  await open(page);
  await button(screen(page), "Ghi từ Chương này").click();
  await valueField(page).fill("thủ kho");
  await dialog(page)
    .getByRole("button", { name: /^Hồ sơ:/ })
    .click();
  await page.keyboard.type("hanh");
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toBeVisible();
  await expect(
    dialog(page).getByRole("button", { name: /^Hồ sơ:/ }),
  ).toContainText("Hạnh");
  await expect(toast(page)).toBeHidden();
});

test("case 8: the record dialog opens with the caret in the value field", async ({
  page,
}) => {
  await open(page);
  await button(screen(page), "Ghi từ Chương này").click();
  await expect(valueField(page)).toBeFocused();
});

test("case 8: focus returns to the panel after undoing a removal", async ({
  page,
}) => {
  await open(page);
  await cell(page, `${SAU}/nghe`, 1).click();
  await openPanel(page);
  await button(field(page, "nghe"), "Sửa…").click();
  await expect(valueField(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await button(field(page, "nghe"), "Gỡ").click();
  await expect(panel(page).getByRole("heading", { level: 2 })).toBeFocused();
  await button(toast(page), "Hoàn tác").click();
  await expect(bands(page, `${SAU}/nghe`)).toHaveCount(2);
  await expect(panel(page).getByRole("heading", { level: 2 })).toBeFocused();
});

test("case 8: an undecided fact opens at the checkbox because its value is locked", async ({
  page,
}) => {
  await open(page);
  await cell(page, `${SAU}/nghe`, 1).click();
  await button(screen(page), "Ghi từ Chương này").click();
  const undecided = dialog(page).getByRole("checkbox", {
    name: /^Chưa xác định/,
  });
  await undecided.check();
  await button(dialog(page), "Ghi").click();
  await openPanel(page);
  await button(field(page, "nghe"), "Sửa…").click();
  await expect(undecided).toBeFocused();
});

test("case 9: a tool that is off keeps the title, the reason and a way to turn it on", async ({
  page,
}) => {
  for (const [query, reason, row] of [
    ["state=off", "Tra tại mốc cần Timeline.", "Timeline"],
    [
      "state=off&case=facts",
      "Dữ kiện theo mốc đang tắt ở Truyện này.",
      "Dữ kiện theo mốc",
    ],
  ]) {
    await open(page, query);
    await expect(
      screen(page).getByRole("heading", { name: "Wiki × Timeline" }),
    ).toBeVisible();
    await expect(screen(page)).toContainText(reason);
    await button(screen(page), "Công cụ và kiểm tra").click();
    await expect(toast(page)).toContainText(`ở dòng ${row}.`);
  }
});

test("case 10: one fact is one line with its two commands, several are listed", async ({
  page,
}) => {
  await open(page);
  await cell(page, `${SAU}/nghe`, 1).click();
  await openPanel(page);
  const job = field(page, "nghe");
  await expect(job.getByText("lái đò", { exact: true })).toHaveCount(1);
  await expect(job).toContainText("còn tiếp diễn · Căn cứ: Tác giả xác lập");
  await expect(job.getByRole("button")).toHaveText(["Sửa…", "Gỡ"]);
  await cell(page, `${LAMP}/nguoi_giu`, 1).click();
  const holder = field(page, "nguoi_giu");
  await expect(holder.locator("[data-fact]")).toHaveCount(2);
  await expect(button(holder, "Gỡ")).toHaveCount(0);
  await expect(holder.getByRole("button")).toHaveCount(2);
});

test("case 11: hovering a band tells value, range and basis", async ({
  page,
}) => {
  await open(page, MANY);
  await expect(cell(page, FIRST_ROW, 3)).toHaveAttribute(
    "title",
    "chài lưới · từ Chương 1 đến trước Chương 18 · Tác giả xác lập",
  );
  await open(page);
  await expect(cell(page, `${SAU}/nghe`, 1)).toHaveAttribute(
    "title",
    "lái đò · từ Chương 1, còn tiếp diễn · Tác giả xác lập",
  );
  await expect(cell(page, `${LAMP}/nguoi_giu`, 1)).toHaveAttribute(
    "title",
    /^Ông Sáu · từ .+ · Tác giả xác lập \/ Hạnh · từ .+ · Tác giả xác lập$/,
  );
});

test("case 12: the tab has no breadcrumb or large title, only a hidden heading", async ({
  page,
}) => {
  await open(page);
  const title = screen(page).getByRole("heading", { level: 1 });
  await expect(title).toHaveText("Wiki × Timeline");
  const box = await title.boundingBox();
  expect(box.width * box.height).toBeLessThanOrEqual(1);
  await expect(screen(page)).not.toContainText("Soạn thảo ›");
  const [layer, profiles] = await Promise.all([
    screen(page).getByText("Lớp Trạng thái").boundingBox(),
    screen(page)
      .getByRole("button", { name: /^Hồ sơ:/ })
      .boundingBox(),
  ]);
  expect(Math.abs(center(layer).y - center(profiles).y)).toBeLessThanOrEqual(2);
});

test("case 13: a large story stays light with the panel open and after long drags", async ({
  page,
}) => {
  await open(page, MANY, 1100);
  await openPanel(page);
  const size = await grid(page).evaluate((node) => ({
    columns: (node.clientWidth - 224) / 144,
    rows: (node.clientHeight - 72) / 36,
  }));
  // Cộng một: ô đang chọn luôn được vẽ dù đã ra khỏi phần đang thấy.
  const limit = 2 * Math.ceil(size.columns) * 2 * Math.ceil(size.rows) + 1;
  const cells = grid(page).getByRole("gridcell");
  const frame = await grid(page).boundingBox();
  for (let step = 0; step < 5; step += 1) {
    await drag(page, { x: frame.x + 460, y: frame.y + 400 }, -200, -250);
    expect(await cells.count()).toBeLessThanOrEqual(limit);
  }
  expect(await scrolled(page)).toEqual([1000, 1250]);
});

test("the grid's own scrollbar is not taken for a drag", async ({ page }) => {
  await open(page, MANY);
  // Trình duyệt thử có thể ẩn thanh cuộn, nên dành chỗ cho nó bằng viền: chỗ đó nằm ngoài vùng nội dung như nhau.
  await grid(page).evaluate((node) => {
    node.style.borderBlockEnd = "16px solid transparent";
  });
  const frame = await grid(page).boundingBox();
  await drag(
    page,
    { x: frame.x + 600, y: frame.y + frame.height - 6 },
    -200,
    0,
  );
  expect(await scrolled(page)).toEqual([0, 0]);
});

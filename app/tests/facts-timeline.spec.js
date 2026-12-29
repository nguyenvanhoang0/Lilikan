import { expect, test } from "@playwright/test";

// Tab Wiki × Timeline trên dữ liệu mẫu (phiếu P-E24).

const SAU = "00000000-0000-0000-0000-000000000022";
const HANH = "00000000-0000-0000-0000-000000000021";
const LAMP = "6555a091-c9f6-5541-bbf7-19b165bbb147";
const WHARF = "00000000-0000-0000-0000-000000000023";
const BRIDGE = "00000000-0000-0000-0000-000000000013";
const FLOOD = "Bên kia mùa nước lớn";
const BRIDGE_NAME = "Chương 1 · Cầu Bến Gió";
const NO_MATCH = "Các hồ sơ đang chọn chưa có bản ghi nào.";
const FIRST =
  "Chưa có dữ kiện nào theo Chương. Chọn một hồ sơ và một Chương để ghi bản ghi đầu tiên.";

const screen = (page) => page.locator("[data-facts-timeline]");
const grid = (page) => page.getByRole("grid", { name: "Hồ sơ theo Chương" });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const line = (page, key) => page.locator(`[data-line="${key}"]`);
const bands = (page, key) => line(page, key).locator("[data-band]");
const cell = (page, key, chapter) =>
  line(page, key).locator(`[data-cell="${chapter}"]`);
const reading = (page) => page.locator("[data-reading]");
const panel = (page) => page.locator("[data-at-panel]");
const field = (page, code) => panel(page).locator(`[data-field="${code}"]`);
const dialog = (page) => page.getByRole("dialog", { name: /^(Ghi|Sửa)/ });
const toast = (page) => page.locator("[data-toast]");
const valueField = (page) =>
  dialog(page).getByRole("textbox", { name: "Giá trị" });

async function open(page, query = "") {
  await page.goto(`/#/p/facts-timeline${query && `?${query}`}`);
  await expect(screen(page)).toBeVisible();
}

async function choose(page, name, option) {
  await dialog(page).getByRole("combobox", { name, exact: true }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

async function command(page, code, value, name) {
  await field(page, code)
    .getByRole("button", { name: new RegExp(`: ${value}$`) })
    .click();
  await page.getByRole("menuitem", { name }).click();
}

test.describe("reading and writing", () => {
  test("shows the stored facts as bands with four distinct looks", async ({
    page,
  }) => {
    await open(page);
    await expect(bands(page, `${SAU}/nghe`)).toHaveText([
      "chài lưới",
      "lái đò ▸",
    ]);
    await expect(bands(page, `${HANH}/dang_o`)).toHaveText([
      "Bến Gió",
      "Chưa xác định ▸",
    ]);
    await expect(bands(page, `${LAMP}/nguoi_giu`)).toHaveText([
      "Ông Sáu",
      "Cần đối chiếu: Ông Sáu / Hạnh ▸",
    ]);
    await expect(bands(page, `${HANH}/nghe`)).toHaveText([
      "Chưa xác định · mất Chương làm mốc",
    ]);
    await expect(bands(page, `${SAU}/dang_o`)).toHaveText([
      "nhà sau bến",
      "Chưa xác định · biên chưa rõ",
    ]);
    await expect(page.locator("[data-group]")).toHaveText([
      "Chương ngoài Quyển",
      "Quyển 2",
    ]);
  });

  test("picks a crossing by name and by chapter, then removes and undoes", async ({
    page,
  }) => {
    await open(page);
    await cell(page, `${SAU}/nghe`, 1).click();
    await expect(reading(page)).toHaveText(
      `Nghề của Ông Sáu ở ${BRIDGE_NAME} là «lái đò».`,
    );
    await line(page, HANH).getByRole("rowheader").click();
    await expect(reading(page)).toContainText(`ở ${BRIDGE_NAME}`);
    await page.locator('[data-chapter="0"]').click();
    await expect(reading(page)).toContainText(
      `Đang ở của Hạnh ở ${FLOOD} là «Bến Gió».`,
    );

    await cell(page, `${LAMP}/nguoi_giu`, 1).click();
    await button(screen(page), "Xem tại mốc").click();
    await expect(field(page, "nguoi_giu").locator("[data-fact] b")).toHaveText([
      "Ông Sáu",
      "Hạnh",
    ]);
    await expect(field(page, "nguoi_giu").locator(".state")).toHaveText(
      "Cần đối chiếu: Ông Sáu / Hạnh",
    );

    await cell(page, `${SAU}/nghe`, 1).click();
    await expect(field(page, "nghe")).toContainText(
      `Hiệu lực từ ${BRIDGE_NAME}, còn tiếp diễn · Căn cứ: Tác giả xác lập`,
    );
    await command(page, "nghe", "lái đò", "Gỡ bản ghi");
    await expect(toast(page)).toContainText("Từ Chương này chưa có giá trị.");
    await expect(bands(page, `${SAU}/nghe`)).toHaveText(["chài lưới"]);
    await expect(reading(page)).toHaveText(
      `Nghề của Ông Sáu ở ${BRIDGE_NAME} chưa có bản ghi.`,
    );
    await button(toast(page), "Hoàn tác").click();
    await expect(bands(page, `${SAU}/nghe`)).toHaveText([
      "chài lưới",
      "lái đò ▸",
    ]);
  });

  test("names the value left after a removal", async ({ page }) => {
    await open(page, `profile=${LAMP}&chapter=${BRIDGE}`);
    await button(screen(page), "Xem tại mốc").click();
    await command(page, "nguoi_giu", "Hạnh", "Gỡ bản ghi");
    await expect(toast(page)).toContainText("Từ Chương này: Ông Sáu.");
    await expect(bands(page, `${LAMP}/nguoi_giu`)).toHaveText(["Ông Sáu ▸"]);
  });

  test("the whole path works with the keyboard alone", async ({ page }) => {
    await open(page);
    await page.locator("[data-active]").focus();
    await page.keyboard.press("ArrowUp");
    await page.keyboard.press("ArrowUp");
    await expect(page.locator('[data-chapter="0"]')).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await expect(page.locator('[data-chapter="1"]')).toBeFocused();
    for (let step = 0; step < 5; step += 1)
      await page.keyboard.press("ArrowDown");
    await expect(cell(page, `${SAU}/nghe`, 1)).toBeFocused();
    await page.keyboard.press("ArrowLeft");
    await page.keyboard.press("ArrowLeft");
    await expect(
      line(page, `${SAU}/nghe`).getByRole("rowheader"),
    ).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("End");
    await page.keyboard.press("Enter");
    await expect(panel(page).getByRole("heading", { level: 2 })).toBeFocused();
    // Nút Đóng, rồi nút ⋯ của bản ghi «lái đò».
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Escape");
    await expect(
      panel(page).getByRole("button", {
        name: "Lệnh của bản ghi Nghề: lái đò",
      }),
    ).toBeFocused();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await expect(valueField(page)).toBeVisible();
    await valueField(page).focus();
    await page.keyboard.press("Control+A");
    await page.keyboard.type("buôn ghe");
    await page.keyboard.press("Enter");
    await expect(dialog(page)).toBeHidden();
    await expect(bands(page, `${SAU}/nghe`)).toHaveText([
      "chài lưới",
      "buôn ghe ▸",
    ]);
    await panel(page)
      .getByRole("button", { name: /buôn ghe$/ })
      .focus();
    await page.keyboard.press("ArrowUp");
    await page.keyboard.press("Enter");
    await expect(bands(page, `${SAU}/nghe`)).toHaveText(["chài lưới"]);
    await expect(panel(page).getByRole("heading", { level: 2 })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(panel(page)).toBeHidden();
    await expect(cell(page, `${SAU}/nghe`, 1)).toBeFocused();
    // Nút Hoàn tác của thông báo cũng tới được bằng Tab trước khi thông báo tự ẩn.
    const undo = button(toast(page), "Hoàn tác");
    for (let step = 0; step < 12; step += 1) {
      if (await undo.evaluate((node) => node === document.activeElement)) break;
      await page.keyboard.press("Tab");
    }
    await expect(undo).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(bands(page, `${SAU}/nghe`)).toHaveText([
      "chài lưới",
      "buôn ghe ▸",
    ]);
  });

  test("jumps between changes and says when there is none", async ({
    page,
  }) => {
    await open(page);
    await cell(page, `${SAU}/nghe`, 0).click();
    await button(screen(page), "Xem tại mốc").click();
    await expect(button(panel(page), "‹ Biến chuyển trước")).toBeDisabled();
    await expect(panel(page).locator('[data-step="next"]')).toContainText(
      `Nghề: chài lưới → lái đò · ${BRIDGE_NAME}`,
    );
    await button(panel(page), "Biến chuyển sau ›").click();
    await expect(field(page, "nghe")).toContainText(
      "Đổi ở Chương này: chài lưới → lái đò",
    );
    await expect(cell(page, `${SAU}/nghe`, 1)).toHaveAttribute(
      "aria-selected",
      "true",
    );
  });
});

test.describe("dialogs", () => {
  test("records from a chapter and undo returns the cut fact", async ({
    page,
  }) => {
    await open(page);
    await cell(page, `${SAU}/dang_o`, 1).click();
    await button(screen(page), "Ghi từ Chương này").click();
    await expect(
      dialog(page).getByRole("radio", { name: "Đang ở" }),
    ).toBeChecked();
    await dialog(page).getByRole("radio", { name: "Nghề" }).click();
    await choose(page, "Hiệu lực từ", FLOOD);
    await valueField(page).fill("đan lưới");
    await button(dialog(page), "Ghi").click();
    await expect(bands(page, `${SAU}/nghe`)).toHaveText([
      "đan lưới",
      "lái đò ▸",
    ]);
    await button(toast(page), "Hoàn tác").click();
    await expect(bands(page, `${SAU}/nghe`)).toHaveText([
      "chài lưới",
      "lái đò ▸",
    ]);

    await cell(page, `${LAMP}/nguoi_giu`, 1).click();
    await button(screen(page), "Ghi từ Chương này").click();
    await dialog(page)
      .getByRole("checkbox", { name: /^Chưa xác định/ })
      .check();
    await button(dialog(page), "Ghi").click();
    await expect(bands(page, `${LAMP}/nguoi_giu`)).toHaveText([
      "Ông Sáu",
      "Chưa xác định ▸",
    ]);
    await button(toast(page), "Hoàn tác").click();
    await expect(bands(page, `${LAMP}/nguoi_giu`).last()).toContainText(
      "Cần đối chiếu",
    );
  });

  test("editing overlaps as a conflict and refuses a reversed range", async ({
    page,
  }) => {
    await open(page);
    await cell(page, `${SAU}/nghe`, 1).click();
    await button(screen(page), "Xem tại mốc").click();
    await command(page, "nghe", "lái đò", "Sửa bản ghi…");
    await choose(page, "Hiệu lực đến", `Trước ${FLOOD}`);
    await expect(dialog(page).getByRole("alert")).toHaveText(
      "Chỗ kết thúc phải sau chỗ bắt đầu.",
    );
    await button(dialog(page), "Lưu bản ghi").click();
    await expect(dialog(page)).toBeVisible();
    await expect(toast(page)).toBeHidden();
    await choose(page, "Hiệu lực đến", "Còn tiếp diễn");
    await choose(page, "Hiệu lực từ", FLOOD);
    await button(dialog(page), "Lưu bản ghi").click();
    await expect(bands(page, `${SAU}/nghe`)).toHaveText([
      "Cần đối chiếu: chài lưới / lái đò",
      "lái đò ▸",
    ]);

    // Hai bản ghi cùng bắt đầu ở một Chương: không đoán bản nào để ghi đè.
    await page.locator('[data-chapter="0"]').click();
    await button(screen(page), "Ghi từ Chương này").click();
    await valueField(page).fill("giữ bến");
    await button(dialog(page), "Ghi").click();
    await expect(dialog(page).getByRole("alert")).toContainText(
      "Đã có nhiều bản ghi bắt đầu ở Chương này.",
    );
  });

  test("a fact that lost its chapter can be edited from the reading line", async ({
    page,
  }) => {
    await open(page);
    await cell(page, `${HANH}/nghe`, 0).click();
    await button(screen(page), "Sửa bản ghi…").click();
    await expect(
      dialog(page).getByRole("combobox", { name: "Hiệu lực đến" }),
    ).toContainText("Chương đã mất");
    await valueField(page).fill("");
    await button(dialog(page), "Lưu bản ghi").click();
    await expect(valueField(page)).toBeFocused();
    await expect(dialog(page)).toContainText("Nhập giá trị");
    await valueField(page).fill("chép sổ ghe");
    await choose(page, "Hiệu lực đến", "Còn tiếp diễn");
    await button(dialog(page), "Lưu bản ghi").click();
    await expect(bands(page, `${HANH}/nghe`)).toHaveText(["chép sổ ghe ▸"]);
  });

  test("Enter while composing keeps the dialog open; Esc returns focus", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Ghi từ Chương này").click();
    await valueField(page).focus();
    const client = await page.context().newCDPSession(page);
    await client.send("Input.imeSetComposition", {
      text: "thợ",
      selectionStart: 3,
      selectionEnd: 3,
    });
    await client.send("Input.dispatchKeyEvent", {
      type: "rawKeyDown",
      key: "Enter",
      code: "Enter",
      windowsVirtualKeyCode: 229,
    });
    await expect(dialog(page)).toBeVisible();
    await expect(toast(page)).toBeHidden();
    await client.send("Input.insertText", { text: "thợ" });
    await expect(valueField(page)).toHaveValue("thợ");
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toBeHidden();
    await expect(button(screen(page), "Ghi từ Chương này")).toBeFocused();
  });
});

test.describe("situations", () => {
  test("first run records the first fact", async ({ page }) => {
    await open(page, "state=first");
    await expect(screen(page)).toContainText(FIRST);
    await button(screen(page), "Ghi bản ghi đầu tiên").click();
    await valueField(page).fill("bến đò");
    await button(dialog(page), "Ghi").click();
    await expect(dialog(page).getByRole("alert")).toHaveText("Chọn một hồ sơ.");
    await dialog(page)
      .getByRole("button", { name: /^Hồ sơ:/ })
      .click();
    await page.getByRole("option", { name: "Bến Gió" }).click();
    await button(dialog(page), "Ghi").click();
    await expect(bands(page, `${WHARF}/nghe`)).toHaveText(["bến đò ▸"]);
    await expect(cell(page, `${WHARF}/nghe`, 0)).toBeFocused();
  });

  test("says why nothing is shown", async ({ page }) => {
    await open(page, "state=no_match");
    await expect(screen(page)).toContainText(NO_MATCH);
    await button(screen(page), "Hiện các hồ sơ có bản ghi").click();
    await expect(bands(page, `${SAU}/nghe`)).toHaveCount(2);
    await open(page, "state=off");
    await expect(screen(page)).toHaveText(
      "Tra tại mốc cần Timeline. Dữ kiện đã ghi vẫn được giữ.",
    );
    await open(page, "state=off&case=facts");
    await expect(screen(page)).toHaveText(
      "Dữ kiện theo mốc đang tắt ở Truyện này. Dữ kiện đã ghi vẫn được giữ.",
    );
    await open(page, "state=loading");
    await expect(screen(page).locator("[aria-busy]")).toBeVisible();
  });

  test("filters profiles", async ({ page }) => {
    await open(page);
    await screen(page)
      .getByRole("button", { name: /^Hồ sơ:/ })
      .click();
    await page.getByRole("option", { name: /^Hạnh/ }).click();
    await page.keyboard.press("Escape");
    await expect(line(page, HANH)).toHaveCount(0);
    await expect(line(page, SAU)).toBeVisible();
  });

  test("read only dims every write and still opens records", async ({
    page,
  }) => {
    await open(page, `state=read_only&profile=${HANH}`);
    await expect(button(screen(page), "Ghi từ Chương này")).toBeDisabled();
    await expect(button(screen(page), "Sửa bản ghi…")).toBeDisabled();
    await button(screen(page), "Xem tại mốc").click();
    await field(page, "dang_o").getByRole("button").click();
    for (const name of ["Sửa bản ghi…", "Gỡ bản ghi"])
      await expect(page.getByRole("menuitem", { name })).toBeDisabled();
  });

  test("a large story draws only what is near and keeps focus", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await open(page, "state=many");
    const room = await grid(page).evaluate((node) => ({
      columns: (node.clientWidth - 224) / 144,
      rows: (node.clientHeight - 72) / 36,
    }));
    const limit = 2 * Math.ceil(room.columns) * 2 * Math.ceil(room.rows);
    const cells = grid(page).getByRole("gridcell");
    expect(await cells.count()).toBeLessThanOrEqual(limit);
    await page.locator("[data-active]").focus();
    await page.keyboard.press("End");
    await expect(page.locator("[data-active]")).toBeFocused();
    await expect(page.locator("[data-active]")).toHaveAttribute(
      "data-cell",
      "299",
    );
    // Cuộn đi xa bằng chuột rồi bấm mũi tên: ô đang chọn vẫn giữ focus.
    await grid(page).evaluate((node) => node.scrollTo(0, 5000));
    await expect(line(page, "sample-profile-50")).toBeVisible();
    await expect(page.locator("[data-active]")).toBeFocused();
    expect(await cells.count()).toBeLessThanOrEqual(limit);
    for (let step = 0; step < 30; step += 1)
      await page.keyboard.press("ArrowDown");
    const active = page.locator("[data-active]");
    await expect(active).toBeFocused();
    await expect(active).toBeInViewport({ ratio: 0.99 });
    // Đầu cột và cột tên đứng yên, không che ô đang chọn.
    const [box, frame] = await Promise.all([
      active.boundingBox(),
      grid(page).boundingBox(),
    ]);
    expect(box.x).toBeGreaterThanOrEqual(frame.x + 223);
    expect(box.y).toBeGreaterThanOrEqual(frame.y + 71);
    await button(screen(page), "Ghi từ Chương này").click();
    await dialog(page).getByRole("combobox", { name: "Hiệu lực từ" }).click();
    await expect(page.getByRole("option").nth(1)).toHaveText(
      "Chương 2 · Chặng 2",
    );
  });
});

for (const width of [1100, 1440]) {
  test(`fits ${width} px with targets of at least 24 px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    for (const query of ["", "state=many"]) {
      await open(page, query);
      await button(screen(page), "Xem tại mốc").click();
      const report = await screen(page).evaluate((node) => {
        const root = node.ownerDocument.documentElement;
        return {
          overflow: root.scrollWidth - root.clientWidth,
          small: [...node.querySelectorAll("button, input")]
            // Lớp nổi đang đóng vẫn nằm trong trang nhưng không có hình.
            .filter((item) => item.getClientRects().length > 0)
            .map((item) => item.getBoundingClientRect())
            .filter((box) => box.width < 24 || box.height < 24).length,
        };
      });
      expect(report).toEqual({ overflow: 0, small: 0 });
    }
  });
}

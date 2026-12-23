// Soạn thảo nhiều tab trên dữ liệu mẫu (phiếu P-B63): tab, khung, khe và phím tắt.
import { expect, test } from "@playwright/test";

const STUDIO = "/#/p/studio";
const CHAPTER_12 = "Chương 12 · Cầu Bến Gió";
const CHAPTER_11 = "Chương 11 · Bên kia mùa nước lớn";
const CHAPTER_12_TITLE = "Cầu Bến Gió";

const tabs = (page) =>
  page.getByRole("tablist", { name: "Tab soạn thảo" }).getByRole("tab");
const activeTab = (page) =>
  page.locator('[data-tab-strip] [role="tab"][aria-selected="true"]');
// Ô đang thấy của tab đang mở, theo thứ tự trên màn.
const cell = (page, index) =>
  page.locator(`[data-panel]:not([inert]) [data-cell="${index}"]`);
const cells = (page) => page.locator("[data-panel]:not([inert]) [data-cell]");
const grip = (page, name = "Đổi độ rộng khung") =>
  page.getByRole("separator", { name });
const dialog = (page) => page.getByRole("dialog");
const editor = (page, name) => page.getByRole("textbox", { name });

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1400, height: 800 });
  await page.goto(STUDIO);
  await expect(editor(page, CHAPTER_12)).toBeVisible();
});

// Đặt cửa sổ sao cho vùng khung rộng đúng `width`: ngưỡng của phiếu đo trên vùng khung. Thanh điều hướng có
// bề rộng lẻ px, nên so với `clientWidth` (số nguyên) mà thành phần đo.
async function setAreaWidth(page, width) {
  const area = page.locator("[data-panel]:not([inert])");
  const viewport = page.viewportSize();
  const now = (await area.boundingBox()).width;
  await page.setViewportSize({
    width: Math.round(viewport.width + width - now),
    height: viewport.height,
  });
  await expect
    .poll(() => area.evaluate((node) => node.clientWidth))
    .toBe(width);
  // Bố cục tính lại sau `ResizeObserver`, chậm hơn bề rộng của vùng. Lề hai bên bằng nhau nghĩa là đã xong;
  // bấm phím sớm hơn thì thao tác rơi vào bố cục cũ.
  await expect
    .poll(() =>
      area.evaluate((node) => {
        const rects = [...node.querySelectorAll("[data-cell]")].map((item) =>
          item.getBoundingClientRect(),
        );
        const { left, right } = node.getBoundingClientRect();
        const before = Math.min(...rects.map((rect) => rect.left)) - left;
        const after = right - Math.max(...rects.map((rect) => rect.right));
        return Math.abs(before - after);
      }),
    )
    .toBeLessThanOrEqual(0.5);
}

// Thân khung chỉ cuộn được sau khi bố cục thấp lại theo cửa sổ, nên đặt lại tới khi nhận.
async function scrollBody(body, top) {
  await expect
    .poll(() =>
      body.evaluate((node, value) => {
        node.scrollTop = value;
        return node.scrollTop;
      }, top),
    )
    .toBe(top);
}

async function pickLayout(page, name) {
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page.getByRole("menuitemradio", { name, exact: true }).click();
}

async function openChapter11(page) {
  await page
    .getByRole("button", { name: `Mở ${CHAPTER_11}` })
    .first()
    .click();
  await expect(editor(page, CHAPTER_11)).toBeVisible();
}

async function boxes(page) {
  const found = await cells(page).all();
  const list = await Promise.all(
    found.map(async (item) => ({
      index: Number(await item.getAttribute("data-cell")),
      box: await item.boundingBox(),
    })),
  );
  return list.sort((a, b) => a.index - b.index).map(({ box }) => box);
}

async function expectWidths(page, expected) {
  await expect
    .poll(async () => (await boxes(page)).length)
    .toBe(expected.length);
  const found = await boxes(page);
  expected.forEach((width, index) => {
    expect(Math.abs(found[index].width - width)).toBeLessThanOrEqual(1);
  });
}

// Không lúc nào có hai khung Chính hay hai khung sửa được, kể cả ở tab đang ẩn.
async function expectOneMain(page, main, editable = main) {
  await expect(page.locator('[data-role="main"]')).toHaveCount(main ? 1 : 0);
  await expect(page.locator('[contenteditable="true"]')).toHaveCount(
    editable ? 1 : 0,
  );
  if (main) {
    await expect(page.locator('[data-role="main"]')).toContainText(main);
  }
  if (editable) {
    await expect(page.locator('[contenteditable="true"]')).toHaveAttribute(
      "aria-label",
      editable,
    );
  }
}

test("goal_flow_with_mouse", async ({ page }) => {
  await page.getByRole("button", { name: "Tab mới" }).click();
  await page.getByRole("menuitem", { name: "Timeline" }).click();
  await expect(activeTab(page)).toHaveText("Timeline");
  await tabs(page).first().click();
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await expectOneMain(page, CHAPTER_12);

  const before = (await boxes(page))[0].width;
  const handle = await grip(page).boundingBox();
  const x = handle.x + handle.width / 2;
  const y = handle.y + handle.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 100, y, { steps: 5 });
  await page.mouse.up();
  expect((await boxes(page))[0].width - before).toBe(100);

  await tabs(page).nth(1).click();
  await page.keyboard.press("Control+w");
  await expect(tabs(page)).toHaveCount(1);
  await expect(dialog(page)).toBeHidden();
  await expectOneMain(page, CHAPTER_12);
});

test("goal_flow_with_keyboard_only", async ({ page }) => {
  await activeTab(page).focus();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Tab mới" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("menuitem", { name: "Tab soạn thảo mới" }),
  ).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(activeTab(page)).toHaveText("Timeline");
  await page.keyboard.press("Control+1");
  await expect(editor(page, CHAPTER_12)).toBeFocused();
  await page.keyboard.press("Control+Backslash");
  await page.keyboard.press("F6");
  await expect(
    page.getByRole("button", { name: `Mở ${CHAPTER_11}` }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(cell(page, 1)).toContainText("Chỉ đọc");
  await expect(cell(page, 1).locator("[data-frame-body]")).toBeFocused();

  const before = (await boxes(page))[0].width;
  await page.keyboard.press("Tab");
  await expect(grip(page)).toBeFocused();
  await page.keyboard.press("ArrowRight");
  const total = (await boxes(page)).reduce((sum, box) => sum + box.width, 0);
  const after = (await boxes(page))[0].width;
  expect(Math.abs(after - before - total * 0.05)).toBeLessThanOrEqual(1);
  await page.keyboard.press("Home");
  expect((await boxes(page))[0].width).toBe(before);

  await page.keyboard.press("Control+Tab");
  await expect(activeTab(page)).toHaveText("Timeline");
  await page.keyboard.press("Control+w");
  await expect(tabs(page)).toHaveCount(1);
  await expect(editor(page, CHAPTER_12)).toBeFocused();
});

test("setting_side_frame_as_main_swaps_roles", async ({ page }) => {
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await cell(page, 1).getByRole("button", { name: "Đặt làm chính" }).click();
  await expectOneMain(page, CHAPTER_11);
  await expect(cell(page, 0)).toContainText("Phụ");
  await expect(editor(page, CHAPTER_11)).toBeFocused();
  // Quyền sửa đi riêng, vai trò không đổi.
  await page.keyboard.press("F6");
  await page.keyboard.press("F6");
  await page.keyboard.press("Control+Shift+E");
  await expectOneMain(page, CHAPTER_11, CHAPTER_12);
  await page.keyboard.press("Control+Shift+M");
  await expectOneMain(page, CHAPTER_12);
});

test("moving_main_from_other_tab_asks_first", async ({ page }) => {
  await page.keyboard.press("Control+t");
  await expect(tabs(page)).toHaveCount(2);
  await expect(cells(page)).toHaveCount(2);
  await openChapter11(page);
  const makeMain = cell(page, 0).getByRole("button", {
    name: "Đặt làm chính",
  });
  await makeMain.click();
  await expect(dialog(page)).toContainText(CHAPTER_12);
  await expect(dialog(page)).toContainText(`tab “${CHAPTER_12_TITLE}”`);
  await dialog(page).getByRole("button", { name: "Hủy" }).click();
  await expectOneMain(page, CHAPTER_12);
  await makeMain.click();
  await dialog(page).getByRole("button", { name: "Lưu và chuyển" }).click();
  await expectOneMain(page, CHAPTER_11);
  await expect(tabs(page)).toHaveCount(2);
});

test("three_columns_follow_frame_area_width", async ({ page }) => {
  await setAreaWidth(page, 1344);
  await pickLayout(page, "Ba cột");
  await openChapter11(page);
  await page.getByRole("button", { name: "Mở Ghi chép về Bến Gió" }).click();
  const children = page
    .getByRole("tablist", { name: "Tab con của khung cuối" })
    .getByRole("tab");
  for (const [width, expected, childCount] of [
    [1344, [640, 320, 320], 0],
    [1264, [560, 320, 320], 0],
    [1263, [729, 486], 2],
    [928, [560, 320], 2],
    [927, [927], 3],
    [1344, [640, 320, 320], 0],
  ]) {
    await setAreaWidth(page, width);
    await expect(children).toHaveCount(childCount);
    await expectWidths(page, expected);
    // Khung giữ quyền sửa luôn thấy được.
    await expect(editor(page, CHAPTER_12)).toBeVisible();
  }
  await expect(cell(page, 0)).toContainText(CHAPTER_12);
  await expect(cell(page, 1)).toContainText(CHAPTER_11);
  await expect(cell(page, 2)).toContainText("Tài liệu");
});

test("hidden_frames_become_child_tabs", async ({ page }) => {
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await setAreaWidth(page, 927);
  const children = page
    .getByRole("tablist", { name: "Tab con của khung cuối" })
    .getByRole("tab");
  await expect(children).toHaveText([/Chương 12/, /Chương 11/]);
  // Khung giữ quyền sửa vẫn thấy khi cửa sổ hẹp lại.
  await expect(editor(page, CHAPTER_12)).toBeVisible();
  await expect(editor(page, CHAPTER_11)).toBeHidden();
  await children.first().focus();
  await page.keyboard.press("ArrowRight");
  await expect(children.nth(1)).toBeFocused();
  await expect(editor(page, CHAPTER_11)).toBeVisible();
  // Thân khung nằm dưới dải tab con, không bị che.
  const strip = await children.first().boundingBox();
  const frame = await cell(page, 0).boundingBox();
  expect(frame.y).toBeGreaterThanOrEqual(strip.y + strip.height - 0.5);
});

test("frame_gap_and_padding_are_exact", async ({ page }) => {
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await setAreaWidth(page, 982);
  await expectWidths(page, [560, 374]);
  const area = await page.locator("[data-panel]:not([inert])").boundingBox();
  let [first, second] = await boxes(page);
  expect(second.x - first.x - first.width).toBeCloseTo(16, 1);
  expect(first.x - area.x).toBeCloseTo(16, 1);
  expect(first.y - area.y).toBeCloseTo(16, 1);
  // Mép phải lệch tối đa nửa px vì vùng khung rộng lẻ px.
  expect(
    Math.abs(area.x + area.width - second.x - second.width - 16),
  ).toBeLessThanOrEqual(0.5);
  expect(area.y + area.height - first.y - first.height).toBeCloseTo(16, 1);

  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page.getByRole("menuitemcheckbox", { name: "Liền khung" }).click();
  await expect
    .poll(async () => (await boxes(page))[0].x - area.x)
    .toBeCloseTo(0, 1);
  [first, second] = await boxes(page);
  expect(second.x - first.x - first.width).toBeCloseTo(1, 1);
  expect(first.y).toBeCloseTo(area.y, 1);
  expect(
    Math.abs(second.x + second.width - area.x - area.width),
  ).toBeLessThanOrEqual(0.5);
  expect(first.height).toBeCloseTo(area.height, 1);
  expect(first.width).toBeGreaterThanOrEqual(560);
  expect(second.width).toBeGreaterThanOrEqual(320);
});

test("grip_stops_at_minimum_width", async ({ page }) => {
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await setAreaWidth(page, 1000);
  const drag = async (delta) => {
    const box = await grip(page).boundingBox();
    const x = box.x + box.width / 2;
    await page.mouse.move(x, box.y + 200);
    await page.mouse.down();
    await page.mouse.move(x + delta, box.y + 200, { steps: 4 });
    await page.mouse.up();
  };
  await drag(300);
  await expectWidths(page, [632, 320]);
  await drag(-300);
  await expectWidths(page, [560, 392]);
  await grip(page).dblclick();
  await expectWidths(page, [571, 381]);
});

test("blank_tab_name_returns_to_document_title", async ({ page }) => {
  await activeTab(page).dblclick();
  const input = page.getByRole("textbox", { name: "Tên tab" });
  await input.fill("Nháp tối");
  await input.press("Enter");
  await expect(activeTab(page)).toHaveAttribute("title", /^Nháp tối ·/);
  await expect(activeTab(page)).toBeFocused();
  await page.getByRole("button", { name: "Lệnh của tab" }).click();
  await page.getByRole("menuitem", { name: "Đổi tên" }).click();
  await input.fill("bỏ đi");
  await input.press("Escape");
  await expect(activeTab(page)).toHaveAttribute("title", /^Nháp tối ·/);
  await activeTab(page).dblclick();
  await input.fill("   ");
  await input.press("Enter");
  await expect(activeTab(page)).toHaveAttribute(
    "title",
    new RegExp(`^${CHAPTER_12_TITLE} ·`),
  );
});

test("keys_belong_to_ime_while_composing", async ({ page }) => {
  await activeTab(page).dblclick();
  const input = page.getByRole("textbox", { name: "Tên tab" });
  await input.evaluate((node) => {
    for (const init of [
      { key: "Enter" },
      { key: "Escape" },
      { key: "t", ctrlKey: true },
      { key: "w", ctrlKey: true },
    ]) {
      node.dispatchEvent(
        new KeyboardEvent("keydown", {
          ...init,
          isComposing: true,
          bubbles: true,
          cancelable: true,
        }),
      );
    }
  });
  await expect(input).toBeFocused();
  await expect(tabs(page)).toHaveCount(0);
  await expect(dialog(page)).toBeHidden();
});

test("closing_tab_with_main_asks_and_cancel_keeps_focus", async ({ page }) => {
  await editor(page, CHAPTER_12).click();
  await page.keyboard.press("Control+w");
  await expect(dialog(page)).toContainText(CHAPTER_12);
  await dialog(page).getByRole("button", { name: "Hủy" }).click();
  await expect(tabs(page)).toHaveCount(1);
  await expect(editor(page, CHAPTER_12)).toBeFocused();
  await expectOneMain(page, CHAPTER_12);
  await page.keyboard.press("Control+w");
  await dialog(page).getByRole("button", { name: "Lưu và đóng tab" }).click();
  await expect(activeTab(page)).toHaveText("Tab mới");
  await expect(cells(page)).toHaveCount(2);
  await expectOneMain(page, null);
});

// Quyết định TL ở #570, câu 2 và 3: đóng khung không hỏi; chỉ đóng tab có bản chính mới hỏi.
test("closing_frames_moves_or_drops_edit_right_without_asking", async ({
  page,
}) => {
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await cell(page, 1).getByRole("button", { name: "Sửa ở đây" }).click();
  await expectOneMain(page, CHAPTER_12, CHAPTER_11);
  await cell(page, 1)
    .getByRole("button", { name: /^Đóng khung/ })
    .click();
  await expectOneMain(page, CHAPTER_12);
  await openChapter11(page);
  await cell(page, 0)
    .getByRole("button", { name: /^Đóng khung/ })
    .click();
  await expect(dialog(page)).toBeHidden();
  await expectOneMain(page, null);
  await expect(cell(page, 0)).toContainText(CHAPTER_11);
});

// Quyết định TL ở #570, câu 1: mỗi hàng giữ 20 % phần chia được, như nhau khi kéo và khi bấm phím.
test("row_grip_stops_at_one_fifth_for_mouse_and_keys", async ({ page }) => {
  await pickLayout(page, "Một lớn, hai chồng");
  const rows = grip(page, "Đổi chiều cao khung");
  const shares = async () => {
    const [, upper, lower] = await boxes(page);
    return upper.height / (upper.height + lower.height);
  };
  const box = await rows.boundingBox();
  const x = box.x + box.width / 2;
  await page.mouse.move(x, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(x, 5, { steps: 4 });
  await page.mouse.up();
  await expect.poll(shares).toBeCloseTo(0.2, 2);
  await rows.focus();
  for (let step = 0; step < 20; step += 1) await rows.press("ArrowDown");
  await expect.poll(shares).toBeCloseTo(0.8, 2);
  await rows.press("Home");
  await expect.poll(shares).toBeCloseTo(0.5, 2);
  await rows.press("ArrowUp");
  await expect.poll(shares).toBeCloseTo(0.45, 2);
  await rows.dblclick();
  await expect.poll(shares).toBeCloseTo(0.5, 2);
});

// Quyết định TL ở #570, câu 4: bỏ qua tab con đang ẩn và tab không mở.
test("f6_cycles_strip_and_visible_frames_only", async ({ page }) => {
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await activeTab(page).focus();
  const text = editor(page, CHAPTER_12);
  const side = cell(page, 1).locator("[data-frame-body]");
  for (const [key, target] of [
    ["F6", text],
    ["F6", side],
    ["F6", activeTab(page)],
    ["Shift+F6", side],
    ["Shift+F6", text],
    ["Shift+F6", activeTab(page)],
  ]) {
    await page.keyboard.press(key);
    await expect(target).toBeFocused();
  }
  await setAreaWidth(page, 900);
  await page.keyboard.press("F6");
  await expect(text).toBeFocused();
  await page.keyboard.press("F6");
  await expect(activeTab(page)).toBeFocused();
});

test("closing_tab_asks_when_main_is_hidden_child", async ({ page }) => {
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await setAreaWidth(page, 900);
  await page.getByRole("tab", { name: CHAPTER_11 }).click();
  await expect(editor(page, CHAPTER_12)).toBeHidden();
  await page.keyboard.press("Control+w");
  await expect(dialog(page)).toContainText(CHAPTER_12);
});

test("undo_and_scroll_survive_switching_tabs", async ({ page }) => {
  await page.setViewportSize({ width: 1400, height: 300 });
  const text = editor(page, CHAPTER_12);
  await text.click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Nước lên.");
  await expect(text).toContainText("Nước lên.");
  const body = cell(page, 0).locator("[data-frame-body]");
  await scrollBody(body, 60);
  await page.getByRole("button", { name: "Tab mới" }).click();
  await page.getByRole("menuitem", { name: "Timeline" }).click();
  await expect(text).toBeHidden();
  await tabs(page).first().click();
  expect(await body.evaluate((node) => node.scrollTop)).toBe(60);
  await text.focus();
  await page.keyboard.press("Control+z");
  await expect(text).not.toContainText("Nước lên.");
});

// Góp ý vòng 1 ở #570: đưa tiêu điểm về bộ soạn thảo bằng phím không được cuộn tới con trỏ.
for (const [name, away, back] of [
  ["ctrl_1", "Timeline", ["Control+1"]],
  ["ctrl_shift_tab", "Timeline", ["Control+Shift+Tab"]],
  ["ctrl_tab", "Timeline", ["Control+Tab"]],
  ["ctrl_w", "Timeline", ["Control+w"]],
  ["cancelled_close", null, ["Control+w", "Escape"]],
  ["f6", null, ["Shift+F6", "F6"]],
]) {
  for (const [place, top] of [
    ["top", 0],
    ["middle", 60],
  ]) {
    test(`reading_position_survives_${name}_from_${place}`, async ({
      page,
    }) => {
      await pickLayout(page, "Một khung");
      await page.setViewportSize({ width: 1400, height: 260 });
      const text = editor(page, CHAPTER_12);
      await text.click();
      await page.keyboard.press("Control+End");
      await page.keyboard.type(" Nước lên.");
      const body = cell(page, 0).locator("[data-frame-body]");
      await scrollBody(body, top);
      if (away) {
        await page.getByRole("button", { name: "Tab mới" }).click();
        await page.getByRole("menuitem", { name: away }).click();
        await expect(text).toBeHidden();
      }
      for (const key of back) {
        await page.keyboard.press(key);
        if (key === "Control+w" && !away) {
          await expect(dialog(page)).toBeVisible();
        }
      }
      await expect(dialog(page)).toBeHidden();
      await expect(text).toBeFocused();
      expect(await body.evaluate((node) => node.scrollTop)).toBe(top);
      // Con trỏ vẫn ở chỗ cũ và gõ được ngay.
      await page.keyboard.type(" Đêm.");
      await expect(text).toContainText("Nước lên. Đêm.");
    });
  }
}

test("typing_after_moving_main_goes_to_new_main", async ({ page }) => {
  await page.keyboard.press("Control+t");
  await expect(cells(page)).toHaveCount(2);
  await openChapter11(page);
  await cell(page, 0).locator("[data-frame-body]").focus();
  await page.keyboard.press("Control+Shift+m");
  await dialog(page).getByRole("button", { name: "Lưu và chuyển" }).click();
  await expect(dialog(page)).toBeHidden();
  await expect(editor(page, CHAPTER_11)).toBeFocused();
  await page.keyboard.type("Trăng lên. ");
  await expect(editor(page, CHAPTER_11)).toContainText("Trăng lên.");
});

test("rename_without_edit_keeps_following_document_title", async ({ page }) => {
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  const input = page.getByRole("textbox", { name: "Tên tab" });
  await activeTab(page).dblclick();
  await input.press("Enter");
  await activeTab(page).dblclick();
  await input.blur();
  await cell(page, 1).getByRole("button", { name: "Đặt làm chính" }).click();
  await expect(activeTab(page)).toHaveAttribute(
    "title",
    /^Bên kia mùa nước lớn ·/,
  );
});

test("edit_and_swap_keep_visible_child", async ({ page }) => {
  await setAreaWidth(page, 1344);
  await pickLayout(page, "Ba cột");
  await openChapter11(page);
  await page.getByRole("button", { name: "Mở Ghi chép về Bến Gió" }).click();
  await pickLayout(page, "Hai cột");
  const children = page
    .getByRole("tablist", { name: "Tab con của khung cuối" })
    .getByRole("tab");
  // Ô cuối có hai tab con; đổi chỗ khung đang thấy phải đổi với ô đầu, không phải với tab con ẩn.
  await children.filter({ hasText: "Ghi chép" }).click();
  await expect(cell(page, 1)).toContainText("Tài liệu");
  await cell(page, 1)
    .getByRole("button", { name: /^Đổi chỗ/ })
    .click();
  await expect(cell(page, 0)).toContainText("Tài liệu");
  await expect(cell(page, 1)).toContainText(CHAPTER_12);
  await children.filter({ hasText: "Chương 11" }).click();
  await cell(page, 1)
    .getByRole("button", { name: /^Đổi chỗ/ })
    .click();
  await expect(cell(page, 0)).toContainText(CHAPTER_11);
  await expect(cell(page, 1)).toContainText("Tài liệu");
  await cell(page, 0).getByRole("button", { name: "Sửa ở đây" }).click();
  await expect(cell(page, 0)).toContainText(CHAPTER_11);
  await expect(cell(page, 1)).toContainText("Tài liệu");
  // Hẹp lại còn một khung thì khung giữ quyền sửa vẫn thấy.
  await setAreaWidth(page, 900);
  await expect(editor(page, CHAPTER_11)).toBeVisible();
});

test("swap_keeps_roles_scroll_and_undo", async ({ page }) => {
  const text = editor(page, CHAPTER_12);
  await text.click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Nước lên.");
  await pickLayout(page, "Hai cột");
  await openChapter11(page);
  await page.setViewportSize({ width: 1400, height: 300 });
  const body = page
    .getByRole("region", { name: /Chương 12/ })
    .locator("[data-frame-body]");
  await scrollBody(body, 40);
  await cell(page, 1)
    .getByRole("button", { name: /^Đổi chỗ/ })
    .click();
  await expect(cell(page, 0)).toContainText(CHAPTER_11);
  await expect(cell(page, 1)).toContainText(CHAPTER_12);
  expect(await body.evaluate((node) => node.scrollTop)).toBe(40);
  await expect(
    cell(page, 0).getByRole("button", { name: /^Đổi chỗ/ }),
  ).toBeFocused();
  await expectOneMain(page, CHAPTER_12);
  await text.focus();
  await page.keyboard.press("Control+z");
  await expect(text).not.toContainText("Nước lên.");
});

test("open_menu_lists_app_pages_once_each", async ({ page }) => {
  const plus = page.getByRole("button", { name: "Tab mới" });
  for (const name of ["Tìm kiếm", "Cài đặt", "Tìm kiếm"]) {
    await plus.click();
    await expect(page.getByRole("menu")).toContainText("Trang ứng dụng");
    await page.getByRole("menuitem", { name }).click();
    await expect(activeTab(page)).toHaveText(name);
    await expect(
      page.locator("[data-panel]:not([inert])").getByRole("heading", { name }),
    ).toBeVisible();
  }
  await expect(tabs(page)).toHaveCount(3);
});

test("twelve_tabs_at_840_overflow_into_quick_find", async ({ page }) => {
  await page.setViewportSize({ width: 840, height: 700 });
  for (let count = 2; count <= 12; count += 1) {
    await page.keyboard.press("Control+t");
  }
  const long = "Bên kia mùa nước lớn và những chuyến đò đêm";
  await activeTab(page).dblclick();
  await page.getByRole("textbox", { name: "Tên tab" }).fill(long);
  await page.keyboard.press("Enter");
  await expect(activeTab(page)).toHaveAttribute("title", long);
  // Cắt giữa: phần cuối của tên còn nguyên trong tab.
  const tail = activeTab(page).getByText("ò đêm", { exact: false });
  const tab = await activeTab(page).boundingBox();
  const end = await tail.last().boundingBox();
  expect(end.x + end.width).toBeLessThanOrEqual(tab.x + tab.width + 0.5);
  const overflow = await page
    .locator("[data-tab-strip]")
    .evaluate((node) => node.scrollWidth - node.clientWidth);
  expect(overflow).toBe(0);

  const more = page.getByRole("button", { name: /tab khác/ });
  await more.click();
  await page.getByRole("searchbox").fill("cau ben");
  await page.keyboard.press("Enter");
  // Tab đầu còn trên dải nên không có trong danh sách.
  await expect(page.getByText(/^Không có tên nào khớp/)).toBeVisible();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+1");
  await more.click();
  await page.getByRole("searchbox").fill("chuyen do");
  await page.keyboard.press("Enter");
  await expect(activeTab(page)).toHaveAttribute("title", long);
});

test("no_layout_overflows_frames_or_headers", async ({ page }) => {
  for (const name of [
    "Hai cột",
    "Ba cột",
    "Một lớn, hai chồng",
    "Hai trên, một dưới",
  ]) {
    await pickLayout(page, name);
    if (name === "Hai cột") await openChapter11(page);
    for (const width of [928, 1264]) {
      await setAreaWidth(page, width);
      const wide = await page
        .locator("[data-panel]:not([inert]) header, [data-frame-body]")
        .evaluateAll((nodes) =>
          nodes.filter((node) => node.scrollWidth > node.clientWidth + 1),
        );
      expect(wide).toHaveLength(0);
    }
  }
});

// nhóm: tool-rail
import { mkdir, readdir, rm, writeFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { createServer } from "vite";
import { copyAppWithProbe } from "./support/app-copy.js";

// Cột công cụ và bảng Ghi chú (phiếu P-B64), trên màn mẫu `#/p/tool-rail`.

const PAGE = "/#/p/tool-rail";
const area = (page) => page.locator("[data-writing]");
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết mẫu" });
const rail = (page) => page.getByRole("navigation", { name: "Công cụ viết" });
const toolButton = (page) =>
  rail(page).getByRole("button", { name: "Ghi chú", exact: true });
const lastToolButton = (page) =>
  rail(page).locator("[data-tool-button]").last();
const arrangeButton = (page) =>
  rail(page).getByRole("button", { name: "Sắp xếp và ẩn" });
const arrange = (page) => page.getByRole("dialog", { name: "Sắp xếp và ẩn" });
const panel = (page) => page.getByRole("region", { name: "Ghi chú" });
const grip = (page) => page.getByRole("separator");
const bigWindow = (page) => page.getByRole("dialog", { name: "Ghi chú" });
const noteRows = (scope) => scope.getByRole("listitem");
const newNote = (scope) => scope.getByRole("textbox", { name: "Ghi chú mới" });
const noteMenu = (scope, number) =>
  scope.getByRole("button", {
    name: `Lệnh của ghi chú · Đoạn ${number}`,
    exact: true,
  });
const box = async (locator) => {
  const result = await locator.boundingBox();
  expect(result).not.toBeNull();
  return result;
};

const open = async (page, query = "") => {
  await page.goto(`${PAGE}${query}`);
  await expect(editor(page)).toBeVisible();
  // Phông tới sau lúc đo thì chữ xuống dòng lại và dòng có con trỏ dời chỗ, dù bề rộng cột không đổi.
  await page.evaluate(() => document.fonts.ready);
};

// Đặt con trỏ vào giữa một đoạn bằng chuột, đọc lại từ vùng chọn của trang.
const putCaret = async (page, number) => {
  const paragraph = editor(page)
    .locator("p")
    .nth(number - 1);
  await paragraph.click();
  return caret(page);
};
const caret = (page) =>
  page.evaluate(() => {
    const { anchorNode, anchorOffset } = getSelection();
    const paragraph = anchorNode.parentElement.closest("p");
    const range = document.createRange();
    range.setStart(anchorNode, anchorOffset);
    const top = range.getBoundingClientRect().top;
    const frame = document
      .querySelector("[data-writing]")
      .getBoundingClientRect();
    return {
      paragraph:
        [...paragraph.parentElement.querySelectorAll("p")].indexOf(paragraph) +
        1,
      offset: anchorOffset,
      top: top - frame.top,
      seen: top >= frame.top && top < frame.bottom,
    };
  });

// Kéo tay kéo theo chiều ngang rồi thả.
const dragGrip = async (page, moved) => {
  const from = await box(grip(page));
  const x = from.x + from.width / 2;
  const y = from.y + from.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + moved / 2, y, { steps: 4 });
  await page.mouse.move(x + moved, y, { steps: 4 });
  await page.mouse.up();
};

test("the goal: open notes, add one at paragraph 4, widen, read in the large window, close", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 700 });
  await open(page);
  const before = await putCaret(page, 4);
  expect(before.paragraph).toBe(4);
  const wide = await box(area(page));

  await toolButton(page).click();
  await expect(toolButton(page)).toHaveAttribute("aria-pressed", "true");
  expect((await box(area(page))).width).toBe(wide.width - 280);
  await expect(panel(page).getByText("Gắn vào đoạn 4")).toBeVisible();
  await newNote(panel(page)).fill("Đèn chài màu gì?");
  await panel(page).getByRole("button", { name: "Thêm" }).click();
  await expect(newNote(panel(page))).toHaveValue("");
  await expect(newNote(panel(page))).toBeFocused();
  await expect(noteRows(panel(page)).nth(1)).toContainText("Đèn chài màu gì?");
  await expect(noteRows(panel(page)).nth(1)).toContainText("Đoạn 4");

  await dragGrip(page, -80);
  expect((await box(panel(page))).width).toBe(360);
  await panel(page)
    .getByRole("button", { name: "Lệnh của bảng Ghi chú" })
    .click();
  await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
  await expect(noteRows(bigWindow(page))).toHaveCount(4);
  await bigWindow(page)
    .getByRole("button", { name: "Về bảng bên cạnh" })
    .click();
  await toolButton(page).click();
  await expect(panel(page)).toHaveCount(0);
  await expect(toolButton(page)).toHaveAttribute("aria-pressed", "false");
  expect((await box(area(page))).width).toBe(wide.width);
});

for (const height of [420, 800]) {
  test(`the caret line stays put while the column opens, drags and closes at ${height}px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 900, height });
    await open(page);
    const start = await putCaret(page, 12);
    expect(start.paragraph).toBe(12);
    const same = async () => {
      // Bù chỗ đọc chạy ở khung hình sau khi bố cục đổi.
      await expect
        .poll(async () => Math.abs((await caret(page)).top - start.top))
        .toBeLessThan(2);
      const now = await caret(page);
      expect(now.seen).toBe(true);
      expect([now.paragraph, now.offset]).toEqual([
        start.paragraph,
        start.offset,
      ]);
    };
    await toolButton(page).click();
    await expect(panel(page)).toBeVisible();
    await same();
    await dragGrip(page, -140);
    await same();
    await dragGrip(page, 180);
    await same();
    await toolButton(page).click();
    await expect(panel(page)).toHaveCount(0);
    await same();
    // Gõ tiếp vào đúng chỗ cũ.
    await editor(page).focus();
    await page.keyboard.type("X");
    expect(await caret(page)).toMatchObject({
      paragraph: start.paragraph,
      offset: start.offset + 1,
    });
  });
}

test("with the caret out of sight the text at the top edge stays", async ({
  page,
}) => {
  await page.setViewportSize({ width: 900, height: 600 });
  await open(page);
  await putCaret(page, 1);
  // Đặt đầu đoạn 9 đúng mép trên để dòng ở mép là chữ đầu đoạn, không đổi khi xuống dòng lại.
  const top = () =>
    editor(page)
      .locator("p")
      .nth(8)
      .evaluate((paragraph) => {
        const frame = paragraph.closest("[data-writing]");
        return (
          paragraph.getBoundingClientRect().top -
          frame.getBoundingClientRect().top
        );
      });
  const offset = await top();
  await area(page).evaluate((element, by) => (element.scrollTop += by), offset);
  expect(Math.abs(await top())).toBeLessThan(2);
  await page.evaluate(() => new Promise(requestAnimationFrame));
  await toolButton(page).click();
  await expect(panel(page)).toBeVisible();
  await expect.poll(async () => Math.abs(await top())).toBeLessThan(2);
});

test("geometry: column 280 by default and 240 to 420, rail 64, buttons at least 40", async ({
  page,
}, testInfo) => {
  await page.setViewportSize({ width: 840, height: 700 });
  await open(page);
  const sample = page.locator("[data-footprint]");
  await expect(sample).toHaveAttribute("data-footprint", "64");
  const railBox = await box(rail(page));
  expect(railBox.width).toBe(64);
  expect(railBox.x + railBox.width).toBe(840);
  for (const button of await rail(page).getByRole("button").all()) {
    const size = await box(button);
    expect(size.width).toBeGreaterThanOrEqual(40);
    expect(size.height).toBeGreaterThanOrEqual(40);
  }

  await toolButton(page).click();
  expect((await box(panel(page))).width).toBe(280);
  await expect(sample).toHaveAttribute("data-footprint", "344");
  const at280 = (await box(area(page))).width;
  await dragGrip(page, -400);
  expect((await box(panel(page))).width).toBe(420);
  await expect(sample).toHaveAttribute("data-footprint", "484");
  const at420 = (await box(area(page))).width;
  expect(at280 - at420).toBe(140);
  testInfo.annotations.push({
    type: "writing width at 840px",
    description: `${at280} / ${at420}`,
  });
  await dragGrip(page, 400);
  expect((await box(panel(page))).width).toBe(240);
  expect(
    await page.evaluate(
      () =>
        document.querySelector("[data-scroll-pane]").scrollWidth -
        document.querySelector("[data-scroll-pane]").clientWidth,
    ),
  ).toBe(0);
});

for (const { nav, wider, narrower, sign } of [
  { nav: "left", wider: "ArrowLeft", narrower: "ArrowRight", sign: -1 },
  { nav: "right", wider: "ArrowRight", narrower: "ArrowLeft", sign: 1 },
]) {
  test(`navigation on the ${nav}: the column is opposite and the grip follows`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 700 });
    await open(page, nav === "right" ? "?nav=right" : "");
    await toolButton(page).click();
    const [writing, column, buttons, handle] = await Promise.all(
      [area(page), panel(page), rail(page), grip(page)].map(box),
    );
    if (nav === "left") {
      expect(column.x).toBe(writing.x + writing.width);
      expect(buttons.x).toBe(column.x + column.width);
      expect(handle.x - column.x).toBeLessThanOrEqual(1);
    } else {
      expect(column.x).toBe(buttons.x + buttons.width);
      expect(writing.x).toBe(column.x + column.width);
      const gap = column.x + column.width - (handle.x + handle.width);
      expect(gap).toBeLessThanOrEqual(1);
    }

    await dragGrip(page, sign * 40);
    await expect(grip(page)).toHaveAttribute("aria-valuenow", "320");
    await grip(page).focus();
    await page.keyboard.press(wider);
    await expect(grip(page)).toHaveAttribute("aria-valuenow", "330");
    await page.keyboard.press(narrower);
    await page.keyboard.press(narrower);
    await expect(grip(page)).toHaveAttribute("aria-valuenow", "310");
    await page.keyboard.press("End");
    await page.keyboard.press(wider);
    await expect(grip(page)).toHaveAttribute("aria-valuenow", "420");
    await page.keyboard.press("Home");
    await page.keyboard.press(narrower);
    await expect(grip(page)).toHaveAttribute("aria-valuenow", "240");
    expect((await box(panel(page))).width).toBe(240);
  });
}

test("a drag ends with the pointer and other buttons do not start one", async ({
  page,
}) => {
  await open(page);
  await toolButton(page).click();
  await dragGrip(page, -40);
  await page.mouse.move(300, 300);
  await expect(grip(page)).toHaveAttribute("aria-valuenow", "320");
  const at = await box(grip(page));
  await page.mouse.move(at.x + 2, at.y + 200);
  await page.mouse.down({ button: "right" });
  await page.mouse.move(at.x - 60, at.y + 200);
  await page.mouse.up({ button: "right" });
  await expect(grip(page)).toHaveAttribute("aria-valuenow", "320");
});

test("hiding the open tool closes it and focuses the arrange button", async ({
  page,
}) => {
  await open(page);
  await toolButton(page).click();
  await arrangeButton(page).click();
  // Lớp nổi mở trên bảng, bảng vẫn mở bên dưới.
  await expect(arrange(page)).toBeVisible();
  await expect(panel(page)).toBeVisible();
  const show = arrange(page).getByRole("checkbox", {
    name: "Hiện Ghi chú ở cột công cụ",
  });
  await expect(show).toBeChecked();
  await show.click();
  await expect(panel(page)).toHaveCount(0);
  await expect(toolButton(page)).toHaveCount(0);
  await expect(arrangeButton(page)).toBeFocused();

  // Ẩn hết thì nút «Sắp xếp và ẩn» vẫn còn để đưa công cụ trở lại; bảng không tự mở.
  await page.keyboard.press("Enter");
  await expect(show).not.toBeChecked();
  await show.click();
  await expect(toolButton(page)).toHaveAttribute("aria-pressed", "false");
  await expect(arrange(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(arrange(page)).toBeHidden();
  await expect(arrangeButton(page)).toBeFocused();
});

for (const nav of ["left", "right"]) {
  test(`Tab past either end of the arrange layer closes it, navigation on the ${nav}`, async ({
    page,
  }) => {
    await open(page, nav === "right" ? "?nav=right" : "");
    await toolButton(page).click();
    await arrangeButton(page).click();
    // Nút cuối là chỗ cuối của trang: Tab rời trang nên không có phần tử nào nhận focus.
    const last = arrange(page).getByRole("button", { name: "Đặt lại thứ tự" });
    await last.focus();
    await page.keyboard.press("Shift+Tab");
    await expect(arrange(page)).toBeVisible();
    await page.keyboard.press("Tab");
    await expect(last).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(arrange(page)).toBeHidden();
    await expect(panel(page)).toBeVisible();

    // Lùi khỏi nút đầu: về nút đã mở, lớp còn mở và Esc vẫn đóng được; lùi tiếp thì đóng.
    await arrangeButton(page).click();
    await expect(arrange(page).getByRole("button").first()).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(arrangeButton(page)).toBeFocused();
    await expect(arrange(page)).toBeVisible();
    await page.keyboard.press("Shift+Tab");
    await expect(arrange(page)).toBeHidden();
    await expect(lastToolButton(page)).toBeFocused();
  });
}

test("Ctrl+Shift+L closes and reopens the column without taking the caret", async ({
  page,
}) => {
  await open(page);
  await putCaret(page, 4);
  await page.keyboard.press("Control+Shift+L");
  await expect(panel(page)).toBeVisible();
  await expect(toolButton(page)).toHaveAttribute(
    "title",
    "Ghi chú · bấm để đóng (Ctrl+Shift+L)",
  );
  await expect(editor(page)).toBeFocused();
  await page.keyboard.press("Control+Shift+L");
  await expect(panel(page)).toHaveCount(0);
  await expect(toolButton(page)).toHaveAttribute("title", "Ghi chú");
  await expect(editor(page)).toBeFocused();

  // Focus đang ở trong bảng thì về nút trên ray, không rơi mất.
  await page.keyboard.press("Control+Shift+L");
  await newNote(panel(page)).fill("gõ dở");
  await page.keyboard.press("Control+Alt+Shift+L");
  await expect(panel(page)).toBeVisible();
  await page.keyboard.press("Control+Shift+L");
  await expect(panel(page)).toHaveCount(0);
  await expect(toolButton(page)).toBeFocused();

  // Cửa sổ lớn đang mở thì phím không đổi cột bên dưới.
  await page.keyboard.press("Control+Shift+L");
  await expect(newNote(panel(page))).toHaveValue("gõ dở");
  await panel(page)
    .getByRole("button", { name: "Lệnh của bảng Ghi chú" })
    .click();
  await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
  await page.keyboard.press("Control+Shift+L");
  await expect(bigWindow(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(panel(page)).toBeVisible();

  // Ẩn hết công cụ thì phím không mở gì.
  await arrangeButton(page).click();
  await arrange(page)
    .getByRole("checkbox", { name: "Hiện Ghi chú ở cột công cụ" })
    .click();
  await page.keyboard.press("Control+Shift+L");
  await expect(panel(page)).toHaveCount(0);
});

test("the rail has its own background and a rule above the fixed button", async ({
  page,
}) => {
  await open(page);
  await toolButton(page).click();
  for (const theme of ["sys", "sang", "nga", "dong_co", "giay_am", "dark"]) {
    // `sang` không theo Windows: thử khi máy tối, vì ở máy sáng nó luôn trùng `sys` (P-B90).
    await page.emulateMedia({
      colorScheme: theme === "sang" ? "dark" : "light",
    });
    await page.evaluate(
      (value) => (document.documentElement.dataset.chuDe = value),
      theme,
    );
    const colors = await Promise.all(
      [rail(page), panel(page), area(page)].map((locator) =>
        locator.evaluate(
          (element) => getComputedStyle(element).backgroundColor,
        ),
      ),
    );
    expect(new Set(colors).size, `${theme}: ${colors}`).toBe(3);
  }
  const rule = await box(page.locator("[data-rail-rule]"));
  expect([rule.width, rule.height]).toEqual([32, 1]);
  const last = await box(toolButton(page));
  expect(rule.y).toBeGreaterThanOrEqual(last.y + last.height);
  expect((await box(arrangeButton(page))).y).toBeGreaterThan(rule.y);
});

test("the header closes the panel back to its rail button", async ({
  page,
}) => {
  await open(page);
  await toolButton(page).click();
  await page.getByRole("button", { name: "Đóng bảng Ghi chú" }).click();
  await expect(panel(page)).toHaveCount(0);
  await expect(toolButton(page)).toBeFocused();
});

test("Esc in the large window returns to the same scroll place and button", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 600 });
  await open(page, "?state=many");
  await toolButton(page).click();
  await expect(noteRows(panel(page))).toHaveCount(100);
  const body = page.locator("[data-tool-body]");
  await body.evaluate((element) => (element.scrollTop = 900));
  const opener = panel(page).getByRole("button", {
    name: "Lệnh của bảng Ghi chú",
  });
  await opener.click();
  await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
  expect((await box(bigWindow(page))).width).toBe(640);
  await expect(noteRows(bigWindow(page))).toHaveCount(100);

  // Esc khi đang sửa chỉ bỏ phần sửa.
  await noteMenu(bigWindow(page), 1).first().click();
  await page.getByRole("menuitem", { name: "Sửa" }).click();
  await page.keyboard.type(" bỏ");
  await page.keyboard.press("Escape");
  await expect(bigWindow(page)).toBeVisible();
  await expect(bigWindow(page).getByText(" bỏ")).toHaveCount(0);
  await expect(noteMenu(bigWindow(page), 1).first()).toBeFocused();

  await page.keyboard.press("Escape");
  await expect(bigWindow(page)).toHaveCount(0);
  await expect(opener).toBeFocused();
  expect(await body.evaluate((element) => element.scrollTop)).toBe(900);
});

test("notes are listed by paragraph and follow edits of the text", async ({
  page,
}) => {
  await open(page);
  await toolButton(page).click();
  const places = noteRows(panel(page)).locator("small");
  await expect(places).toHaveText(["Đoạn 4", "Đoạn 9", "Đoạn 13"]);
  // Tách đoạn 1 làm hai: neo theo id nên số đoạn tăng, ghi chú không đổi chủ.
  await putCaret(page, 1);
  await page.keyboard.press("Enter");
  await expect(places).toHaveText(["Đoạn 5", "Đoạn 10", "Đoạn 14"]);
  // Xóa cả bản văn: ghi chú còn nguyên, lệnh tới chỗ gắn bị tắt.
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.press("Delete");
  await expect(places.filter({ hasText: "Đoạn đã bị xóa" })).not.toHaveCount(0);
  await expect(noteRows(panel(page))).toHaveCount(3);
  await noteRows(panel(page)).last().getByRole("button").click();
  await expect(
    page.getByRole("menuitem", { name: "Tới chỗ gắn ghi chú" }),
  ).toHaveAttribute("aria-disabled", "true");
});

test("blank notes cannot be saved, long ones keep their paragraphs", async ({
  page,
}) => {
  await open(page, "?state=first");
  await toolButton(page).click();
  await expect(panel(page).getByText(/^Chưa có ghi chú/)).toBeVisible();
  const add = panel(page).getByRole("button", { name: "Thêm" });
  await newNote(panel(page)).fill(" \n  ");
  await expect(add).toBeDisabled();
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(noteRows(panel(page))).toHaveCount(0);

  await newNote(panel(page)).fill("Một\n\nHai  ");
  await page.keyboard.press("ControlOrMeta+Enter");
  const text = noteRows(panel(page)).first().locator("p");
  expect(await text.evaluate((element) => element.innerText)).toBe(
    "Một\n\nHai",
  );

  await noteMenu(panel(page), 1).click();
  await page.getByRole("menuitem", { name: "Sửa" }).click();
  const field = panel(page).getByRole("textbox", { name: /^Sửa ghi chú/ });
  await expect(field).toBeFocused();
  await field.fill("  ");
  await expect(panel(page).getByRole("button", { name: "Lưu" })).toBeDisabled();
  await field.fill("Ba");
  await panel(page).getByRole("button", { name: "Lưu" }).click();
  await expect(text).toHaveText("Ba");
  await expect(noteMenu(panel(page), 1)).toBeFocused();
});

test("editing another note first keeps the text of the one being edited", async ({
  page,
}) => {
  await open(page);
  await toolButton(page).click();
  const rows = noteRows(panel(page));
  const field = panel(page).getByRole("textbox", { name: /^Sửa ghi chú/ });
  const edit = async (number) => {
    await noteMenu(panel(page), number).click();
    await page.getByRole("menuitem", { name: "Sửa" }).click();
  };
  await edit(4);
  await field.fill("Nước ròng lúc mấy giờ?");
  await edit(9);
  await expect(field).toHaveCount(1);
  await expect(field).toHaveValue("Thằng Tư chưa biết lá thư.");
  await expect(rows.first()).toContainText("Nước ròng lúc mấy giờ?");
  // Xóa hết chữ rồi sửa ghi chú khác: không lưu ghi chú rỗng, chữ cũ còn nguyên.
  await field.fill("  ");
  await edit(4);
  await expect(field).toHaveValue("Nước ròng lúc mấy giờ?");
  await expect(rows.nth(1)).toContainText("Thằng Tư chưa biết lá thư.");
});

test("selecting the whole text keeps the paragraph the caret was in", async ({
  page,
}) => {
  await open(page);
  await toolButton(page).click();
  await putCaret(page, 6);
  await expect(panel(page).getByText("Gắn vào đoạn 6")).toBeVisible();
  await page.keyboard.press("ControlOrMeta+A");
  await expect(panel(page).getByText("Gắn vào đoạn 6")).toBeVisible();
  await newNote(panel(page)).fill("Cả bài");
  await panel(page).getByRole("button", { name: "Thêm" }).click();
  await expect(noteRows(panel(page)).nth(1)).toContainText("Đoạn 6");
  // Đoạn đã nhớ mất rồi thì theo con trỏ.
  await editor(page).focus();
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.type("Mới");
  await expect(panel(page).getByText("Gắn vào đoạn 1")).toBeVisible();
});

for (const from of ["panel", "large window"]) {
  test(`going to the paragraph from the ${from} puts the caret there`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1000, height: 500 });
    await open(page);
    await toolButton(page).click();
    let scope = panel(page);
    if (from === "large window") {
      await panel(page)
        .getByRole("button", { name: "Lệnh của bảng Ghi chú" })
        .click();
      await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
      scope = bigWindow(page);
    }
    await noteMenu(scope, 13).click();
    await page.getByRole("menuitem", { name: "Tới chỗ gắn ghi chú" }).click();
    await expect(bigWindow(page)).toHaveCount(0);
    await expect(editor(page)).toBeFocused();
    expect(await caret(page)).toMatchObject({
      paragraph: 13,
      offset: 0,
      seen: true,
    });
    // Mở lại cửa sổ lớn được sau khi đã rời nó giữa chừng.
    await panel(page)
      .getByRole("button", { name: "Lệnh của bảng Ghi chú" })
      .click();
    await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
    await expect(bigWindow(page)).toBeVisible();
  });
}

test("text being typed survives the large window and closing the column", async ({
  page,
}) => {
  await open(page);
  await toolButton(page).click();
  await newNote(panel(page)).fill("đang gõ dở");
  await panel(page)
    .getByRole("button", { name: "Lệnh của bảng Ghi chú" })
    .click();
  await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
  await expect(newNote(bigWindow(page))).toHaveValue("đang gõ dở");
  await newNote(bigWindow(page)).fill("gõ tiếp");
  await bigWindow(page)
    .getByRole("button", { name: "Về bảng bên cạnh" })
    .click();
  await expect(newNote(panel(page))).toHaveValue("gõ tiếp");
  await toolButton(page).click();
  await toolButton(page).click();
  await expect(newNote(panel(page))).toHaveValue("gõ tiếp");
});

test("a read-only vault shows notes without any way to change them", async ({
  page,
}) => {
  await open(page, "?state=read_only");
  await toolButton(page).click();
  await expect(noteRows(panel(page))).toHaveCount(3);
  await expect(newNote(panel(page))).toHaveCount(0);
  await expect(editor(page)).toHaveAttribute("contenteditable", "false");
  await noteMenu(panel(page), 4).click();
  await expect(page.getByRole("menuitem", { name: "Sửa" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
});

test("the notes tool also opens on its own in the catalogue", async ({
  page,
}) => {
  await page.goto("/#/p/notes");
  const frame = page.locator("[data-feature-frame]");
  await expect(noteRows(frame)).toHaveCount(3);
  await noteMenu(frame, 4).click();
  await expect(page.getByRole("menuitem")).toHaveText(["Sửa"]);
});

test.describe("other registered tools", () => {
  let copy;
  let server;
  let url;

  // Hai màn `tool` của một thư mục khác; không sửa tệp nào của ray.
  test.beforeAll(async () => {
    copy = await copyAppWithProbe();
    // Chỉ giữ ray và Ghi chú: bảng mẫu của phiếu khác cũng lên ray, danh sách nút dưới đây sẽ đổi theo từng phiếu.
    const features = `${copy.root}/src/lib/features`;
    for (const name of await readdir(features))
      if (name !== "tool-rail")
        await rm(`${features}/${name}/register.sample.ts`, { force: true });
    const folder = `${copy.root}/src/lib/features/more-tools`;
    await mkdir(folder, { recursive: true });
    await writeFile(
      `${folder}/vi.json`,
      JSON.stringify({
        "more_tools.versions": "Phiên bản",
        "more_tools.versions_short": "Bản",
        "more_tools.docs": "Tài liệu",
      }),
    );
    await writeFile(
      `${folder}/Empty.svelte`,
      `<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  let { onback }: FeatureViewProps = $props();
</script>
<p data-other-tool>tool</p>
<button data-other-done onclick={onback}>done</button>
`,
    );
    await writeFile(
      `${folder}/register.sample.ts`,
      `import type { FeatureView } from "../../shell/registry";
import Empty from "./Empty.svelte";
export default [
  { id: "versions", place: "tool", titleKey: "more_tools.versions", shortKey: "more_tools.versions_short", iconPath: "M6 3v12", order: 60, component: Empty },
  { id: "docs", place: "tool", titleKey: "more_tools.docs", order: 10, component: Empty },
] satisfies readonly FeatureView[];
`,
    );
    server = await createServer({
      root: copy.root,
      configFile: `${copy.root}/vite.config.ts`,
      logLevel: "error",
      server: { port: 0, strictPort: false, hmr: false, watch: null },
    });
    await server.listen();
    url = `http://127.0.0.1:${server.httpServer.address().port}${PAGE}`;
  });
  test.afterAll(async () => {
    await server?.close();
    await copy?.remove();
  });

  test("appear in order with their icon and short label; the shell demo does not", async ({
    page,
  }) => {
    await page.goto(url);
    const buttons = page.locator("[data-tool-button] span");
    await expect(buttons).toHaveText(["Tài liệu", "Ghi chú", "Bản"]);
    const versions = rail(page).getByRole("button", { name: "Phiên bản" });
    await expect(versions).toHaveAttribute("title", "Phiên bản");
    await expect(versions.locator("path")).toHaveAttribute("d", "M6 3v12");

    // Mỗi lúc một bảng.
    await toolButton(page).click();
    await versions.click();
    await expect(page.locator("[data-other-tool]")).toBeVisible();
    await expect(panel(page)).toHaveCount(0);
    await expect(rail(page).locator("[aria-pressed=true]")).toHaveCount(1);
  });

  for (const from of ["panel", "large window"]) {
    test(`a tool that goes back from the ${from} closes everything it opened`, async ({
      page,
    }) => {
      await page.goto(url);
      const versions = rail(page).getByRole("button", { name: "Phiên bản" });
      await versions.click();
      const done = page.locator("[data-other-done]");
      if (from === "large window") {
        await page
          .getByRole("button", { name: "Lệnh của bảng Phiên bản" })
          .click();
        await page.getByRole("menuitem", { name: "Mở cửa sổ lớn" }).click();
        await page.locator("dialog[open] [data-other-done]").click();
      } else await done.click();
      await expect(page.locator("dialog[open]")).toHaveCount(0);
      await expect(done).toHaveCount(0);
      await expect(versions).toHaveAttribute("aria-pressed", "false");
      await expect(versions).toBeFocused();
      // Phím mở lại đúng công cụ vừa đóng, không phải công cụ đầu ray.
      await page.keyboard.press("Control+Shift+L");
      await expect(versions).toHaveAttribute("aria-pressed", "true");
      await expect(page.locator("dialog[open]")).toHaveCount(0);
    });
  }

  test("can be reordered by keyboard, hidden and reset", async ({ page }) => {
    await page.goto(url);
    const buttons = page.locator("[data-tool-button] span");
    await arrangeButton(page).focus();
    await page.keyboard.press("Enter");
    const up = arrange(page).getByRole("button", { name: "Đưa Phiên bản lên" });
    await up.focus();
    await page.keyboard.press("Enter");
    await expect(up).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(buttons).toHaveText(["Bản", "Tài liệu", "Ghi chú"]);
    await expect(up).toBeFocused();
    await expect(up).toHaveAttribute("aria-disabled", "true");
    await page.keyboard.press("Enter");
    await expect(buttons).toHaveText(["Bản", "Tài liệu", "Ghi chú"]);

    await arrange(page)
      .getByRole("button", { name: "Đưa Phiên bản xuống" })
      .click();
    await expect(buttons).toHaveText(["Tài liệu", "Bản", "Ghi chú"]);
    // Ẩn một công cụ không mở: lớp nổi vẫn mở để ẩn tiếp.
    await arrange(page)
      .getByRole("checkbox", { name: "Hiện Tài liệu ở cột công cụ" })
      .click();
    await expect(buttons).toHaveText(["Bản", "Ghi chú"]);
    await expect(arrange(page)).toBeVisible();
    await arrange(page).getByRole("button", { name: "Đặt lại thứ tự" }).click();
    await expect(buttons).toHaveText(["Tài liệu", "Ghi chú", "Bản"]);
  });
});

// P-E56 ca 14: nền rê làm nhãn mờ đi, nên chữ đậm lên theo. Số đo in ra để ghi Bàn giao.
for (const theme of ["sang", "giay_am", "nga", "dong_co"])
  test(
    `P-E56 case 14 a hovered tool label stays readable in ${theme}`,
    { tag: theme === "sang" ? [] : "@lap" },
    async ({ page }, testInfo) => {
      await open(page);
      await page.evaluate((value) => {
        document.documentElement.dataset.chuDe = value;
      }, theme);
      const tool = rail(page).getByRole("button", { name: "Ghi chú" });
      await tool.hover();
      const ratio = await tool.evaluate((element) => {
        const canvas = document.createElement("canvas");
        const context = canvas.getContext("2d", { willReadFrequently: true });
        const layers = [];
        for (let node = element; node; node = node.parentElement)
          layers.unshift(getComputedStyle(node).backgroundColor);
        const paint = (color) => {
          context.fillStyle = color;
          context.fillRect(0, 0, 1, 1);
          return context.getImageData(0, 0, 1, 1).data;
        };
        const luminance = ([...rgba]) =>
          rgba.slice(0, 3).reduce((sum, channel, index) => {
            const value = channel / 255;
            const linear =
              value <= 0.04045
                ? value / 12.92
                : ((value + 0.055) / 1.055) ** 2.4;
            return sum + linear * [0.2126, 0.7152, 0.0722][index];
          }, 0);
        paint("white");
        let background;
        for (const color of layers) background = paint(color);
        const base = luminance(background);
        const ink = luminance(
          paint(getComputedStyle(element.querySelector("span")).color),
        );
        return (Math.max(base, ink) + 0.05) / (Math.min(base, ink) + 0.05);
      });
      testInfo.annotations.push({ type: "contrast", description: `${ratio}` });
      console.log(`contrast ${theme} ${ratio.toFixed(2)}`);
      expect(ratio).toBeGreaterThanOrEqual(4.5);
    },
  );

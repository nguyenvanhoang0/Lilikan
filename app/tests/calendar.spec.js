// nhóm: calendar
import { expect, test } from "@playwright/test";

// Màn Bộ lịch trên dữ liệu mẫu (phiếu P-E22).

const UNKNOWN = "Bản mẫu chưa tính được lịch này";
const NIGHT = "ngày 276, 22 giờ";
const AT_24_HOURS = "ngày 11 tháng 10 năm 1, 22:00";
const TOO_SHORT = "Năm ngắn hơn tổng 12 tháng.";
const MONTHS_TOO_LONG = "Tổng 12 tháng là 365 ngày, dài hơn năm 300 ngày.";
const DAY_HOURS = "Một ngày bằng bao nhiêu giờ";
const YEAR_DAYS = "Một năm bằng bao nhiêu ngày";
const FEBRUARY = "Độ dài tháng 2, tính bằng ngày";

const root = (page) => page.locator("[data-calendar]");
const editor = (page) => page.locator("[data-calendar-editor]");
const field = (page, name) =>
  editor(page).getByRole("textbox", { name, exact: true });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const card = (scope, name) => scope.getByRole("button", { name });
const reading = (page) => page.locator("[data-reading]");
const worldTime = (page) => page.locator("[data-world-time]");
const lane = (page) => page.locator("[data-lane]");
const toast = (page) => page.locator("[data-toast]");
const dialog = (page) => page.getByRole("dialog");
const undo = (page) => button(toast(page), "Hoàn tác").click();
// Tên các bậc theo thứ tự trên bảng sửa, gồm cả bậc bảng.
const levelNames = (page) =>
  editor(page)
    .getByRole("textbox", { name: /^Tên bậc / })
    .evaluateAll((inputs) => inputs.map((input) => input.value));

async function open(page, query = "") {
  await page.goto(`/#/p/calendar${query ? `?${query}` : ""}`);
  await expect(root(page)).toBeVisible();
}

async function enter(page, name, text) {
  await field(page, name).fill(text);
  await field(page, name).press("Enter");
}

// Ô báo lỗi đúng cách: trình đọc màn hình đọc câu lỗi như mô tả của ô.
async function expectRefused(page, name, text, message) {
  await expect(field(page, name)).toHaveAttribute("aria-invalid", "true");
  await expect(field(page, name)).toHaveAccessibleDescription(message);
  await expect(field(page, name)).toHaveValue(text);
  // Thông báo của lượt trước có thể còn đó; không được có thông báo đã lưu.
  await expect(toast(page).filter({ hasText: "Đã đổi" })).toHaveCount(0);
}

const composing = (locator, key) =>
  locator.evaluate(
    (node, pressed) =>
      node.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: pressed,
          keyCode: 229,
          isComposing: true,
          bubbles: true,
          cancelable: true,
        }),
      ),
    key,
  );

test.describe("reading at the cursor", () => {
  test("a twenty-hour day changes the reading and leaves the scene alone", async ({
    page,
  }) => {
    await open(page);
    await expect(page.locator("[data-cursor-scene]")).toHaveText(
      "Đêm trước khi đi",
    );
    await expect(worldTime(page)).toHaveText(NIGHT);
    await expect(reading(page)).toHaveText(AT_24_HOURS);

    await enter(page, DAY_HOURS, "20");
    await expect(reading(page)).toHaveText("ngày 8 tháng 12 năm 1, 02:00");
    await expect(worldTime(page)).toHaveText(NIGHT);
    await expect(lane(page)).toContainText("8/12/1");

    await undo(page);
    await expect(reading(page)).toHaveText(AT_24_HOURS);
    await expect(field(page, DAY_HOURS)).toHaveValue("24");
  });

  test("a number outside the table never shows the old reading", async ({
    page,
  }) => {
    await open(page);
    await enter(page, DAY_HOURS, "21");
    await expect(reading(page)).toHaveText(UNKNOWN);
    await expect(lane(page)).toHaveText(UNKNOWN);
    await expect(field(page, DAY_HOURS)).toHaveValue("21");
  });

  test("a position with seconds reads the same as one without", async ({
    page,
  }) => {
    await open(page, "case=greg");
    // Bảng mẫu không có giây; vị trí đầy đủ của lõi thì có.
    const texts = await page.evaluate(async () => {
      const { readingText, shortReading } =
        await import("/src/lib/features/calendar/labels.ts");
      const { TEMPLATES } =
        await import("/src/lib/features/calendar/templates.ts");
      const calendar = { levels: TEMPLATES.greg };
      const position = { nam: 1, thang: 10, ngay: 3, gio: 22, phut: 0 };
      return [position, { ...position, giay: 0 }].map((value) => [
        readingText(calendar, value),
        shortReading(calendar, value),
      ]);
    });
    const expected = ["ngày 3 tháng 10 năm 1, 22:00", "3/10/1"];
    expect(texts).toEqual([expected, expected]);
  });

  test("the cursor walks the seven scenes by button and by key", async ({
    page,
  }) => {
    await open(page);
    const scenes = page.getByRole("radiogroup", {
      name: "Đặt con trỏ ở cảnh",
    });
    await expect(scenes.getByRole("radio")).toHaveCount(7);
    const previous = button(page, "Lùi về cảnh trước");
    await previous.click();
    await expect(worldTime(page)).toHaveText("ngày 209, 20 giờ 10 phút");
    await expect(reading(page)).toHaveText("ngày 3 tháng 8 năm 1, 20:10");
    // Hết đường thì nút mờ nhưng còn giữ focus.
    await expect(previous).toHaveAttribute("aria-disabled", "true");
    await expect(previous).toBeFocused();

    await scenes.getByRole("radio", { checked: true }).focus();
    await page.keyboard.press("End");
    await expect(scenes.getByRole("radio").last()).toBeFocused();
    await expect(reading(page)).toHaveText("ngày 14 tháng 10 năm 1, 05:00");
    await page.keyboard.press("ArrowLeft");
    await expect(reading(page)).toHaveText("ngày 13 tháng 10 năm 1, 04:40");
  });
});

test.describe("seven edits, each with undo", () => {
  test("calendar name and level name", async ({ page }) => {
    await open(page);
    await enter(page, "Tên lịch", "  Lịch con nước ");
    await expect(
      lane(page).locator("xpath=preceding-sibling::*[1]"),
    ).toContainText("Lịch con nước");
    await undo(page);
    await expect(field(page, "Tên lịch")).toHaveValue("Lịch bến");

    await enter(page, "Tên bậc tháng", "tuần trăng");
    await expect(reading(page)).toHaveText(
      "ngày 11 tuần trăng 10 năm 1, 22:00",
    );
    await undo(page);
    await expect(reading(page)).toHaveText(AT_24_HOURS);
  });

  test("blank names are refused under the field", async ({ page }) => {
    await open(page);
    await enter(page, "Tên lịch", "   ");
    await expectRefused(
      page,
      "Tên lịch",
      "   ",
      "Tên lịch không được để trống.",
    );
    await enter(page, "Tên bậc năm", "");
    await expectRefused(
      page,
      "Tên bậc năm",
      "",
      "Tên bậc không được để trống.",
    );
    await expect(page.locator("[data-reading]")).toHaveText(AT_24_HOURS);
  });

  test("part length and the part that takes the remainder", async ({
    page,
  }) => {
    await open(page, "case=greg");
    await expect(reading(page)).toHaveText("ngày 3 tháng 10 năm 1, 22:00");
    await enter(page, FEBRUARY, "27");
    await expect(reading(page)).toHaveText(UNKNOWN);
    await undo(page);
    await expect(field(page, FEBRUARY)).toHaveValue("28");
    await expect(reading(page)).toHaveText("ngày 3 tháng 10 năm 1, 22:00");

    const rest = (month) =>
      button(editor(page), `Dồn phần dư vào tháng ${month}`);
    const pressed = editor(page).locator(".rest[aria-pressed=true]");
    await rest(12).click();
    await expect(pressed).toHaveCount(1);
    await expect(rest(12)).toHaveAttribute("aria-pressed", "true");
    await expect(rest(12)).toBeFocused();
    await undo(page);
    await expect(pressed).toHaveCount(1);
    await expect(rest(2)).toHaveAttribute("aria-pressed", "true");
  });

  test("leap years show only where the count is whole", async ({ page }) => {
    await open(page);
    await expect(editor(page).getByRole("radio")).toHaveCount(0);
    await open(page, "case=greg");
    const leap = page.getByRole("radiogroup", { name: "Nhuận của năm" });
    const option = (name) => leap.getByRole("radio", { name, exact: true });
    await expect(option("4 · bỏ 100 · giữ 400")).toBeChecked();
    await option("Mỗi 4 thêm 1").check();
    await expect(option("Mỗi 4 thêm 1")).toBeChecked();
    await undo(page);
    await expect(option("4 · bỏ 100 · giữ 400")).toBeChecked();
  });

  test("a leap rule still in force shows on a fractional year until removed", async ({
    page,
  }) => {
    await open(page, "case=greg");
    const leap = page.getByRole("radiogroup", { name: "Nhuận của năm" });
    const note = editor(page).getByText(
      "Quy tắc nhuận vẫn đang được tính. Chọn Không để bỏ.",
    );
    await expect(leap).toBeVisible();
    await expect(note).toHaveCount(0);
    await enter(page, YEAR_DAYS, "365,5");
    await expect(leap).toBeVisible();
    await expect(note).toBeVisible();

    // Hàng biến mất ngay nên `check()` không còn ô để đọc lại.
    await leap.getByRole("radio", { name: "Không nhuận" }).click();
    await expect(leap).toHaveCount(0);
    await expect(note).toHaveCount(0);
    // Hàng vừa bấm biến mất thì focus về ô số của bậc đó, không rơi ra đầu trang.
    await expect(field(page, YEAR_DAYS)).toBeFocused();
    await undo(page);
    await expect(note).toBeVisible();
  });

  test("the anchor takes a day, a time before zero and the cursor", async ({
    page,
  }) => {
    await open(page);
    const current = editor(page).getByText(/^Lịch bắt đầu đếm từ/);
    await enter(page, "Ngày", "2");
    await expect(reading(page)).toHaveText("ngày 10 tháng 10 năm 1, 22:00");
    await undo(page);
    await expect(field(page, "Ngày")).toHaveValue("1");
    await expect(reading(page)).toHaveText(AT_24_HOURS);

    await enter(page, "Giờ", "24");
    await expectRefused(page, "Giờ", "24", "Giờ là số nguyên từ 0 đến 23.");
    // Lưu ở ô khác không xóa chữ và lỗi của ô neo.
    await enter(page, "Tên lịch", "Lịch bãi bồi");
    await expect(field(page, "Giờ")).toHaveValue("24");
    await expect(field(page, "Giờ")).toHaveAttribute("aria-invalid", "true");
    await field(page, "Giờ").fill("2");
    await field(page, "Ngày").fill("3");
    await page.getByRole("checkbox", { name: "Trước mốc 0" }).check();
    await button(editor(page), "Đặt neo").click();
    await expect(current).toContainText("trước mốc 0: 3 ngày 2 giờ");

    await button(editor(page), "Lấy tại con trỏ").click();
    await expect(current).toContainText(NIGHT);
    await expect(button(editor(page), "Lấy tại con trỏ")).toBeDisabled();
  });

  test("rebuilding asks first, keeps name and anchor, and undoes whole", async ({
    page,
  }) => {
    await open(page);
    await enter(page, "Ngày", "2");
    await enter(page, "Tên bậc tháng", "tuần trăng");
    const gregory = card(editor(page), /^Gregory/);
    await gregory.click();
    await expect(dialog(page)).toContainText(
      "Giữ tên «Lịch bến» và vị trí neo.",
    );
    await expect(dialog(page)).toContainText("Cảnh không dời.");
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toBeHidden();
    await expect(gregory).toBeFocused();
    await expect(field(page, "Tên bậc tuần trăng")).toHaveValue("tuần trăng");

    await gregory.click();
    await button(dialog(page), "Dựng lại").click();
    await expect(field(page, YEAR_DAYS)).toHaveValue("365");
    await expect(field(page, "Tên bậc tháng")).toHaveValue("tháng");
    await expect(field(page, "Tên lịch")).toHaveValue("Lịch bến");
    await expect(field(page, "Ngày")).toHaveValue("2");
    await expect(worldTime(page)).toHaveText(NIGHT);

    await undo(page);
    await expect(field(page, "Tên bậc tuần trăng")).toHaveValue("tuần trăng");
    await expect(field(page, YEAR_DAYS)).toHaveCount(0);
  });
});

test.describe("refused numbers", () => {
  test("zero days in a month stays in the field until fixed", async ({
    page,
  }) => {
    await open(page, "case=greg");
    await enter(page, FEBRUARY, "0");
    await expectRefused(
      page,
      FEBRUARY,
      "0",
      "Độ dài là số nguyên từ 1 đến 1.000.000.000.",
    );
    await expect(reading(page)).toHaveText("ngày 3 tháng 10 năm 1, 22:00");
    // Lưu ở ô khác không xóa chữ và lỗi của ô này.
    await enter(page, "Tên lịch", "Lịch bãi bồi");
    await expect(field(page, FEBRUARY)).toHaveValue("0");
    await expect(field(page, FEBRUARY)).toHaveAttribute("aria-invalid", "true");
    await enter(page, FEBRUARY, "20");
    await expect(field(page, FEBRUARY)).not.toHaveAttribute("aria-invalid");
    await expect(field(page, FEBRUARY)).toHaveValue("20");
  });

  test("a seventh decimal is refused, not rounded", async ({ page }) => {
    await open(page);
    const month = "Một tháng bằng bao nhiêu ngày";
    await expect(field(page, month)).toHaveValue("29,530589");
    await enter(page, month, "29,5305891");
    await expectRefused(
      page,
      month,
      "29,5305891",
      "Phần lẻ có tối đa 6 chữ số.",
    );
    await enter(page, month, "29.5");
    await expectRefused(
      page,
      month,
      "29.5",
      "Nhập một số, phần lẻ viết sau dấu phẩy.",
    );
    await field(page, month).press("Escape");
    await expect(field(page, month)).toHaveValue("29,530589");
    await enter(page, month, "1.000");
    await expect(field(page, month)).toHaveValue("1.000");
    await expect(toast(page)).toContainText("Đã đổi số của bậc tháng.");
  });

  test("a year too short is explained at the year and at the months", async ({
    page,
  }) => {
    await open(page, "case=greg");
    const unit = page.locator("[data-level=nam] .equals").last();
    const { x } = await unit.boundingBox();
    await enter(page, YEAR_DAYS, "300");
    await expectRefused(page, YEAR_DAYS, "300", TOO_SHORT);
    await expect(
      page.getByRole("group", { name: "Độ dài từng tháng" }),
    ).toHaveAccessibleDescription(MONTHS_TOO_LONG);
    // Câu lỗi không đẩy chữ đơn vị cạnh ô.
    expect((await unit.boundingBox()).x).toBe(x);
    await field(page, YEAR_DAYS).press("Escape");
    await expect(field(page, YEAR_DAYS)).toHaveValue("365");
    await expect(editor(page).getByText(MONTHS_TOO_LONG)).toHaveCount(0);

    // Sửa chỗ khác thì chữ vừa gõ còn nguyên, câu lỗi tính lại theo lịch mới.
    await enter(page, YEAR_DAYS, "300");
    await enter(page, "Tên lịch", "Lịch bãi bồi");
    await expect(field(page, YEAR_DAYS)).toHaveValue("300");
    await expect(field(page, YEAR_DAYS)).toHaveAccessibleDescription(TOO_SHORT);
    await enter(page, FEBRUARY, "27");
    await expect(field(page, YEAR_DAYS)).toHaveValue("300");
    await expect(field(page, YEAR_DAYS)).toHaveAccessibleDescription(TOO_SHORT);
    await expect(editor(page).getByText(MONTHS_TOO_LONG)).toHaveCount(0);
    await expect(
      page.getByRole("group", { name: "Độ dài từng tháng" }),
    ).toHaveAccessibleDescription(
      "Tổng 12 tháng là 364 ngày, dài hơn năm 300 ngày.",
    );
  });

  test("a refused number loses its message once the calendar can take it", async ({
    page,
  }) => {
    await open(page, "case=greg");
    await enter(page, FEBRUARY, "29");
    await expectRefused(
      page,
      FEBRUARY,
      "29",
      "Tổng 12 tháng là 366 ngày, dài hơn năm 365 ngày.",
    );
    // Tháng 3 đổi thì tổng thử lại phải dùng số tháng 3 mới, không dùng số lúc bị từ chối.
    await enter(page, "Độ dài tháng 3, tính bằng ngày", "30");
    await expect(field(page, FEBRUARY)).toHaveValue("29");
    await expect(field(page, FEBRUARY)).not.toHaveAttribute("aria-invalid");
    await enter(page, FEBRUARY, "29");
    await expect(toast(page)).toContainText("Đã đổi các đoạn của bậc tháng.");
    await expect(editor(page)).toContainText("Tổng 12 tháng: 365 ngày.");
  });

  test("the steppers start from the number in the field", async ({ page }) => {
    await open(page);
    await enter(page, DAY_HOURS, "0");
    await expect(field(page, DAY_HOURS)).toHaveAttribute(
      "aria-invalid",
      "true",
    );
    await button(editor(page), `Tăng: ${DAY_HOURS}`).click();
    await expect(field(page, DAY_HOURS)).toHaveValue("1");
    await expect(field(page, DAY_HOURS)).not.toHaveAttribute("aria-invalid");
  });

  test("leaving a field saves it", async ({ page }) => {
    await open(page);
    await field(page, DAY_HOURS).fill("20");
    await field(page, "Tên lịch").focus();
    await expect(reading(page)).toHaveText("ngày 8 tháng 12 năm 1, 02:00");
  });

  test("Enter and Escape belong to the input method while composing", async ({
    page,
  }) => {
    await open(page);
    const name = field(page, "Tên lịch");
    await name.fill("Lịch con nươ");
    await composing(name, "Enter");
    await expect(toast(page)).toHaveCount(0);
    await composing(name, "Escape");
    await expect(name).toHaveValue("Lịch con nươ");
    await name.press("Enter");
    await expect(toast(page)).toContainText("Đã đổi tên lịch.");
  });
});

test.describe("templates", () => {
  test("a story without a calendar gets one from a card, by keyboard", async ({
    page,
  }) => {
    await open(page, "state=first");
    const first = page.locator("[data-calendar-first]");
    await expect(first).toContainText("Truyện này chưa có lịch.");
    await card(first, /^Chỉ đếm ngày/).focus();
    await page.keyboard.press("Enter");
    await expect(field(page, "Tên lịch")).toBeFocused();
    await expect(field(page, "Tên lịch")).toHaveValue("Chỉ đếm ngày");
    await expect(reading(page)).toHaveText(NIGHT);
    await page.keyboard.type("Sổ đếm ngày");
    await page.keyboard.press("Enter");
    await expect(page.locator("[data-calendar] dt").last()).toHaveText(
      "Sổ đếm ngày",
    );
  });

  test("undoing the creation returns to the four cards", async ({ page }) => {
    await open(page, "state=first");
    await card(page, /^Không năm/).click();
    await undo(page);
    await expect(page.locator("[data-calendar-first]")).toBeVisible();
  });

  test("counted days offer no number the core would refuse to change", async ({
    page,
  }) => {
    await open(page, "state=first");
    await card(page, /^Chỉ đếm ngày/).click();
    const levels = editor(page).locator("[data-level]");
    await expect(levels).toHaveCount(2);
    await expect(editor(page)).toContainText("1 ngày = 24 giờ");
    await expect(editor(page)).toContainText(
      "Muốn đổi thì dựng lại từ mẫu khác.",
    );
    // Chỉ còn ô tên bậc, không ô số và không nút tăng giảm.
    await expect(levels.getByRole("textbox")).toHaveCount(2);
    await expect(levels.getByRole("button")).toHaveCount(0);
  });

  // Tên bậc của lõi, ghi cố định: tệp trong `app/` không đọc `crates/`.
  for (const [code, name, levels] of [
    [
      "greg",
      "Gregory",
      ["giây", "phút", "giờ", "ngày", "tháng", "năm", "tuần"],
    ],
    ["amduong", "Âm dương", ["phút", "giờ", "ngày", "tháng", "năm"]],
    ["ngay", "Chỉ đếm ngày", ["ngày", "giờ"]],
    ["chuky", "Không năm", ["ngày", "tuần", "mùa", "giờ"]],
  ])
    test(`the ${code} template shows the level names of the core`, async ({
      page,
    }) => {
      await open(page, "state=first");
      await card(page, new RegExp(`^${name}`)).click();
      await expect(field(page, "Tên lịch")).toHaveValue(name);
      expect((await levelNames(page)).sort()).toEqual([...levels].sort());
    });
});

test.describe("situations", () => {
  test("loading and turned off", async ({ page }) => {
    await open(page, "state=loading");
    await expect(root(page).getByRole("status")).toBeVisible();
    await expect(editor(page)).toHaveCount(0);
    await open(page, "state=off");
    await expect(page.locator("[data-calendar-off]")).toContainText(
      "Lịch đang tắt ở Truyện này.",
    );
    await expect(editor(page)).toHaveCount(0);
  });

  test("a read-only vault greys every write and still reads", async ({
    page,
  }) => {
    await open(page, "state=read_only&case=greg");
    await expect(root(page)).toContainText(
      "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
    );
    const controls = editor(page).locator("input, button");
    expect(await controls.count()).toBeGreaterThan(40);
    expect(
      await controls.evaluateAll((nodes) => nodes.every((n) => n.disabled)),
    ).toBe(true);
    await button(page, "Tiến tới cảnh sau").click();
    await expect(reading(page)).toHaveText("ngày 4 tháng 10 năm 1, 06:30");
    await card(page, /Mở bảng sửa/).click();
    await expect(editor(page)).toBeFocused();
  });

  test("forty parts and a long name stay inside the page", async ({ page }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    await open(page, "state=many");
    await expect(editor(page).locator("[data-part]")).toHaveCount(40);
    await expect(reading(page)).toHaveText("ngày 6 tháng 31 năm 1, 22:00");
  });

  for (const query of ["", "case=greg", "state=many", "state=first"])
    for (const width of [1440, 1100])
      test(
        `no sideways scroll and no small target: ${query || "normal"} at ${width}`,
        { tag: width === 1100 ? [] : "@lap" },
        async ({ page }) => {
          await page.setViewportSize({ width, height: 900 });
          await open(page, query);
          const measured = await root(page).evaluate((node) => {
            const html = node.closest("[data-scroll-pane]");
            const frame = node.getBoundingClientRect();
            // Ô chọn của nhóm nút và ô đánh dấu có đích bấm là cả nhãn.
            // Hộp hỏi đang đóng không có đích bấm nào.
            const targets = [...node.querySelectorAll("button, input")]
              .map((item) => item.closest("label") ?? item)
              .filter((item) => item.getClientRects().length > 0);
            return {
              sideways: html.scrollWidth - html.clientWidth,
              // Làn đủ chỗ thì hiện hết bảy cảnh, không phải cuộn.
              lanes: [...node.querySelectorAll(".scroll")].map(
                (box) => box.scrollWidth - box.clientWidth,
              ),
              small: targets
                .map((item) => item.getBoundingClientRect())
                .filter((box) => box.width < 24 || box.height < 24).length,
              outside: [
                ...node.querySelectorAll("section, .part, .level, .field"),
              ].filter((item) => {
                const box = item.getBoundingClientRect();
                return box.right > frame.right + 1 || box.left < frame.left - 1;
              }).length,
            };
          });
          const lanes = query === "state=first" ? [] : [0];
          expect(measured).toEqual({
            sideways: 0,
            lanes,
            small: 0,
            outside: 0,
          });
        },
      );
});

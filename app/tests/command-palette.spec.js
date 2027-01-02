// nhóm: command-palette
import { expect, test } from "@playwright/test";

// Bảng lệnh và Mở nhanh trên dữ liệu mẫu (phiếu P-B83).

const THEMES = ["sys", "giay_am", "nga", "dong_co", "dark"];

const palette = (page, name = "Mở nhanh") =>
  page.getByRole("dialog", { name, exact: true });
const input = (page) => page.getByRole("dialog").getByRole("combobox");
const rows = (page) => page.getByRole("dialog").getByRole("option");
const selected = (page) =>
  page.getByRole("dialog").locator('[role="option"][aria-selected="true"]');
const group = (page, name) =>
  page.getByRole("dialog").getByRole("group", { name });
const paper = (page) => page.getByRole("textbox", { name: "Trang viết mẫu" });
const toast = (page) => page.locator("[data-toast]");

async function open(page, state) {
  await page.goto(
    `/#/p/command-palette${state === undefined ? "" : `?state=${state}`}`,
  );
  await expect(paper(page)).toBeVisible();
}

async function openQuick(page, state) {
  await open(page, state);
  await page.keyboard.press("Control+p");
  await expect(input(page)).toBeFocused();
}

async function openCommands(page, state) {
  await open(page, state);
  await page.keyboard.press("Control+Shift+P");
  await expect(input(page)).toBeFocused();
}

// Bôi «lá thư» ở đoạn đầu của trang giấy; `backward` là bôi từ cuối chữ về đầu chữ.
async function selectWords(page, { backward = false } = {}) {
  await paper(page).focus();
  await page.evaluate((reversed) => {
    const text = document.querySelector('[role="textbox"] p').firstChild;
    const start = text.data.indexOf("lá thư");
    const end = start + "lá thư".length;
    document
      .getSelection()
      .setBaseAndExtent(
        text,
        reversed ? end : start,
        text,
        reversed ? start : end,
      );
  }, backward);
}

const selectionText = (page) =>
  page.evaluate(() => document.getSelection().toString());

test("quick open starts with the resume row and Enter goes back to writing", async ({
  page,
}) => {
  await openQuick(page);
  await expect(rows(page).first()).toContainText("Viết tiếp · Chương 12");
  await expect(rows(page).first()).toContainText("máy này");
  await expect(selected(page)).toHaveCount(1);
  await expect(group(page, "Gần đây").getByRole("option")).toHaveCount(5);
  await page.keyboard.press("Enter");
  await expect(palette(page)).toBeHidden();
  await expect(toast(page)).toHaveText("Viết tiếp Chương 12 · Cầu Bến Gió");
  await expect(paper(page)).toBeFocused();
});

test("a chapter number puts that chapter first", async ({ page }) => {
  await openQuick(page);
  await page.keyboard.type("12");
  await expect(rows(page)).toHaveCount(1);
  await expect(selected(page)).toContainText("Chương 12 · Cầu Bến Gió");
  await page.keyboard.press("Enter");
  await expect(toast(page)).toHaveText("Mở Chương 12 · Cầu Bến Gió");

  await openQuick(page, "many");
  await page.keyboard.type("12");
  await expect(rows(page)).toHaveCount(8);
  await expect(rows(page).nth(0)).toContainText("Chương 12 ·");
  await expect(rows(page).nth(1)).toContainText("Chương 120 ·");
  await expect(rows(page).nth(2)).toContainText("Chương 121 ·");
  await expect(group(page, "Chương và tài liệu · 11")).toContainText(
    "Còn 3 kết quả, gõ thêm để lọc.",
  );
});

test("the command palette finds layouts, inserts and profiles", async ({
  page,
}) => {
  await openCommands(page);
  await expect(palette(page, "Bảng lệnh")).toBeVisible();
  await expect(group(page, "Gần đây").getByRole("option")).toHaveCount(3);
  await input(page).fill(">bo cuc");
  await expect(group(page, "Lệnh · 6")).toContainText("Hai cột");
  await input(page).fill(">chen");
  await expect(group(page, "Lệnh · 14").getByRole("option")).toHaveCount(8);
  await input(page).fill("@sau");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("Ông Sáu");
  await input(page).fill("#");
  await expect(rows(page)).toHaveCount(3);
  await expect(rows(page).filter({ hasText: "#Bến sông" })).toContainText(
    "3 hồ sơ",
  );
  await input(page).fill(">mo wiki");
  await expect(rows(page).first()).toContainText("Các màn");
  await expect(rows(page)).toContainText(["Mở Wiki"]);
  // Màn cần tham số không mở trống được nên không có lệnh.
  await input(page).fill(">mo ho so wiki");
  await expect(rows(page)).toHaveCount(0);
  await input(page).fill(">ho so dang dung");
  await expect(rows(page)).toHaveCount(0);
  await input(page).fill(">bang lenh va mo nhanh");
  await expect(rows(page)).toHaveCount(0);
});

test("prefixes work in quick open too", async ({ page }) => {
  await openQuick(page);
  await page.keyboard.type(">tập");
  await expect(group(page, "Lệnh · 2")).toContainText("Tập trung");
  await expect(page.getByRole("dialog")).toContainText("Chỉ lệnh");
  await page.keyboard.press("Enter");
  await expect(toast(page)).toHaveText("Chạy «Tập trung»");
});

test("the keys belong to the sample view only", async ({ page }) => {
  await page.goto("/#/library");
  await expect(page.getByRole("main")).toBeVisible();
  await page.keyboard.press("Control+p");
  await page.keyboard.press("Control+Shift+P");
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("the other key switches the open frame and Escape still goes back", async ({
  page,
}) => {
  await open(page);
  await selectWords(page);
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type("dam");
  await page.keyboard.press("Control+p");
  await expect(palette(page)).toBeVisible();
  await expect(input(page)).toHaveValue("");
  await expect(rows(page).first()).toContainText("Viết tiếp");
  await page.keyboard.press("Escape");
  await expect(paper(page)).toBeFocused();
  expect(await selectionText(page)).toBe("lá thư");
});

test("Escape restores the selection, or the button that opened the frame", async ({
  page,
}) => {
  await open(page);
  await selectWords(page);
  await page.keyboard.press("Control+Shift+P");
  await expect(input(page)).toBeFocused();
  await page.keyboard.type("dam");
  await page.keyboard.press("Escape");
  await expect(paper(page)).toBeFocused();
  expect(await selectionText(page)).toBe("lá thư");

  const button = page.getByRole("button", { name: /^Bảng lệnh/ });
  await button.click();
  await expect(input(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(button).toBeFocused();

  // Chạy lệnh từ nút: về trang giấy với đúng vùng đã bôi.
  await button.click();
  await page.keyboard.type(">dam");
  await page.keyboard.press("Enter");
  await expect(toast(page)).toHaveText("Chạy «Đậm»");
  await expect(paper(page)).toBeFocused();
  expect(await selectionText(page)).toBe("lá thư");
});

// Mở từ trang giấy rồi Esc, chạy một lệnh, và mở từ nút: ba đường về đều phải giữ chiều bôi.
for (const backward of [false, true]) {
  test(`a ${backward ? "backward" : "forward"} selection keeps its direction`, async ({
    page,
  }) => {
    await open(page);
    const expectDirection = async () => {
      await expect(paper(page)).toBeFocused();
      await expect.poll(() => selectionText(page)).toBe("lá thư");
      // Shift+← kéo đầu đang di chuyển: bôi ngược thì dài thêm, bôi xuôi thì ngắn lại.
      await page.keyboard.press("Shift+ArrowLeft");
      await expect
        .poll(() => selectionText(page))
        .toBe(backward ? " lá thư" : "lá th");
      await page.keyboard.press("Shift+ArrowRight");
      await expect.poll(() => selectionText(page)).toBe("lá thư");
    };

    await selectWords(page, { backward });
    await page.keyboard.press("Control+p");
    await expect(input(page)).toBeFocused();
    await page.keyboard.press("Escape");
    await expectDirection();

    await page.keyboard.press("Control+Shift+P");
    await expect(input(page)).toBeFocused();
    await page.keyboard.type(">dam");
    await page.keyboard.press("Enter");
    await expect(toast(page)).toHaveText("Chạy «Đậm»");
    await expectDirection();

    await page.getByRole("button", { name: /^Bảng lệnh/ }).click();
    await expect(input(page)).toBeFocused();
    await page.keyboard.type(">nghieng");
    await page.keyboard.press("Enter");
    await expect(toast(page)).toHaveText("Chạy «Nghiêng»");
    await expectDirection();
  });
}

test("a click runs a row, and only a full click outside closes", async ({
  page,
}) => {
  await openQuick(page);
  const box = await palette(page).boundingBox();
  const field = await input(page).boundingBox();
  // Kéo từ ô tìm ra ngoài rồi nhả: khung ở lại.
  await page.mouse.move(field.x + 10, field.y + 10);
  await page.mouse.down();
  await page.mouse.move(box.x - 60, field.y + 10);
  await page.mouse.up();
  await expect(palette(page)).toBeVisible();
  await page.mouse.click(box.x - 60, box.y + 40);
  await expect(palette(page)).toBeHidden();

  await page.keyboard.press("Control+p");
  await rows(page).filter({ hasText: "Chương 11" }).click();
  await expect(toast(page)).toHaveText("Mở Chương 11 · Lá thư gấp tư");
});

test("keys of an IME composition stay with the input method", async ({
  page,
}) => {
  await openCommands(page);
  await page.keyboard.type(">");
  const client = await page.context().newCDPSession(page);
  const compose = (text) =>
    client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await compose("tab");
  await expect(rows(page)).not.toHaveCount(0);
  const before = await rows(page).allTextContents();
  for (const key of ["ArrowDown", "ArrowDown", "Enter", "Escape"]) {
    await page.keyboard.press(key);
    await expect(palette(page, "Bảng lệnh")).toBeVisible();
    await expect(rows(page).first()).toHaveAttribute("aria-selected", "true");
  }
  expect(await rows(page).allTextContents()).toEqual(before);
  await expect(toast(page)).toHaveCount(0);
});

test("adding an accent keeps the chosen row", async ({ page }) => {
  await openCommands(page);
  await input(page).fill(">tap");
  await page.keyboard.press("ArrowDown");
  await expect(selected(page)).toContainText("Tập trung 2");
  await input(page).fill(">tập");
  await expect(selected(page)).toContainText("Tập trung 2");
  await input(page).fill(">tập trung");
  await expect(selected(page)).toContainText("Tập trung");
});

// Gõ thêm dấu đưa «Tìm và thay» lên trước «Timeline»: dòng đã chọn đi theo lệnh, không theo số thứ tự (phiếu P-F70).
test("adding an accent that reorders the commands keeps the chosen one", async ({
  page,
}) => {
  await openCommands(page);
  await input(page).fill(">tim");
  await expect(rows(page).first()).toContainText("Timeline");
  await page.keyboard.press("ArrowDown");
  await expect(selected(page)).toContainText("Tìm và thay");
  await input(page).fill(">tìm");
  await expect(rows(page).first()).toContainText("Tìm và thay");
  await expect(selected(page)).toContainText("Tìm và thay");
});

test("arrows wrap and the chosen row stays in view", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 420 });
  await openCommands(page, "many");
  await input(page).fill("a");
  const count = await rows(page).count();
  expect(count).toBeGreaterThan(12);
  const inView = () =>
    selected(page).evaluate((row) => {
      const list = row.closest(".results").getBoundingClientRect();
      const box = row.getBoundingClientRect();
      return box.top >= list.top - 1 && box.bottom <= list.bottom + 1;
    });
  for (let step = 1; step < count; step += 1) {
    await page.keyboard.press("ArrowDown");
    await expect(rows(page).nth(step)).toHaveAttribute("aria-selected", "true");
    expect(await inView()).toBe(true);
  }
  await page.keyboard.press("ArrowDown");
  await expect(rows(page).first()).toHaveAttribute("aria-selected", "true");
  expect(await inView()).toBe(true);
  await page.keyboard.press("ArrowUp");
  await expect(rows(page).last()).toHaveAttribute("aria-selected", "true");
  expect(await inView()).toBe(true);
  // Trình đọc màn hình theo đúng dòng đang chọn.
  await expect(input(page)).toHaveAttribute(
    "aria-activedescendant",
    await rows(page).last().getAttribute("id"),
  );
});

test("fast typing over 500 chapters and 300 profiles keeps every letter", async ({
  page,
}) => {
  await openCommands(page, "many");
  await page.keyboard.type("nguoi qua cau 29", { delay: 0 });
  await expect(input(page)).toHaveValue("nguoi qua cau 29");
  await expect(group(page, "Hồ sơ Wiki · 11")).toContainText(
    "Người qua cầu 29",
  );
  await expect(rows(page)).toHaveCount(8);
  await expect(page.getByRole("dialog")).toContainText("Còn 3 kết quả");
  await page.keyboard.type("9", { delay: 0 });
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("Người qua cầu 299");
});

test("a read-only vault dims writing commands and still opens documents", async ({
  page,
}) => {
  await openCommands(page, "read_only");
  await expect(page.locator("[data-feature-frame]")).toContainText(
    "Kho đang mở chỉ đọc.",
  );
  await input(page).fill(">chen");
  await expect(rows(page)).toHaveCount(8);
  for (const row of await rows(page).all()) {
    await expect(row).toHaveAttribute("aria-disabled", "true");
    await expect(row).toContainText("Kho chỉ đọc");
  }
  await page.keyboard.press("Enter");
  await rows(page).nth(1).click({ force: true });
  await expect(palette(page, "Bảng lệnh")).toBeVisible();
  await expect(toast(page)).toHaveCount(0);

  await input(page).fill(">hai cot");
  await expect(rows(page)).not.toHaveAttribute("aria-disabled", "true");
  await input(page).fill("cau ben gio");
  await page.keyboard.press("Enter");
  await expect(toast(page)).toHaveText("Mở Chương 12 · Cầu Bến Gió");
});

test("each situation says its own line", async ({ page }) => {
  await openQuick(page, "first");
  await expect(rows(page)).toHaveCount(0);
  await expect(palette(page)).toContainText("Chưa có Chương nào để mở.");
  await page.keyboard.press("Escape");

  await openQuick(page, "loading");
  await expect(rows(page)).toHaveCount(0);
  await expect(palette(page).getByRole("status")).toHaveText("Đang tải…");
  await page.keyboard.press("Enter");
  await expect(palette(page)).toBeVisible();
  await page.keyboard.press("Escape");

  await openQuick(page, "no_match");
  await expect(palette(page).getByRole("status")).toHaveText(
    "Không có kết quả khớp. Thử sửa chữ tìm.",
  );
  await page.keyboard.press("Escape");

  await openCommands(page, "off");
  await input(page).fill(">canh");
  await expect(rows(page).filter({ hasText: "Cột Timeline" })).toHaveCount(0);
  await page.keyboard.press("Escape");
  await openCommands(page);
  await input(page).fill(">canh");
  await expect(rows(page).filter({ hasText: "Cột Timeline" })).toHaveCount(2);
});

for (const width of [1440, 1100, 840]) {
  test(
    `the frame is centred over the page area at ${width}px`,
    { tag: width === 840 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await openCommands(page, "many");
      await input(page).fill(">");
      const sizes = await page.evaluate(() => {
        const rect = (node) => {
          const { left, right, width } = node.getBoundingClientRect();
          return { left, right, width };
        };
        const dialog = document.querySelector("dialog[open]");
        return {
          area: rect(document.querySelector("[data-feature-frame]")),
          frame: rect(dialog),
          rows: [...dialog.querySelectorAll("[role=option]")].map(
            (row) => row.getBoundingClientRect().height,
          ),
          small: [...document.querySelectorAll("button, a, input")]
            .map((node) => [node, node.getBoundingClientRect()])
            .filter(([, box]) => box.width < 24 || box.height < 24)
            .filter(([node]) => node.closest("[data-feature-frame]"))
            .map(([node]) => node.outerHTML),
          overflow:
            document.querySelector("[data-scroll-pane]").scrollWidth -
            document.querySelector("[data-scroll-pane]").clientWidth,
        };
      });
      expect(sizes.frame.width).toBe(620);
      const start = sizes.frame.left - sizes.area.left;
      const end = sizes.area.right - sizes.frame.right;
      expect(Math.abs(start - end)).toBeLessThanOrEqual(1);
      expect(Math.min(start, end)).toBeGreaterThanOrEqual(16);
      // «>» chưa có chữ hiện hết lệnh, cuộn trong khung (phiếu P-F70).
      expect(sizes.rows.length).toBeGreaterThan(8);
      expect(Math.min(...sizes.rows)).toBeGreaterThanOrEqual(40);
      expect(sizes.small).toEqual([]);
      expect(sizes.overflow).toBe(0);
    },
  );
}

test("the frame follows the page area when the window changes", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openQuick(page);
  await page.setViewportSize({ width: 1100, height: 900 });
  await expect
    .poll(() =>
      page.evaluate(() => {
        const area = document
          .querySelector("[data-feature-frame]")
          .getBoundingClientRect();
        const frame = document
          .querySelector("dialog[open]")
          .getBoundingClientRect();
        return Math.abs(area.left + area.right - frame.left - frame.right);
      }),
    )
    .toBeLessThanOrEqual(2);
});

// Độ tương phản của chữ phụ trên nền dòng đang chọn, chỗ thấp nhất của khung.
for (const theme of THEMES) {
  test(
    `secondary text is readable on the chosen row in ${theme}`,
    { tag: theme === "sys" ? [] : "@lap" },
    async ({ page }) => {
      await openQuick(page);
      const ratio = await page.evaluate((value) => {
        document.documentElement.setAttribute("data-chu-de", value);
        const row = document.querySelector('dialog [aria-selected="true"]');
        const context = document.createElement("canvas").getContext("2d");
        const luminance = (color) => {
          context.fillStyle = color;
          context.fillRect(0, 0, 1, 1);
          const [r, g, b] = [...context.getImageData(0, 0, 1, 1).data].map(
            (part) => {
              const unit = part / 255;
              return unit <= 0.04045
                ? unit / 12.92
                : ((unit + 0.055) / 1.055) ** 2.4;
            },
          );
          return 0.2126 * r + 0.7152 * g + 0.0722 * b;
        };
        const pair = [
          luminance(getComputedStyle(row).backgroundColor),
          luminance(getComputedStyle(row.querySelector("small")).color),
        ].sort((a, b) => b - a);
        return (pair[0] + 0.05) / (pair[1] + 0.05);
      }, theme);
      expect(ratio).toBeGreaterThanOrEqual(4.5);
    },
  );
}

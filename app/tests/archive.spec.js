// nhóm: archive
import { expect, test } from "@playwright/test";

// Lưu trữ, xóa và khôi phục trên dữ liệu mẫu (phiếu P-B80).

const volumeId = (number) =>
  `b8000000-0000-4000-8001-${String(number).padStart(12, "0")}`;

const frame = (page) => page.locator("[data-feature-frame]");
const toast = (page) => page.locator("[data-toast]");
const undo = (page) =>
  toast(page).getByRole("button", { name: "Hoàn tác" }).click();
const dialog = (page) => page.getByRole("dialog");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const rows = (page) =>
  page.getByRole("list", { name: "Mục trong Lưu trữ" }).getByRole("listitem");
const row = (page, name) =>
  rows(page).filter({ has: page.locator("b", { hasText: name }) });
const total = (page, text) =>
  expect(page.getByText(text, { exact: true })).toBeVisible();
const restore = (page, name) =>
  page.getByRole("button", { name: `Khôi phục ${name}`, exact: true });
const purge = (page, name) =>
  page.getByRole("button", { name: `Xóa vĩnh viễn… ${name}`, exact: true });
const chapters = (page) => page.locator("[data-chapter]");
const chapterMore = (page, name) =>
  page.getByRole("button", { name: `Lệnh của ${name}`, exact: true });
const goToPage = (page, number) =>
  page
    .getByRole("navigation", { name: "Trang của Lưu trữ" })
    .getByRole("button", { name: String(number), exact: true })
    .click();

const CHAPTER_11 = "Chương 11 · Lá thư gấp tư";
const CHAPTER_12 = "Chương 12 · Cầu Bến Gió";
const CHAPTER_13 = "Chương 13 · Con nước ròng";
const VOLUME_4 = "Quyển 4 · Nước rong";
const ALONG = "Chương 35 · Đêm trên sông";
const ALONG_DRAFT = "Nháp mùa nước rong";
const KEEP_CONTENT = "Xóa Quyển, giữ nội dung";

async function openArchive(page, query = "") {
  await page.goto(`/#/p/archive-sample${query}`);
  await expect(frame(page)).toBeVisible();
}

async function openVolume(page, number = 2, query = "") {
  const volume = number === 2 ? "" : `volume=${volumeId(number)}`;
  const params = [volume, query].filter(Boolean).join("&");
  await page.goto(`/#/p/archive-actions${params ? `?${params}` : ""}`);
  await expect(frame(page)).toBeVisible();
}

// Sang màn khác mà không tải lại trang, để kho mẫu giữ thay đổi.
const go = (page, hash) =>
  page.evaluate((next) => (location.hash = next), hash);

async function chapterCommand(page, name, command) {
  await chapterMore(page, name).click();
  await page.getByRole("menuitem", { name: command }).click();
}

async function volumeCommand(page, number, command) {
  await chapterMore(page, `Quyển ${number}`).click();
  await page.getByRole("menuitem", { name: command, exact: true }).click();
}

async function askWharf(page) {
  await restore(page, "Bến đợi").click();
  await expect(dialog(page)).toContainText("Khôi phục «Bến đợi» về đâu?");
}

test.describe("chapters", () => {
  test("a chapter with nothing attached goes at once and undo puts it back in place", async ({
    page,
  }) => {
    await openVolume(page);
    await expect(chapters(page)).toHaveCount(4);
    await chapterCommand(page, CHAPTER_13, /^Xóa/);
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toContainText(`Đã xóa ${CHAPTER_13}.`);
    await expect(chapters(page)).toHaveCount(3);
    await expect(chapterMore(page, "Chương 14 · Ngọn đèn dầu")).toBeFocused();
    await undo(page);
    await expect(toast(page)).toContainText(
      "Đã hoàn tác. Chương 13 trở lại Quyển 2.",
    );
    await expect(chapters(page).nth(2)).toContainText("Con nước ròng");
    await expect(chapterMore(page, CHAPTER_13)).toBeFocused();
  });

  test("chapter 12 shows its 9 attached items first and adds one archive row", async ({
    page,
  }) => {
    await openVolume(page);
    await chapterCommand(page, CHAPTER_12, /^Xóa/);
    await expect(
      dialog(page).getByRole("heading", {
        name: `Xóa ${CHAPTER_12} và 9 mục đi kèm?`,
      }),
    ).toBeVisible();
    await expect(dialog(page).getByRole("listitem")).toHaveText([
      /Bản thảo cấu thành Chương\s*2/,
      /Ghi chú của Chương\s*3/,
      /Phiên bản\s*4/,
    ]);
    await expect(inDialog(page, "Hủy")).toBeFocused();
    // Enter ở chỗ đang focus là Hủy, không phải nút xóa.
    await page.keyboard.press("Enter");
    await expect(dialog(page)).toHaveCount(0);
    await expect(chapters(page)).toHaveCount(4);
    await expect(chapterMore(page, CHAPTER_12)).toBeFocused();

    await chapterCommand(page, CHAPTER_12, /^Xóa/);
    await inDialog(page, "Xóa 10 mục").click();
    await expect(chapters(page)).toHaveCount(3);
    await toast(page)
      .getByRole("button", { name: "Xem trong Lưu trữ" })
      .click();
    await total(page, "51 mục");
    await expect(rows(page).first()).toContainText(CHAPTER_12);
    await restore(page, CHAPTER_12).click();
    await expect(toast(page)).toContainText(
      `Đã khôi phục ${CHAPTER_12} và 9 mục đi kèm về Quyển 2, vị trí 12.`,
    );
    await undo(page);
    await expect(rows(page).first()).toContainText(CHAPTER_12);
  });

  test("the row menu shows on hover, on focus and while its menu is open", async ({
    page,
  }) => {
    await openVolume(page);
    const more = chapters(page).nth(2).locator("[data-more]");
    await expect(more).toHaveCSS("opacity", "0");
    await chapters(page).nth(2).hover();
    await expect(more).toHaveCSS("opacity", "1");
    await page.mouse.move(0, 0);
    await expect(more).toHaveCSS("opacity", "0");
    await chapterMore(page, CHAPTER_13).focus();
    await expect(more).toHaveCSS("opacity", "1");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("menu")).toBeVisible();
    await expect(more).toHaveCSS("opacity", "1");
  });

  test("right click, Shift+F10 and Delete act on their own row", async ({
    page,
  }) => {
    await openVolume(page);
    await chapters(page).nth(2).click({ button: "right" });
    const menu = page.getByRole("menu", { name: `Lệnh của ${CHAPTER_13}` });
    await expect(menu.getByRole("menuitem")).toHaveText([
      "Mở",
      "Mở ở khung Phụ",
      "Đổi tên…",
      "Dời…",
      "Lưu trữ",
      /Xóa\s*Delete/,
    ]);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
    await expect(chapterMore(page, CHAPTER_13)).toBeFocused();
    await page.keyboard.press("Shift+F10");
    await expect(menu).toBeVisible();
    // Trong menu, Delete không xóa gì.
    await page.keyboard.press("Delete");
    await expect(chapters(page)).toHaveCount(4);
    await page.keyboard.press("Escape");

    // Phím Delete lúc bộ gõ đang ghép thuộc về bộ gõ.
    await chapterMore(page, CHAPTER_13).dispatchEvent("keydown", {
      key: "Delete",
      keyCode: 229,
      isComposing: true,
      bubbles: true,
    });
    await expect(chapters(page)).toHaveCount(4);
    await page.keyboard.press("Delete");
    await expect(toast(page)).toContainText(`Đã xóa ${CHAPTER_13}.`);
    await expect(chapters(page)).toHaveCount(3);
  });

  test("purging a chapter closes the undo notice shown elsewhere", async ({
    page,
  }) => {
    await openVolume(page);
    await chapterCommand(page, CHAPTER_13, "Lưu trữ");
    await expect(toast(page)).toContainText("Hoàn tác");
    await go(page, "#/p/archive-sample");
    await row(page, CHAPTER_13).hover();
    await purge(page, CHAPTER_13).click();
    await expect(toast(page)).toContainText("Hoàn tác");
    await inDialog(page, "Xóa vĩnh viễn").click();
    await expect(toast(page)).toHaveText(
      new RegExp(`Đã xóa vĩnh viễn «${CHAPTER_13}»\\.`),
    );
    await expect(
      toast(page).getByRole("button", { name: "Hoàn tác" }),
    ).toHaveCount(0);
    await total(page, "50 mục");
  });
});

test.describe("volumes", () => {
  test("the heading says when volume 2 was last edited", async ({ page }) => {
    await openVolume(page);
    await expect(frame(page)).toContainText("4 Chương · sửa lần cuối hôm nay");
    await openVolume(page, 3);
    await expect(frame(page)).toContainText("4 Chương · 1 bản thảo");
    await expect(frame(page)).not.toContainText("sửa lần cuối");
  });

  test("an empty volume goes at once, without a link to the archive", async ({
    page,
  }) => {
    await openVolume(page, 7);
    await volumeCommand(page, 7, "Xóa Quyển");
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toContainText("Đã xóa Quyển 7.");
    await expect(toast(page).getByRole("button")).toHaveText(["Hoàn tác"]);
    await expect(frame(page)).toContainText("Quyển 7 đã được xóa.");
    await undo(page);
    await expect(
      page.getByRole("heading", { name: "Quyển 7 · Mùa cá" }),
    ).toBeVisible();
  });

  test("removing volume 3 keeps its content; undo returns all five items", async ({
    page,
  }) => {
    await openVolume(page, 3);
    await volumeCommand(page, 3, "Xóa Quyển");
    await expect(dialog(page).getByRole("listitem")).toHaveText([
      /Chương\s*Chương 28–31 ở đúng chỗ cũ, thành Chương ngoài Quyển; giữ số và thứ tự kể\s*4/,
      /Bản thảo\s*Về Bản thảo của Truyện\s*1/,
      /Mốc gọi theo Quyển\s*«Đầu Quyển 3» thành đầu Chương 28; cùng vị trí, chỉ đổi cách gọi\s*1/,
    ]);
    await expect(dialog(page)).toContainText(
      "Mất theo Quyển: tên, mô tả, ảnh bìa, thẻ riêng của Quyển; Hoàn tác trả lại đủ.",
    );
    await expect(dialog(page)).not.toContainText("đang ở Lưu trữ");
    await inDialog(page, KEEP_CONTENT).click();
    await expect(toast(page)).toContainText(
      "Đã xóa Quyển 3. Chương 28–31 ở Chương ngoài Quyển, đúng chỗ cũ.",
    );
    await expect(
      toast(page).getByRole("button", { name: "Xem trong Lưu trữ" }),
    ).toHaveCount(0);
    await undo(page);
    await expect(toast(page)).toContainText("trở lại cùng 4 Chương.");
    await expect(chapters(page)).toHaveCount(4);
    await expect(frame(page)).toContainText("Ghi chép cửa sông");
  });

  test("archiving volume 3 takes five items and undo returns them", async ({
    page,
  }) => {
    await openVolume(page, 3);
    await volumeCommand(page, 3, "Lưu trữ cả Quyển…");
    await expect(dialog(page)).toContainText(
      "Lưu trữ Quyển 3 · Ra cửa sông và 5 mục đi kèm?",
    );
    await expect(dialog(page)).toContainText(
      "Hồ sơ, ý tưởng và cảnh dự kiến của Quyển chuyển lên Truyện; khôi phục Quyển thì chúng về lại.",
    );
    await inDialog(page, "Lưu trữ 6 mục").click();
    await expect(frame(page)).toContainText("Quyển 3 đang ở Lưu trữ.");
    await expect(
      frame(page).getByRole("button", { name: "Xem trong Lưu trữ" }),
    ).toBeFocused();
    await undo(page);
    await expect(chapters(page)).toHaveCount(4);
    await expect(frame(page)).toContainText("Ghi chép cửa sông");
  });

  test("the archive button in the delete box opens the archive box; cancel closes for good", async ({
    page,
  }) => {
    await openVolume(page, 3);
    await volumeCommand(page, 3, "Xóa Quyển");
    await inDialog(page, "Lưu trữ cả Quyển…").click();
    await expect(dialog(page)).toContainText("và 5 mục đi kèm?");
    await expect(dialog(page)).toHaveCount(1);
    await expect(inDialog(page, "Hủy")).toBeFocused();
    await inDialog(page, "Hủy").click();
    await expect(dialog(page)).toHaveCount(0);
    await expect(chapterMore(page, "Quyển 3")).toBeFocused();
    await expect(chapters(page)).toHaveCount(4);
  });

  test("a volume with only archived chapters still asks, and its chapters end up outside", async ({
    page,
  }) => {
    await openVolume(page, 8);
    await volumeCommand(page, 8, "Xóa Quyển");
    await expect(dialog(page)).toContainText(
      "2 Chương của Quyển đang ở Lưu trữ. Xóa Quyển thì khi khôi phục, chúng về ngoài Quyển.",
    );
    await inDialog(page, KEEP_CONTENT).click();
    await go(page, "#/p/archive-sample");
    const places = ["Con nước ngược", "Qua vàm"].map((name) =>
      row(page, name).locator("[data-place]"),
    );
    for (const place of places) await expect(place).toHaveText("Ngoài Quyển");
    await undo(page);
    for (const place of places)
      await expect(place).toHaveText("Mùa gió chướng › Quyển 8 · Ngược dòng");
  });

  test("an archived draft has its own sentence", async ({ page }) => {
    await openVolume(page, 5);
    await volumeCommand(page, 5, "Xóa Quyển");
    await expect(dialog(page)).toContainText(
      "1 bản thảo của Quyển đang ở Lưu trữ. Xóa Quyển thì khi khôi phục, bản thảo về Bản thảo của Truyện.",
    );
  });

  test("archiving a whole volume exists on the main branch only", async ({
    page,
  }) => {
    await openVolume(page, 3, "branch=other");
    await chapterMore(page, "Quyển 3").click();
    await expect(
      page.getByRole("menuitem", { name: "Xóa Quyển" }),
    ).toBeVisible();
    await expect(
      page.getByRole("menuitem", { name: /Lưu trữ cả/ }),
    ).toHaveCount(0);
    await page.getByRole("menuitem", { name: "Xóa Quyển" }).click();
    await expect(inDialog(page, KEEP_CONTENT)).toBeVisible();
    await expect(inDialog(page, "Lưu trữ cả Quyển…")).toHaveCount(0);
  });
});

// Bấm nút chính của hộp rồi rời màn, `delay` là `null` thì ngay trong cùng một lượt xử lý.
async function submitAndLeave(page, name, hash, delay) {
  const button = await inDialog(page, name).elementHandle();
  await page.evaluate(
    ([target, next, wait]) => {
      const leave = () => (location.hash = next);
      target.click();
      if (wait === null) leave();
      else setTimeout(leave, wait);
    },
    [button, hash, delay],
  );
}

test.describe("leaving while the box is closing", () => {
  const PLACES = ["Con nước ngược", "Qua vàm"];

  for (const [when, delay] of [
    ["in the same task", null],
    ["in the next task", 0],
    ["just after", 20],
  ])
    test(`removing a volume still offers undo: ${when}`, async ({ page }) => {
      await openVolume(page, 8);
      await volumeCommand(page, 8, "Xóa Quyển");
      await submitAndLeave(page, KEEP_CONTENT, "#/p/archive-sample", delay);
      await expect(toast(page)).toHaveCount(1);
      await expect(toast(page)).toContainText("Đã xóa Quyển 8.");
      for (const name of PLACES)
        await expect(row(page, name).locator("[data-place]")).toHaveText(
          "Ngoài Quyển",
        );
      await undo(page);
      await expect(toast(page)).toContainText("Đã hoàn tác. Quyển 8 trở lại.");
      for (const name of PLACES)
        await expect(row(page, name).locator("[data-place]")).toHaveText(
          "Mùa gió chướng › Quyển 8 · Ngược dòng",
        );
    });

  test("archiving keeps naming its own volume on another volume's page", async ({
    page,
  }) => {
    const other = `#/p/archive-actions?volume=${volumeId(8)}`;
    await openVolume(page, 3);
    await volumeCommand(page, 3, "Lưu trữ cả Quyển…");
    await submitAndLeave(page, "Lưu trữ 6 mục", other, null);
    await expect(toast(page)).toContainText(
      "Đã lưu trữ Quyển 3 · Ra cửa sông và 5 mục đi kèm.",
    );
    await undo(page);
    await expect(toast(page)).toContainText(
      "Đã hoàn tác. Quyển 3 trở lại Mùa gió chướng.",
    );

    await openVolume(page);
    await chapterCommand(page, CHAPTER_12, /^Lưu trữ/);
    await submitAndLeave(page, "Lưu trữ 10 mục", other, null);
    await undo(page);
    await expect(toast(page)).toContainText(
      "Đã hoàn tác. Chương 12 trở lại Quyển 2.",
    );
  });

  test("the notice still leads to the archived row", async ({ page }) => {
    await openVolume(page);
    await chapterCommand(page, CHAPTER_12, /^Lưu trữ/);
    await submitAndLeave(
      page,
      "Lưu trữ 10 mục",
      `#/p/archive-actions?volume=${volumeId(8)}`,
      null,
    );
    await toast(page)
      .getByRole("button", { name: "Xem trong Lưu trữ" })
      .click();
    await expect(row(page, CHAPTER_12)).toHaveAttribute(
      "data-highlighted",
      "true",
    );
  });

  test("restoring from the choice box still offers undo", async ({ page }) => {
    await openArchive(page);
    await askWharf(page);
    await submitAndLeave(page, "Khôi phục", "#/p/archive-actions", null);
    await expect(toast(page)).toContainText(`${VOLUME_4} và «Bến đợi»`);
    await undo(page);
    await expect(toast(page)).toContainText("«Bến đợi» trở lại Lưu trữ.");
    await go(page, "#/p/archive-sample");
    await total(page, "50 mục");
  });

  test("purging still closes the old undo notice of that chapter", async ({
    page,
  }) => {
    await openVolume(page);
    await chapterCommand(page, CHAPTER_13, "Lưu trữ");
    await go(page, "#/p/archive-sample");
    await purge(page, CHAPTER_13).focus();
    await page.keyboard.press("Enter");
    await submitAndLeave(page, "Xóa vĩnh viễn", "#/p/archive-actions", null);
    await expect(toast(page)).toContainText("Đã xóa vĩnh viễn");
    await expect(
      toast(page).getByRole("button", { name: "Hoàn tác" }),
    ).toHaveCount(0);
  });

  test("cancelling and leaving reports nothing", async ({ page }) => {
    await openVolume(page, 8);
    await volumeCommand(page, 8, "Xóa Quyển");
    await submitAndLeave(page, "Hủy", "#/p/archive-sample", null);
    await expect(row(page, PLACES[0]).locator("[data-place]")).toHaveText(
      "Mùa gió chướng › Quyển 8 · Ngược dòng",
    );
    await expect(toast(page)).toHaveCount(0);
  });
});

test.describe("restoring from an archived volume", () => {
  test("outside the volume: volume 4 stays; undo asks again next time", async ({
    page,
  }) => {
    await openArchive(page);
    await askWharf(page);
    await dialog(page).getByText("Đặt ngoài Quyển").click();
    await inDialog(page, "Khôi phục").click();
    await expect(toast(page)).toContainText(
      "Đã khôi phục «Bến đợi» về Mùa gió chướng › Chương ngoài Quyển.",
    );
    await expect(row(page, "Bến đợi")).toHaveCount(0);
    await expect(row(page, VOLUME_4)).toHaveCount(1);
    await undo(page);
    await expect(row(page, "Bến đợi").locator("[data-place]")).toHaveText(
      `Mùa gió chướng › ${VOLUME_4}`,
    );
    await askWharf(page);
  });

  test("volume first: all four items return together and undo sends them back", async ({
    page,
  }) => {
    await openArchive(page);
    await askWharf(page);
    await expect(
      dialog(page).getByRole("radio", { name: /Khôi phục cả Quyển 4 trước/ }),
    ).toBeChecked();
    await inDialog(page, "Khôi phục").click();
    await expect(toast(page)).toContainText(
      `Đã khôi phục ${VOLUME_4} và «Bến đợi» về Mùa gió chướng.`,
    );
    await total(page, "46 mục");
    for (const name of ["Bến đợi", VOLUME_4, ALONG, ALONG_DRAFT])
      await expect(row(page, name)).toHaveCount(0);
    await undo(page);
    await total(page, "50 mục");
    await expect(rows(page).nth(0)).toContainText("Bến đợi");
    await expect(rows(page).nth(1)).toContainText(VOLUME_4);
    await expect(rows(page).nth(2)).toContainText(ALONG);
    await expect(rows(page).nth(3)).toContainText(ALONG_DRAFT);
  });

  test("items that went with the volume return only with it", async ({
    page,
  }) => {
    await openArchive(page);
    for (const name of [ALONG, ALONG_DRAFT]) {
      await expect(row(page, name)).toContainText("Đi cùng Quyển 4");
      await expect(row(page, name).getByRole("button")).toHaveText([
        "Khôi phục Quyển 4",
      ]);
    }
    await row(page, ALONG).getByRole("button").click();
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toContainText(
      `Đã khôi phục ${VOLUME_4} và 2 mục đi kèm về Mùa gió chướng, sau Quyển 3.`,
    );
    for (const name of [VOLUME_4, ALONG, ALONG_DRAFT])
      await expect(row(page, name)).toHaveCount(0);
    await expect(row(page, "Bến đợi")).toHaveCount(1);
    await expect(restore(page, "Chậu mai của ông Bảy")).toBeFocused();
  });

  test("after volume 4 is purged the chapter returns outside without asking", async ({
    page,
  }) => {
    await openArchive(page);
    await row(page, VOLUME_4).hover();
    await purge(page, VOLUME_4).click();
    await expect(dialog(page)).toContainText(
      "1 Chương lưu trữ riêng của Quyển này được giữ lại, khi khôi phục sẽ về ngoài Quyển.",
    );
    await inDialog(page, "Xóa vĩnh viễn 3 mục").click();
    await total(page, "47 mục");
    await expect(row(page, "Bến đợi").locator("[data-place]")).toHaveText(
      "Ngoài Quyển",
    );
    await restore(page, "Bến đợi").click();
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toContainText("Chương ngoài Quyển.");
    await total(page, "46 mục");
  });
});

test.describe("archive page", () => {
  test("coming from the notice clears filters, marks the row and shows it", async ({
    page,
  }) => {
    await openVolume(page);
    await chapterCommand(page, CHAPTER_11, "Lưu trữ");
    await toast(page)
      .getByRole("button", { name: "Xem trong Lưu trữ" })
      .click();
    const marked = rows(page).and(page.locator("[data-highlighted]"));
    await expect(marked).toHaveCount(1);
    await expect(marked).toContainText(CHAPTER_11);
    await expect(marked).toBeInViewport({ ratio: 1 });
    await total(page, "51 mục");
  });

  test("a marked row on a later page opens that page", async ({ page }) => {
    await openArchive(page, `?focus=${volumeId(101)}`);
    const marked = page.locator("[data-highlighted]");
    await expect(marked).toContainText("Quyển 1 · Chín đêm");
    await expect(marked).toBeInViewport({ ratio: 1 });
  });

  test("filters by name without accents, kind and story", async ({ page }) => {
    await openArchive(page);
    await total(page, "50 mục");
    await page
      .getByRole("textbox", { name: "Tìm trong Lưu trữ" })
      .fill("ben doi");
    await expect(rows(page)).toHaveCount(1);
    await total(page, "1 / 50 mục");
    await page.getByRole("button", { name: "Bỏ lọc" }).click();
    await page.getByRole("combobox", { name: /Loại/ }).click();
    await page.getByRole("option", { name: "Quyển", exact: true }).click();
    await total(page, "2 / 50 mục");
    await page.getByRole("combobox", { name: /Truyện/ }).click();
    await page.getByRole("option", { name: "Mùa gió chướng" }).click();
    await total(page, "1 / 50 mục");
  });

  test("restoring the last row of the last page goes to the previous page", async ({
    page,
  }) => {
    await openArchive(page);
    await page.getByRole("combobox", { name: /Truyện/ }).click();
    await page.getByRole("option", { name: "Mùa gió chướng" }).click();
    await total(page, "25 / 50 mục");
    await goToPage(page, 2);
    await expect(rows(page)).toHaveCount(1);
    await rows(page)
      .getByRole("button", { name: /^Khôi phục/ })
      .click();
    await expect(rows(page)).toHaveCount(24);
    await expect(
      rows(page)
        .last()
        .getByRole("button", { name: /^Khôi phục/ }),
    ).toBeFocused();
    // Bộ lọc còn nguyên.
    await total(page, "24 / 49 mục");
  });

  test("restoring a volume that empties the last page keeps focus on a row", async ({
    page,
  }) => {
    await openArchive(page);
    await goToPage(page, 3);
    await expect(rows(page)).toHaveCount(2);
    await restore(page, "Quyển 1 · Chín đêm").click();
    await expect(rows(page)).toHaveCount(24);
    await expect(
      rows(page)
        .last()
        .getByRole("button", { name: /^Khôi phục/ }),
    ).toBeFocused();
  });

  test("a batch may continue on the next page", async ({ page }) => {
    await openArchive(page, "?state=many");
    await total(page, "300 mục");
    await expect(rows(page)).toHaveCount(24);
    await expect(rows(page).last()).toContainText(VOLUME_4);
    await goToPage(page, 2);
    await expect(rows(page).first()).toContainText(ALONG);
    await expect(rows(page).first()).toContainText("Đi cùng Quyển 4");
  });

  test("purging a story needs its name, accents optional", async ({ page }) => {
    await openArchive(page);
    await row(page, "Chậu mai của ông Bảy").hover();
    await purge(page, "Chậu mai của ông Bảy").click();
    const submit = inDialog(page, "Xóa vĩnh viễn 26 mục");
    await expect(submit).toBeDisabled();
    const input = dialog(page).getByRole("textbox");
    await input.fill("Chậu mai");
    await expect(submit).toBeDisabled();
    await input.fill("chau mai cua ong bay");
    await expect(submit).toBeEnabled();
    // Enter trong ô, cả lúc bộ gõ đang ghép, không chạy nút xóa.
    await input.dispatchEvent("keydown", {
      key: "Enter",
      keyCode: 229,
      isComposing: true,
      bubbles: true,
    });
    await input.press("Enter");
    await expect(dialog(page)).toBeVisible();
    await submit.click();
    await expect(toast(page)).toContainText(
      "Đã xóa vĩnh viễn «Chậu mai của ông Bảy».",
    );
    await total(page, "49 mục");
  });

  test("purging a profile in use leaves a result line with its reviews", async ({
    page,
  }) => {
    await openArchive(page);
    await row(page, "Người giữ đèn").hover();
    await purge(page, "Người giữ đèn").click();
    await expect(dialog(page)).toContainText("30 việc sẽ vào Cần xử lý.");
    await inDialog(page, "Xóa vĩnh viễn").click();
    const result = page
      .getByRole("status")
      .filter({ hasText: "Đã xóa vĩnh viễn «Người giữ đèn»." });
    await expect(result).toBeVisible();
    await expect(toast(page)).toHaveCount(0);
    await result
      .getByRole("button", { name: "Xem 30 việc trong Cần xử lý" })
      .click();
    await expect(page).toHaveURL(/#\/p\/review-queue-sample$/);
  });
});

test.describe("changes behind an open box", () => {
  test("archiving a chapter asks to look again", async ({ page }) => {
    await openVolume(page, 2, "case=stale");
    await chapterCommand(page, CHAPTER_12, "Lưu trữ");
    await expect(dialog(page)).toContainText(
      "Xem lại ảnh hưởng trước khi lưu trữ.",
    );
    await expect(inDialog(page, "Lưu trữ 10 mục")).toBeDisabled();
    await inDialog(page, "Xem trước lại").click();
    await inDialog(page, "Lưu trữ 11 mục").click();
    await expect(toast(page)).toContainText("và 10 mục đi kèm.");
  });

  test("removing a volume asks to look again", async ({ page }) => {
    await openVolume(page, 3, "case=stale");
    await volumeCommand(page, 3, "Xóa Quyển");
    await expect(inDialog(page, KEEP_CONTENT)).toBeDisabled();
    await inDialog(page, "Xem trước lại").click();
    await expect(dialog(page).getByRole("listitem").nth(1)).toContainText("2");
    await inDialog(page, KEEP_CONTENT).click();
    await expect(toast(page)).toContainText("Đã xóa Quyển 3.");
  });

  test("purging asks to look again", async ({ page }) => {
    await openArchive(page, "?case=stale");
    await row(page, VOLUME_4).hover();
    await purge(page, VOLUME_4).click();
    await expect(inDialog(page, "Xóa vĩnh viễn 3 mục")).toBeDisabled();
    await inDialog(page, "Xem trước lại").click();
    await inDialog(page, "Xóa vĩnh viễn 4 mục").click();
    await expect(toast(page)).toContainText(`Đã xóa vĩnh viễn «${VOLUME_4}».`);
  });
});

test.describe("situations", () => {
  test("first: an explanation and no filters", async ({ page }) => {
    await openArchive(page, "?state=first");
    await expect(frame(page)).toContainText("Chưa có mục nào trong Lưu trữ.");
    await expect(frame(page)).toContainText(
      "Mục bạn xóa hoặc lưu trữ ở Thư viện và Soạn thảo sẽ nằm ở đây, kèm vị trí cũ, cho tới khi bạn khôi phục.",
    );
    await expect(
      page.getByRole("textbox", { name: "Tìm trong Lưu trữ" }),
    ).toHaveCount(0);
  });

  test("loading and no match", async ({ page }) => {
    await openArchive(page, "?state=loading");
    await expect(frame(page)).toContainText("Đang tải Lưu trữ…");
    await expect(rows(page)).toHaveCount(0);
    await openArchive(page, "?state=no_match");
    await expect(frame(page)).toContainText("Không có mục khớp bộ lọc.");
    await expect(frame(page)).toContainText("bỏ lọc để xem cả 50 mục.");
    await page.getByRole("button", { name: "Bỏ lọc" }).last().click();
    await expect(rows(page)).toHaveCount(24);
  });

  test("off: wiki and timeline kinds leave the list and the filter", async ({
    page,
  }) => {
    await openArchive(page, "?state=off");
    await expect(frame(page)).toContainText("Các mục vẫn còn trong kho.");
    await expect(row(page, "Người giữ đèn")).toHaveCount(0);
    await expect(row(page, "Lịch kể mùa nước")).toHaveCount(0);
    await page.getByRole("combobox", { name: /Loại/ }).click();
    await expect(page.getByRole("option", { name: "Bản thảo" })).toBeVisible();
    for (const name of ["Hồ sơ Wiki", "Thẻ Wiki", "Timeline", "Cảnh"])
      await expect(page.getByRole("option", { name })).toHaveCount(0);
  });

  test("read only: every write is disabled, looking still works", async ({
    page,
  }) => {
    await openArchive(page, "?state=read_only");
    await expect(frame(page)).toContainText(
      "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
    );
    await expect(rows(page)).toHaveCount(24);
    for (const button of await rows(page).getByRole("button").all())
      await expect(button).toBeDisabled();
    // Nút xóa vĩnh viễn vẫn chỉ hiện khi rê vào hàng.
    const name = "Người giữ đèn";
    await page.mouse.move(0, 0);
    await expect(purge(page, name)).toHaveCSS("opacity", "0");
    await row(page, name).hover();
    await expect(purge(page, name)).toHaveCSS("opacity", "0.45");
    await goToPage(page, 2);
    await expect(rows(page)).toHaveCount(24);

    await openVolume(page, 3, "state=read_only");
    await expect(
      page.getByRole("button", { name: "Chương", exact: true }),
    ).toBeDisabled();
    await chapterMore(page, "Chương 28 · Cửa sông").focus();
    await page.keyboard.press("Delete");
    await expect(chapters(page)).toHaveCount(4);
    const disabled = (name) =>
      page.locator("[role=menuitem][aria-disabled=true]", { hasText: name });
    await chapterMore(page, "Chương 28 · Cửa sông").click();
    for (const name of ["Đổi tên…", "Dời…", "Lưu trữ", "Xóa"])
      await expect(disabled(name)).toHaveCount(1);
    await expect(disabled("Mở")).toHaveCount(0);
    await page.keyboard.press("Escape");
    await chapterMore(page, "Quyển 3").click();
    for (const name of ["Lưu trữ cả Quyển…", "Xóa Quyển"])
      await expect(disabled(name)).toHaveCount(1);
    await expect(disabled("Xuất Markdown…")).toHaveCount(0);
  });

  test("locked: the table is hidden until the vault reopens", async ({
    page,
  }) => {
    for (const open of [openArchive, (p, q) => openVolume(p, 2, q.slice(1))]) {
      await open(page, "?state=locked");
      await expect(frame(page)).toContainText(
        "Kho đang bị một chương trình khác giữ.",
      );
      await expect(frame(page).getByRole("list")).toHaveCount(0);
      await page.getByRole("button", { name: "Mở lại" }).click();
      await expect(frame(page).getByRole("list").first()).toBeVisible();
    }
  });

  test("busy: rows stay and retry repeats that very write", async ({
    page,
  }) => {
    await openArchive(page, "?state=busy");
    const band = page
      .getByRole("status")
      .filter({ hasText: "Kho đang bận. Thử lại sau giây lát." });
    await expect(band).toBeVisible();
    await expect(row(page, "Sáng chợ · 3")).toHaveCount(1);
    await page.getByRole("button", { name: "Thử lại" }).click();
    await expect(toast(page)).toContainText(
      "Đã khôi phục «Sáng chợ · 3» về Chợ nổi.",
    );
    await expect(row(page, "Sáng chợ · 3")).toHaveCount(0);
    await expect(band).toHaveCount(0);

    await restore(page, "Con đò ở bến sau").click();
    await expect(band).toBeVisible();
    await expect(row(page, "Con đò ở bến sau")).toHaveCount(1);
    await page.getByRole("button", { name: "Thử lại" }).click();
    await expect(toast(page)).toContainText("«Con đò ở bến sau»");
  });

  test("busy: the volume returned but the chapter did not", async ({
    page,
  }) => {
    await openArchive(page, "?state=busy");
    await askWharf(page);
    await inDialog(page, "Khôi phục").click();
    await expect(dialog(page)).toContainText("Kho đang bận.");
    await inDialog(page, "Thử lại").click();
    await expect(toast(page)).toContainText(
      `Đã khôi phục ${VOLUME_4} về Mùa gió chướng. «Bến đợi» còn ở Lưu trữ vì kho đang bận.`,
    );
    await expect(row(page, VOLUME_4)).toHaveCount(0);
    await expect(row(page, "Bến đợi")).toHaveCount(1);
    await frame(page).getByRole("button", { name: "Thử lại" }).click();
    await expect(toast(page)).toContainText(
      "Đã khôi phục «Bến đợi» về Quyển 4, vị trí 34.",
    );
  });

  test("busy: undoing the half restore clears its retry", async ({ page }) => {
    await openArchive(page, "?state=busy");
    await askWharf(page);
    await inDialog(page, "Khôi phục").click();
    await inDialog(page, "Thử lại").click();
    await expect(toast(page)).toContainText("còn ở Lưu trữ");
    const again = frame(page).getByRole("button", { name: "Thử lại" });
    await expect(again).toBeVisible();
    await undo(page);
    await expect(row(page, VOLUME_4)).toHaveCount(1);
    await expect(again).toHaveCount(0);
    await askWharf(page);
  });

  test("busy on the volume page: the row stays and retry finishes it", async ({
    page,
  }) => {
    await openVolume(page, 2, "state=busy");
    await expect(frame(page)).toContainText("Kho đang bận.");
    await expect(chapters(page)).toHaveCount(4);
    await page.getByRole("button", { name: "Thử lại" }).click();
    await expect(toast(page)).toContainText(`Đã lưu trữ ${CHAPTER_11}.`);
    await expect(chapters(page)).toHaveCount(3);
  });
});

test.describe("keyboard", () => {
  test("Escape closes every box and focus returns to its opener", async ({
    page,
  }) => {
    await openArchive(page);
    for (const opener of [
      restore(page, "Bến đợi"),
      purge(page, "Người giữ đèn"),
    ]) {
      await opener.focus();
      await page.keyboard.press("Enter");
      await expect(inDialog(page, "Hủy")).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(dialog(page)).toHaveCount(0);
      await expect(opener).toBeFocused();
    }
    await openVolume(page, 3);
    for (const command of ["Lưu trữ cả Quyển…", "Xóa Quyển"]) {
      await volumeCommand(page, 3, command);
      await expect(inDialog(page, "Hủy")).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(chapterMore(page, "Quyển 3")).toBeFocused();
    }
  });
});

test.describe("geometry", () => {
  const smallTargets = (root) =>
    root.evaluate((node) =>
      [...node.querySelectorAll("button, a[href], input, [role=combobox]")]
        .filter((item) => item.getClientRects().length > 0)
        .map((item) => {
          // Ô chọn bấm được trên cả nhãn.
          const target = item.closest("label") ?? item;
          const { width, height } = target.getBoundingClientRect();
          return [target.textContent.trim(), width, height];
        })
        .filter(([, width, height]) => width < 24 || height < 24),
    );
  const overflow = (page) =>
    page.evaluate(
      () =>
        document.querySelector("[data-scroll-pane]").scrollWidth -
        document.querySelector("[data-scroll-pane]").clientWidth,
    );

  async function expectBox(page, primary) {
    const box = await dialog(page).boundingBox();
    expect(box.width).toBe(560);
    for (const name of ["Hủy", primary]) {
      await expect(inDialog(page, name)).toBeInViewport({ ratio: 1 });
      const button = await inDialog(page, name).boundingBox();
      expect(button.y + button.height).toBeLessThanOrEqual(box.y + box.height);
      expect(button.x + button.width).toBeLessThanOrEqual(box.x + box.width);
    }
    expect(await smallTargets(dialog(page))).toEqual([]);
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toHaveCount(0);
  }

  for (const width of [1440, 1100]) {
    test(
      `fits at ${width} px`,
      { tag: width === 1100 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await openArchive(page);
        expect(await overflow(page)).toBe(0);
        expect(await smallTargets(frame(page))).toEqual([]);
        // Không nút nào tràn khỏi hàng, và cột tiêu đề thẳng cột dữ liệu.
        const cut = await rows(page).evaluateAll(
          (items) =>
            items.filter((item) => item.scrollWidth > item.clientWidth).length,
        );
        expect(cut).toBe(0);
        const head = await page
          .getByText("Vị trí cũ", { exact: true })
          .boundingBox();
        const place = await rows(page)
          .first()
          .locator("[data-place]")
          .boundingBox();
        expect(Math.abs(head.x - place.x)).toBeLessThan(1);

        await askWharf(page);
        await expectBox(page, "Khôi phục");
        await row(page, "Chậu mai của ông Bảy").hover();
        await purge(page, "Chậu mai của ông Bảy").click();
        await expectBox(page, "Xóa vĩnh viễn 26 mục");

        await openVolume(page, 3);
        expect(await overflow(page)).toBe(0);
        expect(await smallTargets(frame(page))).toEqual([]);
        await volumeCommand(page, 3, "Xóa Quyển");
        await expectBox(page, KEEP_CONTENT);
        await volumeCommand(page, 3, "Lưu trữ cả Quyển…");
        await expectBox(page, "Lưu trữ 6 mục");
      },
    );
  }

  test("200 attached items: both buttons stay visible at 1.100 px", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    await openVolume(page, 2, "state=many");
    await chapterCommand(page, CHAPTER_12, /^Xóa/);
    await expect(dialog(page)).toContainText("và 200 mục đi kèm?");
    await expectBox(page, "Xóa 201 mục");
  });
});

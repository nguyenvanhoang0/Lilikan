// Kho có bản làm việc hỏng: phục hồi đúng kho đó từ bản sao lưu trên máy (phiếu P-G11).
import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";

const VAULT = "D:\\Viết\\Kho Lilikan";
const button = (page, name) => page.getByRole("button", { name, exact: true });
const RESTORE = "Phục hồi từ bản sao lưu…";
const failedHeading = (page) =>
  page.getByRole("heading", { name: "Chưa mở được kho", exact: true });
const libraryHeading = (page) =>
  page.getByRole("heading", { name: "Thư viện", exact: true });

// Nút «Đóng» ở chân hộp; đầu hộp còn nút × cùng tên.
const closing = (dialog) => button(dialog, "Đóng").last();

async function press(page, mode, name) {
  const target = button(page, name);
  await expect(target).toBeEnabled();
  if (mode === "mouse") return target.click();
  const focused = () =>
    target.evaluate((node) => node === document.activeElement);
  for (let step = 0; step < 20 && !(await focused()); step += 1) {
    await page.keyboard.press("Tab");
  }
  await expect(target).toBeFocused();
  await page.keyboard.press("Enter");
}

// Ca 1, 9: đi hết Mục tiêu. Hộp nói bản sao lưu lúc nào và chữ viết sau đó nằm ở đâu.
for (const mode of ["mouse", "keyboard"]) {
  test(`P-G11 a damaged vault is restored in place by ${mode} (1, 9)`, async ({
    page,
  }) => {
    await page.goto("/?backup-workspace=damaged");
    await expect(failedHeading(page)).toBeVisible();
    await expect(page.getByRole("alert")).toContainText("đã hỏng hoặc mất");
    await expect(button(page, "Mở kho đang có")).toHaveCount(0);
    await press(page, mode, RESTORE);
    const dialog = page.getByRole("dialog");
    await expect(dialog.getByRole("radio")).toHaveCount(3);
    await press(page, mode, "Tiếp");
    await expect(dialog.locator("[data-replace-loss]")).toContainText(
      /chụp lúc .*nằm ở bản cũ, được cất nguyên trên máy/,
    );
    await expect(dialog.getByTitle(VAULT)).toBeVisible();
    await expect(dialog.getByLabel("Tên thư mục kho mới")).toHaveCount(0);
    await press(page, mode, "Phục hồi");
    const done = page.getByRole("dialog", { name: "Đã phục hồi" });
    await expect(done).toContainText("đúng chỗ cũ");
    await expect(done.locator("[data-old-copy]")).toContainText("Bản cũ đã");
    await press(page, mode, "Mở thư mục");
    await closing(done).click();
    await expect(libraryHeading(page)).toBeVisible();
    await expect(page.getByText("Mùa gió chướng").first()).toBeVisible();
  });
}

// Ca 6b: tệp đang bị giữ không phải là hỏng.
test("P-G11 a held workspace offers no restore (6b)", async ({ page }) => {
  await page.goto("/?backup-workspace=busy");
  await expect(failedHeading(page)).toBeVisible();
  await expect(page.getByRole("alert")).toContainText(
    "Một chương trình khác đang giữ tệp của kho",
  );
  await expect(button(page, RESTORE)).toHaveCount(0);
  await expect(button(page, "Thử lại")).toBeVisible();
});

// Ca 6c: kho mở được mà Chương đọc lỗi. Hộp nêu tên Chương; bỏ hộp thì vẫn ở Soạn thảo.
test("P-G11 a chapter that cannot be read leads to the restore (6c)", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByText("Mùa gió chướng").first().click();
  await expect(page).toHaveURL(/#\/story\//);
  const link = page.locator("a[href*='#/studio/']").first();
  const href = await link.getAttribute("href");
  await page.goto(`/?backup-workspace=chapter${href}`);
  // Lỗi mở trang hiện hộp như mọi mã `dialog`; đóng hộp thì lối phục hồi nằm ngay dưới lỗi.
  const failed = page.getByRole("dialog", { name: "Không mở được trang này" });
  await closing(failed).click();
  const notice = page.locator("[data-damaged-chapter]");
  await expect(notice).toContainText("đã hỏng một phần");
  await button(page, RESTORE).click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await expect(dialog).toContainText("Chương đang đọc lỗi: «");
  await expect(dialog).toContainText(
    "Các Chương khác có thể vẫn đọc được ở bản cũ đã cất.",
  );
  await page.keyboard.press("Escape");
  await expect(notice).toBeVisible();

  await button(page, RESTORE).click();
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  const done = page.getByRole("dialog", { name: "Đã phục hồi" });
  await expect(done).toBeVisible();
  await closing(done).click();
  await expect(libraryHeading(page)).toBeVisible();
});

// Gói hỏng: báo lỗi, màn vẫn còn «Thử lại» và lượt phục hồi quay lại đúng hộp.
test("P-G11 a failed restore keeps the way back (bất biến 2)", async ({
  page,
}) => {
  await page.goto("/?backup-workspace=damaged&backup-corrupt=1");
  await button(page, RESTORE).click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  const card = page.getByRole("region", { name: "Việc nền" });
  await expect(card.getByRole("alert")).toContainText("Không đọc được tệp này");
  await expect(failedHeading(page)).toBeVisible();
  await button(card, "Chọn tệp khác…").click();
  await button(dialog, "Tiếp").click();
  await expect(dialog.locator("[data-replace-loss]")).toBeVisible();
});

// Ca 7: nơi tự chọn có gói của kho khác hoặc chỉ có gói Truyện thì nói rõ lối ra, không phục hồi đè.
for (const [found, message] of [
  ["registered", "là của kho khác"],
  ["stories_only", "chỉ có gói của từng Truyện"],
  ["none", "Không thấy bản sao lưu"],
]) {
  test(`P-G11 a place holding ${found} is refused with a way out (7)`, async ({
    page,
  }) => {
    await page.goto(`/?backup-workspace=damaged&backup-found=${found}`);
    await button(page, RESTORE).click();
    const dialog = page.getByRole("dialog");
    await button(dialog, "Tìm ở nơi khác…").click();
    await expect(dialog.getByRole("alert")).toContainText(message);
    // Bản đã tìm thấy lúc đầu vẫn dùng được.
    await expect(dialog.getByRole("radio")).toHaveCount(3);
    await expect(button(dialog, "Tiếp")).toBeEnabled();
  });
}

// Ca 10: nơi sao lưu riêng được giữ, và tác giả được hỏi một dòng.
test("P-G11 the previous backup place is asked about (10)", async ({
  page,
}) => {
  await page.addInitScript(() => {
    sessionStorage.setItem(
      "lilikan.backup-sample",
      JSON.stringify({
        "backup.destination": "E:\\Sao luu",
        "journal.in_backup": true,
      }),
    );
  });
  await page.goto("/?backup-workspace=damaged");
  await button(page, RESTORE).click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  const asked = dialog.locator("[data-previous-destination]");
  await expect(asked).toContainText("Trước đây bạn sao lưu vào E:\\Sao luu");
  await expect(button(asked, "Chọn nơi khác…")).toBeEnabled();
  await button(asked, "Dùng tiếp").click();
  await expect(dialog).toContainText("Kho này sao lưu vào E:\\Sao luu.");
  await expect(asked).toHaveCount(0);
});

for (const width of [1000, 360]) {
  test(`P-G11 the restore screens fit at ${width} px`, async ({
    page,
  }, info) => {
    await page.setViewportSize({ width, height: 700 });
    await page.goto("/?backup-workspace=damaged");
    await expect(button(page, RESTORE)).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath(`gate-${width}.png`) });
    await button(page, RESTORE).click();
    const dialog = page.getByRole("dialog");
    await button(dialog, "Tiếp").click();
    await expect(button(dialog, "Phục hồi")).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath(`review-${width}.png`) });
    await button(dialog, "Phục hồi").click();
    const done = page.getByRole("dialog", { name: "Đã phục hồi" });
    await expect(closing(done)).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath(`done-${width}.png`) });
    expect(await pageWidth(page)).toBe(width);
  });
}

// nhóm: chinh, settings
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Phiếu P-E90, phần giao diện của Bảng ca. Lõi và adapter ở `rebuild/tests/relink.rs` và
// `src-tauri/src/tests/package_jobs/automatic/recovery.rs`.
const NEW_FOLDER = "E:\\Viết\\Kho Lilikan";
// Nút lặp ở nhiều hàng nên tên truy cập có thêm tên phạm vi.
const backupNow = (scope) =>
  scope.getByRole("button", { name: /^Sao lưu ngay/ });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
// Nối lại, dựng lại chạy nền: kết quả và lỗi ở thẻ, không ở hộp (phiếu P-F42, Phần 2 hàng 2b2).
const card = (page) => page.getByRole("region", { name: "Việc nền" });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const paused = (page) => page.locator("[data-status-backup-paused] button");
const missing = (page) => page.locator("[data-vault-missing]");
const requests = async (page, command) =>
  (await sampleIpc(page.evaluate.bind(page)).calls())
    .filter((call) => call.command === command)
    .map(({ req }) => req);

async function start(page, { destination = "", query = "" } = {}) {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
  await page.addInitScript(
    (value) =>
      sessionStorage.setItem(
        "lilikan.backup-sample",
        JSON.stringify({
          "backup.destination": value,
          "journal.in_backup": true,
        }),
      ),
    destination,
  );
  await page.goto(`/?backup-missing=workspace${query}`);
  await button(page, "Để sau, vẫn viết").click();
}

async function write(page) {
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Nước lên chậm.");
}

async function openData(page) {
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  await page
    .locator("[data-settings-general] nav button")
    .filter({ hasText: "Dữ liệu" })
    .click();
}

test("ca 8: the status bar says backups are paused and reconnects without leaving the studio", async ({
  page,
}) => {
  await start(page);
  await write(page);
  await expect(paused(page)).toHaveText(
    "Sao lưu tạm dừng · không thấy thư mục kho",
  );
  const url = page.url();
  await paused(page).click();
  await expect(dialog(page)).toContainText("Không thấy thư mục kho");
  // Đúng ba lối của màn 4c: «Chỉ chỗ mới…» là nút chính và nhận focus, «Dựng lại bộ tệp…» là dòng dưới
  // (phiếu P-F42, hàng 6e).
  await expect(dialog(page).locator("footer button")).toHaveText([
    "Để sau, vẫn viết",
    "Chỉ chỗ mới…",
    "Dựng lại bộ tệp từ bản làm việc…",
  ]);
  await expect(button(dialog(page), "Chỉ chỗ mới…")).toBeFocused();
  const top = async (name) =>
    (await button(dialog(page), name).boundingBox()).y;
  expect(await top("Chỉ chỗ mới…")).toBe(await top("Để sau, vẫn viết"));
  expect(await top("Dựng lại bộ tệp từ bản làm việc…")).toBeGreaterThan(
    await top("Chỉ chỗ mới…"),
  );
  await button(dialog(page), "Để sau, vẫn viết").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(paused(page)).toBeFocused();
  expect(page.url()).toBe(url);

  const reported = (await requests(page, "vaultBackupAuto")).length;
  await paused(page).click();
  await button(dialog(page), "Chỉ chỗ mới…").click();
  // Hộp đóng ngay khi việc bắt đầu, con trỏ về vùng viết: viết tiếp được trong lúc chạy.
  await expect(dialog(page)).toHaveCount(0);
  await expect(editor(page)).toBeFocused();
  await expect(card(page)).toContainText(NEW_FOLDER);
  await expect(paused(page)).toHaveCount(0);
  const reports = (await requests(page, "vaultBackupAuto")).slice(reported);
  expect(reports.map(({ trigger }) => trigger)).toEqual(["opened"]);
  await button(card(page), "Đóng").click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type(" Gió nổi.");
  await expect(editor(page)).toContainText("Nước lên chậm. Gió nổi.");
  expect(page.url()).toBe(url);
});

test("ca 8: rebuilding from the studio stays in the studio, also when it is dismissed", async ({
  page,
}) => {
  await start(page);
  await write(page);
  const url = page.url();
  await paused(page).click();
  await button(dialog(page), "Dựng lại bộ tệp từ bản làm việc…").click();
  await button(dialog(page), "Hủy").click();
  await expect(dialog(page)).toHaveCount(0);
  await paused(page).click();
  await button(dialog(page), "Dựng lại bộ tệp từ bản làm việc…").click();
  await button(dialog(page), "Chọn…").click();
  await button(dialog(page), "Dựng lại").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(card(page)).toContainText("Kho đang trỏ tới");
  await button(card(page), "Đóng").click();
  await expect(paused(page)).toHaveCount(0);
  await expect(editor(page)).toContainText("Nước lên chậm.");
  expect(page.url()).toBe(url);
});

for (const width of [1440, 900]) {
  test(
    `ca 8: the paused notice fits the status bar at ${width} px`,
    { tag: width === 900 ? [] : "@lap" },
    async ({ page }) => {
      await start(page);
      await write(page);
      await page.setViewportSize({ width, height: 800 });
      const bar = await page.locator("[data-status-bar]").boundingBox();
      const notice = await paused(page).boundingBox();
      const save = await page.locator("[data-status-save]").boundingBox();
      expect(notice.x).toBeGreaterThanOrEqual(save.x + save.width);
      expect(notice.x + notice.width).toBeLessThanOrEqual(bar.x + bar.width);
      expect(notice.y).toBeGreaterThanOrEqual(bar.y);
      expect(notice.y + notice.height).toBeLessThanOrEqual(bar.y + bar.height);
    },
  );
}

test("ca 8b: a separate destination is not paused, and Settings offers both ways back", async ({
  page,
}) => {
  await start(page, { destination: "E:\\Sao lưu" });
  await write(page);
  await expect(page.locator("[data-status-bar]")).toBeVisible();
  await expect(paused(page)).toHaveCount(0);
  await openData(page);
  await expect(missing(page)).toContainText("Không thấy thư mục kho");
  await expect(missing(page).getByRole("button")).toHaveText([
    "Chỉ chỗ mới…",
    "Dựng lại bộ tệp từ bản làm việc…",
  ]);
  await expect(page.getByText(/sao lưu tạm dừng/i)).toHaveCount(0);
  await expect(backupNow(page).first()).toBeEnabled();

  await button(missing(page), "Chỉ chỗ mới…").click();
  await expect(card(page)).toContainText("Kho đang trỏ tới");
  await button(card(page), "Đóng").click();
  await expect(card(page)).toHaveCount(0);
  await expect(missing(page)).toHaveCount(0);
  // Dòng thư mục kho và danh sách kho (P-G43) cùng sang đường dẫn mới.
  const shown = page.getByTitle(NEW_FOLDER, { exact: true });
  await expect(shown).toHaveCount(2);
  await expect(shown.first()).toBeVisible();
  await expect(
    page.locator("[data-vault-list] li[data-current]").getByTitle(NEW_FOLDER),
  ).toBeVisible();
});

for (const [name, code, reason_key, message] of [
  ["ca 4", "io.unreadable", "no_backup", "chưa có bản sao lưu nào của kho"],
  ["ca 6", "conflict.state", "folder_not_empty", "Thư mục này đã có tệp"],
]) {
  test(`${name}: ${reason_key} explains itself and offers another folder`, async ({
    page,
  }) => {
    await start(page);
    await openData(page);
    const ipc = sampleIpc(page.evaluate.bind(page));
    const command =
      name === "ca 4" ? "vaultFolderRelink" : "vaultRebuildFolder";
    await ipc.fail(command, 1, code, {
      fields: [{ field: "destination", reason_key }],
    });
    if (name === "ca 4") {
      await button(missing(page), "Chỉ chỗ mới…").click();
    } else {
      await button(missing(page), "Dựng lại bộ tệp từ bản làm việc…").click();
      await button(dialog(page), "Chọn…").click();
      await button(dialog(page), "Dựng lại").click();
    }
    await expect(card(page).getByRole("alert")).toContainText(message);
    await button(card(page), "Chọn thư mục khác…").click();
    if (name === "ca 6") {
      await expect(dialog(page)).toContainText("Chưa chọn thư mục");
      await button(dialog(page), "Chọn…").click();
      await button(dialog(page), "Dựng lại").click();
    }
    await expect(card(page)).toContainText("Kho đang trỏ tới");
    await button(card(page), "Đóng").click();
    await expect(missing(page)).toHaveCount(0);
    const [first, second] = await requests(page, command);
    expect(second.op_id).not.toBe(first.op_id);
  });
}

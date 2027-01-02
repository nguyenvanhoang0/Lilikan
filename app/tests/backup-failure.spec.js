// nhóm: settings
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Phiếu P-E94, phần giao diện của Bảng ca. Cầu mẫu không tự sao lưu: `settleBackup` kết thúc một lượt như adapter
// (nhớ lỗi, báo sự kiện). Phần adapter ở `src-tauri/src/tests/package_jobs/automatic/failure.rs`.
// Số gói giữ lấy từ danh mục, không chép số vào bộ thử.
const { the_he_sao_luu: KEPT, the_he_toan_thu_vien: KEPT_LIBRARY } = PARAMS.goi;
const SETTINGS_KEY = "lilikan.backup-sample";
const LOST = {
  code: "io.unreadable",
  retry: false,
  detail: JSON.stringify({ reason: "target_lost" }),
  fields: null,
};
const FULL = { code: "io.disk_full", retry: true, detail: null, fields: null };
const LIBRARY = { kind: "library" };

// Nút lặp ở nhiều hàng nên tên truy cập có thêm tên phạm vi.
const backupNow = (scope) =>
  scope.getByRole("button", { name: /^Sao lưu ngay/ });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const link = (page, name) => page.getByRole("link", { name, exact: true });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const error = (page) => page.locator("[data-status-backup-error]");
const time = (page) => page.locator('[data-status-item="last_backup"]');
const notice = (page) => page.locator("[data-backup-notice]");
const cardOf = (page) => page.locator("[data-backup-card]");
const reason = (page) => page.locator("[data-backup-reason]");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const settle = (page, run) =>
  page.evaluate((run) => globalThis.lilikanSample.settleBackup(run), run);
// Giờ hôm nay theo máy chạy bộ thử, để thanh luôn ghi «hôm nay».
const today = (hour, minute = 0) => new Date().setHours(hour, minute, 0, 0);

async function start(page, { destination = "D:\\Sao lưu", query = "" } = {}) {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
  await page.addInitScript(
    ([key, value]) => {
      if (sessionStorage.getItem(key) === null)
        sessionStorage.setItem(
          key,
          JSON.stringify({
            "backup.destination": value,
            "journal.in_backup": true,
          }),
        );
    },
    [SETTINGS_KEY, destination],
  );
  await page.goto(`/${query}`);
}

// Tạo Truyện, mở Chương đầu. Trả phạm vi sao lưu của Truyện.
async function write(page) {
  await button(page, "+ Tạo Truyện").click();
  await expect(page).toHaveURL(/#\/story\//);
  const id = page.url().split("/").at(-1);
  await button(page, "Chương mới").click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Nước lên chậm.");
  return { kind: "story", id };
}

async function showTime(page) {
  await button(page, "Mục trên thanh trạng thái").click();
  await page
    .getByRole("menuitemcheckbox", { name: "Sao lưu gần nhất", exact: true })
    .click();
}

test("ca 1, 3, 7, 12: a lost drive shows at once, explains itself, and clears after the next run", async ({
  page,
}) => {
  await start(page);
  const scope = await write(page);
  await expect(error(page)).toHaveCount(0);
  await settle(page, {
    scope,
    title: "Bến đợi",
    error: LOST,
    unreadable: true,
  });
  // Mục «Sao lưu gần nhất» mặc định tắt: câu lỗi vẫn hiện, không phải rời trang.
  await expect(error(page)).toHaveText("Sao lưu lỗi");
  await expect(time(page)).toHaveCount(0);

  await link(page, "Thư viện").click();
  await expect(notice(page)).toContainText("Sao lưu lỗi · Bến đợi");
  // P-E73: dải mang màu và biểu tượng lỗi, nằm giữa hàng tiêu đề và Kệ; cả trang chỉ có một nút «Viết tiếp».
  await expect(notice(page)).toHaveRole("status");
  await expect(notice(page).locator("svg")).toBeVisible();
  const [border, errorColor] = await notice(page).evaluate((node) => {
    const probe = node.ownerDocument.createElement("i");
    probe.style.color = "var(--color-error)";
    node.append(probe);
    const colors = [
      getComputedStyle(node).borderTopColor,
      getComputedStyle(probe).color,
    ];
    probe.remove();
    return colors;
  });
  expect(border).toBe(errorColor);
  await expect(button(page, "Viết tiếp")).toHaveCount(1);
  const place = async (locator) => (await locator.boundingBox()).y;
  const bandTop = await place(notice(page));
  expect(await place(button(page, "Viết tiếp"))).toBeLessThan(bandTop);
  expect(
    await place(page.getByRole("heading", { name: /^Truyện · / })),
  ).toBeGreaterThan(bandTop);
  await expect(notice(page).getByRole("button")).toHaveText(["Xem"]);
  await button(notice(page), "Xem").click();
  await expect(page).toHaveURL(/#\/settings\/data$/);
  await expect(
    page.getByText("Sao lưu lỗi · không thấy nơi lưu", { exact: true }),
  ).toBeVisible();
  await expect(reason(page)).toBeVisible();

  await page.goBack();
  await expect(notice(page)).toBeVisible();
  await settle(page, { scope });
  await expect(notice(page)).toHaveCount(0);
});

test("ca 2, 3: another story fails, the open one keeps its own time", async ({
  page,
}) => {
  await start(page);
  const scope = await write(page);
  await showTime(page);
  await settle(page, { scope, at: today(0, 1) });
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:01");
  const other = { kind: "story", id: "other" };
  await settle(page, { scope: other, title: "Truyện khác", error: FULL });
  await expect(error(page)).toBeVisible();
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:01");
  await settle(page, { scope: other });
  await expect(error(page)).toHaveCount(0);
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:01");
});

test("ca 4, 5, 11: the time is the newer of the story and the whole library", async ({
  page,
}) => {
  await start(page);
  const scope = await write(page);
  await showTime(page);
  await expect(time(page)).toHaveCount(0);
  await settle(page, { scope, at: today(0, 1) });
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:01");
  await settle(page, { scope: LIBRARY, at: today(0, 3) });
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:03");
  await settle(page, { scope, at: today(0, 5) });
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:05");
  // Gói của Truyện khác không phải giờ của Truyện này.
  await settle(page, {
    scope: { kind: "story", id: "other" },
    at: today(0, 7),
  });
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:05");
});

test("ca 6: an independent draft reads its own scope", async ({ page }) => {
  await start(page);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.keyboard.press("Control+n");
  await expect(editor(page)).toBeFocused();
  await showTime(page);
  const reads = async () =>
    (await ipcOf(page).calls())
      .filter(({ command }) => command === "vaultBackupList")
      .map(({ req }) => req.scope);
  await expect
    .poll(async () => (await reads()).at(-1)?.kind)
    .toBe("library_item");
  const scope = (await reads()).at(-1);
  await settle(page, { scope, at: today(0, 1) });
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:01");
  await settle(page, { scope, error: LOST, unreadable: true });
  // Nơi lưu không đọc được: chỉ có câu lỗi, không có giờ.
  await expect(error(page)).toBeVisible();
  await expect(time(page)).toHaveCount(0);
  await link(page, "Thư viện").click();
  await expect(notice(page)).toContainText(
    "Sao lưu lỗi · Bản thảo chưa đặt tên",
  );
});

test("ca 8: no destination and a missing vault folder are not failures", async ({
  page,
}) => {
  // Từ P-E75 chỉ còn kho ở nơi đồng bộ là không có nơi lưu nào.
  await start(page, { destination: "", query: "?backup-vault=synced" });
  const scope = await write(page);
  await settle(page, { scope, error: LOST });
  await expect(editor(page)).toBeVisible();
  await expect(error(page)).toHaveCount(0);
  await link(page, "Thư viện").click();
  await expect(notice(page)).toContainText("nên Lilikan không sao lưu vào đó.");
});

test("ca 8: a paused vault keeps the known failure quiet", async ({ page }) => {
  await start(page, { destination: "", query: "?backup-missing=workspace" });
  await button(page, "Để sau, vẫn viết").click();
  await settle(page, { scope: LIBRARY, error: LOST });
  const scope = await write(page);
  await settle(page, { scope, error: LOST });
  await expect(error(page)).toHaveCount(0);
});

test("ca 9: the bar keeps its text while a newer reading is on its way", async ({
  page,
}) => {
  await start(page);
  const scope = await write(page);
  await showTime(page);
  await settle(page, { scope, at: today(0, 1) });
  await settle(page, { scope: LIBRARY, title: "", error: FULL });
  await expect(error(page)).toBeVisible();
  const ipc = ipcOf(page);
  const count = (await ipc.calls()).filter(
    ({ command }) => command === "vaultBackupList",
  ).length;
  await ipc.hold("vaultBackupList", count + 1);
  await settle(page, { scope, at: today(0, 3) });
  await expect.poll(ipc.held).toHaveLength(1);
  await expect(error(page)).toBeVisible();
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:01");
  await ipc.release("vaultBackupList", count + 1);
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:03");
});

for (const failed of [false, true]) {
  test(`ca 13: a manual run that ${failed ? "fails" : "succeeds"} after leaving Settings reaches the bar`, async ({
    page,
  }) => {
    // `backup-failure` làm hỏng lượt đầu của Truyện thứ hai trên kệ.
    await start(page, { query: failed ? "?backup-failure=1" : "" });
    await write(page);
    await showTime(page);
    await link(page, "Cài đặt").click();
    await page
      .locator("[data-settings-general] nav button")
      .filter({ hasText: "Dữ liệu" })
      .click();
    const row = page
      .getByRole("table", { name: "Độ phủ sao lưu theo phạm vi" })
      .getByRole("row", {
        name: failed ? /Những lá thư gửi từ/ : /Toàn Thư viện/,
      });
    await backupNow(row).click();
    await button(page, "Trở lại chỗ đang viết").click();
    await expect(editor(page)).toBeVisible();
    if (failed) await expect(error(page)).toBeVisible();
    else await expect(time(page)).toContainText("Sao lưu hôm nay");
  });
}

test("Settings gives the reason only to the scope it belongs to", async ({
  page,
}) => {
  await start(page);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  // Lỗi đầu tiên thuộc phạm vi không có dòng ở thẻ; dòng Toàn Thư viện lỗi sau nên chỉ ghi câu chung.
  await settle(page, {
    scope: { kind: "story", id: "archived" },
    title: "Truyện cũ",
    error: LOST,
  });
  await settle(page, { scope: LIBRARY, error: FULL });
  await button(notice(page), "Xem").click();
  await expect(cardOf(page)).toContainText("Sao lưu lỗi");
  await expect(reason(page)).toHaveCount(0);
  await page.goBack();
  await settle(page, { scope: { kind: "story", id: "archived" } });
  await expect(notice(page)).toContainText("Sao lưu lỗi · Toàn Thư viện");
  await button(notice(page), "Xem").click();
  await expect(reason(page)).toBeVisible();
  await expect(
    page.getByText("Sao lưu lỗi · ổ đích đầy", { exact: true }),
  ).toBeVisible();
});

test("the library row shows its own reason over an older draft's", async ({
  page,
}) => {
  // Mục Nên sửa của #1322, làm ở P-E97.
  await start(page);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await settle(page, {
    scope: { kind: "library_item", id: "draft" },
    title: "Bản thảo cũ",
    error: LOST,
  });
  await expect(notice(page)).toContainText("Sao lưu lỗi · Bản thảo cũ");
  await settle(page, { scope: LIBRARY, error: FULL });
  await expect(notice(page)).toContainText("Sao lưu lỗi · Toàn Thư viện");
  await button(notice(page), "Xem").click();
  await expect(
    page.getByText("Sao lưu lỗi · ổ đích đầy", { exact: true }),
  ).toBeVisible();
});

test("ca 16: Settings states how many packages each kind keeps", async ({
  page,
}) => {
  await start(page, { query: "#/settings/data" });
  await expect(page.getByText(`${KEPT} gói mỗi Truyện`)).toBeVisible();
  await expect(
    page.getByText(
      `Toàn Thư viện: ${KEPT_LIBRARY} gói tự động, ${KEPT} gói tạo tay`,
    ),
  ).toBeVisible();
});

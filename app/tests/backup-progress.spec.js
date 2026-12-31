// P-F42 Phần 2: trạng thái sao lưu nói đúng khi thẻ thu gọn, khi rời Cài đặt và khi đọc lỗi.
import { expect, test } from "@playwright/test";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const row = (page, name) =>
  page
    .getByRole("table", { name: "Độ phủ sao lưu theo phạm vi" })
    .getByRole("row", { name: new RegExp(name) });
const card = (page) => page.getByRole("region", { name: "Việc nền" });
const asked = async (ipc) =>
  (await ipc.calls()).filter(({ command }) => command === "vaultJobStatus")
    .length;

async function settings(page, query = "") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${query}#/settings/data`);
  await expect(
    page.getByRole("heading", { name: "Dữ liệu", exact: true }),
  ).toBeVisible();
  return sampleIpc(page.evaluate.bind(page));
}

async function startMinimized(page, story = "Mùa gió chướng") {
  await expect(row(page, story)).toBeVisible();
  await button(row(page, story), "Sao lưu ngay").click();
  await expect(card(page)).toContainText("Đang chờ tới lượt");
  await button(card(page), "Thu gọn thẻ việc nền").click();
  await expect(
    page.getByRole("button", { name: new RegExp(`^Sao lưu · ${story}`) }),
  ).toBeFocused();
}

test("ca 1: a minimized backup is still followed every two seconds until it is done", async ({
  page,
}) => {
  await freezePageClock(page);
  const ipc = await settings(page);
  await startMinimized(page);
  const count = await asked(ipc);
  await page.clock.runFor(1999);
  expect(await asked(ipc)).toBe(count);
  await page.clock.runFor(1);
  await expect(button(page, "Đã sao lưu · Mùa gió chướng")).toBeVisible();
  expect(await asked(ipc)).toBe(count + 1);
  await expect(row(page, "Mùa gió chướng")).toContainText("Đã sao lưu");
  await expect(
    button(row(page, "Mùa gió chướng"), "Sao lưu ngay"),
  ).toBeEnabled();
  await expect(card(page)).toHaveCount(0);
});

for (const away of [false, true]) {
  test(`ca 1, 2: a minimized backup that fails says so ${away ? "after leaving Settings" : "in Settings"} and opens its card`, async ({
    page,
  }) => {
    await freezePageClock(page);
    await settings(page, "?backup-failure=1");
    // Cầu mẫu cho lượt đầu của Truyện thứ hai bị lỗi.
    await startMinimized(page, "Những lá thư gửi từ");
    if (away) {
      await button(page, "Trở lại Thư viện").click();
      await expect(page).toHaveURL(/#\/library$/);
    }
    await page.clock.runFor(2000);
    const slot = page.getByRole("button", {
      name: /^Sao lưu lỗi · Những lá thư gửi từ/,
    });
    await expect(slot).toBeVisible();
    await expect(slot.locator('[data-state="failed"]')).toHaveCount(1);
    // Tên Truyện rất dài không đẩy ô tràn khỏi cửa sổ.
    const box = await slot.boundingBox();
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(page.viewportSize().width);
    await slot.click();
    await expect(card(page).getByRole("alert")).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });
}

test("ca 1b: failed progress reads stay quiet, then the slot offers to read again", async ({
  page,
}) => {
  await freezePageClock(page);
  const ipc = await settings(page);
  // Lượt 1 lúc thẻ còn mở; ba lượt sau hỏi khi đã thu gọn, lượt 5 là «Thử lại» còn lỗi.
  for (const call of [2, 3, 4, 5])
    await ipc.fail("vaultJobStatus", call, "internal.bug");
  await startMinimized(page);
  for (const count of [2, 3]) {
    await page.clock.runFor(2000);
    await expect.poll(() => asked(ipc)).toBe(count);
    await expect(button(page, "Sao lưu · Mùa gió chướng")).toBeVisible();
  }
  await page.clock.runFor(2000);
  const slot = button(page, "Chưa đọc được tiến độ sao lưu");
  await expect(slot).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await slot.click();
  await expect(card(page)).toContainText("Chưa đọc được tiến độ sao lưu");
  await button(card(page), "Thử lại").click();
  await expect.poll(() => asked(ipc)).toBe(5);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await button(card(page), "Thử lại").click();
  await expect(card(page)).toContainText("Xong");
});

test("ca 1: a hidden window asks nothing and asks once as soon as it is back", async ({
  page,
}) => {
  await freezePageClock(page);
  const ipc = await settings(page);
  await startMinimized(page);
  const visibility = (hidden) =>
    page.evaluate((value) => {
      Object.defineProperty(document, "hidden", {
        configurable: true,
        get: () => value,
      });
      document.dispatchEvent(new Event("visibilitychange"));
    }, hidden);
  await ipc.hold("vaultJobStatus", 2);
  await visibility(true);
  await page.clock.runFor(2000);
  await ipc.release("vaultJobStatus", 2);
  await page.clock.runFor(6000);
  expect(await asked(ipc)).toBeLessThanOrEqual(2);
  const before = await asked(ipc);
  await visibility(false);
  await expect(button(page, "Đã sao lưu · Mùa gió chướng")).toBeVisible();
  expect(await asked(ipc)).toBeLessThanOrEqual(before + 1);
});

test("ca 2: a restore that ends while the author is elsewhere waits in the slot", async ({
  page,
}) => {
  await freezePageClock(page);
  await settings(page);
  await button(page, "Phục hồi toàn Thư viện…").click();
  await button(page.getByRole("dialog"), "Tiếp").click();
  await button(page.getByRole("dialog"), "Phục hồi").click();
  await button(card(page), "Thu gọn thẻ việc nền").click();
  await button(page, "Trở lại Thư viện").click();
  await page.clock.runFor(2000);
  const slot = button(page, "Đã phục hồi · bấm để xem");
  await expect(slot).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await slot.click();
  await expect(page.getByRole("dialog", { name: "Đã phục hồi" })).toBeVisible();
});

test("ca 5: an unreadable backup state is told in place with a way to read again", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/#/library");
  const ipc = sampleIpc(page.evaluate.bind(page));
  const read = (await ipc.calls()).filter(
    ({ command }) => command === "vaultBackupList",
  ).length;
  // Mọi phạm vi đọc cùng lúc nên lượt đầu lỗi là cả lần đọc lỗi.
  for (let call = read + 1; call <= read + 3; call += 1)
    await ipc.fail("vaultBackupList", call, "io.permission");
  await page.evaluate(() => (location.hash = "#/settings/data"));
  const notice = page.locator("[data-backup-unread]");
  await expect(notice).toContainText("Chưa đọc được trạng thái sao lưu");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(page.locator("p.lead")).toHaveAttribute("aria-busy", "false");
  await button(notice, "Thử lại").click();
  await expect(row(page, "Mùa gió chướng")).toBeVisible();
  await expect(notice).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Dữ liệu", exact: true }),
  ).toBeFocused();
});

test("ca 5c: a missing vault folder reads as a warning, not as a footnote", async ({
  page,
}) => {
  await page.goto("/?backup-missing=workspace");
  await button(page, "Để sau, vẫn viết").click();
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  await page.evaluate(() => (location.hash = "#/settings/data"));
  const line = page.locator("[data-vault-missing] [role=status]");
  await expect(line).toContainText("Không thấy thư mục kho");
  const style = await line.evaluate((node) => {
    const probe = document.createElement("i");
    probe.style.color = "var(--color-warning)";
    node.append(probe);
    const warning = getComputedStyle(probe).color;
    probe.remove();
    const { color, fontSize, fontWeight } = getComputedStyle(node);
    return { warning: color === warning, fontSize, bold: +fontWeight >= 600 };
  });
  expect(style).toEqual({ warning: true, fontSize: "14px", bold: true });
});

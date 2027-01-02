// nhóm: settings, studio-tabs
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Phiếu P-G59, phần giao diện của Bảng ca. Phần lõi ở `backup/tests/unreadable.rs`.
const LIBRARY = { kind: "library" };
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));

async function start(page, query = "") {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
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

const libraryReads = async (page) =>
  (await ipcOf(page).calls()).filter(
    ({ command, req }) =>
      command === "vaultBackupList" && req.scope.kind === "library",
  ).length;

// Mỗi Truyện báo ở một tác vụ riêng, như sự kiện của adapter.
const settleStories = (page, count) =>
  page.evaluate(async (count) => {
    for (let index = 0; index < count; index += 1) {
      globalThis.lilikanSample.settleBackup({
        scope: { kind: "story", id: `story-${index}` },
      });
      await new Promise((resolve) => setTimeout(resolve));
    }
  }, count);

for (const place of ["Library", "Studio"]) {
  test(`ca 9: 24 stories in a row ask for the whole library once in the ${place}`, async ({
    page,
  }) => {
    await start(page);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(
      "Thư viện",
    );
    if (place === "Studio") await write(page);
    await expect.poll(() => libraryReads(page)).toBeGreaterThan(0);
    // Lúc mở app còn vài lượt hỏi của nơi khác (nơi lưu, cùng ổ đĩa): chờ chúng xong rồi mới đếm.
    await page.waitForTimeout(2 * PARAMS.goi.chu_ky_hoi_tien_do);
    const before = await libraryReads(page);
    await settleStories(page, 24);
    await expect.poll(() => libraryReads(page)).toBe(before + 1);
    // Qua thêm một nhịp để chắc không có lượt hỏi thứ hai.
    await page.waitForTimeout(2 * PARAMS.goi.chu_ky_hoi_tien_do);
    expect(await libraryReads(page)).toBe(before + 1);
  });
}

const time = (page) => page.locator('[data-status-item="last_backup"]');
const settle = (page, run) =>
  page.evaluate((run) => globalThis.lilikanSample.settleBackup(run), run);
const READ_FAILED = { reason: "read_failed" };
const INVALID = { reason: "invalid" };
// Ngày trong năm nay, để câu không kèm năm.
const MONTH_DAY = new Date(new Date().getFullYear(), 0, 1, 12).getTime();

test("ca 1, 3, 5: the bar names unchecked packages of this story and the library only", async ({
  page,
}) => {
  await start(page);
  const scope = await write(page);
  await button(page, "Mục trên thanh trạng thái").click();
  await page
    .getByRole("menuitemcheckbox", { name: "Sao lưu gần nhất", exact: true })
    .click();
  const at = new Date().setHours(0, 1, 0, 0);
  const old = { ...READ_FAILED, number: 1, published_utc_ms: MONTH_DAY };
  await settle(page, {
    scope: { kind: "story", id: "other" },
    at,
    rejected: [old],
  });
  await settle(page, { scope, at });
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:01");

  await settle(page, { scope, at, rejected: [old] });
  await expect(time(page)).toHaveText(
    "Sao lưu hôm nay 00:01 · Một bản cũ chưa kiểm được: 01/01",
  );
  await settle(page, {
    scope: LIBRARY,
    at,
    rejected: [{ ...READ_FAILED, number: 12, published_utc_ms: null }],
  });
  await expect(time(page)).toHaveText(
    "Sao lưu hôm nay 00:01 · 2 bản cũ chưa kiểm được: bản số 12, 01/01",
  );
  // Bản hỏng chỉ nói ở Cài đặt (TL 2/1).
  await settle(page, {
    scope,
    at,
    rejected: [{ ...INVALID, number: 2, published_utc_ms: MONTH_DAY }],
  });
  await settle(page, { scope: LIBRARY, at });
  await expect(time(page)).toHaveText("Sao lưu hôm nay 00:01");
});

test("Settings names damaged packages until they are gone", async ({
  page,
}) => {
  await start(page);
  const library = page.getByRole("heading", { level: 1, name: "Thư viện" });
  await expect(library).toBeVisible();
  const first = { ...INVALID, number: 1, published_utc_ms: MONTH_DAY };
  const second = { ...INVALID, number: 2, published_utc_ms: null };
  // Cài đặt đọc danh sách mỗi lần mở.
  const expectNote = async (rejected, text) => {
    await settle(page, { scope: LIBRARY, rejected });
    await page.evaluate(() => (location.hash = "#/settings/data"));
    const row = page.getByRole("row", { name: /Toàn Thư viện/ });
    await expect(row).toBeVisible();
    const note = row.locator("[data-old-backups]");
    if (text === null) await expect(note).toHaveCount(0);
    else await expect(note).toHaveText(text);
    await page.evaluate(() => (location.hash = "#/"));
    await expect(library).toBeVisible();
  };
  await expectNote([first], "Một bản cũ bị hỏng: 01/01");
  await expectNote([first, second], "2 bản cũ bị hỏng: 01/01, bản số 2");
  await expectNote([], null);
});

for (const width of [1440, 360])
  test(`the note stays inside its own row at ${width} px`, async ({ page }) => {
    await start(page);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(
      "Thư viện",
    );
    await settle(page, {
      scope: LIBRARY,
      rejected: [1, 2, 3, 4].map((number) => ({
        ...(number === 4 ? INVALID : READ_FAILED),
        number,
        published_utc_ms: null,
      })),
    });
    await page.evaluate(() => (location.hash = "#/settings/data"));
    await page.setViewportSize({ width, height: 900 });
    const note = page.locator("[data-old-backups]");
    await expect(note).toHaveText(
      "3 bản cũ chưa kiểm được: bản số 1, bản số 2, bản số 3 · Một bản cũ bị hỏng: bản số 4",
    );
    const box = await note.boundingBox();
    const row = await page
      .getByRole("row", { name: /Toàn Thư viện/ })
      .boundingBox();
    expect(box.x).toBeGreaterThanOrEqual(row.x);
    expect(box.x + box.width).toBeLessThanOrEqual(row.x + row.width);
    expect(box.y + box.height).toBeLessThanOrEqual(row.y + row.height);
    expect(
      await note.evaluate((node) => node.scrollWidth <= node.clientWidth),
    ).toBe(true);
  });

// nhóm: settings, app
// P-F42 Phần 2: trạng thái sao lưu nói đúng khi thẻ thu gọn, khi rời Cài đặt và khi đọc lỗi.
import { expect, test } from "@playwright/test";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc";

// Nút lặp ở nhiều hàng nên tên truy cập có thêm tên phạm vi.
const backupNow = (scope) =>
  scope.getByRole("button", { name: /^Sao lưu ngay/ });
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
  await backupNow(row(page, story)).click();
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
  await expect(backupNow(row(page, "Mùa gió chướng"))).toBeEnabled();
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

const summary = (page) => page.locator("[data-backup-card]");
const table = (page) =>
  page.getByRole("table", { name: "Độ phủ sao lưu theo phạm vi" });
const statusbar = (page) =>
  page.getByRole("region", { name: "Thanh trạng thái" });
const everyStory = (page) => button(page, /^Xem cả \d+ Truyện$/);
const LONG_STORY = "Những lá thư gửi từ";

test("row 3: many waiting stories are one sentence, and its button backs up the whole Library", async ({
  page,
}) => {
  const ipc = await settings(page);
  await expect(summary(page)).toContainText(/^\s*\d+ Truyện chờ sao lưu/);
  await button(summary(page), "Sao lưu toàn Thư viện").click();
  await expect(card(page)).toContainText("Sao lưu · Toàn Thư viện");
  const [request] = (await ipc.calls()).filter(
    ({ command }) => command === "vaultBackupNow",
  );
  expect(request.req.scope).toEqual({ kind: "library" });
});

test("row 3: the card names the failed story, then reports that story after «Thử lại»", async ({
  page,
}) => {
  await settings(page, "?backup-failure=1");
  await backupNow(row(page, LONG_STORY)).click();
  await expect(summary(page)).toContainText(`Sao lưu lỗi · ${LONG_STORY}`);
  await button(summary(page), "Thử lại").click();
  await expect(summary(page)).toContainText(`Đã sao lưu · ${LONG_STORY}`);
  // Hàng 10: thanh dưới ghi giờ của gói vừa xong.
  await button(card(page), "Đóng").click();
  await expect(statusbar(page)).toContainText(/Sao lưu hôm nay \d\d:\d\d/);
});

test("row 4: a read-only vault says so and locks every write, but still restores", async ({
  page,
}) => {
  const ipc = await settings(page, "?vault=read-only");
  const locked = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";
  await expect(
    page.getByRole("status").filter({ hasText: locked }),
  ).toBeVisible();
  await expect(table(page)).toBeVisible();
  const journal = page.getByRole("switch", {
    name: "Đưa nhật ký vào bản sao lưu kho",
  });
  const locks = [
    backupNow(row(page, "Toàn Thư viện")),
    button(summary(page), "Sao lưu toàn Thư viện"),
    button(page, "Đổi nơi lưu…"),
    journal,
  ];
  for (const control of locks) {
    await expect(control).toBeDisabled();
    await expect(
      page.getByTitle(locked).and(control.locator("..")),
    ).toHaveCount(1);
    await control.click({ force: true });
  }
  const writes = (await ipc.calls()).filter(({ command }) =>
    ["vaultBackupNow", "cfgLocalSet"].includes(command),
  );
  expect(writes).toEqual([]);
  await button(page, "Phục hồi toàn Thư viện…").click();
  await expect(page.getByRole("dialog")).toBeVisible();
});

test("row 5b: a missing vault folder is unread, not never backed up", async ({
  page,
}) => {
  await settings(page);
  await expect(table(page)).toBeVisible();
  await page.evaluate(() => globalThis.lilikanSample.loseVaultFolder());
  await page.evaluate(() =>
    globalThis.dispatchEvent(new globalThis.Event("focus")),
  );
  await expect(summary(page)).toContainText(
    "Các gói nằm trong thư mục kho, chưa đọc được",
  );
  await expect(table(page)).toContainText("Chưa đọc được");
  await expect(table(page)).not.toContainText("Chưa có");
  const paused = "Sao lưu tạm dừng · không thấy thư mục kho";
  await expect(statusbar(page)).toContainText(paused);
  await expect(table(page).getByTitle(paused).first()).toBeVisible();
  await button(page, "Phục hồi toàn Thư viện…").click();
  const dialog = page.getByRole("dialog", { name: "Chưa đọc được các gói" });
  await expect(dialog).not.toContainText("Chưa có gói");
  await button(dialog, "Chỉ chỗ mới…").click();
  await expect(dialog).toHaveCount(0);
  await expect(card(page)).toContainText("Kho đang trỏ tới");
});

// Chữ rộng như ở máy CI Linux; trên Windows, Verdana gần cùng bề rộng với DejaVu Sans.
const WIDE_FONT = '"DejaVu Sans", Verdana, sans-serif';
for (const query of [
  "",
  "?vault=read-only",
  "?backup-missing=workspace",
  // Chưa có gói nào: trạng thái đầu của mọi Thư viện mới.
  "?backup-generations=0",
  // Chưa có nơi lưu dùng được.
  "?backup-vault=synced",
  "?backup-vault=no_folder",
  "?backup-vault=not_local",
  // Lượt sao lưu trước đã lỗi, có gói cũ và chưa có gói nào.
  "?failed",
  "?backup-generations=0&failed",
  // Nơi lưu cùng ổ với dữ liệu: câu cảnh báo và nút của nó chỉ có khi đọc xong.
  "?backup-same-drive=1",
  "?backup-same-drive=1&vault=read-only",
])
  for (const width of [1100, 1440])
    for (const font of ["", WIDE_FONT])
      test(`row 6: nothing moves when the first read ends, at ${width} px${font && " in a wide font"}${query && ` with ${query}`}`, async ({
        page,
      }) => {
        await page.setViewportSize({ width, height: 900 });
        await page.addInitScript(installSampleHook);
        await page.goto(`/${query}#/library`);
        const ipc = sampleIpc(page.evaluate.bind(page));
        if (query.includes("missing"))
          await button(page, "Để sau, vẫn viết").click();
        await expect(
          page.getByRole("heading", { name: "Thư viện", exact: true }),
        ).toBeVisible();
        if (font)
          await page.evaluate(
            (family) =>
              document.documentElement.style.setProperty("--font-ui", family),
            font,
          );
        if (query.includes("failed"))
          await page.evaluate(() =>
            globalThis.lilikanSample.settleBackup({
              scope: { kind: "library" },
              error: {
                code: "io.disk_full",
                retry: true,
                detail: null,
                fields: null,
              },
            }),
          );
        // Màn khác có thể đã hỏi trước, nên giữ lượt kế.
        const next =
          1 +
          (await ipc.calls()).filter(
            ({ command }) => command === "vaultBackupList",
          ).length;
        await ipc.hold("vaultBackupList", next);
        await page.evaluate(
          () => (globalThis.location.hash = "#/settings/data"),
        );
        const waiting = page.locator("[data-backup-waiting]");
        await expect(waiting).toHaveAttribute("aria-busy", "true");
        // Mép trên của từng dòng thiết lập, trên và dưới bảng sao lưu.
        const tops = () =>
          page
            .locator(".settings-content .setting-row")
            .evaluateAll((rows) =>
              rows.map((line) => [
                line.querySelector("strong, p").textContent.trim(),
                Math.round(line.getBoundingClientRect().top),
              ]),
            );
        const held = await tops();
        expect(held.map(([name]) => name)).toContain("Nơi lưu gói");
        await ipc.release("vaultBackupList", next);
        await expect(table(page)).toBeVisible();
        await expect(waiting).toHaveCount(0);
        if (query.includes("failed"))
          await expect(summary(page)).toContainText("Sao lưu lỗi");
        // Câu dài có thể bị cắt ở dòng hai nên đủ câu phải ở chú giải.
        const detail = summary(page).locator(".detail");
        if (await detail.count())
          expect(await detail.getAttribute("title")).toBe(
            (await detail.innerText()).trim().replace(/\s+/g, " "),
          );
        expect(await tops()).toEqual(held);
      });

test("row 6, 7: a long story name stays on one line with the full name at hand", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await settings(page);
  const name = row(page, "Những lá thư gửi từ").locator("strong");
  await expect(name).toHaveAttribute("title", /^Những lá thư gửi từ .+/);
  const heights = await table(page)
    .getByRole("row")
    .evaluateAll((rows) =>
      rows.slice(1).map((line) => line.getBoundingClientRect().height),
    );
  expect(new Set(heights).size).toBe(1);
});

test("row 7: the table lists the Library and five stories until asked for all", async ({
  page,
}) => {
  await settings(page);
  await expect(table(page).getByRole("row")).toHaveCount(1 + 1 + 5);
  await expect(
    table(page).getByRole("button", { name: "Sao lưu ngay · Mùa gió chướng" }),
  ).toBeVisible();
  const count = Number(/\d+/.exec(await everyStory(page).textContent())[0]);
  await everyStory(page).click();
  await expect(table(page).getByRole("row")).toHaveCount(2 + count);
  await button(page, "Chỉ xem Truyện cần sao lưu").click();
  await expect(table(page).getByRole("row")).toHaveCount(7);
});

for (const width of [1100, 1440])
  test(`row 8: at ${width} px every heading stands over its column`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await settings(page);
    const lefts = (role, line) =>
      table(page)
        .getByRole("row")
        .nth(line)
        .getByRole(role)
        .evaluateAll((cells) =>
          cells.map((cell) => Math.round(cell.getBoundingClientRect().left)),
        );
    await expect(table(page)).toBeVisible();
    expect(await lefts("columnheader", 0)).toEqual(await lefts("cell", 1));
  });

test("row 9: backing up keeps the cursor on its button, and closing the card returns to it", async ({
  page,
}) => {
  await settings(page);
  const pressed = backupNow(row(page, "Mùa gió chướng"));
  await pressed.press("Enter");
  await expect(card(page)).toContainText("Xong");
  await expect(pressed).toBeFocused();
  await button(card(page), "Đóng").click();
  await expect(card(page)).toHaveCount(0);
  await expect(pressed).toBeFocused();
});

test("row 9: the journal switch keeps the cursor while it saves", async ({
  page,
}) => {
  const ipc = await settings(page);
  const journal = page.getByRole("switch", {
    name: "Đưa nhật ký vào bản sao lưu kho",
  });
  await expect(table(page)).toBeVisible();
  await expect(journal).toContainText("Bật");
  await ipc.hold("cfgLocalSet", 1);
  await journal.press("Space");
  await expect
    .poll(ipc.held)
    .toContainEqual({ command: "cfgLocalSet", callNumber: 1 });
  await expect(journal).toBeFocused();
  await ipc.release("cfgLocalSet", 1);
  await expect(journal).toContainText("Tắt");
  await expect(journal).toBeFocused();
});

// P-F51 thêm mục «Hoạt động trên máy này», nên thanh tab có lại với đúng hai mục; khối sao lưu nằm trong tab đầu.
test("row 10: the two sub-pages share one tab strip and the group says so", async ({
  page,
}) => {
  await settings(page);
  const tabs = page.getByRole("tab");
  await expect(tabs).toHaveText(["Kho và sao lưu", "Hoạt động trên máy này"]);
  await expect(page.getByRole("tabpanel").locator(table(page))).toBeVisible();
  await expect(page.getByText("Kho, sao lưu, hoạt động")).toBeVisible();
});

// Kho chỉ đọc: câu báo nằm trong từng tab, nên mỗi tab có đúng một câu.
test("row 4: each tab of a read-only vault says so once", async ({ page }) => {
  await page.goto("/?vault=read-only#/settings/data");
  const note = page
    .getByRole("main")
    .getByText("Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.");
  await expect(note).toHaveCount(1);
  await page.getByRole("tab", { name: "Hoạt động trên máy này" }).click();
  await expect(
    page.getByRole("switch", { name: "Ghi hoạt động trên máy" }),
  ).toBeDisabled();
  await expect(note).toHaveCount(1);
});

test("row 2l: in high contrast a running backup has another mark than a waiting one", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  const ipc = await settings(page);
  await ipc.hold("vaultJobStatus", 1);
  const shape = (locator) =>
    locator
      .locator("[data-state]")
      .evaluate((mark) => [
        mark.dataset.state,
        getComputedStyle(mark).borderTopStyle,
        getComputedStyle(mark).borderTopWidth,
      ]);
  const story = row(page, "Mùa gió chướng");
  await expect(story.locator('[data-state="pending"]')).toBeVisible();
  const [, ...waiting] = await shape(story);
  await backupNow(story).click();
  await expect(story.locator('[data-state="running"]')).toBeVisible();
  const [, ...running] = await shape(story);
  expect(running).not.toEqual(waiting);
});

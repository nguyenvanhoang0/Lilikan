// nhóm: settings, library
// P-G43: đặt tên kho mới, danh sách kho trên máy, dải «Đây là bản sao» và «Mở kho khác…».
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc";

const MAIN = "D:\\Viết\\Kho Lilikan";
const button = (page, name) => page.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const strip = (page) => page.getByRole("region", { name: "Kho bản sao" });
const vaults = (page) =>
  page.getByRole("list", { name: "Các kho trên máy này" });
const vaultRow = (page, name) =>
  vaults(page).getByRole("listitem", { name, exact: true });
const libraryHeading = (page) =>
  page.getByRole("heading", { name: "Thư viện", exact: true, level: 1 });
const requests = async (ipc, command) =>
  (await ipc.calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

async function settings(page, query = "") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${query}#/settings/data`);
  await expect(vaults(page)).toBeVisible();
  return sampleIpc(page.evaluate.bind(page));
}

// Tới bước xem lại, nơi chọn chỗ đặt và tên thư mục.
async function review(page) {
  await button(page, "Phục hồi toàn Thư viện…").click();
  await button(dialog(page), "Tiếp").click();
  return dialog(page).getByRole("textbox", { name: "Tên thư mục kho mới" });
}

async function restoreAs(page, name) {
  await (await review(page)).fill(name);
  await button(dialog(page), "Phục hồi").click();
}

async function keep(page) {
  await button(page, "Lệnh của kho này").click();
  await page
    .getByRole("menuitem", { name: "Dùng kho này làm kho chính" })
    .click();
}

// Ca 7.
test("the new vault folder has a dated name the author can change", async ({
  page,
}) => {
  const ipc = await settings(page);
  const name = await review(page);
  await expect(name).toHaveValue(/^Kho phục hồi \d{4}-\d\d-\d\d \d\d-\d\d$/);
  await expect(dialog(page)).toContainText("D:\\Viết");
  for (const bad of ["", "Kho: cũ", "Kho.", "con"]) {
    await name.fill(bad);
    await expect(name).toHaveAttribute("aria-invalid", "true");
    await expect(button(dialog(page), "Phục hồi")).toBeDisabled();
  }
  await name.fill("Kho Chương 14");
  await button(dialog(page), "Chọn nơi đặt…").click();
  await expect(dialog(page)).toContainText("E:\\Viết\\Kho phục hồi");
  await expect(name).toHaveValue("Kho Chương 14");
  await button(dialog(page), "Phục hồi").click();
  await expect(dialog(page)).toContainText("Đã phục hồi");
  expect((await requests(ipc, "vaultBackupRestore"))[0].vault_folder).toBe(
    "E:\\Viết\\Kho phục hồi\\Kho Chương 14",
  );
});

// Ca 4 và 12: kho mẫu từ chối đúng lý do, và lối ra là chọn chỗ khác.
test("a folder that belongs to another vault offers another place", async ({
  page,
}) => {
  await settings(page);
  await restoreAs(page, "Kho Lilikan");
  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job.getByRole("alert")).toContainText(
    "đang là của một kho khác trên máy",
  );
  await expect(vaults(page).getByRole("listitem")).toHaveCount(1);
  await button(job, "Chọn thư mục khác…").click();
  await button(dialog(page), "Tiếp").click();
  await expect(dialog(page)).toContainText("E:\\Viết\\Kho phục hồi");
  await button(dialog(page), "Phục hồi").click();
  await expect(dialog(page)).toContainText("Đã phục hồi");
});

// Ca 8 và 8b.
test("the copy is listed, marked and leads back to the vault being written", async ({
  page,
}) => {
  const ipc = await settings(page);
  await expect(vaultRow(page, "Kho Lilikan")).toContainText("Đang mở");
  await restoreAs(page, "Kho cũ");
  await button(dialog(page), "Đóng").last().click();
  const copy = vaultRow(page, "Kho cũ");
  await expect(copy).toContainText("Chưa mở lần nào");
  await expect(copy).toContainText("bản sao từ bản sao lưu");
  await button(copy, "Mở").click();
  await expect(libraryHeading(page)).toBeVisible();
  await expect(strip(page)).toContainText(
    /Đây là kho bản sao, phục hồi từ bản sao lưu lúc .*12\/12\/2026/,
  );
  await page.goto("/#/settings/data");
  await expect(strip(page)).toHaveCount(0);
  await expect(copy).toContainText("Đang mở");
  await button(page, "Trở lại Thư viện").click();
  await button(strip(page), "Về kho chính").click();
  await expect(libraryHeading(page)).toBeVisible();
  await expect(strip(page)).toHaveCount(0);
  const opened = await requests(ipc, "vaultOpen");
  expect(opened.at(-1).vault_folder).toBe(MAIN);
});

// Ca 8b: dải cũng ở đầu Soạn thảo và không đẩy vùng viết ra khỏi cửa sổ.
test("the strip stays above the page while writing", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 760 });
  await settings(page);
  await restoreAs(page, "Kho cũ");
  await button(dialog(page), "Mở kho mới").click();
  await page
    .getByRole("link", { name: /Mùa gió chướng/ })
    .first()
    .click();
  await button(page, "Chương mới").click();
  await expect(page).toHaveURL(/#\/studio/);
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
  await expect(strip(page)).toBeVisible();
  const overflow = await page
    .locator("[data-scroll-pane]")
    .evaluate((pane) => pane.scrollHeight - pane.clientHeight);
  expect(overflow).toBeLessThanOrEqual(1);
});

// P-F88 ca 24, 24b.
const copyLine = (page) => page.locator("[data-written-copy]");

// Mở kho bản sao «Kho cũ» rồi tạo một Chương ở đó, chưa gõ gì.
async function editorInCopy(page, name = "Kho cũ") {
  await restoreAs(page, name);
  await button(dialog(page), "Mở kho mới").click();
  await page
    .getByRole("link", { name: /Mùa gió chướng/ })
    .first()
    .click();
  await button(page, "Chương mới").click();
  const editor = page.getByRole("textbox", { name: "Vùng viết" });
  await expect(editor).toBeFocused();
  return editor;
}

test("P-F88 new words in a copy change the strip without taking the caret (24)", async ({
  page,
}) => {
  await settings(page);
  const editor = await editorInCopy(page);
  await expect(strip(page)).toContainText(
    "Đây là kho bản sao, phục hồi từ bản sao lưu",
  );
  await expect(button(strip(page), "Dùng kho này làm kho chính")).toHaveCount(
    0,
  );
  await page.keyboard.type("Gió đổi chiều.");
  await expect(strip(page)).toContainText(
    "Bạn đang viết trong bản sao. Lần sau mở app sẽ vào «Kho Lilikan».",
  );
  await expect(editor).toBeFocused();
  await page.keyboard.type(" Nước lên.");
  await expect(editor).toContainText("Gió đổi chiều. Nước lên.");
  // Hai lối ngang nhau, không còn menu ⋯.
  await expect(strip(page).getByRole("button")).toHaveText([
    "Dùng kho này làm kho chính",
    "Về kho chính",
  ]);
  await button(strip(page), "Dùng kho này làm kho chính").click();
  await expect(strip(page)).toHaveCount(0);
});

test("P-F88 the library points at the copy written last until it is hidden (24b)", async ({
  page,
}) => {
  const ipc = await settings(page);
  await restoreAs(page, "Kho không viết");
  await button(dialog(page), "Mở kho mới").click();
  await button(strip(page), "Về kho chính").click();
  await expect(libraryHeading(page)).toBeVisible();
  // Chưa viết gì ở bản sao thì không có dòng nào.
  await expect(strip(page)).toHaveCount(0);
  await expect(copyLine(page)).toHaveCount(0);

  await page.goto("/#/settings/data");
  await editorInCopy(page);
  await page.keyboard.type("Gió đổi chiều.");
  await expect(strip(page)).toContainText("Bạn đang viết trong bản sao.");
  await expect(copyLine(page)).toHaveCount(0);
  await page.evaluate(() => (location.hash = "#/library"));
  await button(strip(page), "Về kho chính").click();
  await expect(copyLine(page)).toContainText(
    "Hôm nay bạn viết ở kho «Kho cũ».",
  );
  await button(copyLine(page), "Mở kho đó").click();
  await expect(strip(page)).toContainText("Bạn đang viết trong bản sao.");
  await expect(copyLine(page)).toHaveCount(0);
  expect((await requests(ipc, "vaultOpen")).at(-1).vault_folder).toBe(
    "D:\\Viết\\Kho cũ",
  );
  await button(strip(page), "Về kho chính").click();
  await button(copyLine(page), "Ẩn dòng nhắc").click();
  await expect(copyLine(page)).toHaveCount(0);
  await expect(libraryHeading(page)).toBeFocused();
  // Ẩn rồi thì sang màn khác hay mở lại kho cũng không hiện lại.
  await page.evaluate(() => (location.hash = "#/settings/data"));
  await button(vaultRow(page, "Kho cũ"), "Mở").click();
  await button(strip(page), "Về kho chính").click();
  await expect(strip(page)).toHaveCount(0);
  await expect(copyLine(page)).toHaveCount(0);
});

test("P-F88 the library line says when the copy was written (24b)", async ({
  page,
}) => {
  const at = (day, hour) => new Date(2026, 11, day, hour);
  await page.clock.setFixedTime(at(23, 21));
  await settings(page);
  await editorInCopy(page);
  await page.keyboard.type("Gió đổi chiều.");
  await expect(strip(page)).toContainText("Bạn đang viết trong bản sao.");
  await page.evaluate(() => (location.hash = "#/library"));
  for (const [day, hour, when] of [
    [23, 23, "Hôm nay"],
    [24, 8, "Tối qua"],
    [26, 8, "3 ngày trước"],
    [30, 8, "Ngày 23/12/2026"],
    // Đồng hồ máy lùi lại: ghi ngày, không nói «ngày mai».
    [22, 8, "Ngày 23/12/2026"],
  ]) {
    await page.clock.setFixedTime(at(day, hour));
    await button(strip(page), "Về kho chính").click();
    await expect(copyLine(page).getByRole("paragraph")).toHaveText(
      `${when} bạn viết ở kho «Kho cũ».`,
    );
    await button(copyLine(page), "Mở kho đó").click();
    await expect(strip(page)).toBeVisible();
  }
});

// Ca 8b: chọn làm kho chính thì dải mất. Lượt đầu mất phản hồi thì gửi lại cùng `op_id` (MHT-06).
test("keeping the copy as the main vault removes the strip", async ({
  page,
}) => {
  const ipc = await settings(page);
  await restoreAs(page, "Kho cũ");
  await button(dialog(page), "Mở kho mới").click();
  await expect(strip(page)).toBeVisible();
  await ipc.fail("vaultRegistrySetPrimary", 1, "io.permission");
  await keep(page);
  await expect(page.getByRole("main").getByRole("alert")).toBeVisible();
  await expect(strip(page)).toBeVisible();
  await keep(page);
  await expect(strip(page)).toHaveCount(0);
  await expect(page.getByRole("main").getByRole("alert")).toHaveCount(0);
  const [first, second] = await requests(ipc, "vaultRegistrySetPrimary");
  expect(second).toEqual(first);
});

// Dải mất thì focus về trang đang đứng, không rơi xuống `body`; phím Tab đi tiếp từ đó.
for (const answer of [null, "Dùng tiếp nơi này"]) {
  test(`keyboard focus stays on the page when the strip goes away: ${answer ?? "no question"}`, async ({
    page,
  }) => {
    if (answer !== null)
      await page.addInitScript(() => {
        if (sessionStorage.getItem("lilikan.backup-sample") === null)
          sessionStorage.setItem(
            "lilikan.backup-sample",
            JSON.stringify({ "backup.destination": "D:\\Sao lưu\\Lilikan" }),
          );
      });
    await settings(page);
    await restoreAs(page, "Kho cũ");
    await button(dialog(page), "Mở kho mới").click();
    await button(page, "Lệnh của kho này").focus();
    await page.keyboard.press("Enter");
    await expect(
      page.getByRole("menuitem", { name: "Dùng kho này làm kho chính" }),
    ).toBeFocused();
    await page.keyboard.press("Enter");
    if (answer !== null) {
      await button(strip(page), answer).focus();
      await page.keyboard.press("Enter");
    }
    await expect(strip(page)).toHaveCount(0);
    await expect(page.locator("[data-scroll-pane]")).toBeFocused();
  });
}

// Hộp chọn của hệ điều hành không mở được: nói lý do ngay tại mục Kho.
test("a folder picker that cannot open is reported in the vault list", async ({
  page,
}) => {
  const unhandled = [];
  page.on("pageerror", (error) => unhandled.push(error.message));
  await settings(page, "?backup-picker=denied");
  await button(page, "Mở kho khác…").click();
  const alert = page.locator("[data-vault-list]").getByRole("alert");
  await expect(alert).toContainText("Máy không cho phép đọc hoặc ghi tệp này.");
  await expect(button(page, "Mở kho khác…")).toBeEnabled();
  await expect(vaults(page).getByRole("listitem")).toHaveCount(1);
  // Bấm lại: vẫn một câu báo, không chồng thêm.
  await button(page, "Mở kho khác…").click();
  await expect(alert).toHaveCount(1);
  expect(unhandled).toEqual([]);
});

// Cùng lỗi đó khi chọn lại từ hộp hỏi của P-E71.
test("a folder picker that cannot reopen is reported behind the question", async ({
  page,
}) => {
  const unhandled = [];
  page.on("pageerror", (error) => unhandled.push(error.message));
  await page.goto("/?backup-found=unreadable&backup-picker=denied-again");
  await button(page, "Mở kho…").click();
  await button(dialog(page), "Chọn thư mục khác…").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(page.getByRole("main").getByRole("alert")).toContainText(
    "Máy không cho phép đọc hoặc ghi tệp này.",
  );
  expect(unhandled).toEqual([]);
});

// TL bổ sung 30/12: dấu chuyển sang kho cũ.
test("the replaced vault says which vault is the main one", async ({
  page,
}) => {
  const ipc = await settings(page);
  await restoreAs(page, "Kho cũ hơn");
  await button(dialog(page), "Mở kho mới").click();
  await keep(page);
  await expect(strip(page)).toHaveCount(0);
  await page.goto("/#/settings/data");
  const old = vaultRow(page, "Kho Lilikan");
  await expect(old).toContainText("kho cũ");
  await button(old, "Mở").click();
  const replaced = page.getByRole("region", { name: "Kho cũ", exact: true });
  await expect(replaced).toContainText(
    "Đây là kho cũ, kho chính là «Kho cũ hơn».",
  );
  await button(replaced, "Về kho chính").click();
  await expect(replaced).toHaveCount(0);
  expect((await requests(ipc, "vaultOpen")).at(-1).vault_folder).toBe(
    "D:\\Viết\\Kho cũ hơn",
  );
});

// TL bổ sung 30/12: kho cũ đang sao lưu ra nơi riêng thì hỏi trước khi đổi kho chính.
for (const [answer, expected] of [
  ["Dùng tiếp nơi này", "D:\\Sao lưu\\Lilikan"],
  ["Chọn nơi khác…", "E:\\Sao lưu"],
]) {
  test(`the old backup folder is asked about: ${answer}`, async ({ page }) => {
    await page.addInitScript(() => {
      if (sessionStorage.getItem("lilikan.backup-sample") === null)
        sessionStorage.setItem(
          "lilikan.backup-sample",
          JSON.stringify({
            "backup.destination": "D:\\Sao lưu\\Lilikan",
            "journal.in_backup": true,
          }),
        );
    });
    const ipc = await settings(page, "?backup-picker=local-other");
    await restoreAs(page, "Kho bản hai");
    await button(dialog(page), "Mở kho mới").click();
    await keep(page);
    await expect(strip(page)).toContainText(
      "Kho cũ đang sao lưu vào D:\\Sao lưu\\Lilikan. Kho này sẽ sao lưu vào đâu?",
    );
    await button(strip(page), answer).click();
    await expect(strip(page)).toHaveCount(0);
    const sent = await requests(ipc, "vaultRegistrySetPrimary");
    expect(sent.map((req) => req.take_backup_destination)).toEqual([
      undefined,
      answer === "Dùng tiếp nơi này",
    ]);
    const stored = await page.evaluate(() =>
      sessionStorage.getItem("lilikan.backup-sample"),
    );
    expect(JSON.parse(stored)["backup.destination"]).toBe(expected);
  });
}

// Ca 9: từ kho đang mở, chỉ vào thư mục chép từ máy cũ.
test("another vault folder is recognized and restored from inside the app", async ({
  page,
}) => {
  await page.goto("/?backup-found=library");
  // Vào app bằng một kho vừa phục hồi, rồi chỉ lại vào thư mục chép từ máy cũ.
  await button(page, "Mở kho…").click();
  await button(dialog(page), "Phục hồi từ bản này…").click();
  await button(dialog(page), "Tiếp").click();
  await button(dialog(page), "Phục hồi").click();
  await button(dialog(page), "Mở kho mới").click();
  await expect(libraryHeading(page)).toBeVisible();
  await page.goto("/?backup-found=library#/settings/data");
  await button(page, "Mở kho khác…").click();
  await expect(dialog(page)).toContainText(
    "Thư mục này có bản sao lưu Lilikan",
  );
  await button(dialog(page), "Phục hồi từ bản này…").click();
  await button(dialog(page), "Tiếp").click();
  await button(dialog(page), "Phục hồi").click();
  await expect(dialog(page)).toContainText("Đã phục hồi");
  await button(dialog(page), "Mở kho mới").click();
  await expect(libraryHeading(page)).toBeVisible();
});

// Ca 9b.
test("a backup of a vault on this machine can still become a second vault", async ({
  page,
}) => {
  await page.goto("/?backup-found=registered");
  await button(page, "Mở kho…").click();
  await button(dialog(page), "Mở kho đang có").click();
  await expect(libraryHeading(page)).toBeVisible();
  await page.goto("/?backup-found=registered#/settings/data");
  await button(page, "Mở kho khác…").click();
  await expect(button(dialog(page), "Mở kho đang có")).toBeVisible();
  await button(dialog(page), "Phục hồi thành kho mới…").click();
  await expect(dialog(page)).toContainText("Phục hồi toàn Thư viện");
});

// Ca 10: đọc sổ lỗi thì nói lý do; kho gốc vẫn viết được.
test("a failed registry read is reported in the vault list", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/");
  await expect(libraryHeading(page)).toBeVisible();
  const ipc = sampleIpc(page.evaluate.bind(page));
  const calls = (await requests(ipc, "vaultRegistryList")).length;
  await ipc.fail("vaultRegistryList", calls + 1, "io.unreadable");
  await page.goto("/#/settings/data");
  await expect(
    page.locator("[data-vault-list]").getByRole("alert"),
  ).toBeVisible();
});

for (const width of [1100, 1440]) {
  test(
    `P-F88 the written copy strip and its library line fit at ${width}px (24)`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await settings(page);
      await editorInCopy(page, "Kho cũ của bộ truyện dài Mùa gió chướng");
      await page.keyboard.type("Gió đổi chiều.");
      await expect(strip(page)).toContainText("Bạn đang viết trong bản sao.");
      const apart = async (line) => {
        const boxes = [await line.getByRole("paragraph").boundingBox()];
        for (const item of await line.getByRole("button").all())
          boxes.push(await item.boundingBox());
        for (const [index, box] of boxes.entries()) {
          expect(box.x + box.width).toBeLessThanOrEqual(width);
          if (index === 0) continue;
          const before = boxes[index - 1];
          expect(before.x + before.width).toBeLessThanOrEqual(box.x);
        }
      };
      await apart(strip(page));
      await page.evaluate(() => (location.hash = "#/library"));
      await button(strip(page), "Về kho chính").click();
      await expect(copyLine(page)).toBeVisible();
      await apart(copyLine(page));
    },
  );

  test(
    `the list and the strip fit at ${width}px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await settings(page);
      await restoreAs(page, "Kho cũ của bộ truyện dài Mùa gió chướng");
      await button(dialog(page), "Mở kho mới").click();
      const fits = async (target) => {
        const box = await target.boundingBox();
        expect(box.x).toBeGreaterThanOrEqual(0);
        expect(box.x + box.width).toBeLessThanOrEqual(width);
      };
      await fits(strip(page));
      const [notice, back] = await Promise.all([
        strip(page).getByRole("paragraph").boundingBox(),
        button(strip(page), "Về kho chính").boundingBox(),
      ]);
      expect(notice.x + notice.width).toBeLessThanOrEqual(back.x);
      await page.goto("/#/settings/data");
      for (const item of await vaults(page).getByRole("listitem").all())
        await fits(item);
    },
  );
}

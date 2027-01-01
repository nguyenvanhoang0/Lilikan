// nhóm: chinh, library, transfer
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Phiếu P-E78, phần Thư viện của Bảng ca. Chọn chỗ và dựng kho ở lõi: `src-tauri/src/tests/first_run.rs`.
const FOLDER = "C:\\Users\\Hạnh\\Documents\\Lilikan";
const SAME_DRIVE =
  "Bản sao lưu đang cùng ổ với bản đang viết: hỏng ổ là mất cả hai.";
const button = (page, name) => page.getByRole("button", { name, exact: true });
const place = (page) => page.locator("[data-vault-place]");
const notice = (page) => page.locator("[data-backup-notice]");
const title = (page) =>
  page.getByRole("heading", { level: 1, name: "Thư viện", exact: true });
const go = (page, hash) =>
  page.evaluate((next) => (location.hash = next), hash);

// Mở app vào một ngày; giờ địa phương giữa trưa để múi giờ của máy chạy không đổi ngày.
async function openOn(page, day, query = "?vault=first-run") {
  await page.clock.setFixedTime(new Date(2026, 11, day, 12));
  await page.goto("about:blank");
  await page.goto(`/${query}#/library`);
  await expect(title(page)).toBeVisible();
  await expect(notice(page).or(place(page))).toBeVisible();
}

const DRIVE = "?vault=first-run&backup-same-drive=1";

test("P-E78 the first start is ready to write (1)", async ({ page }) => {
  await page.goto("/?vault=first-run&sample=empty");
  await expect(
    page.getByRole("heading", { name: /Viết câu đầu tiên đi\./ }),
  ).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(place(page)).toContainText(`Kho của bạn ở ${FOLDER}`);
  const card = await page.locator(".library .empty").first().boundingBox();
  const line = await place(page).boundingBox();
  expect(line.y).toBeGreaterThanOrEqual(card.y + card.height);
  await button(page, "Tạo nháp").click();
  const editor = page.getByRole("textbox", { name: "Vùng viết" });
  await expect(editor).toBeFocused();
  await page.keyboard.type("Sông Hậu đêm ấy không có trăng.");
  await expect(editor).toContainText("Sông Hậu đêm ấy không có trăng.");
});

test("P-E78 the vault line stays until it is hidden on this machine (1)", async ({
  page,
}) => {
  await page.goto("/?vault=first-run");
  await expect(place(page)).toContainText(FOLDER);
  await page.reload();
  await place(page).getByRole("button", { name: "Ẩn dòng nhắc" }).click();
  await expect(place(page)).toHaveCount(0);
  await expect(title(page)).toBeFocused();
  await page.reload();
  await expect(title(page)).toBeVisible();
  // Kho trống cũng không hiện lại: việc ẩn nhớ theo máy. Bộ mẫu giữ Truyện theo tab nên phải xóa trước.
  await page.evaluate(() => sessionStorage.clear());
  await page.goto("/?vault=first-run&sample=empty");
  await expect(button(page, "Tạo nháp")).toBeVisible();
  await expect(place(page)).toHaveCount(0);
});

test("P-E78 the vault line fits a narrow window (1)", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 600 });
  await page.goto("/?vault=first-run&sample=empty");
  const box = await place(page).boundingBox();
  expect(box.x + box.width).toBeLessThanOrEqual(360);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth),
  ).toBeLessThanOrEqual(360);
});

test("P-E78 an empty library offers the two ways in, by keyboard (8)", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/?vault=first-run&sample=empty&backup-found=library");
  const ipc = sampleIpc(page.evaluate.bind(page));
  const elsewhere = button(page, "Đã có Truyện ở máy khác?");
  await elsewhere.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("menuitem")).toHaveText([
    "Mở kho…",
    "Phục hồi từ bản sao lưu…",
    "Nhập gói của một Truyện…",
  ]);
  await page.keyboard.press("Escape");
  await expect(elsewhere).toBeFocused();
  await elsewhere.click();
  await page
    .getByRole("menuitem", { name: "Phục hồi từ bản sao lưu…" })
    .click();
  const question = page.getByRole("dialog");
  await expect(question).toContainText("Thư mục này có bản sao lưu Lilikan");
  // Kho trống vừa tạo vẫn mở phía sau; chưa gửi lượt tạo hay phục hồi nào.
  await expect(title(page)).toHaveCount(1);
  await question.getByRole("button", { name: "Phục hồi từ bản này…" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  const calls = await ipc.calls();
  expect(calls.some(({ req }) => req?.create_new === true)).toBe(false);
});

test("P-E78 opening another vault from an empty library lands in its library (8)", async ({
  page,
}) => {
  await page.goto("/?vault=first-run&sample=empty");
  await button(page, "Đã có Truyện ở máy khác?").click();
  await page.getByRole("menuitem", { name: "Mở kho…" }).click();
  await expect(title(page)).toBeVisible();
  await expect(place(page)).toBeVisible();
  await expect(place(page)).not.toContainText(FOLDER);
});

// Chờ màn dựng xong rồi mới lùi: lùi ngay khi địa chỉ vừa đổi thì app còn đang ghi lại mục lịch sử đó.
async function backFromImport(page) {
  await expect(page).toHaveURL(/#\/.*import-package/);
  await expect(
    page.getByRole("heading", { level: 1, name: /^Nhập gói/ }),
  ).toBeVisible();
  await page.goBack();
}

test("P-F88 a package of one story goes into the open vault (21)", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/?vault=first-run&sample=empty&backup-found=stories_only");
  const ipc = sampleIpc(page.evaluate.bind(page));
  const elsewhere = button(page, "Đã có Truyện ở máy khác?");
  await elsewhere.click();
  await page
    .getByRole("menuitem", { name: "Nhập gói của một Truyện…" })
    .click();
  await backFromImport(page);

  // Chỉ nhầm thư mục gói Truyện ở Mở kho hay Phục hồi: dẫn sang Nhập gói, không mời tạo kho trên USB.
  for (const name of ["Mở kho…", "Phục hồi từ bản sao lưu…"]) {
    await elsewhere.click();
    await page.getByRole("menuitem", { name }).click();
    const question = page.getByRole("dialog");
    await expect(question).toContainText(
      "Đây là gói của từng Truyện. Dùng Nhập gói để đưa vào kho đang mở.",
    );
    await expect(
      question.getByRole("button", { name: /ạo kho mới/ }),
    ).toHaveCount(0);
    await button(question, "Nhập gói…").click();
    await expect(question).toHaveCount(0);
    await backFromImport(page);
  }
  const calls = await ipc.calls();
  expect(calls.some(({ req }) => req?.create_new === true)).toBe(false);
});

test("P-E78 a library with content does not offer the ways in (8)", async ({
  page,
}) => {
  await page.goto("/?vault=first-run");
  await expect(place(page)).toBeVisible();
  await expect(button(page, "Đã có Truyện ở máy khác?")).toHaveCount(0);
});

test("P-E78 the same-drive line starts on the third day and replaces the vault line (9, 11)", async ({
  page,
}) => {
  await openOn(page, 1, DRIVE);
  await openOn(page, 1, DRIVE);
  await openOn(page, 1, DRIVE);
  await expect(place(page)).toBeVisible();
  // Cách ngày vẫn tính: đếm ngày có mở app, không đếm ngày trôi qua.
  await openOn(page, 5, DRIVE);
  await expect(place(page)).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
  await openOn(page, 9, DRIVE);
  await expect(notice(page)).toContainText(SAME_DRIVE);
  await expect(place(page)).toHaveCount(0);
  await go(page, "#/settings");
  await expect(page.getByText(SAME_DRIVE)).toHaveCount(0);
  await go(page, "#/library");
  await button(page, "Chọn nơi khác…").click();
  await expect(page).toHaveURL(/#\/settings/);
});

test("P-E78 an app left open overnight still counts the day (9)", async ({
  page,
}) => {
  await openOn(page, 1, DRIVE);
  for (const day of [2, 3]) {
    await expect(notice(page)).toHaveCount(0);
    await page.clock.setFixedTime(new Date(2026, 11, day, 12));
    await go(page, "#/settings");
    await expect(title(page)).toHaveCount(0);
    await go(page, "#/library");
    await expect(title(page)).toBeVisible();
  }
  await expect(notice(page)).toContainText(SAME_DRIVE);
});

test("P-E78 a hidden same-drive line never returns for this vault (10)", async ({
  page,
}) => {
  for (const day of [1, 2, 3]) await openOn(page, day, DRIVE);
  await notice(page).getByRole("button", { name: "Ẩn dòng nhắc" }).click();
  await expect(notice(page)).toHaveCount(0);
  await expect(title(page)).toBeFocused();
  await expect(place(page)).toBeVisible();
  await openOn(page, 4, DRIVE);
  await expect(notice(page)).toHaveCount(0);
  // Sang ổ khác rồi về ổ cũ.
  await openOn(page, 5);
  await openOn(page, 6, DRIVE);
  await expect(place(page)).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
});

test("P-E78 another drive or an unknown one shows no same-drive line (11)", async ({
  page,
}) => {
  for (const day of [1, 2, 3]) await openOn(page, day);
  await expect(place(page)).toBeVisible();
  await expect(notice(page)).toHaveCount(0);

  await page.addInitScript(installSampleHook);
  // Mỗi lỗi giả chỉ nổ một lần, mà nhiều chỗ cùng đọc danh sách này lúc khởi động.
  await page.addInitScript(() => {
    for (let read = 0; read < 9; read += 1)
      window.lilikanSample.faults.push({
        command: "vaultBackupList",
        code: "db.busy",
      });
  });
  await openOn(page, 4, DRIVE);
  await expect(place(page)).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
});

test("P-E78 other backup lines come before the same-drive line (11)", async ({
  page,
}) => {
  for (const day of [1, 2, 3]) await openOn(page, day, DRIVE);
  await expect(notice(page)).toContainText(SAME_DRIVE);

  await openOn(page, 4, `${DRIVE}&backup-vault=synced`);
  await expect(notice(page)).toHaveCount(1);
  await expect(notice(page)).toContainText("OneDrive hoặc Dropbox đồng bộ");
  await expect(page.getByText(SAME_DRIVE)).toHaveCount(0);

  await page.addInitScript(installSampleHook);
  await openOn(page, 5, DRIVE);
  await page.evaluate(() =>
    globalThis.lilikanSample.settleBackup({
      scope: { kind: "library" },
      error: { code: "io.disk_full", retry: true, detail: null, fields: null },
    }),
  );
  await expect(notice(page)).toHaveCount(1);
  await expect(notice(page)).toContainText("Sao lưu lỗi");
  await expect(page.getByText(SAME_DRIVE)).toHaveCount(0);
});

test("P-F88 a vault marked as a copy shows no same-drive line (4)", async ({
  page,
}) => {
  const vaults = (primary_folder) => [
    {
      vault_folder: FOLDER,
      last_opened_utc_ms: 0,
      folder_exists: true,
      is_current: true,
      copy_of: null,
      primary_folder,
    },
  ];
  await page.addInitScript((copy) => {
    // Mọi lượt đọc sổ kho đều nói kho này đã có kho khác thay.
    globalThis.lilikanSample = {
      calls: [],
      held: [],
      faults: Array.from({ length: 20 }, () => ({
        command: "vaultRegistryList",
        replace: { vaults: copy },
      })),
    };
  }, vaults("D:\\Viết\\Kho đang viết"));
  const strip = page.locator("[data-vault-copy]");
  for (const day of [1, 2, 3, 4]) {
    await page.clock.setFixedTime(new Date(2026, 11, day, 12));
    await page.goto("about:blank");
    await page.goto(`/${DRIVE}#/library`);
    await expect(strip).toBeVisible();
    await expect(place(page)).toBeVisible();
    await expect(page.getByText(SAME_DRIVE)).toHaveCount(0);
  }
  // Thôi là bản sao thì nhắc như mọi kho.
  await page.addInitScript(() => {
    globalThis.lilikanSample.faults = [];
  });
  await openOn(page, 5, DRIVE);
  await expect(notice(page)).toContainText(SAME_DRIVE);
});

test("P-F88 a restored first vault is the one the app opens (5)", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.goto("/?backup-found=library");
  const opens = async () =>
    (await sampleIpc(page.evaluate.bind(page)).calls())
      .filter(({ command }) => command === "vaultOpen")
      .map(({ req }) => req.vault_folder);
  for (const name of [
    "Mở kho…",
    "Phục hồi từ bản này…",
    "Tiếp",
    "Phục hồi",
    "Mở kho mới",
  ])
    await button(page, name).click();
  await expect(title(page)).toBeVisible();
  const opened = (await opens()).at(-1);
  expect(opened).toMatch(/Kho phục hồi [\d-]+ \d\d-\d\d$/u);
  // Mở lại app: giao diện để lõi chọn kho mở gần nhất (ca Rust `the_first_vault_of_a_machine_can_be_a_restored_one`).
  await page.reload();
  await expect.poll(async () => (await opens())[0]).toBeNull();
});

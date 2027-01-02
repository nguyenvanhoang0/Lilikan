// nhóm: settings, journey, library
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Phiếu P-B61, phần giao diện của Bảng ca: giao diện chỉ báo lúc nào, adapter chọn phạm vi (bộ thử Rust
// `tests/package_jobs/automatic.rs`). Số ca trong tên là số dòng Bảng ca của phiếu.
const button = (page, name) => page.getByRole("button", { name, exact: true });
const link = (page, name) => page.getByRole("link", { name, exact: true });
const title = (page, name) =>
  page.getByRole("heading", { level: 1, name, exact: true });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const notice = (page) =>
  page.getByText(
    "Chưa có bản sao lưu: thư mục kho đang được OneDrive hoặc Dropbox đồng bộ nên Lilikan không sao lưu vào đó.",
    { exact: true },
  );
// Từ P-E75 chỉ kho ở nơi đồng bộ mới không có nơi lưu nào.
const SYNCED = "/?backup-vault=synced";
const SETTINGS_KEY = "lilikan.backup-sample";
const DESTINATION = "D:\\Sao lưu\\Lilikan";

function saveDestination(page, destination = DESTINATION) {
  return page.addInitScript(
    ({ key, value }) => {
      if (sessionStorage.getItem(key) === null)
        sessionStorage.setItem(
          key,
          JSON.stringify({
            "backup.destination": value,
            "journal.in_backup": true,
          }),
        );
    },
    { key: SETTINGS_KEY, value: destination },
  );
}

async function start(page, address = "/") {
  await page.addInitScript(installSampleHook);
  await page.goto(address);
  return sampleIpc(page.evaluate.bind(page));
}

// Lần báo vào màn có ca riêng ở `screen-backup.spec.js` (P-C47).
const isReport = ({ command, req }) =>
  command === "vaultBackupAuto" && req.trigger !== "screen_changed";

async function triggers(ipc) {
  return (await ipc.calls()).filter(isReport).map(({ req }) => req.trigger);
}

async function openStory(page) {
  await button(page, "+ Tạo Truyện").click();
  await expect(title(page, "Truyện chưa đặt tên")).toBeVisible();
}

async function write(page, text) {
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type(text);
}

async function newChapter(page, text) {
  await button(page, "Chương mới").click();
  await write(page, text);
}

const go = (page, hash) =>
  page.evaluate((next) => (location.hash = next), hash);
const hashOf = (page) => page.evaluate(() => location.hash);

test("ca 1: leaving the studio is reported once, after the last save succeeds", async ({
  page,
}) => {
  await saveDestination(page);
  const ipc = await start(page);
  await openStory(page);
  const story = await hashOf(page);
  await newChapter(page, "Chương 12");
  expect(await triggers(ipc)).toEqual(["opened"]);
  await ipc.hold("edDocSave", 1);
  await go(page, story);
  await expect.poll(ipc.held).toHaveLength(1);
  expect(await triggers(ipc)).toEqual(["opened"]);
  await ipc.release("edDocSave", 1);
  await expect(title(page, "Truyện chưa đặt tên")).toBeVisible();
  await expect.poll(() => triggers(ipc)).toEqual(["opened", "left_studio"]);
});

test("ca 1: a failed last save keeps the author in the studio without a report", async ({
  page,
}) => {
  await saveDestination(page);
  const ipc = await start(page);
  await openStory(page);
  const story = await hashOf(page);
  await newChapter(page, "Không lưu được");
  await ipc.fail("edDocSave", 1, "db.disk_full");
  await go(page, story);
  await expect
    .poll(async () =>
      (await ipc.calls()).some((c) => c.command === "edDocSave" && c.done),
    )
    .toBe(true);
  await expect(editor(page)).toContainText("Không lưu được");
  expect(await triggers(ipc)).toEqual(["opened"]);
});

test("ca 2: changing chapters inside the studio is not leaving", async ({
  page,
}) => {
  await saveDestination(page);
  const ipc = await start(page);
  await openStory(page);
  const story = await hashOf(page);
  await newChapter(page, "Chương 12");
  const first = await hashOf(page);
  await go(page, story);
  await expect(title(page, "Truyện chưa đặt tên")).toBeVisible();
  await newChapter(page, "Chương 13");
  const before = await triggers(ipc);
  await go(page, first);
  await expect(editor(page)).toContainText("Chương 12");
  expect(await triggers(ipc)).toEqual(before);
});

test("ca 12, 13, 17: settings and search are stops on the way, any other page is leaving", async ({
  page,
}) => {
  await saveDestination(page);
  const ipc = await start(page);
  await openStory(page);
  const story = await hashOf(page);
  await newChapter(page, "Đang viết dở");
  const chapter = await hashOf(page);
  await link(page, "Cài đặt").click();
  await button(page, "Trở lại chỗ đang viết").click();
  await expect(editor(page)).toContainText("Đang viết dở");
  await link(page, "Tìm kiếm").click();
  await expect(page).toHaveURL(/#\/search/);
  await go(page, chapter);
  await expect(editor(page)).toContainText("Đang viết dở");
  expect(await triggers(ipc)).toEqual(["opened"]);

  await link(page, "Cài đặt").click();
  await expect(page).toHaveURL(/#\/settings/);
  await go(page, story);
  await expect.poll(() => triggers(ipc)).toEqual(["opened", "left_studio"]);
  await go(page, "#/library");
  await expect(title(page, "Thư viện")).toBeVisible();
  expect(await triggers(ipc)).toEqual(["opened", "left_studio"]);
});

test("P-G65 ca 1b: leaving the journey is reported once, and settings is a stop on the way", async ({
  page,
}) => {
  await saveDestination(page);
  const ipc = await start(page);
  await openStory(page);
  const story = await hashOf(page);
  await newChapter(page, "Chương 12");
  const chapter = await hashOf(page);
  const journey = `#/p/journey?story=${story.split("/").at(-1)}`;
  await go(page, journey);
  await expect(title(page, "Hành trình viết")).toBeVisible();
  // Rời Studio để vào Hành trình viết là rời Studio, chưa phải rời Hành trình viết.
  const before = ["opened", "left_studio"];
  await expect.poll(() => triggers(ipc)).toEqual(before);
  await link(page, "Cài đặt").click();
  await expect(page).toHaveURL(/#\/settings/);
  await go(page, journey);
  await expect(title(page, "Hành trình viết")).toBeVisible();
  expect(await triggers(ipc)).toEqual(before);

  await link(page, "Cài đặt").click();
  await expect(page).toHaveURL(/#\/settings/);
  await go(page, story);
  await expect.poll(() => triggers(ipc)).toEqual([...before, "left_journey"]);
  await go(page, journey);
  await expect(title(page, "Hành trình viết")).toBeVisible();
  await go(page, chapter);
  await expect(editor(page)).toContainText("Chương 12");
  await expect
    .poll(() => triggers(ipc))
    .toEqual([...before, "left_journey", "left_journey"]);
});

test("ca 14: closing the window from settings reports nothing", async ({
  page,
}) => {
  await saveDestination(page);
  const ipc = await start(page);
  await openStory(page);
  await newChapter(page, "Viết rồi đóng");
  await link(page, "Cài đặt").click();
  await expect(page).toHaveURL(/#\/settings/);
  expect(await page.evaluate(() => window.lilikanSample.requestClose())).toBe(
    true,
  );
  expect(await triggers(ipc)).toEqual(["opened"]);
});

test("ca 15, 18: a resumed chapter reports opened once it is editable, and a second vault reports again", async ({
  page,
}) => {
  await saveDestination(page);
  let ipc = await start(page);
  await openStory(page);
  await newChapter(page, "Viết tiếp");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i, {
    timeout: 10_000,
  });
  await page.goto("about:blank");
  await page.goto("/");
  ipc = sampleIpc(page.evaluate.bind(page));
  await expect(editor(page)).toContainText("Viết tiếp");
  await expect.poll(() => triggers(ipc)).toEqual(["opened"]);
  const calls = await ipc.calls();
  expect(calls.findIndex(isReport)).toBeGreaterThan(
    calls.findIndex(({ command }) => command === "edDocOpen"),
  );
  await link(page, "Cài đặt").click();
  await page
    .locator("[data-settings-general] nav button")
    .filter({ hasText: "Dữ liệu" })
    .click();
  await button(page, "Phục hồi toàn Thư viện…").click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await button(dialog, "Mở kho mới").click();
  await expect(title(page, "Thư viện")).toBeVisible();
  // Kho mới chỉ có lượt mở; phần vừa viết thuộc kho cũ nên không báo rời Studio.
  await expect.poll(() => triggers(ipc)).toEqual(["opened", "opened"]);
  const ids = (await ipc.calls()).filter(isReport).map(({ req }) => req.op_id);
  expect(new Set(ids).size).toBe(2);
});

test("ca 7: the library asks for a destination, and stops asking once one is chosen", async ({
  page,
}) => {
  const ipc = await start(page, SYNCED);
  await expect(notice(page)).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await button(page, "Chọn nơi lưu…").click();
  await expect(page).toHaveURL(/#\/settings\/data$/);
  await expect(
    page.getByText(
      "Lilikan lưu trên máy. Chưa có nơi sao lưu nên chưa tự sao lưu.",
      { exact: true },
    ),
  ).toBeVisible();
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(notice(page)).toBeVisible();
  await page.evaluate(({ key }) => sessionStorage.removeItem(key), {
    key: SETTINGS_KEY,
  });
  await link(page, "Cài đặt").click();
  await page
    .locator("[data-settings-general] nav button")
    .filter({ hasText: "Dữ liệu" })
    .click();
  await button(page, "Đổi nơi lưu…").first().click();
  await expect(
    page.getByText(
      "Lilikan lưu trên máy và tự sao lưu theo Truyện khi bạn rời trang viết. Thay đổi áp ngay, không có nút Lưu.",
      { exact: true },
    ),
  ).toBeVisible();
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(title(page, "Thư viện")).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
  expect((await triggers(ipc)).every((name) => name === "opened")).toBe(true);
});

test("ca 7: the author can hide the reminder for this opening", async ({
  page,
}) => {
  await start(page, SYNCED);
  await button(page, "Ẩn dòng nhắc").click();
  await expect(notice(page)).toHaveCount(0);
  await expect(title(page, "Thư viện")).toBeFocused();
  await openStory(page);
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(title(page, "Thư viện")).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
});

test("P-E75 ca 1: a vault in an ordinary folder is never asked for a destination", async ({
  page,
}) => {
  const ipc = await start(page);
  await expect.poll(() => triggers(ipc)).toEqual(["opened"]);
  await expect(title(page, "Thư viện")).toBeVisible();
  await expect(page.locator("[data-backup-notice]")).toHaveCount(0);
});

test("ca 7: an empty vault has nothing to back up, so nothing is asked", async ({
  page,
}) => {
  const ipc = await start(page, "/?sample=empty&backup-vault=synced");
  await expect.poll(() => triggers(ipc)).toEqual(["opened"]);
  await expect(notice(page)).toHaveCount(0);
});

test("ca 8: a failed report opens no dialog and leaves the library usable", async ({
  page,
}) => {
  await page.addInitScript(installSampleHook);
  await page.addInitScript(() =>
    window.lilikanSample.faults.push({
      command: "vaultBackupAuto",
      code: "io.unreadable",
    }),
  );
  await page.goto("/");
  const ipc = sampleIpc(page.evaluate.bind(page));
  await expect.poll(() => triggers(ipc)).toEqual(["opened"]);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await openStory(page);
});

for (const chosen of [true, false]) {
  test(`ca 19: the missing-folder screen ${chosen ? "does not claim a pause at the chosen destination" : "says backups in the vault folder are paused"}`, async ({
    page,
  }) => {
    if (chosen) await saveDestination(page);
    await start(page, "/?backup-missing=workspace");
    // Chưa chọn nơi lưu riêng thì nơi lưu là chính thư mục đang mất (P-E75).
    // Nơi lưu riêng ở ổ khác thì sao lưu vẫn chạy (P-E90, ca 8b).
    const paused =
      "Bản đang viết vẫn mở được; sao lưu tạm dừng tới khi nối lại thư mục.";
    const text = chosen ? "Bản đang viết vẫn mở được." : paused;
    await expect(page.getByText(text, { exact: true })).toBeVisible();
    await button(page, "Để sau, vẫn viết").click();
    await link(page, "Cài đặt").click();
    await page
      .locator("[data-settings-general] nav button")
      .filter({ hasText: "Dữ liệu" })
      .click();
    await expect(page.locator("[data-vault-missing]")).toBeVisible();
    await expect(page.getByText(paused, { exact: true })).toHaveCount(
      chosen ? 0 : 1,
    );
  });
}

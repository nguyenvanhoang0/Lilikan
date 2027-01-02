// nhóm: settings, app
// Phiếu P-C47: màn đang mở nói hộ lõi phần vừa sửa thuộc Truyện nào (ca 6, 9c), và chọn kho sau khi sổ kho bị mất
// (ca 2, 2b, 2c). Lượt sao lưu thật ở bộ thử Rust `tests/package_jobs/automatic/changes.rs`, `tests/registry.rs`.
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc";

const MAIN = "D:\\Viết\\Kho Lilikan";
const button = (page, name) => page.getByRole("button", { name, exact: true });
const libraryHeading = (page) =>
  page.getByRole("heading", { name: "Thư viện", exact: true, level: 1 });
const found = (page) =>
  page.getByRole("list", { name: "Các kho trên máy này" });

async function start(page, address = "/") {
  await page.addInitScript(installSampleHook);
  await page.goto(address);
  return sampleIpc(page.evaluate.bind(page));
}

const requests = async (ipc, command) =>
  (await ipc.calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

// Truyện của từng lần báo vào màn; `null` là màn chung.
const screens = async (ipc) =>
  (await requests(ipc, "vaultBackupAuto"))
    .filter(({ trigger }) => trigger === "screen_changed")
    .map(({ scope }) => scope?.story_id ?? null);

const go = (page, hash) =>
  page.evaluate((next) => (location.hash = next), hash);

async function createStory(page) {
  await button(page, "+ Tạo Truyện").click();
  await expect(
    page.getByRole("heading", { level: 1, name: "Truyện chưa đặt tên" }),
  ).toBeVisible();
  const hash = await page.evaluate(() => location.hash);
  return /#\/story\/([^/?]+)/.exec(hash)[1];
}

test("case 6, 9c: entering a story, the studio and a shared screen is reported once each", async ({
  page,
}) => {
  const ipc = await start(page);
  await expect(libraryHeading(page)).toBeVisible();
  await expect.poll(() => screens(ipc)).toEqual([null]);
  const story = await createStory(page);
  await expect.poll(() => screens(ipc)).toEqual([null, story]);

  // Soạn thảo của cùng Truyện: cùng phạm vi, không báo lại.
  await button(page, "Chương mới").click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeFocused();
  await go(page, "#/p/ideas");
  await expect.poll(() => screens(ipc)).toEqual([null, story, null]);
  await go(page, "#/library");
  await expect(libraryHeading(page)).toBeVisible();
  expect(await screens(ipc)).toEqual([null, story, null]);
});

test("case 9b: a profile opened from a story still belongs to that story", async ({
  page,
}) => {
  const ipc = await start(page);
  const story = await createStory(page);
  await go(page, "#/p/wiki-profile?id=00000000-0000-4000-8000-00000000c470");
  await expect(page).toHaveURL(/wiki-profile/);
  await expect.poll(() => screens(ipc)).toEqual([null, story]);

  // Mở từ màn chung thì không biết hồ sơ của Truyện nào.
  await go(page, "#/library");
  await expect(libraryHeading(page)).toBeVisible();
  await go(page, "#/p/wiki-profile?id=00000000-0000-4000-8000-00000000c470");
  await expect(page).toHaveURL(/wiki-profile/);
  await expect.poll(() => screens(ipc)).toEqual([null, story, null]);
});

test("case 9c: a failed report is sent again on the next page of the same story", async ({
  page,
}) => {
  const ipc = await start(page);
  await expect(libraryHeading(page)).toBeVisible();
  await expect.poll(() => screens(ipc)).toEqual([null]);
  const count = (await requests(ipc, "vaultBackupAuto")).length;
  await ipc.fail("vaultBackupAuto", count + 1, "internal.bug");
  const story = await createStory(page);
  await expect.poll(() => screens(ipc)).toEqual([null, story]);

  await go(page, `#/p/wiki?story=${story}`);
  await expect.poll(() => screens(ipc)).toEqual([null, story, story]);
  // Báo được rồi thì thôi.
  await go(page, `#/story/${story}`);
  await expect(
    page.getByRole("heading", { level: 1, name: "Truyện chưa đặt tên" }),
  ).toBeVisible();
  expect(await screens(ipc)).toEqual([null, story, story]);
});

test("case 2, 2b: the list says how many vaults could not be read", async ({
  page,
}) => {
  await start(page, "/?backup-registry=partial");
  await expect(found(page).getByRole("listitem")).toHaveCount(1);
  await expect(
    page.getByText("Còn 1 kho chưa đọc được nên chưa có ở đây.", {
      exact: false,
    }),
  ).toBeVisible();
  await expect(button(page, "Phục hồi từ bản sao lưu…")).toBeVisible();
});

test("case 2b: a rebuilt list asks which vault is being written", async ({
  page,
}) => {
  const ipc = await start(page, "/?backup-registry=rebuilt");
  await expect(
    page.getByText("App đã dựng lại danh sách kho. Chọn kho bạn đang viết.", {
      exact: true,
    }),
  ).toBeVisible();
  const rows = found(page).getByRole("listitem");
  await expect(rows).toHaveCount(2);
  await expect(rows.first()).toContainText("Kho Lilikan");
  await expect(rows.first()).toContainText("Sửa lần cuối 21:15, 30/12/2026");
  await expect(rows.first()).toContainText("112 Chương");
  await expect(rows.nth(1)).toContainText("30 Chương");
  await expect(button(rows.first(), "Mở")).toBeFocused();
  // Kho còn đó nên không mời tạo kho như lần đầu.
  await expect(button(page, "Mở kho…")).toBeVisible();

  await page.keyboard.press("Enter");
  await expect(libraryHeading(page)).toBeVisible();
  const opened = await requests(ipc, "vaultOpen");
  expect(opened.map(({ vault_folder }) => vault_folder)).toEqual([null, MAIN]);
  await go(page, "#/settings/data");
  await expect(found(page).getByRole("listitem")).toHaveCount(2);
  await expect(page.getByText("App đã dựng lại danh sách kho")).toHaveCount(0);
});

test("case 2: no readable vault says so and leads to Restore", async ({
  page,
}) => {
  await start(page, "/?backup-registry=unreadable");
  await expect(
    page.getByText("Lilikan không đọc được kho nào trên máy này.", {
      exact: false,
    }),
  ).toBeVisible();
  await expect(found(page)).toHaveCount(0);
  await expect(button(page, "Phục hồi từ bản sao lưu…")).toBeVisible();
  await expect(page.getByText("Lilikan định tạo sẵn kho")).toHaveCount(0);
});

test("case 2c: two working copies of one folder open exactly the chosen one", async ({
  page,
}) => {
  const ipc = await start(page, "/?backup-registry=shared");
  const rows = found(page).getByRole("listitem");
  await expect(rows).toHaveCount(2);
  await button(rows.nth(1), "Mở").click();
  await expect(libraryHeading(page)).toBeVisible();
  const second = "00000000-0000-4000-8000-0000000000b2";
  expect((await requests(ipc, "vaultOpen")).at(-1)).toMatchObject({
    vault_folder: MAIN,
    workspace: second,
  });

  await go(page, "#/settings/data");
  const listed = found(page).getByRole("listitem");
  await expect(listed).toHaveCount(2);
  await expect(listed.nth(1)).toContainText("Đang mở");
  await button(listed.first(), "Mở").click();
  await expect(libraryHeading(page)).toBeVisible();
  expect((await requests(ipc, "vaultOpen")).at(-1)).toMatchObject({
    vault_folder: MAIN,
    workspace: "00000000-0000-4000-8000-0000000000b1",
  });
});

test("the rebuilt list wraps in a narrow window", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 600 });
  await start(page, "/?backup-registry=rebuilt");
  await expect(found(page)).toBeVisible();
  const overflow = await page.evaluate(
    () =>
      document.documentElement.scrollWidth -
      document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});

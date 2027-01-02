// nhóm: versions, studio-tabs
// Mốc cuối phiên trong Soạn thảo thật (phiếu P-F44, Bảng ca): chữ đã tự lưu hết rồi mới rời thì cột Phiên bản vẫn có mốc
// của buổi đó. Chuỗi lượt lưu và ca lỗi ở `session-end.test.js`; lõi thật ở `src-tauri/src/tests/session_end.rs`.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1900, height: 900 });
  await page.addInitScript(() => {
    globalThis.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const writing = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const pageTitle = (page) => page.getByRole("heading", { level: 1 });
const saves = async (page) =>
  (await ipcOf(page).calls())
    .filter(({ command }) => command === "edDocSave")
    .map(({ req }) => req);
const kinds = async (page) =>
  (await saves(page)).map(({ save_kind }) => save_kind);

// Mọi mốc cuối phiên trong kho: chữ của bản được gắn mốc.
const marks = (page) =>
  page.evaluate((key) => {
    const textOf = (node) =>
      node.text ?? (node.content ?? []).map(textOf).join("");
    return Object.values(JSON.parse(sessionStorage.getItem(key)).docs).flatMap(
      ({ versions }) =>
        (versions?.list.checkpoints ?? [])
          .filter(({ checkpoint_kind }) => checkpoint_kind === "session_end")
          .map(({ revision_id }) => textOf(versions.contents[revision_id])),
    );
  }, SAMPLE_KEY);

const storedText = (page) =>
  page.evaluate((key) => sessionStorage.getItem(key) ?? "", SAMPLE_KEY);

// Chương mới, gõ xong và chờ nhịp tự lưu ghi hết.
async function writeAndRest(page, text) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type(text);
  await expect.poll(() => storedText(page)).toContain(text);
  await expect.poll(() => kinds(page)).toEqual(["auto"]);
}

const toLibrary = async (page) => {
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(pageTitle(page)).toHaveText("Thư viện");
};
const openChapter = async (page) => {
  await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
  await page.getByRole("link", { name: "Chương chưa đặt tên" }).click();
  await expect(writing(page)).toBeFocused();
};

const exits = {
  "another chapter": async (page) => {
    await page.getByRole("link", { name: /^(← |Về )/ }).click();
    await button(page, "Chương mới").click();
    await expect(writing(page)).toHaveText("");
    await expect(writing(page)).toBeFocused();
  },
  "the Library": toLibrary,
  "a closed window": async (page) => {
    expect(
      await page.evaluate(() => globalThis.lilikanSample.requestClose()),
    ).toBe(true);
  },
};
for (const [name, leave] of Object.entries(exits)) {
  test(`case 1: saved text gets one session mark when leaving for ${name}`, async ({
    page,
  }) => {
    await writeAndRest(page, "Chương 12 viết hai tiếng");
    expect(await marks(page)).toEqual([]);
    await leave(page);
    expect(await marks(page)).toEqual(["Chương 12 viết hai tiếng"]);
    expect(await kinds(page)).toEqual(["auto", "session_end"]);
  });
}

test("case 1: the mark is listed in the versions column", async ({ page }) => {
  await writeAndRest(page, "Có mốc");
  await toLibrary(page);
  await openChapter(page);
  await page.locator('[data-tool-button="versions"]').click();
  await page.getByRole("button", { name: /Các mốc/ }).click();
  await expect(
    page.locator("[data-tool-body] .marks button").first(),
  ).toBeVisible();
});

test("case 2, 5b: reading, or undoing everything, never marks the text of an earlier session", async ({
  page: lastNight,
}) => {
  await writeAndRest(lastNight, "Bản tối qua");
  // App sập: trang cũ không kịp khép phiên. Trang mới chỉ nhận kho đã ghi.
  const stored = await storedText(lastNight);
  const page = await lastNight.context().newPage();
  await page.addInitScript(
    ({ key, stored }) => {
      sessionStorage.setItem(key, stored);
      globalThis.lilikanSample = { faults: [], held: [], calls: [] };
    },
    { key: SAMPLE_KEY, stored },
  );
  await page.goto(`/${new URL(lastNight.url()).hash}`);
  await expect(writing(page)).toHaveText("Bản tối qua");
  await toLibrary(page);
  expect(await saves(page)).toEqual([]);

  await openChapter(page);
  await page.keyboard.type("!");
  await expect(writing(page)).toContainText("!");
  await page.keyboard.press("Control+z");
  await expect(writing(page)).toHaveText("Bản tối qua");
  await toLibrary(page);
  expect(await kinds(page)).toEqual(["auto"]);
  expect(await marks(page)).toEqual([]);
});

test("case 3: text not saved yet still gets one mark", async ({ page }) => {
  await writeAndRest(page, "Đã lưu");
  await page.keyboard.type(", thêm vội");
  await toLibrary(page);
  expect(await marks(page)).toEqual(["Đã lưu, thêm vội"]);
});

test("case 4b: a refused mark neither warns nor keeps the chapter open", async ({
  page,
}) => {
  await writeAndRest(page, "Đã lưu hết");
  await ipcOf(page).fail("edDocSave", undefined, "db.busy", {
    match: { save_kind: "session_end" },
  });
  await toLibrary(page);
  await expect(page.getByText("Kho đang bận")).toHaveCount(0);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(await kinds(page)).toEqual(["auto", "session_end"]);
});

test("case 6: restoring keeps one mark of the text being replaced", async ({
  page,
}) => {
  await writeAndRest(page, "Một.");
  await page.locator('[data-tool-button="versions"]').click();
  const column = page.locator("[data-tool-body]");
  await button(column, "Tạo phiên bản…").click();
  await button(page.getByRole("dialog"), "Tạo phiên bản").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Sắp bị thay.");
  await expect.poll(() => storedText(page)).toContain("Sắp bị thay.");
  await column
    .getByRole("button", { name: /Các mốc/ })
    .last()
    .click();
  await column.locator(".marks button").last().click();
  await button(page, "Khôi phục…").click();
  await button(page.getByRole("dialog"), "Khôi phục").click();
  await expect(writing(page)).toHaveText("Một.");
  expect(
    (await marks(page)).filter((text) => text.includes("Sắp bị thay.")),
  ).toHaveLength(1);
});

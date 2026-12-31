// Cột Phiên bản, khung mốc và So sánh trong Soạn thảo thật (phiếu P-E25, Bảng ca), trên bộ lệnh mẫu theo luật của
// lõi. Thứ tự năm bước của một lượt ghi ở `version-writer.test.js`; ở đây kiểm chữ vào đúng bản trên màn.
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
const writing = (page) =>
  page.locator('.ProseMirror[contenteditable="true"]').first();
const column = (page) => page.locator("[data-tool-body]");
const row = (page, no) =>
  column(page)
    .locator("[data-version]")
    .filter({
      has: page.locator("b", { hasText: new RegExp(`^v${no}( ·|$)`) }),
    });
const toast = (page) => page.locator("[data-toast]");
const notice = (page) => page.locator("[data-working-notice]");
const revision = (page) => page.locator("[data-pane-text]");
const callsOf = async (page, name) =>
  (await ipcOf(page).calls()).filter(({ command }) => command === name);

// Chữ ở đầu mỗi phiên bản của Doc có nhiều phiên bản nhất, theo số phiên bản, đọc thẳng từ kho.
const stored = (page) =>
  page.evaluate((key) => {
    const { docs } = JSON.parse(sessionStorage.getItem(key));
    const count = (item) => item.versions?.list.versions.length ?? 0;
    const doc = Object.values(docs).sort((a, b) => count(b) - count(a))[0];
    const textOf = (node) =>
      node.text ?? (node.content ?? []).map(textOf).join("");
    const { list, contents } = doc.versions;
    return Object.fromEntries(
      list.versions.map((item) => [
        `v${item.version_no}`,
        textOf(contents[item.tip_revision_id]),
      ]),
    );
  }, SAMPLE_KEY);
const expectStored = (page, texts) =>
  expect.poll(() => stored(page)).toEqual(texts);

const type = async (page, value) => {
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(value);
};

// Một Chương có chữ «Một.» và cột Phiên bản đang mở.
async function openColumn(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Một.");
  await page.locator('[data-tool-button="versions"]').click();
  await expect(row(page, 1)).toBeVisible();
}

async function create(page) {
  await button(column(page), "Tạo phiên bản…").click();
  await button(page.getByRole("dialog"), "Lưu phiên bản").click();
}

async function setMain(page, no) {
  await button(row(page, no), "Đặt làm bản chính…").click();
  await button(page.getByRole("dialog"), "Đặt làm bản chính").click();
}

const openMark = async (page, no, at) => {
  await row(page, no)
    .getByRole("button", { name: /Các mốc/ })
    .click();
  await row(page, no).locator(".marks button").nth(at).click();
  await expect(revision(page)).toHaveCount(1);
};

const restore = async (page) => {
  await button(page, "Khôi phục…").click();
  await button(page.getByRole("dialog"), "Khôi phục").click();
};

// Mở Chương từ trang Truyện, không qua thẻ Viết tiếp của Thư viện.
const openFromList = async (page) => {
  const { story, doc } = await page.evaluate((key) => {
    const { chapters } = JSON.parse(sessionStorage.getItem(key));
    const { story_id, doc_id } = chapters.at(-1);
    return { story: story_id, doc: doc_id };
  }, SAMPLE_KEY);
  await page.evaluate((id) => {
    location.hash = `#/story/${id}`;
  }, story);
  await page.locator(`a[href*="${doc}"]`).first().click();
  await expect(writing(page)).toBeVisible();
};

const reopenApp = async (page) => {
  await page.goto("about:blank");
  await page.goto("/");
  await expect(writing(page)).toBeVisible();
};

test("case 1, 7: text typed right before and after creating goes to the right version", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await expect(toast(page)).toContainText("Đã tạo v2.");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type(" Hai.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai." });
  // Bản chép giống hệt nên trình soạn còn nguyên: hoàn tác lùi được qua cả chữ gõ trước khi tạo.
  await page.keyboard.press("Control+z");
  await page.keyboard.press("Control+z");
  await expect(writing(page)).toHaveText("");
});

test("case 2: restoring while v1 is pinned writes to v2, the version on screen", async ({
  page,
}) => {
  await openColumn(page);
  await setMain(page, 1);
  await create(page);
  await expect(row(page, 2)).toContainText("Đang viết");
  await type(page, " Hai.");
  await openMark(page, 1, 0);
  await expect(revision(page)).toHaveText("Một.");
  await restore(page);
  await expect(toast(page)).toContainText("Đã khôi phục mốc vào v2.");
  await expect(writing(page)).toHaveText("Một.");
  await type(page, " Ba.");
  await expectStored(page, { v1: "Một.", v2: "Một. Ba." });
});

// Bản chính đặt tay v1, chỗ viết ở v2, rồi mở Chương từ mục lục: màn hiện v1.
async function openPinned(page) {
  await openColumn(page);
  await setMain(page, 1);
  await create(page);
  // Rời đi khi chưa tự lưu, để lượt chốt phiên ghi mốc cho v2.
  await type(page, " Hai.");
  await openFromList(page);
  await expect(writing(page)).toHaveText("Một.");
  if ((await column(page).count()) === 0)
    await page.locator('[data-tool-button="versions"]').click();
  await expect(row(page, 2)).toBeVisible();
}

test("case 3: creating from the shown v1 without typing copies v1, not v2", async ({
  page,
}) => {
  await openPinned(page);
  await create(page);
  await expect(toast(page)).toContainText("Đã tạo v3.");
  await type(page, " Ba.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai.", v3: "Một. Ba." });
});

test("case 4: restoring from the shown v1 writes to v1, not to the hidden v2", async ({
  page,
}) => {
  await openPinned(page);
  await openMark(page, 2, 0);
  await expect(revision(page)).toHaveText("Một. Hai.");
  await restore(page);
  await expect(toast(page)).toContainText("Đã khôi phục mốc vào v1.");
  await type(page, " Bốn.");
  await expectStored(page, { v1: "Một. Hai. Bốn.", v2: "Một. Hai." });
});

test("case 5, 6: setting v1 as main moves the text there, undo turns automatic back on", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await expect(row(page, 2)).toContainText("Bản chính (tự động)");
  await setMain(page, 1);
  await expect(toast(page)).toContainText("Đã đặt v1 làm bản chính.");
  await expect(writing(page)).toHaveText("Một.");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(
    "Bản chính theo bản viết gần nhất: v2.",
  );
  await expect(row(page, 2)).toContainText("Bản chính (tự động)");
  await setMain(page, 1);
  await expect(row(page, 1)).toContainText("Đang viết");
  await type(page, " Năm.");
  await expectStored(page, { v1: "Một. Năm.", v2: "Một. Hai." });
});

test("case 7: the text from right before a restore is kept as a mark after the app reopens", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Sắp bị thay.");
  // Chờ tự lưu xong: lượt chốt phiên không còn gì để gửi, mốc vẫn phải có.
  await expectStored(page, { v1: "Một.", v2: "Một. Sắp bị thay." });
  await openMark(page, 1, 0);
  await restore(page);
  await expect(writing(page)).toHaveText("Một.");
  await reopenApp(page);
  await expect(writing(page)).toHaveText("Một.");
  await page.locator('[data-tool-button="versions"]').click();
  await openMark(page, 2, 0);
  await expect(revision(page)).toHaveText("Một. Sắp bị thay.");
  await restore(page);
  await expect(writing(page)).toHaveText("Một. Sắp bị thay.");
});

test("case 8: a refused write says so and the text goes on in the same version", async ({
  page,
}) => {
  await openColumn(page);
  await ipcOf(page).fail("verCreate", undefined, "io.disk_full");
  await create(page);
  await expect(page.getByRole("alert")).toBeVisible();
  await type(page, " Viết tiếp.");
  await expect(row(page, 2)).toHaveCount(0);
  await expect(writing(page)).toHaveText("Một. Viết tiếp.");
});

test("case 9: a lost answer and a retry after typing make one version", async ({
  page,
}) => {
  await openColumn(page);
  // Lệnh đã ghi xong nhưng mất phản hồi, và lượt đọc danh sách để đối chiếu ngay sau đó cũng lỗi.
  await ipcOf(page).fail("verCreate", undefined, "db.busy", { after: true });
  const lists = (await callsOf(page, "verList")).length;
  await ipcOf(page).fail("verList", lists + 2, "db.busy");
  await create(page);
  await expect(button(page, "Thử lại")).toBeVisible();
  await type(page, " Hai.");
  await button(page, "Thử lại").click();
  await expect(row(page, 2)).toBeVisible();
  await expect(row(page, 3)).toHaveCount(0);
  await type(page, " Ba.");
  await expect(writing(page)).toHaveText("Một. Hai. Ba.");
});

test("case 10: a mark opens beside its own chapter, never editable, and never saves", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  for (let turn = 0; turn < 2; turn += 1) {
    await button(row(page, 1), "Mở ở khung Phụ").click();
    await expect(revision(page)).toHaveText("Một.");
    await expect(writing(page)).toHaveText("Một. Hai.");
    await expect(page.locator("[data-frame]")).toHaveCount(2);
    const frame = page.locator('[data-role="doc"]');
    await expect(button(frame, "Sửa ở đây")).toHaveCount(0);
    await expect(button(frame, "Đặt làm chính")).toHaveCount(0);
    await button(frame, "Đóng khung Phụ").click();
    await expect(revision(page)).toHaveCount(0);
  }
  const opens = await callsOf(page, "edDocOpen");
  expect(opens.every(({ req }) => req.is_main_pane)).toBe(true);
});

test("comparing shows the last typed words, and two equal versions say so", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await button(row(page, 1), "So sánh").click();
  await expect(page.getByText("Hai bản giống nhau")).toBeVisible();
  await button(page, "Đóng so sánh").click();
  await type(page, " Hai.");
  await button(row(page, 1), "So sánh").click();
  await expect(revision(page).nth(0)).toContainText("Một.");
  await expect(revision(page).nth(1)).toContainText("Một. Hai.");
  await expect(page.getByText("1 / 1", { exact: true })).toBeVisible();
});

// Chương sau ở khung Chính, đang sửa; Chương đầu ở khung bên.
async function openTwoChapters(page) {
  await openColumn(page);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Chương sau.");
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page.locator(".openers button").first().click();
  if ((await column(page).count()) === 0)
    await page.locator('[data-tool-button="versions"]').click();
  await writing(page).click();
}

test("no frame takes the edit right while a version is being written", async ({
  page,
}) => {
  await openTwoChapters(page);
  await ipcOf(page).hold("verCreate");
  await create(page);
  await expect.poll(async () => (await ipcOf(page).held()).length).toBe(1);
  const opens = (await callsOf(page, "edDocOpen")).length;
  await button(page, "Sửa ở đây").last().click();
  await page.waitForTimeout(300);
  expect(await callsOf(page, "edDocOpen")).toHaveLength(opens);
  const [held] = await ipcOf(page).held();
  await ipcOf(page).release(held.command, held.callNumber);
  await expect(writing(page)).toHaveText("Một.");
  await expectStored(page, { v1: "Chương sau.", v2: "Chương sau." });
});

test("no version is written while the edit right is moving", async ({
  page,
}) => {
  await openTwoChapters(page);
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Thêm.");
  await ipcOf(page).hold("edDocSave", undefined, { save_kind: "session_end" });
  await button(page, "Sửa ở đây").last().click();
  await expect.poll(async () => (await ipcOf(page).held()).length).toBe(1);
  await expect(button(column(page), "Tạo phiên bản…")).toBeDisabled();
  const [held] = await ipcOf(page).held();
  await ipcOf(page).release(held.command, held.callNumber);
  await expect(writing(page)).toHaveText("Một.");
  await expect(button(column(page), "Tạo phiên bản…")).toBeEnabled();
});

test("a read-only vault still reads and compares, and writes nothing", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai." });
  const { hash } = new URL(page.url());
  await page.goto("about:blank");
  await page.goto(`/?vault=read-only${hash}`);
  await page.locator('[data-tool-button="versions"]').click();
  await expect(button(column(page), "Tạo phiên bản…")).toBeDisabled();
  await expect(button(row(page, 1), "Đặt làm bản chính…")).toBeDisabled();
  await button(row(page, 1), "Mở ở khung Phụ").click();
  await expect(revision(page)).toHaveText("Một.");
  await expect(button(page, "Khôi phục…")).toBeDisabled();
});

test("a pruned mark says it is gone and the column reads the list again", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await expect(toast(page)).toBeVisible();
  const before = (await callsOf(page, "verList")).length;
  await ipcOf(page).fail("verRevisionGet", undefined, "notfound.object");
  await button(row(page, 1), "Mở ở khung Phụ").click();
  await expect(page.getByText("Không còn mốc này.")).toBeVisible();
  await expect
    .poll(async () => (await callsOf(page, "verList")).length)
    .toBeGreaterThan(before + 1);
});

test("case 12: reopening the app goes on in v2, the list opens v1 and leads to v2", async ({
  page,
}) => {
  await openColumn(page);
  await setMain(page, 1);
  await create(page);
  await expect(row(page, 2)).toContainText("Đang viết");
  await reopenApp(page);
  await expect(notice(page)).toHaveCount(0);
  await type(page, " Hai.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai." });
  await openFromList(page);
  await expect(notice(page)).toContainText("Bạn đang viết v2.");
  await expect(writing(page)).toHaveText("Một.");
  await button(notice(page), "Mở v2").click();
  await expect(writing(page)).toHaveText("Một. Hai.");
  await expect(notice(page)).toHaveCount(0);
  await type(page, " Ba.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai. Ba." });
});

test("the version on the status bar opens the column", async ({ page }) => {
  await openColumn(page);
  await page.locator('[data-tool-button="versions"]').click();
  await expect(column(page)).toHaveCount(0);
  await page
    .locator("footer, [data-status-bar]")
    .getByRole("button", { name: /v1/ })
    .click();
  await expect(row(page, 1)).toBeVisible();
});

for (const width of [1440, 1100]) {
  test(`at ${width}px a comparison goes to its own tab, a mark asks first`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openColumn(page);
    await create(page);
    await type(page, " Hai.");
    await button(row(page, 1), "So sánh").click();
    await expect(revision(page)).toHaveCount(2);
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("tab")).toHaveCount(2);
    const panes = await revision(page).evaluateAll((items) =>
      items.map((item) => item.getBoundingClientRect().toJSON()),
    );
    expect(panes[0].right).toBeLessThanOrEqual(panes[1].left);
    expect(panes[1].right).toBeLessThanOrEqual(width);
    expect(panes[0].height).toBeGreaterThan(300);
    expect(panes[0].bottom).toBeLessThanOrEqual(900);
    await button(page, "Đóng so sánh").click();
  });
}

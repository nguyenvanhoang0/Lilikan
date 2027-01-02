// Cột Phiên bản, khung mốc và So sánh trong Soạn thảo thật (phiếu P-E25, Bảng ca), trên bộ lệnh mẫu theo luật của
// lõi. Thứ tự năm bước của một lượt ghi ở `version-writer.test.js`; ở đây kiểm chữ vào đúng bản trên màn.
import { expect, test } from "@playwright/test";
import { isWorkingProbe, sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";

// Chromium headless tự ẩn thanh cuộn nếu giữ cờ này; bề rộng chữ phải đo khi thanh cuộn chiếm chỗ như trên máy thật.
test.use({ launchOptions: { ignoreDefaultArgs: ["--hide-scrollbars"] } });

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
  await button(page.getByRole("dialog"), "Tạo phiên bản").click();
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
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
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
  await expect(page.locator(".ProseMirror")).toHaveText("Một.");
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

test("setting v1 as main leaves the text in v2, undo turns automatic back on", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await expect(row(page, 2)).toContainText("Bản chính (tự động)");
  await setMain(page, 1);
  await expect(toast(page)).toContainText(
    "Bản chính là v1. Bạn vẫn đang viết v2.",
  );
  await expect(writing(page)).toHaveText("Một. Hai.");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(
    "Bản chính theo bản viết gần nhất: v2.",
  );
  await expect(row(page, 2)).toContainText("Bản chính (tự động)");
  await setMain(page, 1);
  await expect(row(page, 2)).toContainText("Đang viết");
  await type(page, " Năm.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai. Năm." });
  await expect(row(page, 1)).toContainText("Bản chính");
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
    const frame = page.locator('[data-role="side"]');
    await expect(button(frame, "Sửa ở đây")).toHaveCount(0);
    await expect(button(frame, "Đưa vào khung Chính")).toHaveCount(0);
    await frame.getByRole("button", { name: /^Đóng/ }).click();
    await expect(revision(page)).toHaveCount(0);
  }
  const opens = await callsOf(page, "edDocOpen");
  expect(
    opens.every(({ req }) => req.is_main_pane || isWorkingProbe(req)),
  ).toBe(true);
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
  // Nhãn ẩn cho trình đọc màn hình đứng trước chữ mới (P-F46, ca 8).
  await expect(revision(page).nth(1)).toContainText(
    /Một\.\s*chữ thêm:\s*Hai\./,
  );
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
  await expect(page.locator(".ProseMirror")).toHaveText("Một.");
  await expect(writing(page)).toHaveCount(0);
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

// ---------- đọc được, phím chạy ngay (phiếu P-F69) ----------

const COMPARE_TEXT_MIN = 320;
// Bề rộng chữ thật của từng bản: vùng cuộn trừ lề của nó và lề của đoạn.
const textWidths = (page) =>
  revision(page).evaluateAll((panes) =>
    panes.map((pane) =>
      Math.min(...Array.from(pane.querySelectorAll("p"), (p) => p.clientWidth)),
    ),
  );
// Hai bản đều dài quá khung, nên thanh cuộn dọc có mặt và chiếm chỗ.
const scrollbarWidths = (page) =>
  revision(page).evaluateAll((panes) =>
    panes.map((pane) => pane.offsetWidth - pane.clientWidth),
  );
const LONG_TEXT = "Gió chướng về từ nửa đêm. ".repeat(160);
// Phông rộng như phông của máy CI: DejaVu Sans có trên Linux, Verdana có trên Windows, hai phông gần cùng bề rộng.
// Ca đo chỗ chạy thêm với phông này để kết quả không tùy phông của máy.
const useWideFont = (page) => useFont(page, '"DejaVu Sans", Verdana');
// Phông có bề rộng thường gặp: phông thật của app trên Windows, Liberation Sans trên Linux (đi cùng Chromium của CI).
const useOrdinaryFont = (page) =>
  useFont(page, '"Segoe UI", "Liberation Sans", Arial');
const useFont = (page, family) =>
  page.evaluate(
    (value) => document.documentElement.style.setProperty("--font-ui", value),
    family,
  );
// Bề rộng thanh cuộn của vùng chứa cột Phiên bản; 0 khi cột không phải cuộn.
const columnScrollbar = (page) =>
  column(page).evaluate((element) => {
    for (let box = element; box; box = box.parentElement)
      if (getComputedStyle(box).overflowY === "auto")
        return box.offsetWidth - box.clientWidth;
    return 0;
  });
const frames = (page) => page.locator("[data-panel]:not([inert]) [data-frame]");
const position = (page, text) => page.getByText(text, { exact: true });

// Cửa sổ hẹp thì cột nằm đè và tự đóng khi tác giả bấm vào bài (P-F14).
const showColumn = async (page) => {
  if ((await column(page).count()) === 0)
    await page.locator('[data-tool-button="versions"]').click();
  await expect(row(page, 1)).toBeVisible();
};

// v1 «Một.», v2 có hai chỗ khác v1. `filler` nối vào đoạn đầu của cả hai bản.
async function openTwoPlaces(page, filler = "") {
  await openColumn(page);
  await page.keyboard.press("Escape");
  await writing(page).click();
  await page.keyboard.press("Control+End");
  if (filler) await page.keyboard.insertText(filler);
  await page.keyboard.press("Enter");
  await page.keyboard.type("Giữa.");
  await showColumn(page);
  await create(page);
  await expect(toast(page)).toContainText("Đã tạo v2.");
  await writing(page).click();
  await page.keyboard.press("Control+Home");
  await page.keyboard.type("Đầu ");
  await type(page, " Cuối");
  await showColumn(page);
}

test("both dialogs name the version that is written or copied, not the hidden one", async ({
  page,
}) => {
  await openPinned(page);
  await button(column(page), "Tạo phiên bản…").click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText("Nguồn: v1");
  await button(dialog, "Quay lại").click();
  await openMark(page, 2, 0);
  await button(page, "Khôi phục…").click();
  await expect(dialog).toContainText("v1 trở về nội dung của mốc này");
});

test("a list that never answers before a restore ends in an error with a retry", async ({
  page,
}) => {
  test.setTimeout(60_000);
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai." });
  await openMark(page, 1, 0);
  await ipcOf(page).hold("verList");
  await restore(page);
  await expect(button(page, "Thử lại")).toBeVisible({ timeout: 40_000 });
  await expect(writing(page)).toHaveText("Một. Hai.");
  await button(page, "Thử lại").click();
  await expect(writing(page)).toHaveText("Một.");
});

for (const [width, tabs, wideFont = false] of [
  [1100, 2],
  [1100, 2, true],
  [1140, 2],
  [1440, 2],
  [1600, 2],
  [1900, 2],
  [2400, 2],
  [2400, 2, true],
  [2720, 1],
  [2720, 1, true],
  [3000, 1],
]) {
  test(`at ${width}px each compared version keeps ${COMPARE_TEXT_MIN}px of text${wideFont ? ", with a wide font" : ""}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openTwoPlaces(page, LONG_TEXT);
    if (wideFont) await useWideFont(page);
    await button(row(page, 1), "So sánh").click();
    await expect(revision(page)).toHaveCount(2);
    await expect(page.locator("[data-tab-strip] [role=tab]")).toHaveCount(tabs);
    await expect
      .poll(async () => Math.min(...(await scrollbarWidths(page))))
      .toBeGreaterThan(0);
    await expect
      .poll(async () => Math.min(...(await textWidths(page))))
      .toBeGreaterThanOrEqual(COMPARE_TEXT_MIN);
    // Tab riêng của So sánh mở với cột đã thu; cột trở lại khi rời.
    await expect(column(page)).toHaveCount(tabs === 2 ? 0 : 1);
    await button(page, "Đóng so sánh").click();
    await expect(button(row(page, 1), "So sánh")).toBeFocused();
    // Tab mở riêng cho So sánh đóng theo: bài đang viết lại ở trước mặt.
    await expect(page.locator("[data-tab-strip] [role=tab]")).toHaveCount(1);
    await expect(writing(page)).toBeVisible();
  });
}

test("the arrow keys go through the places right after opening, by key too", async ({
  page,
}) => {
  await openTwoPlaces(page);
  await button(row(page, 1), "So sánh").focus();
  await page.keyboard.press("Enter");
  await expect(position(page, "1 / 2")).toBeVisible();
  await page.keyboard.press("ArrowRight");
  await expect(position(page, "2 / 2")).toBeVisible();
  await page.keyboard.press("ArrowLeft");
  await expect(position(page, "1 / 2")).toBeVisible();
});

test("leaving a comparison for another tab gives the column back", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await openTwoPlaces(page);
  await button(row(page, 1), "So sánh").click();
  await expect(column(page)).toHaveCount(0);
  await page.keyboard.press("Control+1");
  await expect(row(page, 1)).toBeVisible();
  await page.keyboard.press("Control+2");
  await expect(column(page)).toHaveCount(0);
});

test("an old version has one heading and one way to close it", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await button(row(page, 1), "Mở ở khung Phụ").click();
  const frame = frames(page).last();
  await expect(revision(page)).toHaveText("Một.");
  await expect(frame.getByText("Phụ", { exact: true })).toBeVisible();
  await expect(frame.getByText("Chỉ đọc", { exact: true })).toHaveCount(1);
  await expect(frame.getByText(/· v1$/)).toHaveCount(1);
  await expect(frame.getByRole("button", { name: /^Đóng/ })).toHaveCount(1);
  await expect(button(frame, "Khôi phục…")).toBeVisible();
  await expect(button(frame, "Sửa ở đây")).toHaveCount(0);
  // Phím và Bảng lệnh cũng không đưa được mốc vào khung Chính hay cho sửa.
  await frame.locator("[data-frame-body]").focus();
  await page.keyboard.press("Control+Shift+M");
  await page.keyboard.press("Control+Shift+E");
  await expect(frame.locator('[data-role="side"]')).toHaveCount(1);
  await expect(writing(page)).toHaveText("Một. Hai.");
  await frame.getByRole("button", { name: /^Đóng/ }).click();
  await expect(button(row(page, 1), "Mở ở khung Phụ")).toBeFocused();
});

test("an old version alone in a tab is not called a side frame", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await openColumn(page);
  await create(page);
  await button(row(page, 1), "Mở ở khung Phụ").click();
  await expect(revision(page)).toHaveText("Một.");
  const frame = frames(page);
  await expect(frame.getByText("Phụ", { exact: true })).toHaveCount(0);
  await expect(page.getByRole("region", { name: /Phụ/ })).toHaveCount(0);
  await frame.getByRole("button", { name: /^Đóng/ }).click();
  await expect(button(row(page, 1), "Mở ở khung Phụ")).toBeFocused();
});

test("a mark has one name in the list, on the frame and on the tab, and takes focus back", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await openColumn(page);
  await create(page);
  await row(page, 1)
    .getByRole("button", { name: /Các mốc/ })
    .click();
  const mark = row(page, 1).locator(".marks button").first();
  await expect(mark).toHaveText(/^v1 · \d{2}:\d{2}$/);
  const name = (await mark.innerText()).trim();
  await mark.click();
  await expect(frames(page).getByText(name)).toHaveCount(1);
  await expect(
    page.locator('[data-tab-strip] [aria-selected="true"]'),
  ).toHaveAccessibleName(new RegExp(name));
  await frames(page).getByRole("button", { name: /^Đóng/ }).click();
  await expect(mark).toBeFocused();
});

// Phần `text` của đầu khung có nằm trọn trong mọi hộp cắt chữ không.
const headerShows = (page, text) =>
  frames(page)
    .last()
    .locator("section.frame > header")
    .evaluate((header, text) => {
      const walker = document.createTreeWalker(header, NodeFilter.SHOW_TEXT);
      while (walker.nextNode()) {
        const node = walker.currentNode;
        const at = node.data.indexOf(text);
        if (at < 0) continue;
        const range = document.createRange();
        range.setStart(node, at);
        range.setEnd(node, at + text.length);
        const { left, right } = range.getBoundingClientRect();
        for (let box = node.parentElement; ; box = box.parentElement) {
          const edge = box.getBoundingClientRect();
          if (left < edge.left - 1 || right > edge.right + 1) return false;
          if (box === header) return right > left;
        }
      }
      return false;
    }, text);

// Hai mốc của v1 trong cùng một phút, đọc lại vào hôm sau: tên dài nhất, có cả ngày lẫn giây.
async function openDatedMarks(page) {
  await page.clock.setFixedTime(new Date(2026, 11, 29, 22, 16, 5));
  await openColumn(page);
  await create(page);
  await expect(row(page, 2)).toBeVisible();
  await setMain(page, 1);
  await button(row(page, 1), "Viết bản này").click();
  await expect(row(page, 1)).toContainText("Đang viết");
  await page.clock.setFixedTime(new Date(2026, 11, 29, 22, 16, 40));
  await type(page, " Hai.");
  await create(page);
  await expect(row(page, 3)).toBeVisible();
  await page.clock.setFixedTime(new Date(2026, 11, 30, 9, 0, 0));
}

for (const width of [1600, 1900, 2560]) {
  test(`at ${width}px the side frame header shows the whole name of a mark`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openColumn(page);
    await create(page);
    await type(page, " Hai.");
    await create(page);
    await expect(row(page, 3)).toBeVisible();
    await openMark(page, 1, 0);
    await expect(frames(page)).toHaveCount(2);
    const name = await row(page, 1).locator(".marks button").innerText();
    expect(name).toMatch(/^v1 · \d{2}:\d{2}$/);
    expect(await headerShows(page, name)).toBe(true);
  });

  test(`at ${width}px marks of the same minute stay apart in the side frame header`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openDatedMarks(page);
    await openMark(page, 1, 0);
    await expect(frames(page)).toHaveCount(2);
    expect(await headerShows(page, "v1 · 29/12 22:16:40")).toBe(true);
    await row(page, 1).locator(".marks button").nth(1).click();
    await expect(frames(page).last()).toContainText("v1 · 29/12 22:16:05");
    expect(await headerShows(page, "v1 · 29/12 22:16:05")).toBe(true);
  });
}

test("at 1600px the side frame header shows which version it holds", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1600, height: 900 });
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await button(row(page, 1), "Mở ở khung Phụ").click();
  await expect(frames(page)).toHaveCount(2);
  expect(await headerShows(page, "· v1")).toBe(true);
});

test("at 1600px a long typed version name ends in an ellipsis, its number stays", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1600, height: 900 });
  await openColumn(page);
  await button(column(page), "Tạo phiên bản…").click();
  const dialog = page.getByRole("dialog");
  await dialog
    .getByRole("textbox", { name: /bản sẽ viết/ })
    .fill("Bản gửi biên tập lần hai, sau khi sửa theo góp ý của chị Hà");
  await button(dialog, "Tạo phiên bản").click();
  await type(page, " Hai.");
  await create(page);
  await expect(row(page, 3)).toBeVisible();
  await button(row(page, 2), "Mở ở khung Phụ").click();
  await expect(frames(page)).toHaveCount(2);
  expect(await headerShows(page, "Chương")).toBe(true);
  expect(await headerShows(page, "· v2")).toBe(true);
  expect(await headerShows(page, "· Bản")).toBe(true);
  // Chữ bị cắt phải có «…», không đứt ngang ở mép khung.
  const cut = await frames(page)
    .last()
    .locator("section.frame > header")
    .evaluate((header) => {
      const find = document.createTreeWalker(header, NodeFilter.SHOW_TEXT);
      while (find.nextNode())
        if (find.currentNode.data.includes("chị Hà")) break;
      const box = find.currentNode.parentElement;
      return {
        clipped: box.scrollWidth > box.clientWidth,
        mark: getComputedStyle(box).textOverflow,
        inside:
          box.getBoundingClientRect().right <=
          header.getBoundingClientRect().right,
      };
    });
  expect(cut).toEqual({ clipped: true, mark: "ellipsis", inside: true });
});

test("one version with marks points at them; a row tells when it was last edited", async ({
  page,
}) => {
  await openColumn(page);
  await expect(row(page, 1)).toContainText(/Sửa lần cuối \d{2}:\d{2}/);
  await openFromList(page);
  if ((await column(page).count()) === 0)
    await page.locator('[data-tool-button="versions"]').click();
  await expect(column(page)).toContainText(
    "Mới có một phiên bản. Mở «Các mốc» để đọc lại bản trước.",
  );
  await expect(column(page)).not.toContainText("Chưa có mốc");
  await create(page);
  await expect(row(page, 2)).toBeVisible();
  await expect(row(page, 2)).not.toContainText("Sửa lần cuối");
});

for (const wideFont of [false, true]) {
  test(`three versions fit in a 676px window, with two commands on one line${wideFont ? ", with a wide font" : ""}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 676 });
    await openColumn(page);
    if (wideFont) await useWideFont(page);
    // Cả ba đều đã sửa, nên hàng nào cũng có «Sửa lần cuối».
    for (const no of [2, 3]) {
      await create(page);
      await expect(row(page, no)).toBeVisible();
      await type(page, ` Bản ${no}.`);
      await expect(row(page, no)).toContainText("Sửa lần cuối");
    }
    // Ba hàng cao hơn cột, nên thanh cuộn lấy bớt bề rộng của hàng lệnh.
    await expect.poll(() => columnScrollbar(page)).toBeGreaterThan(0);
    const box = (locator) => locator.boundingBox();
    for (const no of [1, 2, 3]) {
      const open = await box(button(row(page, no), "Mở ở khung Phụ"));
      const compare = await box(button(row(page, no), "So sánh"));
      expect(compare.y).toBe(open.y);
      // Phông trên Windows rộng hơn vài px: còn dư mới không đẩy «So sánh» xuống dòng.
      const line = await box(row(page, no).locator(".actions"));
      const spare = line.x + line.width - (compare.x + compare.width);
      expect(spare).toBeGreaterThanOrEqual(8);
    }
    // Ba phiên bản đều thấy tên, lúc sửa và hai lệnh đọc, không phải cuộn.
    for (const no of [3, 2, 1])
      for (const name of ["Mở ở khung Phụ", "So sánh"])
        await expect(button(row(page, no), name)).toBeInViewport({ ratio: 1 });
  });
}

test("Enter sets the main version; the restore dialog starts at cancel", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await button(row(page, 1), "Đặt làm bản chính…").click();
  const dialog = page.getByRole("dialog");
  await expect(button(dialog, "Đặt làm bản chính")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(toast(page)).toContainText("Bản chính là v1.");
  await openMark(page, 1, 0);
  await button(page, "Khôi phục…").click();
  await expect(button(dialog, "Hủy")).toBeFocused();
});

// ---------- «bản chính» chỉ là phiên bản (phiếu P-F69, phần 2) ----------

const statusItem = (page, id) => page.locator(`[data-status-item="${id}"]`);

test("the status bar tells the main version apart from the main frame", async ({
  page,
}) => {
  await openColumn(page);
  await setMain(page, 1);
  await create(page);
  await expect(statusItem(page, "version")).toHaveText("v2 · bản chính là v1");
  await page.keyboard.press("Control+t");
  await page.keyboard.press("Control+1");
  await expect(statusItem(page, "main_version")).toHaveText(/^Khung Chính ở: /);
  // Thanh hẹp: mục này còn lại sau cùng, kề trước là Số tiếng (phiếu P-F20, `resume-reopen.spec.js`).
  await page.setViewportSize({ width: 660, height: 900 });
  // Phông trên Windows hẹp hơn nên mốc gấp khác nhau: thu dần tới khi mục này gấp.
  await expect
    .poll(async () => {
      const { width } = page.viewportSize();
      if (await statusItem(page, "main_version").isHidden()) return true;
      await page.setViewportSize({ width: width - 40, height: 900 });
      return false;
    })
    .toBe(true);
  await expect(statusItem(page, "version")).toBeVisible();
  await page.setViewportSize({ width: 1900, height: 900 });
  await setMain(page, 2);
  await expect(statusItem(page, "version")).toHaveText("v2 · bản chính");
});

test("the main version can follow the last written one again, and undo pins it back", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await setMain(page, 1);
  await expect(row(page, 2)).toContainText("Đang viết");
  // Tạo v3 mà chưa gõ: bản viết gần nhất vẫn là v2.
  await create(page);
  await expect(row(page, 3)).toContainText("Đang viết");
  await row(page, 1).getByRole("button", { name: "Lệnh của v1" }).click();
  await page
    .getByRole("menuitem", {
      name: "Để bản chính tự theo bản viết gần nhất",
    })
    .click();
  await expect(toast(page)).toContainText(
    "Bản chính là v2. Bạn vẫn đang viết v3.",
  );
  await expect(row(page, 2)).toContainText("Bản chính (tự động)");
  await expect(writing(page)).toHaveText("Một. Hai.");
  await button(toast(page), "Hoàn tác").click();
  await expect(row(page, 1)).toContainText("Bản chính");
  await expect(row(page, 1)).not.toContainText("(tự động)");
});

test("the edit right in another tab does not contradict the main frame on the bar", async ({
  page,
}) => {
  await openTwoChapters(page);
  await button(page, "Sửa ở đây").last().click();
  await expect(writing(page)).toHaveText("Một.");
  await page.keyboard.press("Control+t");
  await page.keyboard.press("Control+1");
  await expect(statusItem(page, "edit_right")).toHaveText(/^✎ Quyền sửa: /);
  await expect(statusItem(page, "main_version")).toHaveText(/^Khung Chính ở: /);
  await expect(page.locator("[data-status-bar]")).not.toContainText("★");
});

// Ca 11 của P-E25: lõi đã khôi phục mà mất phản hồi, lượt đọc danh sách để đối chiếu cũng lỗi.
test("a lost answer to a restore and a retry leave one restored save", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai." });
  await openMark(page, 1, 0);
  const saves = () =>
    page.evaluate((key) => {
      const { docs } = JSON.parse(sessionStorage.getItem(key));
      return Object.values(docs).flatMap(
        ({ versions }) => versions?.list.revisions ?? [],
      ).length;
    }, SAMPLE_KEY);
  const before = await saves();
  await ipcOf(page).fail("verRestore", undefined, "db.busy", { after: true });
  const lists = (await callsOf(page, "verList")).length;
  // Sau lượt ghi: một lượt giữ mốc, một lượt trước khi ghi, rồi lượt đối chiếu.
  await ipcOf(page).fail("verList", lists + 3, "db.busy");
  await restore(page);
  await expect(button(page, "Thử lại")).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(toast(page)).toContainText("Đã khôi phục mốc vào v2.");
  await expect(writing(page)).toHaveText("Một.");
  expect(await saves()).toBe(before + 1);
});

// ---------- P-F46 ----------

test("P-F46 case 12, 12b: after setting v1 as main the page keeps its undo, and v2 can still be restored and copied", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await setMain(page, 1);
  await expect(toast(page)).toContainText("Bạn vẫn đang viết v2.");
  // Hoàn tác của trang còn nguyên vì phiên viết không khép.
  await writing(page).click();
  await page.keyboard.press("Control+z");
  await expect(writing(page)).not.toHaveText("Một. Hai.");
  await page.keyboard.press("Control+Shift+z");
  await expect(writing(page)).toHaveText("Một. Hai.");
  await create(page);
  await expect(row(page, 3)).toContainText("Đang viết");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã bỏ v3. Bạn đang viết v2.");
  await expect(row(page, 3)).toHaveCount(0);
  await expect(row(page, 1)).toContainText("Bản chính");
  await type(page, " Ba.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai. Ba." });
});

test("P-F46 case 13: writing v1 moves only the writing place", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await setMain(page, 2);
  await expect(button(row(page, 2), "Viết bản này")).toHaveCount(0);
  await button(row(page, 1), "Viết bản này").click();
  await expect(toast(page)).toContainText(
    "Bạn đang viết v1. Bản chính vẫn là v2.",
  );
  await expect(row(page, 2)).toContainText("Bản chính");
  await type(page, " Ba.");
  await expectStored(page, { v1: "Một. Ba.", v2: "Một. Hai." });
});

test("P-F46 case 11: the dialog says which version is kept and names both", async ({
  page,
}) => {
  await openColumn(page);
  await expect(column(page)).toContainText(
    "Tạo phiên bản mới để giữ nguyên bản này rồi viết tiếp ở bản chép.",
  );
  await button(column(page), "Tạo phiên bản…").click();
  const box = page.getByRole("dialog", { name: "Tạo phiên bản" });
  await expect(box).toContainText(
    "v1 giữ nguyên như bây giờ. Bạn viết tiếp ở v2.",
  );
  await box.getByLabel("Tên cho v1 (bản giữ lại)").fill("Bản gửi chị Lam");
  await button(box, "Tạo phiên bản").click();
  await expect(row(page, 1).locator("b")).toHaveText("v1 · Bản gửi chị Lam");
  await expect(row(page, 2).locator("b")).toHaveText("v2");
  // Hoàn tác trả cả tên cũ của v1.
  await button(toast(page), "Hoàn tác").click();
  await expect(row(page, 2)).toHaveCount(0);
  await expect(row(page, 1).locator("b")).toHaveText("v1");
});

test("P-F46 case 11: the dialog starts in the first name and leaves the cursor where the author moves it", async ({
  page,
}) => {
  await openColumn(page);
  // Mở hộp, sang ô thứ hai ngay, rồi chờ qua vài khung hình.
  const focused = await button(column(page), "Tạo phiên bản…").evaluate(
    async (open) => {
      const field = () => {
        const { activeElement } = document;
        return activeElement?.labels?.[0]?.textContent.trim();
      };
      open.click();
      await Promise.resolve();
      const first = field();
      document.querySelectorAll("dialog[open] input")[1].focus();
      for (let left = 5; left > 0; left -= 1)
        await new Promise(requestAnimationFrame);
      return [first, field()];
    },
  );
  expect(focused).toEqual([
    "Tên cho v2 (bản sẽ viết)",
    "Tên cho v1 (bản giữ lại)",
  ]);
});

test("P-F46 case 11: undoing takes back a kept name that was only saved on retry", async ({
  page,
}) => {
  await openColumn(page);
  await button(column(page), "Tạo phiên bản…").click();
  const box = page.getByRole("dialog", { name: "Tạo phiên bản" });
  await box.getByLabel("Tên cho v1 (bản giữ lại)").fill("Bản gửi chị Lam");
  await ipcOf(page).fail("verRename", 1, "db.busy");
  await button(box, "Tạo phiên bản").click();
  await expect(row(page, 2)).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(row(page, 1).locator("b")).toHaveText("v1 · Bản gửi chị Lam");
  await button(toast(page), "Hoàn tác").click();
  await expect(row(page, 2)).toHaveCount(0);
  await expect(row(page, 1).locator("b")).toHaveText("v1");
});

test("P-F46 case 9: F2 and the menu rename a version in its row, typing ends the undo of creating", async ({
  page,
}) => {
  await openColumn(page);
  await row(page, 1).focus();
  await page.keyboard.press("F2");
  await expect(page.getByLabel("Tên của v1")).toBeFocused();
  await page.keyboard.type("Nháp đầu");
  await page.keyboard.press("Enter");
  await expect(row(page, 1).locator("b")).toHaveText("v1 · Nháp đầu");
  await expect(row(page, 1)).toBeFocused();
  await row(page, 1).getByRole("button", { name: "Lệnh của v1" }).click();
  await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
  await expect(page.getByLabel("Tên của v1")).toBeFocused();
  await page.keyboard.type("Khác");
  await page.keyboard.press("Escape");
  await expect(row(page, 1).locator("b")).toHaveText("v1 · Nháp đầu");
  await create(page);
  await expect(button(toast(page), "Hoàn tác")).toBeVisible();
  await type(page, " Hai.");
  await expect(button(toast(page), "Hoàn tác")).toHaveCount(0);
  await expect(row(page, 2)).toBeVisible();
});

test("P-F46 case 4, 5: an old version compares with the written one and starts a new version", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await expect(row(page, 2)).toContainText("Bản chính (tự động)");
  await button(row(page, 1), "Mở ở khung Phụ").click();
  await expect(revision(page)).toHaveText(/Một\./);
  await button(page, "Viết bản mới…").click();
  const box = page.getByRole("dialog", { name: "Tạo phiên bản" });
  await expect(box).toContainText("Nguồn: v1.");
  await button(box, "Tạo phiên bản").click();
  await expect(row(page, 3)).toContainText("Đang viết");
  await expect(writing(page)).toHaveText("Một.");
  // Bản chính không bị ghim.
  await expect(row(page, 2)).toContainText("Bản chính (tự động)");
  await type(page, " Ba.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai.", v3: "Một. Ba." });
  await button(page, "So với bản đang viết").click();
  const compared = page.getByRole("region", { name: "So sánh", exact: true });
  await expect(compared).toContainText("v1 ↔ v3");
});

const paper = (page) => page.locator(".ProseMirror").first();

test("P-F46 case 12c: the main version opened while v2 is written takes no text until chosen, and leads back to the caret of v2", async ({
  page,
}) => {
  await openPinned(page);
  await openFromList(page);
  await expect(notice(page)).toContainText(
    "Bạn đang viết v2. Khung này đang mở v1.",
  );
  await expect(paper(page)).toHaveAttribute("contenteditable", "false");
  await expect(page.getByText("Tài liệu này đang mở chỉ để đọc")).toHaveCount(
    0,
  );
  await expect(page.locator("[data-frame-body] [role=alert]")).toHaveCount(0);
  await paper(page).click();
  await page.keyboard.type("tieengs");
  const client = await page.context().newCDPSession(page);
  await client.send("Input.imeSetComposition", {
    text: "tiếng",
    selectionStart: 5,
    selectionEnd: 5,
  });
  await client.send("Input.insertText", { text: "tiếng" });
  await page.evaluate(() => {
    const clipboardData = new DataTransfer();
    clipboardData.setData("text/plain", "dán");
    document.querySelector(".ProseMirror").dispatchEvent(
      new ClipboardEvent("paste", {
        clipboardData,
        bubbles: true,
        cancelable: true,
      }),
    );
  });
  await expect(paper(page)).toHaveText("Một.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai." });

  await button(notice(page), "Mở v2").click();
  await expect(writing(page)).toHaveText("Một. Hai.");
  await expect(writing(page)).toBeFocused();
  // Con trỏ ở cuối chữ vừa viết, không phải chỗ vừa bấm trong v1.
  await page.keyboard.type(" Ba.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai. Ba." });
});

test("P-F46 case 12c: nothing chosen leaves Continue at v2, choosing v1 makes it the written version", async ({
  page,
}) => {
  await openPinned(page);
  await reopenApp(page);
  await expect(writing(page)).toHaveText("Một. Hai.");
  await openFromList(page);
  await button(notice(page), "Viết bản này").click();
  await expect(notice(page)).toHaveCount(0);
  await expect(writing(page)).toHaveText("Một.");
  await type(page, " Bốn.");
  await expectStored(page, { v1: "Một. Bốn.", v2: "Một. Hai." });
  await reopenApp(page);
  await expect(writing(page)).toHaveText("Một. Bốn.");
});

// P-E87 gộp sau: Tập trung cất dải báo, khung vẫn chỉ đọc; ra thì dải báo và hai lối đi còn nguyên.
test("P-F46 case 12c: focus mode keeps the main version read-only and gives the choice back on leaving", async ({
  page,
}) => {
  await openPinned(page);
  await openFromList(page);
  await expect(notice(page)).toBeVisible();
  await page.keyboard.press("F11");
  await expect(notice(page)).toBeHidden();
  await paper(page).click();
  await page.keyboard.type("Lạc.");
  await expect(paper(page)).toHaveText("Một.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai." });

  await page.keyboard.press("F11");
  await button(notice(page), "Mở v2").click();
  await expect(writing(page)).toHaveText("Một. Hai.");
  await expect(writing(page)).toBeFocused();
});

test("P-F46 case 12c: the main version that is also written opens ready to type", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await openFromList(page);
  await expect(writing(page)).toHaveText("Một. Hai.");
  await expect(notice(page)).toHaveCount(0);
});

test("P-F46 case 8: one changed word in a long paragraph is marked on both sides", async ({
  page,
}) => {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.insertText(`${"gió ".repeat(149)}bắc`);
  await page.locator('[data-tool-button="versions"]').click();
  await create(page);
  await expect(row(page, 2)).toContainText("Đang viết");
  await writing(page).click();
  await page.keyboard.press("Control+End");
  for (let at = 0; at < 3; at += 1) await page.keyboard.press("Backspace");
  await page.keyboard.type("nam");
  await button(row(page, 1), "So sánh").click();
  await expect(page.locator("output")).toHaveText("1 / 1");
  // Trình đọc màn hình đọc cả nhãn ẩn trước chữ khác.
  await expect(revision(page).locator("del")).toHaveText(/^\s*chữ bớt:\s*bắc$/);
  await expect(revision(page).locator("ins")).toHaveText(
    /^\s*chữ thêm:\s*nam$/,
  );
});

test("P-F46 case 10: in a read-only vault an old version is read and compared, its writing command says why it is off", async ({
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
  await button(row(page, 1), "Mở ở khung Phụ").click();
  await expect(revision(page)).toHaveText(/Một\./);
  await expect(button(page, "Viết bản mới…")).toBeDisabled();
  // Lý do chỉ ở chú giải, không thêm dòng vào khung (P-C50, hàng 22).
  const reason = page.getByText(
    "Chưa tạo được phiên bản: kho hoặc bài đang chỉ đọc.",
  );
  await expect(reason).toHaveCount(0);
  await button(page, "Viết bản mới…").hover({ force: true });
  await expect(reason).toBeVisible();
  await expect(button(row(page, 1), "Viết bản này")).toBeDisabled();
  await button(page, "So với bản đang viết").click();
  await expect(page.locator("output")).toHaveText("1 / 1");
});

test("HD-411: the status bar follows the automatic main version after typing in v2", async ({
  page,
}) => {
  await openColumn(page);
  await create(page);
  await expect(statusItem(page, "version")).toHaveText("v2 · bản chính là v1");
  await type(page, " Hai.");
  await expectStored(page, { v1: "Một.", v2: "Một. Hai." });
  await expect(statusItem(page, "version")).toHaveText("v2 · bản chính");
});

test("HD-412, HD-413: at 1440px an old version keeps its text width and one scroll bar, alone or compared", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openColumn(page);
  await page.keyboard.insertText(" gió".repeat(900));
  await create(page);
  await type(page, " Hai.");
  await button(row(page, 1), "Mở ở khung Phụ").click();
  await expect(revision(page)).toHaveCount(1);
  const measure = () =>
    page.evaluate(() => {
      const pane = [...document.querySelectorAll("[data-pane-text]")].findLast(
        (item) => item.checkVisibility({ visibilityProperty: true }),
      );
      const body = pane.closest("[data-frame-body]");
      const text = pane.querySelector("p").getBoundingClientRect().width;
      return {
        text,
        outer: body.scrollHeight - body.clientHeight,
        inner: pane.scrollHeight - pane.clientHeight,
      };
    });
  const alone = await measure();
  expect.soft(alone.text).toBeGreaterThanOrEqual(265);
  expect(alone.outer).toBe(0);
  expect(alone.inner).toBeGreaterThan(0);
  await button(page, "So với bản đang viết").click();
  await expect(button(page, "Đóng so sánh")).toBeVisible();
  await expect(revision(page).filter({ visible: true })).toHaveCount(2);
  const compared = await measure();
  expect(compared.outer).toBe(0);
  expect(compared.inner).toBeGreaterThan(0);
});

test("HD-414: the tab of an old version keeps its version number when the name is cut", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1240, height: 900 });
  await openColumn(page);
  await create(page);
  await button(row(page, 1), "Mở ở khung Phụ").click();
  await expect(revision(page)).toHaveCount(1);
  const tab = page.locator(
    '[data-tab-strip] [role="tab"][aria-selected="true"]',
  );
  await expect(tab.locator(".tail")).toHaveText("· v1");
});

// Phiếu P-E95: chữ của v1 qua các lúc trong một ngày; mỗi lúc chờ lưu xong rồi mới sang lúc kế.
async function writeAt(page, date, text) {
  await page.clock.setFixedTime(date);
  await writing(page).click();
  await page.keyboard.press("Control+a");
  await page.keyboard.type(text);
  // Trước lần lưu đầu, Doc mẫu chưa có sổ phiên bản để đọc.
  await expect(async () =>
    expect(await stored(page)).toEqual({ v1: text }),
  ).toPass();
}
const dayMarks = (page) => row(page, 1).locator("[data-day-marks]");
const dayRows = (page, group) =>
  dayMarks(page).locator(`li[data-command^="${group}-"]`);
async function openDayMarks(page) {
  await row(page, 1)
    .getByRole("button", { name: /Các mốc/ })
    .click();
  await button(dayMarks(page), "24 giờ qua").click();
}

test("P-E95 case 1, 11: a scene deleted by mistake is found by its time and word count, then restored", async ({
  page,
}) => {
  const at = (hour, minute, second = 0) =>
    new Date(2026, 11, 29, hour, minute, second);
  await page.clock.setFixedTime(at(20, 0));
  await openColumn(page);
  await writeAt(page, at(20, 29), "Cảnh chia tay còn đủ.");
  await writeAt(page, at(20, 30, 10), "Còn.");
  await writeAt(page, at(20, 30, 20), "Còn lại.");
  await page.clock.setFixedTime(at(21, 0));

  await openDayMarks(page);
  await expect(dayRows(page, "save")).toHaveCount(0);
  await expect(dayRows(page, "day").first()).toHaveText(
    /^\s*v1 · 20:29\s*\+3 tiếng\s*$/,
  );
  await button(dayMarks(page), "Mở mốc v1 · 20:29").click();
  await expect(revision(page)).toHaveText("Cảnh chia tay còn đủ.");

  // Lần tự lưu ngay trước đó nằm ở «Vài phút gần nhất», kèm giây.
  await dayMarks(page)
    .getByRole("button", { name: /^Vài phút gần nhất \(\d+\)$/ })
    .click();
  await expect(dayRows(page, "save").first()).toHaveText(
    /^\s*v1 · 20:30:10\s*−1 tiếng\s*$/,
  );

  await restore(page);
  await expectStored(page, { v1: "Cảnh chia tay còn đủ." });
  // Bản ngay trước lúc khôi phục còn nguyên (Bất biến 4).
  await expect(button(dayMarks(page), "Mở mốc v1 · 20:30")).toBeVisible();
});

test("P-E95 case 8: after midnight the points of the evening say yesterday", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date(2026, 11, 29, 23, 40));
  await openColumn(page);
  await writeAt(page, new Date(2026, 11, 29, 23, 49), "Còn đủ cảnh.");
  await writeAt(page, new Date(2026, 11, 29, 23, 50), "Mất.");
  await writeAt(page, new Date(2026, 11, 30, 0, 20), "Mất rồi.");
  await openDayMarks(page);
  await expect(dayRows(page, "day").nth(0)).toContainText("v1 · 23:50 hôm qua");
  await expect(dayRows(page, "day").nth(1)).toContainText("v1 · 23:49 hôm qua");
  await button(dayMarks(page), "Mở mốc v1 · 23:49 hôm qua").click();
  await expect(revision(page)).toHaveText("Còn đủ cảnh.");
});

test("P-E95 case 7: words are read only while the group is open, and a pruned point reads the list again", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date(2026, 11, 29, 20, 0));
  await openColumn(page);
  await writeAt(page, new Date(2026, 11, 29, 20, 15), "Hai ba.");
  await writeAt(page, new Date(2026, 11, 29, 20, 35), "Bốn.");
  await row(page, 1)
    .getByRole("button", { name: /Các mốc/ })
    .click();
  await expect(button(dayMarks(page), "24 giờ qua")).toBeVisible();
  expect(await callsOf(page, "verRevisionGet")).toHaveLength(0);

  const lists = (await callsOf(page, "verList")).length;
  await ipcOf(page).fail("verRevisionGet", undefined, "notfound.object");
  await button(dayMarks(page), "24 giờ qua").click();
  await expect
    .poll(async () => (await callsOf(page, "verList")).length)
    .toBeGreaterThan(lists);
});

test("P-E95: one failed read of the current text does not hide every word gap", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date(2026, 11, 29, 20, 0));
  await openColumn(page);
  await writeAt(page, new Date(2026, 11, 29, 20, 15), "Hai ba.");
  await writeAt(page, new Date(2026, 11, 29, 20, 35), "Bốn.");
  // Bản đang viết luôn được đọc trước.
  await ipcOf(page).fail("verRevisionGet", 1, "db.busy");
  await openDayMarks(page);
  await expect(dayRows(page, "day").first()).toHaveText(
    /^\s*v1 · 20:15\s*\+1 tiếng\s*$/,
  );
});

test("P-E95: a working text that keeps failing is read twice, then left alone", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date(2026, 11, 29, 20, 0));
  await openColumn(page);
  await writeAt(page, new Date(2026, 11, 29, 20, 15), "Hai ba.");
  await writeAt(page, new Date(2026, 11, 29, 20, 35), "Bốn.");
  for (const call of [1, 2])
    await ipcOf(page).fail("verRevisionGet", call, "db.busy");
  await openDayMarks(page);
  const working = async () => {
    const calls = await callsOf(page, "verRevisionGet");
    const first = calls[0]?.req.revision_id;
    return calls.filter(({ req }) => req.revision_id === first).length;
  };
  // Đọc hỏng cả hai lần thì sang mốc kế, không quay lại.
  await expect
    .poll(async () => {
      const calls = await callsOf(page, "verRevisionGet");
      return new Set(calls.map(({ req }) => req.revision_id)).size;
    })
    .toBeGreaterThan(1);
  expect(await working()).toBe(2);
  await expect(dayRows(page, "day").first()).toHaveText(/^\s*v1 · 20:15\s*$/);
});

test("P-E95: opening a point pruned a moment ago says so and reads the list again", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date(2026, 11, 29, 20, 0));
  await openColumn(page);
  await writeAt(page, new Date(2026, 11, 29, 20, 15), "Hai ba.");
  await writeAt(page, new Date(2026, 11, 29, 20, 35), "Bốn.");
  await openDayMarks(page);
  await expect(dayRows(page, "day").first()).toContainText("+1 tiếng");
  const lists = (await callsOf(page, "verList")).length;
  await ipcOf(page).fail("verRevisionGet", undefined, "notfound.object");
  await button(dayMarks(page), "Mở mốc v1 · 20:15").click();
  await expect(page.getByText("Không còn mốc này.").first()).toBeVisible();
  await expect
    .poll(async () => (await callsOf(page, "verList")).length)
    .toBeGreaterThan(lists);
});

const boxOf = (locator) => locator.boundingBox();

for (const wideFont of [false, true]) {
  test(`P-C50 row 20, 21: the name field takes a whole line, and the menu stays at the corner of a named row${wideFont ? ", with a wide font" : ""}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await openColumn(page);
    await (wideFont ? useWideFont : useOrdinaryFont)(page);
    await create(page);
    await type(page, " Hai.");
    const second = row(page, 2);
    await expect(second).toContainText("Bản chính");
    await expect(second).toContainText("Đang viết");
    // Đang đổi tên thì hàng không còn chữ «v2», nên tìm hàng bằng mã.
    const id = await second.getAttribute("data-version");
    const renamed = column(page).locator(`[data-version="${id}"]`);
    await second.focus();
    await page.keyboard.press("F2");
    const field = page.getByLabel("Tên của v2");
    await expect(field).toBeFocused();
    const menu = renamed.getByRole("button", { name: "Lệnh của v2" });
    const head = await boxOf(renamed.locator(".head"));
    const typed = await boxOf(field);
    expect(typed.width).toBeCloseTo(head.width, 0);
    for (const below of [renamed.locator(".tag").first(), menu])
      expect((await boxOf(below)).y).toBeGreaterThanOrEqual(
        typed.y + typed.height - 1,
      );
    await page.keyboard.type("Viết lại cảnh cầu");
    const fits = await field.evaluate(
      (input) => input.scrollWidth <= input.clientWidth,
    );
    expect(fits).toBe(true);
    await page.keyboard.press("Enter");

    const name = renamed.locator("b");
    await expect(name).toHaveText("v2 · Viết lại cảnh cầu");
    // Đọc và Tab gặp tên trước nút ⋯.
    await expect(renamed).toHaveText(/^\s*v2 · Viết lại cảnh cầu/);
    const [named, corner, whole] = await Promise.all(
      [name, menu, renamed.locator(".head")].map(boxOf),
    );
    expect(corner.y).toBeLessThan(named.y + named.height / 2);
    expect(corner.x + corner.width).toBeCloseTo(whole.x + whole.width, 0);
    const tags = await renamed.locator(".tag").all();
    const [main, working] = await Promise.all(tags.map(boxOf));
    // Một dòng tên, một dòng có cả hai nhãn, không còn dòng nào khác. Phông rộng thì hai nhãn không đủ chỗ chung dòng:
    // nhãn sau xuống dòng, mỗi nhãn vẫn nguyên một dòng và nằm trong hàng.
    if (!wideFont) expect(working.y).toBe(main.y);
    expect(main.y).toBeGreaterThan(named.y);
    expect(working.height).toBe(main.height);
    for (const tag of [main, working])
      expect(tag.x + tag.width).toBeLessThanOrEqual(whole.x + whole.width);
    const last = wideFont ? working : main;
    expect(whole.y + whole.height - last.y - last.height).toBeLessThanOrEqual(
      4,
    );
  });
}

for (const wideFont of [false, true]) {
  test(`P-C50 row 22, 23: at 1440px an old version has one line of commands and the paragraphs of the page beside it${wideFont ? ", with a wide font" : ""}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await openColumn(page);
    await (wideFont ? useWideFont : useOrdinaryFont)(page);
    await writing(page).click();
    await page.keyboard.press("Control+End");
    for (const text of ["Đoạn hai.", "Đoạn ba."]) {
      await page.keyboard.press("Enter");
      await page.keyboard.type(text);
    }
    await create(page);
    await type(page, " Hết.");
    await button(row(page, 1), "Mở ở khung Phụ").click();
    await expect(revision(page)).toHaveCount(1);
    const compare = await boxOf(button(page, "So với bản đang viết"));
    const writeNew = await boxOf(button(page, "Viết bản mới…"));
    // Phông rộng thì lệnh sau được xuống dòng, nhưng nhãn của nút không gãy dòng và không lệnh nào ra ngoài khung.
    if (!wideFont) expect(writeNew.y).toBe(compare.y);
    expect(writeNew.height).toBe(compare.height);
    const pane = await boxOf(revision(page));
    for (const command of [compare, writeNew])
      expect(command.x + command.width).toBeLessThanOrEqual(
        pane.x + pane.width,
      );

    const layout = (root) =>
      root.evaluate((element) => {
        const blocks = [...element.querySelectorAll("p")].slice(0, 3);
        const [first, second] = blocks.map((item) =>
          item.getBoundingClientRect(),
        );
        return {
          indent: getComputedStyle(blocks[0]).textIndent,
          gap: Math.round(second.top - first.bottom),
        };
      });
    const old = await layout(revision(page));
    expect(old).toEqual(await layout(writing(page)));
    expect(parseFloat(old.indent)).toBeGreaterThan(20);

    // So sánh giữ như cũ: không thụt, có chỗ cho nhãn.
    await button(page, "So với bản đang viết").click();
    await expect(revision(page).filter({ visible: true })).toHaveCount(2);
    const compared = await layout(
      revision(page).filter({ visible: true }).first(),
    );
    expect(compared.indent).toBe("0px");
    expect(compared.gap).toBeGreaterThan(old.gap);
  });
}

test("P-C50 row 24: in high contrast the changed words keep a mark of their own", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  await openColumn(page);
  await create(page);
  await type(page, " Hai.");
  await button(row(page, 1), "So sánh").click();
  await expect(page.locator("output")).toHaveText("1 / 1");
  const word = revision(page).locator("ins").first();
  const outline = await word.evaluate((element) => {
    const { outlineStyle, outlineWidth } = getComputedStyle(element);
    return { outlineStyle, width: parseFloat(outlineWidth) };
  });
  expect(outline).toEqual({ outlineStyle: "solid", width: 1 });
});

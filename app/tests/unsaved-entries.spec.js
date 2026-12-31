// Các hộp nhập không tự lưu được hỏi trước khi đóng cửa sổ, đổi màn, đổi kho (phiếu P-F25, Bảng ca).
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const DROP = "Bỏ phần chưa lưu";
const button = (root, name) => root.getByRole("button", { name, exact: true });
const box = (page, name) => page.getByRole("dialog", { name, exact: true });
const leaving = (page) => box(page, "Rời màn khi chưa lưu?");
const switching = (page) => box(page, "Đổi kho khi chưa lưu?");
const closing = (page) => box(page, "Đóng khi chưa lưu?");
const questions = (page) =>
  page.getByRole("dialog", { name: /khi chưa lưu\?$/ });
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const fault = (page, ...items) =>
  page.evaluate((all) => window.lilikanSample.faults.push(...all), items);
const hash = (page) => page.evaluate(() => location.hash);
const go = (page, address) =>
  page.evaluate((next) => {
    location.hash = next;
  }, address);
// Alt+← là phím của trình duyệt: Playwright gửi phím thẳng vào trang nên không lùi. Lệnh lùi thì đi cùng một đường.
const back = (page) => page.evaluate(() => history.back());
// Yêu cầu đóng như Alt+F4, không chờ kết quả.
const close = (page) =>
  page.evaluate(() => {
    const results = (window.closeResults ??= []);
    const at = results.push("waiting") - 1;
    void window.lilikanSample.requestClose().then((ok) => (results[at] = ok));
  });
const closes = (page) => page.evaluate(() => window.closeResults);

async function menu(page, label, item) {
  await button(page, label).click();
  await page.getByRole("menuitem", { name: item }).click();
}
async function addIdea(page) {
  await button(page, "Ghi ý").first().click();
  const capture = box(page, "Ghi ý");
  await capture.getByLabel("Nội dung").fill("Hạnh giấu lá thư");
  await button(capture, "Ghi ý").click();
  await expect(
    page.locator("[data-idea-detail]").getByLabel("Nội dung"),
  ).toBeEditable();
}
// Soạn thảo của một Chương mới; trả địa chỉ để đến lại sau khi qua màn khác.
async function openStudio(page) {
  await go(page, "#/library");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(page.locator(".ProseMirror").first()).toBeFocused();
  await page.keyboard.type("Đò đêm.");
}
const textbox = (page, name) =>
  page.getByRole("dialog").getByRole("textbox", { name, exact: true });

// Mỗi chỗ: mở màn, mở hộp rồi trả ô để gõ.
const PLACES = {
  "tên tag từ trang Ý tưởng": async (page) => {
    await go(page, "#/p/ideas");
    await addIdea(page);
    await menu(page, "Thêm tag…", "Tạo tag mới…");
    return page.getByRole("dialog").getByRole("textbox");
  },
  "tên tag từ Quản lý thẻ": async (page) => {
    await go(page, "#/p/ideas");
    await menu(page, "Thêm lệnh của Ý tưởng", "Quản lý tag…");
    await button(page.getByRole("dialog"), "Thêm tag…").click();
    return page.getByRole("dialog").getByRole("textbox").last();
  },
  "hộp Cảnh": async (page) => {
    await go(page, `#/p/timeline?story=${STORY}`);
    await button(page.locator("[data-timeline-main]"), "Cảnh dự kiến").click();
    return textbox(page, "Tên");
  },
  "hộp Arc": async (page) => {
    await go(page, `#/p/timeline?story=${STORY}`);
    await menu(page, "Thêm lệnh của Timeline", "Arc…");
    await button(page.locator("[data-add-arc]"), "Arc").click();
    return textbox(page, "Tên Arc");
  },
  "mục tiêu viết": async (page) => {
    await go(page, `#/p/journey?story=${STORY}`);
    await button(page, "Mục tiêu viết…").click();
    return page.getByLabel("Số tiếng mỗi ngày");
  },
  "cột mốc mới": async (page) => {
    await go(page, `#/p/journey?story=${STORY}`);
    await page.getByRole("tab", { name: "Cột mốc" }).click();
    await button(page, "Tạo cột mốc…").click();
    return page.getByLabel("Tên cột mốc");
  },
  "tên cột mốc": async (page) => {
    await go(page, `#/p/journey?story=${STORY}`);
    await page.getByRole("tab", { name: "Cột mốc" }).click();
    await button(page, "Tạo cột mốc…").click();
    await page.getByLabel("Tên cột mốc").fill("Xong Quyển 1");
    await button(page, "Lưu cột mốc").click();
    await menu(page, "Lệnh cho cột mốc Xong Quyển 1", "Đổi tên…");
    return page.getByRole("dialog").getByRole("textbox");
  },
  "tên phiên bản": async (page) => {
    await openStudio(page);
    await page.locator('[data-tool-button="versions"]').click();
    await button(page.locator("[data-tool-body]"), "Tạo phiên bản…").click();
    return page.getByRole("dialog").getByRole("textbox");
  },
  "thuật ngữ bản dịch": async (page) => {
    await go(page, `#/p/translation-terms?story=${STORY}`);
    await button(page, "Thêm thuật ngữ…").first().click();
    return page.getByRole("dialog").getByLabel(/^Gốc · /);
  },
  "hộp ghi lần đăng": async (page) => {
    await go(page, `#/story/${STORY}?tab=progress`);
    await button(page, "Thêm nơi đăng").click();
    await page.getByRole("dialog").getByRole("textbox").fill("Blog");
    await button(page.getByRole("dialog"), "Thêm").click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await button(page, "Ghi lần đăng…").click();
    return page.getByRole("dialog").getByLabel("Liên kết");
  },
  "hộp thêm nơi đăng": async (page) => {
    await go(page, `#/story/${STORY}?tab=progress`);
    await button(page, "Thêm nơi đăng").click();
    return page.getByRole("dialog").getByRole("textbox");
  },
};

test.describe.configure({ mode: "parallel" });
test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
  await page.goto("/?terms=design#/settings");
  await expect(
    page.getByRole("heading", { name: "Cài đặt", level: 1 }),
  ).toBeVisible();
});

for (const [name, open] of Object.entries(PLACES)) {
  test(`case 1, 1b, 2: ${name}`, async ({ page }) => {
    const field = await open(page);
    const here = await hash(page);
    const typed = name === "mục tiêu viết" ? "1234" : "Con nước lớn";
    await field.fill(typed);
    await expect(field).toBeFocused();

    // Lùi trước: ở lại sau khi đổi màn thì mục lịch sử liền trước cũng là màn này.
    await back(page);
    await expect(leaving(page)).toBeVisible();
    await page.keyboard.press("Enter");
    await expect(questions(page)).toHaveCount(0);
    await expect(field).toBeFocused();
    await expect(field).toHaveValue(typed);
    expect(await hash(page)).toBe(here);

    // Đổi màn.
    await go(page, "#/search");
    await expect(leaving(page)).toBeVisible();
    await expect(questions(page)).toHaveCount(1);
    await expect(leaving(page).locator("footer button")).toHaveText([
      DROP,
      "Ở lại",
    ]);
    await button(leaving(page), "Ở lại").click();
    await expect(questions(page)).toHaveCount(0);
    await expect(field).toBeFocused();
    await expect(field).toHaveValue(typed);
    expect(await hash(page)).toBe(here);

    // Đóng cửa sổ: hỏi ngay lần đầu, bằng câu cũ.
    await close(page);
    await expect(closing(page)).toBeVisible();
    await expect(questions(page)).toHaveCount(1);
    await button(closing(page), "Ở lại").click();
    await expect(field).toBeFocused();
    await expect(field).toHaveValue(typed);
    expect(await closes(page)).toEqual([false]);

    await go(page, "#/search");
    await button(leaving(page), DROP).click();
    await expect(
      page.getByRole("heading", { name: "Tìm kiếm", level: 1 }),
    ).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    expect(await hash(page)).toBe("#/search");
    await close(page);
    await expect.poll(() => closes(page)).toEqual([false, true]);
  });

  test(`case 2: ${name}, nothing typed`, async ({ page }) => {
    const field = await open(page);
    await expect(field).toBeVisible();
    await go(page, "#/search");
    await expect(
      page.getByRole("heading", { name: "Tìm kiếm", level: 1 }),
    ).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });
}

const pending = (page) =>
  page.evaluate(async () =>
    (await import("/src/lib/workspace/pending-saves.ts")).hasPendingSaves(),
  );
const title = (page) => page.getByRole("textbox", { name: /^Đổi tên / });
const search = (page) =>
  page.getByRole("heading", { name: "Tìm kiếm", level: 1 });
const busy = (command, times) =>
  Array.from({ length: times }, () => ({ command, code: "db.busy" }));

// Tên đang sửa: trang Truyện, và Soạn thảo.
const TITLES = {
  "trang Truyện": {
    command: "libStoryUpdate",
    open: async (page) => {
      await go(page, `#/story/${STORY}`);
      await page
        .getByRole("heading", { level: 1 })
        .getByRole("button")
        .first()
        .click();
    },
  },
  "Soạn thảo": {
    command: "libChapterUpdate",
    open: async (page) => {
      await openStudio(page);
      await paperName(page).click();
    },
  },
};

for (const [name, { command, open }] of Object.entries(TITLES)) {
  test(`case 3: a name being edited is saved on the way out, ${name}`, async ({
    page,
  }) => {
    await open(page);
    await title(page).fill("Bến sông");
    await go(page, "#/search");
    await expect(search(page)).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    expect((await calls(page, command)).map((req) => req.title)).toEqual([
      "Bến sông",
    ]);
  });

  test(`case 3: a name that cannot be saved is asked about, ${name}`, async ({
    page,
  }) => {
    await open(page);
    await title(page).fill("Bến sông");
    const here = await hash(page);
    await fault(page, ...busy(command, 50));
    await go(page, "#/search");
    await expect(leaving(page)).toBeVisible();
    await button(leaving(page), "Ở lại").click();
    await expect(title(page)).toBeFocused();
    await expect(title(page)).toHaveValue("Bến sông");
    expect(await hash(page)).toBe(here);

    await close(page);
    await expect(closing(page)).toBeVisible();
    await button(closing(page), "Ở lại").click();
    await expect(title(page)).toBeFocused();

    await go(page, "#/search");
    await expect(leaving(page)).toBeVisible();
    // Bỏ rồi thì không gửi lại tên lúc màn cũ gỡ.
    const before = (await calls(page, command)).length;
    await button(leaving(page), DROP).click();
    await expect(search(page)).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    expect(await calls(page, command)).toHaveLength(before);
    expect(await pending(page)).toBe(false);
  });
}

test("case 4: two places with unsaved text ask once", async ({ page }) => {
  await openStudio(page);
  await page.locator('[data-tool-button="versions"]').click();
  await fault(page, ...busy("libChapterUpdate", 50));
  await paperName(page).click();
  await title(page).fill("Bến sông");
  await button(page.locator("[data-tool-body]"), "Tạo phiên bản…").click();
  const version = page.getByRole("dialog").getByRole("textbox");
  await version.fill("Bản đầu");
  await go(page, "#/search");
  await expect(leaving(page)).toBeVisible();
  await expect(questions(page)).toHaveCount(1);
  await button(leaving(page), "Ở lại").click();
  await expect(questions(page)).toHaveCount(0);
  await expect(version).toBeFocused();
  await expect(version).toHaveValue("Bản đầu");
  await expect(page.locator(".ProseMirror").first()).toHaveAttribute(
    "contenteditable",
    "true",
  );
  await go(page, "#/search");
  await button(leaving(page), DROP).click();
  await expect(search(page)).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("case 4: closing the window while leaving is being asked reuses the box", async ({
  page,
}) => {
  const field = await PLACES["hộp Cảnh"](page);
  await field.fill("Trả lại lá thư");
  await go(page, "#/search");
  await expect(leaving(page)).toBeVisible();
  await close(page);
  await expect(closing(page)).toBeVisible();
  await expect(questions(page)).toHaveCount(1);
  await button(closing(page), "Ở lại").click();
  await expect(questions(page)).toHaveCount(0);
  await expect(field).toBeFocused();
  await expect(field).toHaveValue("Trả lại lá thư");
  // Lượt rời màn đã dừng, lượt sau hỏi lại từ đầu.
  await go(page, "#/search");
  await expect(leaving(page)).toBeVisible();
});

test("a save already running is waited for, not asked about", async ({
  page,
}) => {
  const field = await PLACES["hộp Cảnh"](page);
  await field.fill("Trả lại lá thư");
  await ipc(page).hold("tlSceneCreate", 1);
  await button(page.getByRole("dialog"), "Thêm cảnh").click();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await go(page, "#/search");
  await page.evaluate(() => new Promise((done) => setTimeout(done, 100)));
  await expect(questions(page)).toHaveCount(0);
  await expect(field).toHaveValue("Trả lại lá thư");
  await ipc(page).release("tlSceneCreate", 1);
  await expect(search(page)).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

// Mở kho khác ở Cài đặt, như ca 5b của P-F11.
async function switchVault(page) {
  await go(page, "#/settings/data");
  await button(page, "Phục hồi toàn Thư viện…").click();
  const restore = page.getByRole("dialog");
  await button(restore, "Tiếp").click();
  await button(restore, "Phục hồi").click();
  await button(restore, "Mở kho mới").click();
}
const LINE = "Hạnh giấu lá thư";
async function typeIdea(page) {
  await go(page, "#/p/ideas");
  await button(page, "Ghi ý").first().click();
  await box(page, "Ghi ý").getByLabel("Nội dung").fill(LINE);
}
const opened = async (page) => (await calls(page, "vaultOpen")).length;

test("case 4b: text left in the idea box is saved into the open vault first", async ({
  page,
}) => {
  await typeIdea(page);
  await switchVault(page);
  await expect.poll(() => opened(page)).toBe(2);
  await expect(page).toHaveURL(/#\/library$/);
  await expect(questions(page)).toHaveCount(0);
  const order = (await ipc(page).calls())
    .map(({ command }) => command)
    .filter((command) => ["ideaCreate", "vaultOpen"].includes(command));
  expect(order).toEqual(["vaultOpen", "ideaCreate", "vaultOpen"]);
  expect((await calls(page, "ideaCreate"))[0].body).toBe(LINE);
  await close(page);
  await expect.poll(() => closes(page)).toEqual([true]);
});

test("case 4b: an idea that cannot be saved is asked about before the switch", async ({
  page,
}) => {
  await typeIdea(page);
  await fault(page, ...busy("ideaCreate", 2));
  await switchVault(page);
  await expect(switching(page)).toBeVisible();
  await expect(questions(page)).toHaveCount(1);
  await button(switching(page), "Ở lại").click();
  await expect(questions(page)).toHaveCount(0);
  expect(await opened(page)).toBe(1);

  await switchVault(page);
  await button(switching(page), DROP).click();
  await expect.poll(() => opened(page)).toBe(2);
  await expect(page).toHaveURL(/#\/library$/);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  // Chữ đã bỏ không theo sang kho mới, cũng không làm lượt đóng phải hỏi.
  await go(page, "#/p/ideas");
  await button(page, "Ghi ý").first().click();
  await expect(box(page, "Ghi ý").getByLabel("Nội dung")).toHaveValue("");
  await close(page);
  await expect.poll(() => closes(page)).toEqual([true]);
});

test("case 5, 5b: nothing stays registered once the box or the name is closed", async ({
  page,
}) => {
  const field = await PLACES["hộp Cảnh"](page);
  await field.fill("Trả lại lá thư");
  expect(await pending(page)).toBe(true);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(await pending(page)).toBe(false);

  await TITLES["trang Truyện"].open(page);
  await expect(title(page)).toBeFocused();
  expect(await pending(page)).toBe(true);
  await page.keyboard.press("Escape");
  await expect(title(page)).toHaveCount(0);
  expect(await pending(page)).toBe(false);
});

test("case 5: a read-only vault registers nothing", async ({ page }) => {
  await page.goto("/?vault=read-only#/settings");
  await go(page, `#/p/journey?story=${STORY}`);
  await page.getByRole("tab", { name: "Cột mốc" }).click();
  await expect(button(page, "Tạo cột mốc…")).toBeDisabled();
  expect(await pending(page)).toBe(false);
  await go(page, `#/story/${STORY}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  expect(await pending(page)).toBe(false);
});

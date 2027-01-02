// nhóm: workspace, ideas, journey, library, settings, timeline, translation-terms
// Hộp nhập tay và tên sửa tại chỗ qua cổng lưu chung (phiếu P-F25, Bảng ca), trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const WORDS = "Đò ngang";
const KEEP = "Ở lại";
const DROP = "Bỏ phần chưa lưu";
const LEAVE = "Rời màn khi chưa lưu?";
const CLOSE = "Đóng khi chưa lưu?";
const VAULT = "Đổi kho khi chưa lưu?";

const button = (root, name) => root.getByRole("button", { name, exact: true });
const form = (page, name) => page.getByRole("dialog", { name, exact: true });
const question = (page, name) => page.getByRole("dialog", { name });
// Mọi hộp hỏi, dù đang nói về việc gì.
const questions = (page) =>
  page.getByRole("dialog", { name: /khi chưa lưu\?$/ });
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const hash = (page) => page.evaluate(() => location.hash);
const go = (page, to) =>
  page.evaluate((next) => {
    location.hash = next;
  }, to);
const close = (page) =>
  page.evaluate(() => {
    window.closing = window.lilikanSample.requestClose();
  });
const closed = (page) => page.evaluate(() => window.closing);
const library = (page) =>
  page.locator("main").getByRole("heading", { level: 1, name: "Thư viện" });

// Vùng viết nhận focus ở khung hình sau, nên chờ qua vài khung hình rồi mới gõ tiếp.
const settled = (page) =>
  page.evaluate(
    () =>
      new Promise((resolve) => {
        let left = 5;
        const next = () =>
          left-- > 0 ? requestAnimationFrame(next) : resolve(undefined);
        next();
      }),
  );

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
});

// Đi qua Thư viện trước để Lùi có chỗ về.
async function visit(page, to, query = "") {
  await page.goto(`/${query}#/library`);
  await expect(library(page)).toBeVisible();
  await go(page, to);
}
async function openIdea(page) {
  await visit(page, "#/p/ideas");
  await button(page, "Ghi ý").first().click();
  await form(page, "Ghi ý").getByLabel("Nội dung").fill("Lá thư trong mái");
  await button(form(page, "Ghi ý"), "Ghi ý").click();
  await expect(page.locator("[data-idea-detail]")).toBeVisible();
}
async function openTimeline(page) {
  await visit(page, `#/p/timeline?story=${STORY}`, "?chapters=3");
  await expect(page.locator("[data-chapter]")).not.toHaveCount(0);
}
async function openMilestones(page) {
  await visit(page, `#/p/journey?story=${STORY}`);
  await page.getByRole("tab", { name: "Cột mốc" }).click();
  await button(page, "Tạo cột mốc…").click();
}
async function openChapter(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(page.locator(".ProseMirror")).toBeFocused();
  await page.keyboard.type("Một.");
}

// Mỗi chỗ ở «Danh sách chỗ phải nối»: mở ô rồi trả ô chữ của nó.
const PLACES = {
  "a new tag of an idea": async (page) => {
    await openIdea(page);
    await button(page.locator("[data-idea-detail]"), "Thêm tag…").click();
    await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
    return page.getByRole("dialog").getByLabel("Tên tag");
  },
  "a new tag in the tag manager": async (page) => {
    await openIdea(page);
    await button(page, "Thêm lệnh của Ý tưởng").click();
    await page.getByRole("menuitem", { name: "Quản lý tag…" }).click();
    await button(form(page, "Quản lý tag"), "Thêm tag…").click();
    return page.getByRole("dialog").getByLabel("Tên tag");
  },
  "a planned scene": async (page) => {
    await openTimeline(page);
    await button(page.locator("[data-timeline-main]"), "Cảnh dự kiến").click();
    return page
      .getByRole("dialog")
      .getByRole("textbox", { name: "Tên", exact: true });
  },
  "an arc": async (page) => {
    await openTimeline(page);
    await button(page, "Thêm lệnh của Timeline").click();
    await page.getByRole("menuitem", { name: "Arc…" }).click();
    await button(page.locator("[data-add-arc]"), "Arc").click();
    return page.getByRole("dialog").getByRole("textbox", { name: "Tên Arc" });
  },
  "a writing goal": async (page) => {
    await visit(page, `#/p/journey?story=${STORY}`);
    await button(page, "Mục tiêu viết…").click();
    return page.getByLabel("Số tiếng mỗi ngày");
  },
  "a new milestone": async (page) => {
    await openMilestones(page);
    return page.getByLabel("Tên cột mốc");
  },
  "the name of a milestone": async (page) => {
    await openMilestones(page);
    await page.getByLabel("Tên cột mốc").fill("Xong Quyển 1");
    await button(page, "Lưu cột mốc").click();
    await button(page, "Lệnh cho cột mốc Xong Quyển 1").click();
    await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
    return page
      .getByRole("dialog")
      .getByRole("textbox", { name: "Tên", exact: true });
  },
  "a version name": async (page) => {
    await openChapter(page);
    await page.locator('[data-tool-button="versions"]').click();
    await button(page, "Tạo phiên bản…").click();
    return page.getByRole("dialog").getByLabel(/^Tên cho v2/);
  },
  "the name of the kept version": async (page) => {
    await openChapter(page);
    await page.locator('[data-tool-button="versions"]').click();
    await button(page, "Tạo phiên bản…").click();
    return page.getByRole("dialog").getByLabel(/^Tên cho v1/);
  },
  "a translation term": async (page) => {
    await visit(page, `#/p/translation-terms?story=${STORY}`, "?terms=design");
    await button(page, "Thêm thuật ngữ…").first().click();
    return page.getByRole("dialog").getByLabel(/^Gốc · /);
  },
  "a published entry": async (page) => {
    await visit(page, `#/story/${STORY}?tab=progress`);
    await button(page, "Thêm nơi đăng").click();
    await page.getByRole("dialog").getByRole("textbox").fill("Blog");
    await button(page.getByRole("dialog"), "Thêm").click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await button(page, "Ghi lần đăng…").click();
    return page.getByRole("dialog").getByLabel("Liên kết");
  },
  "many published entries": async (page) => {
    await visit(page, `#/story/${STORY}?tab=progress`);
    await button(page, "Thêm nơi đăng").click();
    await page.getByRole("dialog").getByRole("textbox").fill("Blog");
    await button(page.getByRole("dialog"), "Thêm").click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await button(page, "Ghi nhiều Chương đã đăng…").click();
    return page.getByRole("dialog").getByLabel("Ngày đăng");
  },
  "a place to publish": async (page) => {
    await visit(page, `#/story/${STORY}?tab=progress`);
    await button(page, "Thêm nơi đăng").click();
    return page.getByRole("dialog").getByLabel("Tên nơi đăng");
  },
};

for (const [name, open] of Object.entries(PLACES)) {
  test(`P-F25 case 1: words in ${name} are asked about on every way out`, async ({
    page,
  }) => {
    const field = await open(page);
    await field.fill(WORDS);
    const here = await hash(page);
    const stays = async (title) => {
      await expect(question(page, title)).toBeVisible();
      await expect(questions(page)).toHaveCount(1);
      await expect(button(question(page, title), KEEP)).toBeFocused();
      await button(question(page, title), KEEP).click();
      await expect(questions(page)).toHaveCount(0);
      await expect(field).toHaveValue(WORDS);
      await expect(field).toBeFocused();
      expect(await hash(page)).toBe(here);
    };
    // Đóng cửa sổ: hỏi ngay lần đầu.
    await close(page);
    await stays(CLOSE);
    expect(await closed(page)).toBe(false);
    await page.goBack();
    await stays(LEAVE);
    await go(page, "#/library");
    await stays(LEAVE);
    await go(page, "#/library");
    await button(question(page, LEAVE), DROP).click();
    await expect(field).toHaveCount(0);
    await expect(library(page)).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });

  test(`P-F25 case 2: ${name} left as it was does not hold the screen`, async ({
    page,
  }) => {
    const field = await open(page);
    const kept = await field.inputValue();
    await field.fill(WORDS);
    await field.fill(kept);
    await go(page, "#/library");
    await expect(library(page)).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });
}

test("P-F25 case 1: a scene edited beside the text is asked about", async ({
  page,
}) => {
  await openChapter(page);
  await page.locator('[data-tool-button="scene-panel"]').click();
  const panel = page.locator("[data-scene-panel]");
  await button(panel, "Cảnh dự kiến").click();
  await panel.getByRole("textbox").fill("Bến vắng");
  await page.keyboard.press("Enter");
  await panel
    .getByRole("button", { name: /^(Thêm lệnh|Lệnh)/ })
    .last()
    .click();
  await page.getByRole("menuitem", { name: "Sửa cảnh…" }).click();
  const summary = form(page, "Sửa cảnh").getByLabel("Tóm tắt");
  await summary.fill(WORDS);
  await go(page, "#/library");
  await button(question(page, LEAVE), KEEP).click();
  await expect(summary).toHaveValue(WORDS);
  await expect(summary).toBeFocused();
  await go(page, "#/library");
  await button(question(page, LEAVE), DROP).click();
  await expect(library(page)).toBeVisible();
});

test("P-F25 case 1: dropping at the close question lets the window go", async ({
  page,
}) => {
  const field = await PLACES["a new milestone"](page);
  await field.fill(WORDS);
  await close(page);
  await button(question(page, CLOSE), "Đóng và bỏ phần chưa lưu").click();
  await expect(questions(page)).toHaveCount(0);
  await expect
    .poll(() =>
      page.evaluate(() =>
        import("/src/lib/workspace/writing-session.ts").then((m) =>
          m.isWindowClosing(),
        ),
      ),
    )
    .toBe(true);
  expect(await calls(page, "jourMilestoneCreate")).toEqual([]);
});

// Trình duyệt của bộ thử không có phím tắt Alt+←, nên gọi thẳng lượt lùi lịch sử mà phím đó gây ra.
test("P-F25 case 1b: going back in history while a box is open asks like any other way out", async ({
  page,
}) => {
  const field = await PLACES["a planned scene"](page);
  const here = await hash(page);
  await field.fill(WORDS);
  await page.evaluate(() => history.back());
  await button(question(page, LEAVE), KEEP).click();
  await expect(field).toHaveValue(WORDS);
  await expect(field).toBeFocused();
  expect(await hash(page)).toBe(here);
  await go(page, "#/library");
  await button(question(page, LEAVE), DROP).click();
  await expect(library(page)).toBeVisible();
});

test("P-F25 case 1: closing the window takes over an open leave question", async ({
  page,
}) => {
  const field = await PLACES["a new milestone"](page);
  const here = await hash(page);
  await field.fill(WORDS);
  await go(page, "#/library");
  await expect(question(page, LEAVE)).toBeVisible();
  await close(page);
  await expect(question(page, CLOSE)).toBeVisible();
  await expect(questions(page)).toHaveCount(1);
  await button(question(page, CLOSE), KEEP).click();
  await expect(questions(page)).toHaveCount(0);
  await expect(field).toHaveValue(WORDS);
  expect(await hash(page)).toBe(here);
  // Cửa sổ ở lại thì điều hướng mở lại.
  await go(page, "#/library");
  await button(question(page, LEAVE), DROP).click();
  await expect(library(page)).toBeVisible();
});

test("P-F25 case 1: a scene being sent is waited for, and only asked about when it fails", async ({
  page,
}) => {
  const field = await PLACES["a planned scene"](page);
  await ipc(page).hold("tlSceneCreate", 1);
  await field.fill(WORDS);
  await page.keyboard.press("Enter");
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await go(page, "#/library");
  await expect(questions(page)).toHaveCount(0);
  await expect(library(page)).toHaveCount(0);
  await ipc(page).release("tlSceneCreate", 1);
  await expect(library(page)).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(await calls(page, "tlSceneCreate")).toHaveLength(1);
});

const busy = (page, command, ...numbers) =>
  Promise.all(
    numbers.map((number) => ipc(page).fail(command, number, "db.busy")),
  );
const nameField = (page) => page.getByRole("textbox", { name: /^Đổi tên / });

test("P-F25 case 3: a story name being typed is saved on the way out", async ({
  page,
}) => {
  await visit(page, `#/story/${STORY}`);
  await page.getByRole("heading", { level: 1 }).getByRole("button").click();
  await nameField(page).fill(WORDS);
  await ipc(page).hold("libStoryUpdate", 1);
  await go(page, "#/library");
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  // Chưa có kết quả thì chưa rời màn.
  await expect(library(page)).toHaveCount(0);
  await ipc(page).release("libStoryUpdate", 1);
  await expect(library(page)).toBeVisible();
  await expect(questions(page)).toHaveCount(0);
  await expect(
    page.getByRole("link", { name: new RegExp(`^${WORDS}`) }),
  ).toBeVisible();
});

test("P-F25 case 3: a story name that cannot be saved is asked about, and dropping never sends it again", async ({
  page,
}) => {
  await visit(page, `#/story/${STORY}`);
  await page.getByRole("heading", { level: 1 }).getByRole("button").click();
  const field = nameField(page);
  await field.fill(WORDS);
  await busy(page, "libStoryUpdate", 1, 2, 3, 4, 5, 6);
  await go(page, "#/library");
  await button(question(page, LEAVE), KEEP).click();
  await expect(field).toHaveValue(WORDS);
  await expect(field).toBeFocused();
  await go(page, "#/library");
  await expect(question(page, LEAVE)).toBeVisible();
  const sent = (await calls(page, "libStoryUpdate")).length;
  await button(question(page, LEAVE), DROP).click();
  await expect(library(page)).toBeVisible();
  expect(await calls(page, "libStoryUpdate")).toHaveLength(sent);
});

test("P-F25 case 3: staying at the close question goes back to the story name", async ({
  page,
}) => {
  await visit(page, `#/story/${STORY}`);
  await page.getByRole("heading", { level: 1 }).getByRole("button").click();
  const field = nameField(page);
  await field.fill(WORDS);
  await busy(page, "libStoryUpdate", 1, 2, 3, 4, 5, 6);
  await close(page);
  await button(question(page, CLOSE), KEEP).click();
  await expect(questions(page)).toHaveCount(0);
  await settled(page);
  // Mất focus vì hộp mở thì ô tự gửi lại, chỉ đọc cho tới khi có kết quả.
  await expect(field).toBeEditable();
  await page.keyboard.type(" xưa");
  await expect(field).toHaveValue(`${WORDS} xưa`);
});

for (const [way, leave] of Object.entries({
  "closing the window": [CLOSE, (page) => close(page)],
  "changing the screen": [LEAVE, (page) => go(page, "#/library")],
}))
  test(`P-F25 case 3: staying after ${way} keeps typing in the chapter name, not in the chapter`, async ({
    page,
  }) => {
    const [title, start] = leave;
    await openChapter(page);
    await paperName(page).click();
    const field = nameField(page);
    await field.fill(WORDS);
    await busy(page, "libChapterUpdate", 1, 2, 3, 4, 5, 6, 7, 8);
    await start(page);
    await button(question(page, title), KEEP).click();
    await expect(questions(page)).toHaveCount(0);
    await settled(page);
    await expect(field).toBeEditable();
    await page.keyboard.type(" xưa");
    await expect(field).toHaveValue(`${WORDS} xưa`);
    await expect(page.locator(".ProseMirror")).toHaveText("Một.");
    // Vùng viết vẫn mở: bấm vào là gõ tiếp được.
    await page.locator(".ProseMirror").click();
    await page.keyboard.press("Control+End");
    await page.keyboard.type(" Hai.");
    await expect(page.locator(".ProseMirror")).toHaveText("Một. Hai.");
  });

test("P-F25 case 3: a chapter name being typed in the Studio is saved when the window closes", async ({
  page,
}) => {
  await openChapter(page);
  await paperName(page).click();
  await nameField(page).fill(WORDS);
  await close(page);
  expect(await closed(page)).toBe(true);
  const [sent, ...rest] = await calls(page, "libChapterUpdate");
  expect(rest).toEqual([]);
  expect(sent.title).toBe(WORDS);
});

test("P-F25 case 3: dropping an unsaved chapter name in the Studio never sends it again", async ({
  page,
}) => {
  await openChapter(page);
  await paperName(page).click();
  await nameField(page).fill(WORDS);
  await busy(page, "libChapterUpdate", 1, 2, 3, 4, 5, 6);
  await go(page, "#/library");
  await expect(question(page, LEAVE)).toBeVisible();
  const sent = (await calls(page, "libChapterUpdate")).length;
  await button(question(page, LEAVE), DROP).click();
  await expect(library(page)).toBeVisible();
  expect(await calls(page, "libChapterUpdate")).toHaveLength(sent);
});

test("P-F25 case 4: two places with unsaved words share one question", async ({
  page,
}) => {
  await openMilestones(page);
  await page.getByLabel("Tên cột mốc").fill("Xong Quyển 1");
  await button(page, "Lưu cột mốc").click();
  await expect(button(page, "Lệnh cho cột mốc Xong Quyển 1")).toBeVisible();
  // Ô tạo còn chữ, rồi mở thêm hộp đổi tên.
  await button(page, "Tạo cột mốc…").click();
  const create = page.getByRole("textbox", { name: "Tên cột mốc" });
  await create.fill(WORDS);
  await button(page, "Lệnh cho cột mốc Xong Quyển 1").click();
  await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
  const rename = page
    .getByRole("dialog")
    .getByRole("textbox", { name: "Tên", exact: true });
  await rename.fill("Xong Quyển 2");
  await go(page, "#/library");
  await expect(questions(page)).toHaveCount(1);
  await button(question(page, LEAVE), KEEP).click();
  await expect(questions(page)).toHaveCount(0);
  await expect(rename).toHaveValue("Xong Quyển 2");
  await expect(create).toHaveValue(WORDS);
  await go(page, "#/library");
  await button(question(page, LEAVE), DROP).click();
  await expect(library(page)).toBeVisible();
  await expect(questions(page)).toHaveCount(0);
  expect(await calls(page, "jourMilestoneCreate")).toHaveLength(1);
});

const other = (page) => button(page, "Mở kho khác…");
// Đổi sang một kho khác từ Cài đặt, khi hộp «Ghi ý» đã đóng bằng Esc mà còn nhớ chữ.
async function switchVault(page) {
  await visit(page, "#/p/ideas");
  await button(page, "Ghi ý").first().click();
  await form(page, "Ghi ý").getByLabel("Nội dung").fill(WORDS);
  await page.keyboard.press("Escape");
  await go(page, "#/settings/data");
  await other(page).click();
}
const opened = (page) =>
  expect.poll(async () => (await calls(page, "vaultOpen")).length).toBe(2);

test("P-F25 case 4b: words kept by the idea box are saved into the open vault before switching", async ({
  page,
}) => {
  await switchVault(page);
  await opened(page);
  const all = (await ipc(page).calls()).map(({ command }) => command);
  const [sent, ...rest] = await calls(page, "ideaCreate");
  expect(rest).toEqual([]);
  expect(sent.body).toBe(WORDS);
  // Ghi trước lượt mở kho thứ hai.
  expect(all.indexOf("ideaCreate")).toBeLessThan(all.lastIndexOf("vaultOpen"));
  await expect(questions(page)).toHaveCount(0);
});

test("P-F25 case 4b: words that cannot be saved are asked about, dropped ones never reach the next vault", async ({
  page,
}) => {
  await page.addInitScript(() => {
    for (const callNumber of [1, 2, 3])
      window.lilikanSample.faults.push({
        command: "ideaCreate",
        callNumber,
        code: "db.busy",
      });
  });
  await switchVault(page);
  // Lần đầu ở lại và báo, như đóng cửa sổ.
  await expect(page.locator("[data-toast]")).toContainText(
    "Ý đang gõ chưa ghi được.",
  );
  expect(await calls(page, "vaultOpen")).toHaveLength(1);
  await other(page).click();
  await button(question(page, VAULT), KEEP).click();
  await expect(questions(page)).toHaveCount(0);
  expect(await calls(page, "vaultOpen")).toHaveLength(1);
  await other(page).click();
  await button(question(page, VAULT), DROP).click();
  await opened(page);
  await expect(questions(page)).toHaveCount(0);
  await go(page, "#/p/ideas");
  await button(page, "Ghi ý").first().click();
  await expect(form(page, "Ghi ý").getByLabel("Nội dung")).toHaveValue("");
  await page.keyboard.press("Escape");
  await close(page);
  expect(await closed(page)).toBe(true);
  expect(await calls(page, "ideaCreate")).toHaveLength(3);
});

test("P-F25 case 3: staying while the chapter itself is being typed goes on at the same caret", async ({
  page,
}) => {
  await openChapter(page);
  await paperName(page).click();
  await busy(page, "libChapterUpdate", 1, 2, 3, 4, 5, 6, 7, 8);
  await nameField(page).fill(WORDS);
  // Tên lưu lỗi còn mở, tác giả đã sang viết tiếp trong bài.
  await page.locator(".ProseMirror").click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Hai.");
  await close(page);
  await button(question(page, CLOSE), KEEP).click();
  await expect(questions(page)).toHaveCount(0);
  await expect(page.locator(".ProseMirror")).toBeFocused();
  await settled(page);
  await page.keyboard.type(" Ba.");
  await expect(page.locator(".ProseMirror")).toHaveText("Một. Hai. Ba.");
  await expect(nameField(page)).toHaveValue(WORDS);
});

test("P-F25 case 1b: going back while the vault question is open answers it as staying", async ({
  page,
}) => {
  await page.addInitScript(() => {
    for (const callNumber of [1, 2, 3, 4])
      window.lilikanSample.faults.push({
        command: "ideaCreate",
        callNumber,
        code: "db.busy",
      });
  });
  await switchVault(page);
  await expect(page.locator("[data-toast]")).toContainText(
    "Ý đang gõ chưa ghi được.",
  );
  await other(page).click();
  await expect(question(page, VAULT)).toBeVisible();
  await page.evaluate(() => history.back());
  await expect.poll(() => hash(page)).toBe("#/library?tab=ideas");
  await expect(questions(page)).toHaveCount(0);
  expect(await calls(page, "vaultOpen")).toHaveLength(1);
  // Lượt đổi kho đã khép: nút dùng lại được và chữ còn nguyên.
  await go(page, "#/settings/data");
  await expect(other(page)).toBeEnabled();
  await other(page).click();
  await button(question(page, VAULT), DROP).click();
  await opened(page);
});

test("P-F25 case 5: a read-only vault never asks, and nothing stays registered after leaving", async ({
  page,
}) => {
  const pending = () =>
    page.evaluate(() =>
      import("/src/lib/workspace/pending-saves.ts").then((m) =>
        m.hasPendingSaves(),
      ),
    );
  const field = await PLACES["a new milestone"](page);
  expect(await pending()).toBe(false);
  await field.fill(WORDS);
  await expect.poll(pending).toBe(true);
  await go(page, "#/library");
  await button(question(page, LEAVE), DROP).click();
  await expect(library(page)).toBeVisible();
  expect(await pending()).toBe(false);

  await visit(page, `#/story/${STORY}`, "?vault=read-only");
  await expect(
    page.getByRole("heading", { level: 1 }).getByRole("button"),
  ).toHaveCount(0);
  expect(await pending()).toBe(false);
  await go(page, `#/p/journey?story=${STORY}`);
  await page.getByRole("tab", { name: "Cột mốc" }).click();
  await expect(button(page, "Tạo cột mốc…")).toBeDisabled();
  expect(await pending()).toBe(false);
});

test("P-F25 case 5b: with no field open the screen changes in the same turn", async ({
  page,
}) => {
  await visit(page, `#/story/${STORY}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  // Đổi trong đúng lượt `hashchange`, không qua một lượt chờ nào của cổng.
  const same = await page.evaluate(
    () =>
      new Promise((resolve) => {
        const story = document.querySelector("main h1").textContent;
        window.addEventListener("hashchange", () =>
          queueMicrotask(() =>
            resolve(document.querySelector("main h1")?.textContent !== story),
          ),
        );
        location.hash = "#/library";
      }),
  );
  expect(same).toBe(true);
});

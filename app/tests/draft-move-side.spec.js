// nhóm: library, transfer, idea-capture, studio-tabs, versions
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Viết ở khung phụ rồi dùng ⋯ (phiếu P-F89, Bảng ca), trên bộ lệnh mẫu. Khung Chính luôn là Chương 1 «Cầu Bến Gió»,
// khung phụ là bản thảo «Ghi chép về Bến Gió» của Thư viện và đang giữ quyền sửa.
const read = async (path) =>
  JSON.parse(await readFile(new URL(path, import.meta.url), "utf8"));
const workspace = await read("../src/lib/samples/workspace.json");
const messages = await read("../src/lib/i18n/vi.json");
const STORY = workspace.stories[0];
const VOLUME = workspace.volumes[0];
const LIBRARY = workspace.library_context_id;
const DRAFT = workspace.docs.find((doc) => doc.title === "Ghi chép về Bến Gió");
const CHAPTER = workspace.chapters.find((item) => item.doc_id !== null);
const MAIN_URL = `#/studio/${STORY.context_id}/${CHAPTER.doc_id}`;
const DRAFT_URL = `#/studio/${LIBRARY}/${DRAFT.doc_id}`;
const SAMPLE_KEY = "lilikan.sample";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(() => {
    globalThis.lilikanSample = { faults: [], held: [], calls: [] };
    globalThis.copied = [];
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: {
        writeText: async (text) => void globalThis.copied.push(text),
        readText: async () => globalThis.copied.at(-1) ?? "",
      },
    });
  });
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);
const hash = (page) => page.evaluate(() => location.hash);
const openHash = (page, next) =>
  page.evaluate((value) => {
    location.hash = value;
  }, next);
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const DRAFT_NAME = "Ghi chép về Bến Gió";
const MAIN_NAME = "Cầu Bến Gió";
const side = (page) => frame(page, DRAFT_NAME).locator(".ProseMirror");
const main = (page) => frame(page, MAIN_NAME).locator(".ProseMirror");
const dialog = (page) => page.getByRole("dialog", { name: /«|Tạo Chương/ });
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const toast = (page) => page.locator("[data-toast]");
const copied = (page) => page.evaluate(() => globalThis.copied);
const sampleDoc = (page) =>
  page.evaluate(
    ([key, id]) => JSON.parse(sessionStorage.getItem(key)).docs[id],
    [SAMPLE_KEY, DRAFT.doc_id],
  );

const docMenu = async (page, item) => {
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  await page.getByRole("menuitem", { name: item }).click();
};

const beside = async (page, title) => {
  await page.keyboard.press("Control+p");
  // Bản thảo của Thư viện chỉ có ở nhóm Gần đây khi khung Chính là một Chương.
  const row = page.getByRole("option", { name: new RegExp(title) }).first();
  await expect(row).toBeVisible();
  for (let step = 0; step < 10; step += 1) {
    if ((await row.getAttribute("aria-selected")) === "true") break;
    await page.keyboard.press("ArrowDown");
  }
  await expect(row).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("Control+Enter");
};

// Mở `title` ở khung phụ cạnh bài ở `mainUrl` rồi nhận quyền sửa ở đó.
async function write(page, title, url, mainUrl) {
  await page.goto(`/${url}`);
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeFocused();
  await openHash(page, mainUrl);
  await expect(page.locator(".ProseMirror:focus")).toHaveCount(1);
  await expect(frame(page, title)).toHaveCount(0);
  await beside(page, title);
  await frame(page, title)
    .getByRole("button", { name: "Sửa ở đây", exact: true })
    .click();
  const text = frame(page, title).locator(".ProseMirror");
  await expect(text).toHaveAttribute("contenteditable", "true");
  await text.click();
  await page.keyboard.press("Control+End");
}
const writeBeside = (page) => write(page, DRAFT_NAME, DRAFT_URL, MAIN_URL);
const writeChapterBeside = (page) =>
  write(page, MAIN_NAME, MAIN_URL, DRAFT_URL);

async function chooseVolume(page) {
  await dialog(page)
    .getByRole("button", { name: /^Truyện:/ })
    .click();
  await page.getByRole("option", { name: STORY.title }).click();
  await dialog(page)
    .getByRole("combobox", { name: /Nơi đến/ })
    .click();
  await page.getByRole("option", { name: /^Quyển 1/ }).click();
  await inDialog(page, "Tiếp").click();
}
const MOVE = "Dời vào Quyển 1";

// Khung Chính, địa chỉ và điểm Viết tiếp của không gian đứng yên (Bất biến 3).
async function mainUntouched(page) {
  expect(await hash(page)).toBe(MAIN_URL);
  await expect(main(page)).toHaveAttribute("contenteditable", "false");
  await expect(
    frame(page, MAIN_NAME).locator("section > header .role"),
  ).toHaveText("Chính");
}

test("case 1: a draft written in the side frame moves and is written on", async ({
  page,
}) => {
  await writeBeside(page);
  await page.keyboard.type(" Trước khi dời.");
  await docMenu(page, "Dời vào Truyện…");
  await chooseVolume(page);
  await inDialog(page, MOVE).click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText(`Đã dời «${DRAFT_NAME}»`);
  await expect(side(page)).toBeFocused();
  await expect(side(page)).toHaveAttribute("contenteditable", "true");
  await expect(toast(page).getByRole("button", { name: "Mở" })).toHaveCount(0);
  await page.keyboard.type(" Sau khi dời.");
  await expect(side(page)).toContainText("Trước khi dời. Sau khi dời.");
  await mainUntouched(page);
  await expect
    .poll(async () => JSON.stringify((await sampleDoc(page)).content))
    .toContain("Trước khi dời. Sau khi dời.");
  expect((await sampleDoc(page)).context_id).toBe(STORY.context_id);

  // Phiên khép, chữ lưu xong ở chỗ cũ rồi mới dời.
  const order = (await ipc(page).calls()).filter(
    ({ command, req }) =>
      command === "libDraftMove" ||
      (command === "edDocSave" && req.doc_id === DRAFT.doc_id),
  );
  const at = order.findIndex(({ command }) => command === "libDraftMove");
  expect(at).toBeGreaterThan(0);
  expect(JSON.stringify(order[at - 1].req.content)).toContain("Trước khi dời.");
  expect(
    order.slice(0, at).every(({ req }) => req.context_id === LIBRARY),
  ).toBe(true);
  expect(
    order.slice(at + 1).every(({ req }) => req.context_id === STORY.context_id),
  ).toBe(true);
});

test("case 1b: while saving fails nothing moves, and the text can be saved again", async ({
  page,
}) => {
  await writeBeside(page);
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.push(
      ...Array.from({ length: 50 }, () => ({
        command: "edDocSave",
        code: "db.disk_full",
      })),
    );
  });
  await page.keyboard.type(" Chưa lưu được.");
  await expect(page.locator("[data-save-cause]")).toBeVisible({
    timeout: 15_000,
  });
  await docMenu(page, "Dời vào Truyện…");
  await chooseVolume(page);
  await inDialog(page, MOVE).click();
  await expect(dialog(page)).toContainText(messages["library.move.unsaved"]);
  expect(await calls(page, "libDraftMove")).toEqual([]);
  await inDialog(page, "Hủy").click();
  await expect(side(page)).toContainText("Chưa lưu được.");
  await expect(page.locator("[data-save-cause]")).toBeVisible();
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.length = 0;
  });
  await page.getByRole("button", { name: "Thử lại" }).first().click();
  await expect(page.locator("[data-save-cause]")).toHaveCount(0);
  expect(JSON.stringify((await sampleDoc(page)).content)).toContain(
    "Chưa lưu được.",
  );
  await mainUntouched(page);
});

// Lệnh ở lõi chạy xong mà mất phản hồi (MHT-06): bài đã sang Truyện, khung không mở lại được ở chỗ cũ.
for (const lost of [1, 2])
  test(`case 1: after ${lost} lost replies the retry gives the side frame back to write on`, async ({
    page,
  }) => {
    await writeBeside(page);
    await page.keyboard.type(" Trước.");
    for (let call = 1; call <= lost; call += 1)
      await ipc(page).fail("libDraftMove", call, "db.busy", { after: true });
    await docMenu(page, "Dời vào Truyện…");
    await chooseVolume(page);
    await inDialog(page, MOVE).click();
    for (let call = 1; call <= lost; call += 1) {
      await expect.poll(() => calls(page, "libDraftMove")).toHaveLength(call);
      await expect(dialog(page)).toContainText(messages["loi.db.busy"]);
      await inDialog(page, "Thử lại").click();
    }
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toContainText(`Đã dời «${DRAFT_NAME}»`);
    await expect(side(page)).toBeFocused();
    await page.keyboard.type(" Sau.");
    await expect(side(page)).toContainText("Trước. Sau.");
    await mainUntouched(page);
    await expect
      .poll(async () => JSON.stringify((await sampleDoc(page)).content))
      .toContain("Trước. Sau.");
    expect((await sampleDoc(page)).context_id).toBe(STORY.context_id);
    const sent = await calls(page, "libDraftMove");
    expect(sent).toHaveLength(lost + 1);
    expect(new Set(sent.map(({ op_id }) => op_id)).size).toBe(1);
  });

test("case 1: a lost reply while v2 is written comes back to v2 at the same caret", async ({
  page,
}) => {
  await writeBeside(page);
  await page.locator('[data-tool-button="versions"]').click();
  await page
    .locator("[data-tool-body]")
    .getByRole("button", { name: "Tạo phiên bản…" })
    .click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Tạo phiên bản" })
    .click();
  await expect(toast(page)).toContainText("Đã tạo v2.");
  await expect(side(page)).toBeFocused();
  await page.keyboard.type(" Của v2.");
  for (let step = 0; step < 3; step += 1)
    await page.keyboard.press("ArrowLeft");
  await ipc(page).fail("libDraftMove", 1, "db.busy", { after: true });
  await docMenu(page, "Dời vào Truyện…");
  await chooseVolume(page);
  await inDialog(page, MOVE).click();
  await expect(dialog(page)).toContainText(messages["loi.db.busy"]);
  await inDialog(page, "Thử lại").click();
  await expect(side(page)).toBeFocused();
  await expect(page.locator("[data-working-notice]")).toHaveCount(0);
  await page.keyboard.type("bản ");
  await expect(side(page)).toContainText("Của bản v2.");
  await mainUntouched(page);
});

test("case 1: a move the core refuses reopens the side frame where it was", async ({
  page,
}) => {
  await writeBeside(page);
  await page.keyboard.type(" Còn đủ");
  await ipc(page).fail("libDraftMove", 1, "conflict.state", {
    fields: [{ field: "m04_tl", reason_key: "in_use" }],
  });
  await docMenu(page, "Dời vào Truyện…");
  await chooseVolume(page);
  await inDialog(page, MOVE).click();
  await expect(dialog(page)).toContainText("Bản thảo còn gắn với Timeline");
  await inDialog(page, "Hủy").click();
  await expect(side(page)).toBeFocused();
  await page.keyboard.type("!");
  await expect(side(page)).toContainText("Còn đủ!");
  await mainUntouched(page);
  await expect
    .poll(async () => JSON.stringify((await sampleDoc(page)).content))
    .toContain("Còn đủ!");
  expect((await sampleDoc(page)).context_id).toBe(LIBRARY);
});

test("case 2: Create Chapter beside moves the Library draft first, then still asks", async ({
  page,
}) => {
  await writeBeside(page);
  await docMenu(page, "Tạo Chương từ bản thảo…");
  await chooseVolume(page);
  await inDialog(page, MOVE).click();
  await expect(inDialog(page, "Tạo Chương luôn")).toBeVisible();
  expect(await calls(page, "libDraftToChapter")).toEqual([]);
  await inDialog(page, "Tạo Chương luôn").click();
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Tạo Chương").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText("Đã tạo Chương 2");
  // Nhãn khung có số của Chương vừa tạo, và vẫn viết tiếp được ở đó.
  await expect(
    frame(page, new RegExp(`Chương \\d+ · ${DRAFT_NAME}`)),
  ).toHaveCount(1);
  await expect(side(page)).toBeFocused();
  await page.keyboard.type(" Nay là Chương.");
  await expect(side(page)).toContainText("Nay là Chương.");
  await mainUntouched(page);
});

test("case 3: copying from ⋯ takes the text of the side frame", async ({
  page,
}) => {
  await writeBeside(page);
  await page.keyboard.type(" Chữ vừa gõ.");
  await docMenu(page, "Sao chép văn bản thuần");
  await expect.poll(() => copied(page)).toHaveLength(1);
  await docMenu(page, "Sao chép Markdown");
  await expect.poll(() => copied(page)).toHaveLength(2);
  const [plain, markdown] = await copied(page);
  expect(plain).toContain("Chữ vừa gõ.");
  expect(markdown).toContain(`# ${DRAFT_NAME}`);
  expect(markdown).toContain("Chữ vừa gõ.");
  await mainUntouched(page);
});

test("case 3: exporting from ⋯ takes the chapter of the side frame", async ({
  page,
}) => {
  await writeChapterBeside(page);
  await docMenu(page, "Xuất Markdown…");
  await expect.poll(() => calls(page, "vaultExport")).toHaveLength(1);
  const [request] = await calls(page, "vaultExport");
  expect(request).toMatchObject({
    story_id: STORY.story_id,
    context_id: STORY.context_id,
    scope: { Chapter: CHAPTER.chapter_id },
    include_archived: false,
  });
  // Mã lấy từ chỗ của Doc, không dựng cả bài thành Markdown (ca 7).
  expect(await calls(page, "vaultChapterMarkdownGet")).toEqual([]);
  expect(await hash(page)).toBe(DRAFT_URL);
});

test("case 3: a draft of the Story beside becomes a Chapter in place", async ({
  page,
}) => {
  await writeBeside(page);
  await docMenu(page, "Dời vào Truyện…");
  await chooseVolume(page);
  await inDialog(page, MOVE).click();
  await expect(side(page)).toBeFocused();
  await docMenu(page, "Tạo Chương từ bản thảo…");
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Tạo Chương").click();
  await expect(dialog(page)).toHaveCount(0);
  const [request] = await calls(page, "libDraftToChapter");
  expect(request).toMatchObject({
    context_id: STORY.context_id,
    doc_id: DRAFT.doc_id,
  });
  await expect(
    frame(page, new RegExp(`Chương \\d+ · ${DRAFT_NAME}`)),
  ).toHaveCount(1);
  await expect(toast(page).getByRole("button", { name: "Mở" })).toHaveCount(0);
  await mainUntouched(page);
});

test("case 3: an idea from ⋯ is attached to the side frame's document", async ({
  page,
}) => {
  await writeBeside(page);
  await docMenu(page, /^Ghi ý nhanh/);
  const field = page.getByRole("textbox", { name: "Ghi ý nhanh", exact: true });
  await expect(field).toBeFocused();
  await page.keyboard.type("Cô Hạnh giấu chiếc nhẫn.");
  await page.keyboard.press("Enter");
  await expect.poll(() => calls(page, "ideaUseAttach")).toHaveLength(1);
  const [attached] = await calls(page, "ideaUseAttach");
  expect(JSON.stringify(attached)).toContain(DRAFT.doc_id);
  await mainUntouched(page);
});

test("case 5: an old version of the draft open in another tab follows it", async ({
  page,
}) => {
  await writeBeside(page);
  await page.keyboard.type(" Chữ của mốc.");
  await page.locator('[data-tool-button="versions"]').click();
  const column = page.locator("[data-tool-body]");
  // Tạo v2 thì v1 có một mốc để mở.
  await column.getByRole("button", { name: "Tạo phiên bản…" }).click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Tạo phiên bản" })
    .click();
  await expect(toast(page)).toContainText("Đã tạo v2.");
  await expect(side(page)).toBeFocused();
  await page.keyboard.type(" Của v2.");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  const version = column.locator("[data-version]", { hasText: /^\s*v1/ });
  await version.getByRole("button", { name: /Các mốc/ }).click();
  await version.locator(".marks button").first().click();
  await version.locator(".marks button").first().click();
  const marks = page.locator("[data-panel]:not([inert]) [data-pane-text]");
  await expect(marks).toContainText("Chữ của mốc.");
  // Tab đã đủ ba khung nên So sánh mở ở tab mới.
  await version.getByRole("button", { name: "So sánh", exact: true }).click();
  const tabs = page
    .getByRole("tablist", { name: "Tab soạn thảo" })
    .getByRole("tab");
  await expect(tabs).toHaveCount(2);
  await tabs.first().click();
  await docMenu(page, "Dời vào Truyện…");
  await chooseVolume(page);
  await inDialog(page, MOVE).click();
  await expect(side(page)).toBeFocused();
  // Vẫn ở bản v2 đang viết, không nhảy về bản chính v1.
  await expect(side(page)).toContainText("Của v2.");
  await expect(page.locator("[data-working-notice]")).toHaveCount(0);
  await expect(marks).toContainText("Chữ của mốc.");
  await tabs.last().click();
  await expect(
    page.getByRole("region", { name: "So sánh phiên bản" }),
  ).toContainText("Chữ của mốc.");
  await expect(page.getByRole("alert")).toHaveCount(0);
  const reads = (await calls(page, "verRevisionGet")).filter(
    ({ doc_id }) => doc_id === DRAFT.doc_id,
  );
  expect(reads.at(-1).context_id).toBe(STORY.context_id);
});

test("case 6: closing the side frame right after confirming still moves the draft", async ({
  page,
}) => {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await writeBeside(page);
  await page.keyboard.type(" Câu cuối.");
  await ipc(page).hold("libDraftMove");
  await docMenu(page, "Dời vào Truyện…");
  await chooseVolume(page);
  await inDialog(page, MOVE).click();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  // Hộp đang che nên bấm bằng chuột không tới; yêu cầu đóng tới từ phím hay trình đọc màn hình.
  await frame(page, DRAFT_NAME)
    .getByRole("button", { name: new RegExp(`^Đóng khung .*${DRAFT_NAME}`) })
    .evaluate((button) => button.click());
  await ipc(page).release("libDraftMove", 1);
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText(`Đã dời «${DRAFT_NAME}»`);
  await expect(frame(page, DRAFT_NAME)).toHaveCount(0);
  await expect(main(page)).toHaveAttribute("contenteditable", "true");
  await expect(page.getByRole("alert")).toHaveCount(0);
  const doc = await sampleDoc(page);
  expect(doc.context_id).toBe(STORY.context_id);
  expect(JSON.stringify(doc.content)).toContain("Câu cuối.");
  expect(await hash(page)).toBe(MAIN_URL);
  // Bài không còn trước mắt nên thông báo có lối mở.
  await toast(page).getByRole("button", { name: "Mở" }).click();
  await expect
    .poll(() => hash(page))
    .toBe(`#/studio/${STORY.context_id}/${DRAFT.doc_id}`);
  expect(errors).toEqual([]);
});

test("case 7: opening a chapter builds no Markdown, copying builds it once", async ({
  page,
}) => {
  await page.goto(`/${MAIN_URL}`);
  await expect(main(page)).toBeFocused();
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  await expect(
    page.getByRole("menuitem", { name: "Xuất Markdown…" }),
  ).toBeEnabled();
  await page.keyboard.press("Escape");
  expect(await calls(page, "vaultChapterMarkdownGet")).toEqual([]);
  await docMenu(page, "Sao chép Markdown");
  await expect.poll(() => copied(page)).toHaveLength(1);
  expect(await calls(page, "vaultChapterMarkdownGet")).toHaveLength(1);
});

test("case 7: a translation can be copied but not exported", async ({
  page,
}) => {
  await page.addInitScript((doc_id) => {
    globalThis.lilikanSample.faults.push(
      ...Array.from({ length: 10 }, () => ({
        command: "libDocPlaceGet",
        match: { doc_id },
        patch: { role_code: "translation" },
      })),
    );
  }, CHAPTER.doc_id);
  await page.goto(`/${MAIN_URL}`);
  await expect(main(page)).toBeFocused();
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  await expect(
    page.getByRole("menuitem", { name: "Xuất Markdown…" }),
  ).toBeDisabled();
  await expect(
    page.getByRole("menuitem", { name: "Sao chép Markdown" }),
  ).toBeEnabled();
});

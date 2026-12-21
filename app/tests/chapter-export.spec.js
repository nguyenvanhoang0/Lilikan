import { expect, test } from "@playwright/test";

// Nghiệm thu P-B51: sao chép Markdown / văn bản thuần và xuất Markdown từ menu ⋯ của Soạn thảo.
const FAULTS_KEY = "lilikan.sample.faults";
const SAMPLE_KEY = "lilikan.sample";

async function installHooks(page) {
  await page.addInitScript((key) => {
    window.lilikanClipboard = { writes: [], fail: false };
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: {
        writeText: async (text) => {
          if (window.lilikanClipboard.fail) {
            throw new DOMException("Clipboard denied", "NotAllowedError");
          }
          window.lilikanClipboard.writes.push(text);
        },
        readText: async () => window.lilikanClipboard.writes.at(-1) ?? "",
      },
    });
    window.lilikanSample = {
      faults: JSON.parse(sessionStorage.getItem(key) ?? "[]"),
      held: [],
      calls: [],
    };
    sessionStorage.removeItem(key);
  }, FAULTS_KEY);
}

const calls = (page, command) =>
  page.evaluate(
    (name) =>
      window.lilikanSample.calls
        .filter((call) => call.command === name)
        .map((call) => call.req),
    command,
  );
const heldCount = (page) =>
  page.evaluate(() => window.lilikanSample.held.length);
const releaseHeld = (page) =>
  page.evaluate(() => window.lilikanSample.held.shift()());
const addFault = (page, fault) =>
  page.evaluate((item) => window.lilikanSample.faults.push(item), fault);
const lastClipboard = (page) =>
  page.evaluate(() => window.lilikanClipboard.writes.at(-1) ?? null);
const clipboardWrites = (page) =>
  page.evaluate(() => window.lilikanClipboard.writes);
const sampleState = (page) =>
  page.evaluate((key) => JSON.parse(sessionStorage.getItem(key)), SAMPLE_KEY);
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const menuButton = (page) =>
  page.getByRole("button", { name: "Thao tác Chương" });

async function openNewChapter(page, search = "") {
  await page.goto(`/${search}`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.getByRole("button", { name: "Truyện mới" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Truyện chưa đặt tên",
  );
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Đang viết");
  await expect(editor(page)).toBeFocused();
}

test("B51-1 copies Markdown from vault_chapter_markdown_get verbatim and waits for unsaved save", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  // Chờ lượt đọc siêu dữ liệu lúc mở xong để kiểm tra rõ Copy không gọi lại trước khi lưu xong.
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);
  await editor(page).click();
  await page.keyboard.type("Dòng NFD a\u0302\u0301");
  await addFault(page, { command: "edDocSave", hold: true });

  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Sao chép Markdown" }).click();

  await expect.poll(() => heldCount(page)).toBe(1);
  expect((await calls(page, "vaultChapterMarkdownGet")).length).toBe(1);
  expect(await clipboardWrites(page)).toEqual([]);

  await releaseHeld(page);
  await expect
    .poll(() => clipboardWrites(page).then((list) => list.length))
    .toBe(1);

  const mdCalls = await calls(page, "vaultChapterMarkdownGet");
  expect(mdCalls.length).toBe(2);
  const lastReq = mdCalls.at(-1);
  const state = await sampleState(page);
  expect(lastReq.revision_id).toBe(state.docs[lastReq.doc_id].revision_id);
  const copied = await lastClipboard(page);
  expect(copied).toContain("a\u0302\u0301");
});

test("B51-2 copies plain text matching Ctrl+C and round-trips empty paragraphs on plain paste", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  await editor(page).click();
  await page.keyboard.type("Đoạn một ");
  await page.keyboard.press("Control+b");
  await page.keyboard.type("đậm");
  await page.keyboard.press("Control+b");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Control+i");
  await page.keyboard.type("Đoạn ba");
  await page.keyboard.press("Control+i");
  await expect(page.getByRole("status")).toHaveText("Đã lưu");

  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Sao chép văn bản thuần" }).click();
  await expect
    .poll(() => clipboardWrites(page).then((list) => list.length))
    .toBe(1);

  const plain = await lastClipboard(page);
  expect(plain).toBe("Đoạn một đậm\n\nĐoạn ba");
  expect(plain).not.toMatch(/[#*_]/);

  // Mở Chương trống mới và dán thuần nội dung vừa chép.
  await page.getByRole("link", { name: "← Thư viện" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.getByRole("link", { name: "Truyện chưa đặt tên" }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(editor(page)).toBeFocused();

  await page.evaluate((text) => {
    const target = document.querySelector(".ProseMirror");
    const transfer = new DataTransfer();
    transfer.setData("text/plain", text);
    target.dispatchEvent(
      new ClipboardEvent("paste", {
        clipboardData: transfer,
        bubbles: true,
        cancelable: true,
      }),
    );
  }, plain);

  const paragraphs = await page.evaluate(() =>
    Array.from(document.querySelectorAll(".ProseMirror p")).map(
      (p) => p.textContent,
    ),
  );
  expect(paragraphs).toEqual(["Đoạn một đậm", "", "Đoạn ba"]);
});

test("B51-3 shows error when clipboard write is rejected", async ({ page }) => {
  await installHooks(page);
  await openNewChapter(page);
  await page.evaluate(() => {
    window.lilikanClipboard.fail = true;
  });

  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Sao chép Markdown" }).click();
  await expect(page.getByRole("alert")).toContainText("clipboard");
});

test("B51-4 cancels folder picker without calling export, then exports and confirms overwrite", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page, "?backup-picker=cancel");
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);
  const listCallsBefore = (await calls(page, "libChapterList")).length;
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  // Hủy hộp chọn thì không gọi thêm vaultExport hay libChapterList.
  expect(await calls(page, "vaultExport")).toEqual([]);
  expect((await calls(page, "libChapterList")).length).toBe(listCallsBefore);

  // Luồng trùng tên tệp: hỏi «Thay tệp cũ?», Giữ không ghi, Thay gửi lại với op_id mới và replace_existing: true.
  await openNewChapter(page, "?export-conflict=1");
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();

  const replaceDialog = page.getByRole("dialog", { name: "Thay tệp cũ?" });
  await expect(replaceDialog).toBeVisible();
  await expect(replaceDialog).toContainText(".md");
  await replaceDialog.getByRole("button", { name: "Giữ tệp cũ" }).click();
  await expect(replaceDialog).toBeHidden();
  expect((await calls(page, "vaultExport")).length).toBe(1);

  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  await expect(replaceDialog).toBeVisible();
  await replaceDialog.getByRole("button", { name: "Thay tệp cũ" }).click();

  await expect(page.getByRole("region", { name: "Việc nền" })).toContainText(
    "Xong",
  );
  const exports = await calls(page, "vaultExport");
  expect(exports.length).toBe(3);
  expect(exports[0].replace_existing).toBe(false);
  expect(exports[2].replace_existing).toBe(true);
  expect(exports[2].op_id).not.toBe(exports[1].op_id);
  expect(exports[2].include_archived).toBe(false);
  expect(exports[2].scope).toHaveProperty("Chapter");
});

test("B51-5 hides export menu item for non-main docs while allowing copy", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  const studioHash = new URL(page.url()).hash;
  const docId = decodeURIComponent(studioHash.split("/")[3]);
  // Rời Studio trước để pagehide không ghi đè lại sessionStorage khi tải lại trang.
  await page.getByRole("link", { name: "← Thư viện" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");

  await page.evaluate(
    ([key, id]) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      const chapter = state.chapters.find((item) => item.doc_id === id);
      state.docs[id].title = "Chapter EN";
      chapter.doc_id = null;
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    [SAMPLE_KEY, docId],
  );
  await page.goto(`/?reloaded=1${studioHash}`);
  await expect(editor(page)).toBeVisible();
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);

  await menuButton(page).click();
  await expect(
    page.getByRole("menuitem", { name: "Sao chép Markdown" }),
  ).toBeVisible();
  await expect(
    page.getByRole("menuitem", { name: "Sao chép văn bản thuần" }),
  ).toBeVisible();
  await expect(
    page.getByRole("menuitem", { name: "Xuất Markdown…" }),
  ).toHaveCount(0);

  await page.getByRole("menuitem", { name: "Sao chép Markdown" }).click();
  await expect
    .poll(() => clipboardWrites(page).then((list) => list.length))
    .toBe(1);
  expect(await lastClipboard(page)).toContain("Chapter EN");
});

test("B51-6 passes include_archived true when open chapter is archived", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  const studioHash = new URL(page.url()).hash;
  const docId = decodeURIComponent(studioHash.split("/")[3]);
  await page.getByRole("link", { name: "← Thư viện" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");

  await page.evaluate(
    ([key, id]) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      const chapter = state.chapters.find((item) => item.doc_id === id);
      chapter.archived = true;
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    [SAMPLE_KEY, docId],
  );
  await page.goto(`/?reloaded=1${studioHash}`);
  await expect(editor(page)).toBeVisible();
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);

  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  await expect(page.getByRole("region", { name: "Việc nền" })).toContainText(
    "Xong",
  );
  const exports = await calls(page, "vaultExport");
  expect(exports.at(-1).include_archived).toBe(true);
});

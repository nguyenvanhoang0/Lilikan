// nhóm: transfer
import { expect, test } from "@playwright/test";
import { expectClearOfRail } from "./support/job-card";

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
  page.getByRole("button", { name: "Lệnh của tài liệu" });

async function openNewChapter(page, search = "") {
  await page.goto(`/${search}`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Truyện chưa đặt tên",
  );
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Chương chưa đặt tên",
  );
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
  const chapter = state.chapters.find((item) => item.doc_id === lastReq.doc_id);
  const copied = await lastClipboard(page);
  expect(copied).toBe(`# ${chapter.title}\n\nDòng NFD a\u0302\u0301\n`);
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
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);

  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Sao chép văn bản thuần" }).click();
  await expect
    .poll(() => clipboardWrites(page).then((list) => list.length))
    .toBe(1);

  const plain = await lastClipboard(page);
  expect(plain).toBe("Đoạn một đậm\n\nĐoạn ba");
  expect(plain).not.toMatch(/[#*_]/);

  // Mở Chương trống mới và dán thuần nội dung vừa chép.
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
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
  await expect(page.getByRole("alert")).toContainText("máy không cho phép");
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

  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job).toContainText("Xong");
  await expect(job).toContainText(".md");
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
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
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
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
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

test("B51-7 shows catalog toast and retry when initial metadata read fails, restoring export after retry", async ({
  page,
}) => {
  await page.addInitScript((key) => {
    sessionStorage.setItem(
      key,
      JSON.stringify([
        { command: "vaultChapterMarkdownGet", callNumber: 1, code: "db.busy" },
        { command: "vaultChapterMarkdownGet", callNumber: 2, code: "db.busy" },
      ]),
    );
  }, FAULTS_KEY);
  await installHooks(page);
  await openNewChapter(page);
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);

  const toast = page.locator('[data-presentation="toast"]');
  await expect(toast).toBeVisible();
  await expect(toast).toContainText("Kho đang bận. Thử lại sau giây lát.");
  await expect(toast.getByRole("button", { name: "Thử lại" })).toBeVisible();

  await menuButton(page).click();
  await expect(
    page.getByRole("menuitem", { name: "Sao chép Markdown" }),
  ).toBeVisible();
  await expect(
    page.getByRole("menuitem", { name: "Xuất Markdown…" }),
  ).toHaveCount(0);

  // Thử lại lần đầu vẫn gặp db.busy → toast và nút Thử lại còn nguyên.
  await toast.getByRole("button", { name: "Thử lại" }).click();
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(2);
  await expect(toast).toBeVisible();
  await expect(toast.getByRole("button", { name: "Thử lại" })).toBeVisible();

  // Sửa và lưu lên revision mới trước khi thử lại → lượt thử lại phải gửi revision mới nhất.
  await editor(page).click();
  await page.keyboard.type("Chữ mới");
  await expect
    .poll(() => calls(page, "edDocSave").then((l) => l.length))
    .toBe(1);
  await expect(
    page.locator("[data-status-save]").filter({ hasText: /đã lưu/i }),
  ).toBeVisible();
  const stateAfterSave = await sampleState(page);

  // Thử lại lần hai thành công → ẩn toast và hiện lại mục Xuất Markdown….
  await toast.getByRole("button", { name: "Thử lại" }).click();
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(3);
  const thirdReq = (await calls(page, "vaultChapterMarkdownGet")).at(-1);
  expect(thirdReq.revision_id).toBe(
    stateAfterSave.docs[thirdReq.doc_id].revision_id,
  );
  await expect(toast).toHaveCount(0);

  await menuButton(page).click();
  await expect(
    page.getByRole("menuitem", { name: "Xuất Markdown…" }),
  ).toBeVisible();
});

test("B51-8 keeps Markdown query errors separate from save errors and clears them on copy retry", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);

  await addFault(page, {
    command: "vaultChapterMarkdownGet",
    callNumber: 2,
    code: "db.busy",
  });
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Sao chép Markdown" }).click();

  const toast = page.locator('[data-presentation="toast"]');
  await expect(toast).toBeVisible();
  await expect(toast).toContainText("Kho đang bận. Thử lại sau giây lát.");
  await expect(toast.getByRole("button", { name: "Thử lại" })).toBeVisible();
  // Chỉ có lỗi truy vấn dạng toast có nút Thử lại (không rơi vào saveError).
  await expect(page.locator('[data-presentation="banner"]')).toHaveCount(0);
  expect(await clipboardWrites(page)).toEqual([]);

  // Thử lại Sao chép Markdown thành công → xóa sạch lỗi truy vấn.
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Sao chép Markdown" }).click();
  await expect
    .poll(() => clipboardWrites(page).then((list) => list.length))
    .toBe(1);
  await expect(toast).toHaveCount(0);
  await expect(page.locator('[data-presentation="banner"]')).toHaveCount(0);
});

test("B51-9 catches rejected folder picker promise without unhandled rejection or calling export", async ({
  page,
}) => {
  const pageErrors = [];
  page.on("pageerror", (err) => pageErrors.push(err.message));
  await installHooks(page);
  await openNewChapter(page);
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);

  await addFault(page, { command: "vaultFolderPick", code: "io.permission" });
  const listCallsBefore = (await calls(page, "libChapterList")).length;

  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();

  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job).toBeVisible();
  await expect(job).toContainText("Lỗi");
  await expect(job).toContainText("Máy không cho phép đọc hoặc ghi tệp này.");
  expect(pageErrors).toEqual([]);
  expect(await calls(page, "vaultExport")).toEqual([]);
  expect((await calls(page, "libChapterList")).length).toBe(listCallsBefore);
});

test("B51-10 returns focus on Escape and keeps replace dialog and job card inside supported viewports", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1500, height: 950 });
  await installHooks(page);
  await openNewChapter(page, "?export-conflict=1");
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);

  // Mở menu bằng bàn phím rồi Esc → đóng menu và trả focus về nút ⋯.
  await menuButton(page).focus();
  await page.keyboard.press("ArrowDown");
  await expect(
    page.getByRole("menuitem", { name: "Sao chép Markdown" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toHaveCount(0);
  await expect(menuButton(page)).toBeFocused();

  // Mở hộp Thay tệp cũ?, kiểm hình học ở 1500x950 và 390x720, rồi Esc trả focus về nút ⋯.
  await page.keyboard.press("Enter");
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  const replaceDialog = page.getByRole("dialog", { name: "Thay tệp cũ?" });
  await expect(replaceDialog).toBeVisible();

  for (const viewport of [
    { width: 1500, height: 950 },
    { width: 390, height: 720 },
  ]) {
    await page.setViewportSize(viewport);
    const box = await replaceDialog.boundingBox();
    expect(box).not.toBeNull();
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.y).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(viewport.width);
    expect(box.y + box.height).toBeLessThanOrEqual(viewport.height);
  }

  await page.keyboard.press("Escape");
  await expect(replaceDialog).toBeHidden();
  await expect(menuButton(page)).toBeFocused();
  expect((await calls(page, "vaultExport")).length).toBe(1);

  // Xác nhận thay tệp và kiểm hình học thẻ Việc nền ở 1500x950 và 390x720.
  await page.setViewportSize({ width: 1500, height: 950 });
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  await expect(replaceDialog).toBeVisible();
  await replaceDialog.getByRole("button", { name: "Thay tệp cũ" }).click();

  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job).toBeVisible();
  await expect(job).toContainText("Xong");
  for (const viewport of [
    { width: 1500, height: 950 },
    { width: 390, height: 720 },
  ]) {
    await page.setViewportSize(viewport);
    const box = await job.boundingBox();
    expect(box).not.toBeNull();
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.y).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(viewport.width);
    expect(box.y + box.height).toBeLessThanOrEqual(viewport.height);
  }
});

test("B51-11 shows verbatim receipt.file_name (sanitized/truncated), wraps long names at 390x720, and falls back when receipt is null", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  const studioHash = new URL(page.url()).hash;
  const docId = decodeURIComponent(studioHash.split("/")[3]);
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");

  await page.evaluate(
    ([key, id]) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      const chapter = state.chapters.find((item) => item.doc_id === id);
      chapter.title = "Chương 1: Ra khơi?";
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    [SAMPLE_KEY, docId],
  );
  await page.goto(`/?reloaded=1${studioHash}`);
  await expect(editor(page)).toBeVisible();
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);

  // Tiêm receipt rút gọn không khoảng trắng khác với tiêu đề để chắc UI hiện nguyên văn.
  const longShortened = `001-${"chuongdai".repeat(12)}.md`;
  await addFault(page, {
    command: "vaultJobStatus",
    callNumber: 2,
    receipt: { file_name: longShortened },
  });
  await page.setViewportSize({ width: 390, height: 720 });
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();

  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job).toContainText("Xong");
  await expect(job).toContainText(longShortened);
  await expect(job).not.toContainText("001-Chương 1: Ra khơi?.md");
  const box = await job.boundingBox();
  expect(box).not.toBeNull();
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(390);
  const messageScroll = await job
    .locator("p")
    .evaluate((el) => ({ scroll: el.scrollWidth, client: el.clientWidth }));
  expect(messageScroll.scroll).toBeLessThanOrEqual(messageScroll.client + 1);

  // Đóng thẻ và thử việc cũ có receipt: null → giữ hiển thị thư mục, không hiện null/undefined.
  await job.getByRole("button", { name: "Đóng" }).first().click();
  await addFault(page, {
    command: "vaultJobStatus",
    callNumber: 4,
    receipt: null,
  });
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  await expect(job).toContainText("Xong");
  await expect(job).toContainText("Bản chính hiện tại của Chương");
  await expect(job).not.toContainText(".md");
  await expect(job).not.toContainText("null");
  await expect(job).not.toContainText("undefined");
});

test("B51-12 sends include_archived true for archived main doc inside active chapter without calling libChapterList", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  const studioHash = new URL(page.url()).hash;
  const docId = decodeURIComponent(studioHash.split("/")[3]);
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");

  await page.evaluate(
    ([key, id]) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      const chapter = state.chapters.find((item) => item.doc_id === id);
      chapter.archived = false;
      state.docs[id].archived = true;
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    [SAMPLE_KEY, docId],
  );
  await page.goto(`/?reloaded=1${studioHash}`);
  await expect(editor(page)).toBeVisible();
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);
  const listCallsBefore = (await calls(page, "libChapterList")).length;

  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job).toContainText("Xong");
  const exports = await calls(page, "vaultExport");
  expect(exports.at(-1).include_archived).toBe(true);
  expect((await calls(page, "libChapterList")).length).toBe(listCallsBefore);
});

// Phiếu P-E17, dòng 38 sổ nợ hình: nút ⋯ không viền và menu chia nhóm có dòng phụ.
test("P-E17 the borderless ⋯ button measures 34 × 30 px and still takes 32 px of clicks", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  const button = menuButton(page);
  const box = await button.boundingBox();
  expect([box.width, box.height]).toEqual([34, 30]);
  await expect(button).toHaveCSS("border-top-width", "0px");
  const hit = await button.evaluate((node) => {
    const { left, top, bottom, width } = node.getBoundingClientRect();
    const at = (y) =>
      node.contains(document.elementFromPoint(left + width / 2, y));
    return [at(top - 0.5), at(bottom + 0.5)];
  });
  expect(hit).toEqual([true, true]);
});

test("P-E17 the ⋯ menu groups its commands and describes each one", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  await menuButton(page).focus();
  await page.keyboard.press("Enter");
  const menu = page.getByRole("menu");
  await expect(menu.locator(".heading")).toHaveText([/^Tài liệu · /, "Tab"]);
  const details = [
    ["Sao chép Markdown", "giữ cách chia đoạn, chữ đậm, chữ nghiêng"],
    ["Sao chép văn bản thuần", "chỉ chữ, bỏ định dạng"],
    ["Xuất Markdown…", "lưu thành tệp .md"],
  ];
  for (const [name, detail] of details) {
    // Mũi tên đi từng mục, bỏ qua tiêu đề nhóm; tên mục không gồm dòng phụ.
    const item = menu.getByRole("menuitem", { name, exact: true });
    await expect(item).toBeFocused();
    await expect(item).toHaveAccessibleDescription(detail);
    await expect(item.getByText(detail)).toBeVisible();
    await page.keyboard.press("ArrowDown");
  }
});

test("P-E17 menu details keep 4.5:1 on the focused item in every theme", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  await menuButton(page).focus();
  await page.keyboard.press("Enter");
  const detail = page.getByText("giữ cách chia đoạn, chữ đậm, chữ nghiêng");
  for (const theme of ["sys", "sang", "giay_am", "nga", "dong_co", "dark"]) {
    const ratio = await detail.evaluate((node, chuDe) => {
      document.documentElement.dataset.chuDe = chuDe;
      const luminance = (color) => {
        const [r, g, b] = color.match(/[\d.]+/g).map((value) => {
          const channel = Number(value) / 255;
          return channel <= 0.04045
            ? channel / 12.92
            : ((channel + 0.055) / 1.055) ** 2.4;
        });
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
      };
      const text = luminance(getComputedStyle(node).color);
      const row = luminance(
        getComputedStyle(node.closest('[role="menuitem"]')).backgroundColor,
      );
      return (Math.max(text, row) + 0.05) / (Math.min(text, row) + 0.05);
    }, theme);
    expect(ratio, theme).toBeGreaterThanOrEqual(4.5);
  }
});

// Phiếu P-E17, dòng 39 sổ nợ hình: một chỗ đóng, tên dài cắt hai dòng, thẻ nằm trong vùng trang ở 390 px.
test("P-E17 the finished export card has one way to close and clears the rail at 390 px", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  const studioHash = new URL(page.url()).hash;
  const docId = decodeURIComponent(studioHash.split("/")[3]);
  const title = "Bến đợi mùa nước nổi ".repeat(10).slice(0, 200);
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.evaluate(
    ([key, id, name]) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      state.chapters.find((item) => item.doc_id === id).title = name;
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    [SAMPLE_KEY, docId, title],
  );
  await page.goto(`/?reloaded=1${studioHash}`);
  await expect(editor(page)).toBeVisible();
  await page.setViewportSize({ width: 390, height: 720 });
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  const job = page.getByRole("region", { name: "Việc nền" });
  await expect(job).toContainText("Xong");
  await expect(job.getByRole("button")).toHaveCount(2);
  await expect(
    job.getByRole("button", { name: "Đóng", exact: true }),
  ).toHaveCount(1);
  const heading = job.locator("strong");
  const lines = await heading.evaluate(
    (node) =>
      node.getBoundingClientRect().height /
      parseFloat(getComputedStyle(node).lineHeight),
  );
  expect(lines).toBeCloseTo(2, 1);
  await expect(heading).toHaveAttribute("title", new RegExp(title.trim()));
  await expectClearOfRail(page, job);

  // Thu gọn: ô thay thẻ cũng không chạm thanh điều hướng.
  await job.getByRole("button", { name: "Thu gọn thẻ việc nền" }).click();
  const chip = page.getByRole("button", { name: /^Xuất Markdown · / });
  await expect(chip).toBeFocused();
  await expectClearOfRail(page, chip);
  await chip.click();
  await job.getByRole("button", { name: "Đóng", exact: true }).click();
  await expect(job).toHaveCount(0);
});

// P-E56 ca 1, 2: thẻ xuất ở Soạn thảo giữ việc khi đọc tiến độ hay lệnh hủy lỗi.
const jobCard = (page) => page.getByRole("region", { name: "Việc nền" });
const jobButton = (page, name) =>
  jobCard(page).getByRole("button", { name, exact: true });
const RUNNING = { phase: "running", item_count: 0, receipt: null, error: null };

async function startExport(page, faults) {
  await installHooks(page);
  await openNewChapter(page);
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);
  for (const fault of faults) await addFault(page, fault);
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
}

test("P-E56 case 1 the Studio keeps following an export while the vault is busy", async ({
  page,
}) => {
  await startExport(page, [
    ...["db.busy", "op.timeout", "db.busy"].map((code, index) => ({
      command: "vaultJobStatus",
      callNumber: index + 1,
      code,
    })),
    { command: "vaultJobStatus", callNumber: 4, hold: true },
  ]);
  await expect.poll(() => heldCount(page)).toBe(1);
  await expect(jobCard(page).getByRole("alert")).toHaveCount(0);
  await expect(jobButton(page, "Hủy")).toBeVisible();
  await releaseHeld(page);
  await expect(jobCard(page)).toContainText("Xong");
  expect(await calls(page, "vaultExport")).toHaveLength(1);
});

test("P-E56 case 1 the Studio stops after ten busy reads and checks the same job on request", async ({
  page,
}) => {
  await startExport(page, [
    { command: "vaultJobStatus", callNumber: 1, replace: RUNNING },
    ...Array.from({ length: 10 }, (_, index) => ({
      command: "vaultJobStatus",
      callNumber: index + 2,
      code: "db.busy",
    })),
  ]);
  await expect(jobButton(page, "Kiểm tra lại")).toBeVisible({
    timeout: 15_000,
  });
  await expect(jobCard(page)).toContainText("Đang chạy");
  await expect(jobCard(page).getByRole("alert")).toContainText("Kho đang bận");
  expect(await calls(page, "vaultJobStatus")).toHaveLength(11);
  await jobButton(page, "Kiểm tra lại").focus();
  await page.keyboard.press("Enter");
  await expect(jobCard(page)).toContainText("Xong");
  expect(
    await page.evaluate(() => document.activeElement === document.body),
  ).toBe(false);
  expect(await calls(page, "vaultExport")).toHaveLength(1);
});

test("P-E56 case 2 a failed cancel in the Studio keeps the job and can be pressed again", async ({
  page,
}) => {
  await startExport(page, [
    { command: "vaultJobStatus", callNumber: 1, replace: RUNNING },
    {
      command: "vaultJobStatus",
      callNumber: 2,
      replace: RUNNING,
      hold: true,
    },
    { command: "vaultJobStatus", callNumber: 3, hold: true },
    { command: "vaultJobCancel", callNumber: 1, code: "db.busy" },
  ]);
  await expect.poll(() => heldCount(page)).toBe(1);
  await jobButton(page, "Hủy").click();
  const alert = jobCard(page).getByRole("alert");
  await expect(alert).toContainText("Kho đang bận");
  await expect(jobCard(page)).toContainText("Đang chạy");
  await releaseHeld(page);
  await expect
    .poll(() => calls(page, "vaultJobStatus").then((l) => l.length))
    .toBe(3);
  await expect(alert).toContainText("Kho đang bận");
  await jobButton(page, "Hủy").click();
  await expect(alert).toHaveCount(0);
  await expect
    .poll(() => calls(page, "vaultJobCancel").then((l) => l.length))
    .toBe(2);
  await releaseHeld(page);
  await expect(jobCard(page)).toContainText("Đã dừng");
});

// Thẻ xuất lỗi (phiếu P-E70, hàng 7).
const exportsOf = (page) => calls(page, "vaultExport");
async function exportWith(page, faults, search = "") {
  await installHooks(page);
  await openNewChapter(page, search);
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(1);
  for (const fault of faults) await addFault(page, fault);
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
}
const failedJob = {
  command: "vaultJobStatus",
  patch: {
    phase: "failed",
    receipt: null,
    error: { code: "io.permission", retry: false, detail: null, fields: null },
  },
};

test("P-E70 an unanswered export is sent again with the same op_id", async ({
  page,
}) => {
  await exportWith(page, [{ command: "vaultExport", code: "op.timeout" }]);
  await expect(jobCard(page)).toContainText("Lỗi");
  await jobButton(page, "Thử lại").click();
  await expect(jobCard(page)).toContainText("Xong");
  const [first, second] = await exportsOf(page);
  expect(second).toEqual(first);
});

test("P-E70 a failed export is retried as a new run of the same chapter", async ({
  page,
}) => {
  await installHooks(page);
  await openNewChapter(page);
  const other = new URL(page.url()).hash;
  await page.keyboard.type("Chương kia.");
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(editor(page)).toBeFocused();
  await expect
    .poll(() => calls(page, "vaultChapterMarkdownGet").then((l) => l.length))
    .toBe(2);
  await addFault(page, failedJob);
  await menuButton(page).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  await expect(jobCard(page)).toContainText("Lỗi");
  // Sang Chương khác rồi mới bấm: vẫn xuất Chương cũ.
  await page.evaluate((hash) => (location.hash = hash), other);
  await expect(editor(page)).toHaveText("Chương kia.");
  await jobButton(page, "Thử lại").click();
  await expect(jobCard(page)).toContainText("Xong");
  const [first, second] = await exportsOf(page);
  expect(second.op_id).not.toBe(first.op_id);
  expect({ ...second, op_id: "" }).toEqual({ ...first, op_id: "" });
});

test("P-E70 changing the folder starts a new run there", async ({ page }) => {
  await exportWith(page, [{ command: "vaultExport", code: "op.timeout" }]);
  await expect(jobCard(page)).toContainText("Lỗi");
  await addFault(page, { command: "vaultFolderPick", replace: null });
  await jobButton(page, "Đổi nơi lưu…").click();
  // Bỏ hộp chọn thì thẻ còn nguyên, chưa gửi gì.
  await expect
    .poll(() => calls(page, "vaultFolderPick").then((l) => l.length))
    .toBe(2);
  await expect(jobButton(page, "Thử lại")).toBeEnabled();
  expect(await exportsOf(page)).toHaveLength(1);
  await jobButton(page, "Đổi nơi lưu…").click();
  await expect(jobCard(page)).toContainText("Xong");
  const [first, second] = await exportsOf(page);
  expect(second.op_id).not.toBe(first.op_id);
  expect(second.replace_existing).toBe(false);
  expect(second.scope).toEqual(first.scope);
});

test("P-E70 after a refused folder picker, retry opens it again", async ({
  page,
}) => {
  await exportWith(page, [
    { command: "vaultFolderPick", code: "io.permission" },
  ]);
  await expect(jobCard(page)).toContainText("Lỗi");
  await jobButton(page, "Thử lại").click();
  await expect(jobCard(page)).toContainText("Xong");
  expect(await calls(page, "vaultFolderPick")).toHaveLength(2);
  expect(await exportsOf(page)).toHaveLength(1);
});

test("P-E70 resending keeps the choice to replace the old file", async ({
  page,
}) => {
  await exportWith(page, [], "?export-conflict=1");
  const dialog = page.getByRole("dialog", { name: "Thay tệp cũ?" });
  await expect(dialog).toBeVisible();
  await addFault(page, { command: "vaultExport", code: "op.timeout" });
  await dialog.getByRole("button", { name: "Thay tệp cũ" }).click();
  await expect(jobCard(page)).toContainText("Lỗi");
  await jobButton(page, "Thử lại").click();
  await expect(jobCard(page)).toContainText("Xong");
  const [, second, third] = await exportsOf(page);
  expect(second.replace_existing).toBe(true);
  expect(third).toEqual(second);
});

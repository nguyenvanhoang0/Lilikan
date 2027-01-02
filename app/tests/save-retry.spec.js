// nhóm: chinh, workspace
// Lưu lỗi thoáng qua thì tự thử lại, và chép được chữ khi chưa lưu được (phiếu P-E93, Bảng ca). Nhịp thử lại và thứ tự
// lượt gửi ở `autosave.test.js`; ở đây kiểm câu trên màn, clipboard và hộp đóng cửa sổ, trên bộ lệnh mẫu với đồng hồ giả.
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";
import { paperName } from "./support/paper-name.js";

const SAMPLE_KEY = "lilikan.sample";
const SAVE_WAIT = PARAMS.luu.tu_luu_lang + 100;
const RETRYING =
  "Phần gõ từ 21:00 đến giờ chưa lưu được. Lilikan đang thử lại.";
const SAVING_STOPPED = "Phần bạn đang viết vẫn được giữ lại trên màn hình.";
const COPIED = "Đã sao chép phần đang viết, gồm chữ chưa lưu";

const writing = (page) => page.locator('.ProseMirror[contenteditable="true"]');
const save = (page) => page.locator("[data-status-save]");
const cause = (page) => page.locator("[data-save-cause]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const writes = (page) => page.evaluate(() => globalThis.lilikanWrites);
// Chữ trên màn lấy sau khi trình soạn chốt từ đang ghép, tức một `setTimeout(0)`.
const letSettle = (page) => page.clock.runFor(50);
const copyFromMenu = async (page, name) => {
  await button(page, "Lệnh của tài liệu").click();
  await page.getByRole("menuitem", { name }).click();
  await letSettle(page);
};
const closeDialog = (page) =>
  page.getByRole("dialog", {
    name: /^(Chưa lưu được|Đã lưu xong) phần đang viết$/,
  });
const requestClose = (page) =>
  page.evaluate(() => globalThis.lilikanSample.requestClose());

// Mọi lượt lưu lỗi với mã này cho tới khi `recover`.
const breakSaves = (page, code) =>
  page.evaluate((code) => {
    globalThis.lilikanSample.faults.push(
      ...Array.from({ length: 200 }, () => ({ command: "edDocSave", code })),
    );
  }, code);
const recover = (page) =>
  page.evaluate(() => {
    globalThis.lilikanSample.faults.length = 0;
  });

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
  await page.addInitScript(() => {
    globalThis.lilikanWrites = [];
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: {
        writeText: async (text) => void globalThis.lilikanWrites.push(text),
      },
    });
  });
});

async function newChapter(page, title, words) {
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type(words);
  await paperName(page).click();
  await page.keyboard.type(title);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
  await expect(save(page)).toContainText("Đã lưu trên máy");
}

// Một Chương đã lưu «Nước lên chậm.»; đồng hồ đứng ở 20:59:58, chỉ chạy khi ca thử cho chạy.
async function openChapter(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Bến đợi", "Nước lên chậm.");
  await freeze(page);
}
async function freeze(page) {
  await page.clock.install({ time: new Date(2026, 11, 24, 20, 59) });
  await page.clock.pauseAt(new Date(2026, 11, 24, 20, 59, 58, 500));
}
async function typeAtEnd(page, text) {
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(text);
}
// Qua lượt lỗi thứ hai: 21:00:00 rồi 21:00:05.
async function failTwice(page) {
  await page.clock.runFor(SAVE_WAIT);
  await page.clock.runFor(PARAMS.luu.thu_lai_khi_loi_dau + 100);
}

test("case 1: the bar says it is trying again, then the text is saved and survives reopening", async ({
  page,
}) => {
  await openChapter(page);
  await breakSaves(page, "db.disk_full");
  await typeAtEnd(page, " Gió");
  await page.clock.runFor(SAVE_WAIT);
  // Một lượt lỗi thoáng qua thì chưa báo.
  await expect(save(page)).toContainText("Đang sửa");
  await expect(cause(page)).toHaveCount(0);
  await page.clock.runFor(PARAMS.luu.thu_lai_khi_loi_dau + 100);
  await expect(save(page)).toContainText(RETRYING);
  await expect(cause(page)).toContainText("Ổ đĩa đã đầy");
  for (let minute = 0; minute < 5; minute += 1) {
    await page.keyboard.type(" đổi");
    await page.clock.runFor(60_000);
  }
  await expect(save(page)).toContainText(RETRYING);
  await recover(page);
  await page.clock.runFor(PARAMS.luu.thu_lai_khi_loi_tran);
  await expect(save(page)).toContainText("Đã lưu trên máy");
  await expect(cause(page)).toHaveCount(0);
  const text = "Nước lên chậm. Gió đổi đổi đổi đổi đổi";
  await expect(writing(page)).toHaveText(text);
  await page.reload();
  await expect(writing(page)).toHaveText(text);
});

test("case 2c: the sentence stands still while saves keep failing", async ({
  page,
}) => {
  await openChapter(page);
  await breakSaves(page, "db.busy");
  await typeAtEnd(page, " Gió");
  await failTwice(page);
  await expect(save(page).getByRole("alert")).toHaveText(RETRYING);
  const sends = async () =>
    (await ipcOf(page).calls()).filter(({ command }) => command === "edDocSave")
      .length;
  const before = await sends();
  await page.evaluate(() => {
    globalThis.lilikanMutations = 0;
    const observer = new MutationObserver((records) => {
      globalThis.lilikanMutations += records.length;
    });
    for (const node of document.querySelectorAll(
      "[data-status-save], [data-save-cause]",
    ))
      observer.observe(node, {
        childList: true,
        subtree: true,
        characterData: true,
      });
  });
  for (let step = 0; step < 24; step += 1) {
    await page.keyboard.type("x");
    await page.clock.runFor(5000);
  }
  expect(await sends()).toBeGreaterThan(before + 2);
  expect(await page.evaluate(() => globalThis.lilikanMutations)).toBe(0);
});

test("case 3: an error that cannot pass names its cause and keeps the retry button", async ({
  page,
}) => {
  await openChapter(page);
  await breakSaves(page, "vault.read_only");
  await typeAtEnd(page, " Gió");
  await page.clock.runFor(SAVE_WAIT);
  await expect(save(page).getByRole("alert")).toHaveText(
    `Chưa lưu được. Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được. ${SAVING_STOPPED}`,
  );
  await expect(button(save(page), "Thử lại")).toBeEnabled();
  await page.clock.runFor(600_000);
  await expect(save(page)).toContainText(SAVING_STOPPED);
  await expect(save(page)).not.toContainText("đang thử lại");
});

test("the cause stays in view while the chapter scrolls, above the find bar", async ({
  page,
}) => {
  await openChapter(page);
  await writing(page).evaluate((dom) => {
    const line = {
      type: "paragraph",
      content: [{ type: "text", text: "Sông dài, đò chậm." }],
    };
    dom.editor.commands.insertContentAt(
      dom.editor.state.doc.content.size,
      Array.from({ length: 80 }, () => line),
    );
  });
  await breakSaves(page, "db.disk_full");
  await typeAtEnd(page, " Gió");
  await failTwice(page);
  await page.keyboard.press("Control+f");
  await page.clock.runFor(1000);
  const area = page.locator("[data-frame-body]");
  await area.evaluate((node) => node.scrollTo(0, node.scrollHeight));
  const top = (await area.boundingBox()).y;
  const causeBox = await cause(page).boundingBox();
  expect(Math.abs(causeBox.y - top)).toBeLessThanOrEqual(2);
  const findBox = await page
    .getByRole("search")
    .or(page.locator(".find-bar"))
    .first()
    .boundingBox();
  expect(findBox.y).toBeGreaterThanOrEqual(causeBox.y + causeBox.height - 1);
});

for (const code of ["db.disk_full", "vault.read_only"]) {
  test(`case 7: ${code}, plain text on screen is copied without the vault`, async ({
    page,
  }) => {
    await openChapter(page);
    await breakSaves(page, code);
    await typeAtEnd(page, " Gió");
    await failTwice(page);
    // Gõ thêm sau lượt lỗi: chép chữ trên màn, không phải bản đã lưu hay bản của lượt lỗi.
    await page.keyboard.type(" đổi chiều.");
    await copyFromMenu(page, "Sao chép văn bản thuần");
    await expect(page.getByText(COPIED, { exact: true })).toBeVisible();
    expect(await writes(page)).toEqual(["Nước lên chậm. Gió đổi chiều."]);
  });
}

test("case 7: a copy that meets the first failure still takes the text along", async ({
  page,
}) => {
  await openChapter(page);
  await breakSaves(page, "db.busy");
  await typeAtEnd(page, " Gió");
  await copyFromMenu(page, "Sao chép văn bản thuần");
  await expect(page.getByText(COPIED, { exact: true })).toBeVisible();
  expect(await writes(page)).toEqual(["Nước lên chậm. Gió"]);
});

test("case 8: Markdown says why it cannot be copied and leaves the clipboard alone", async ({
  page,
}) => {
  await openChapter(page);
  await breakSaves(page, "db.disk_full");
  await typeAtEnd(page, " Gió");
  await failTwice(page);
  await copyFromMenu(page, "Sao chép Markdown");
  await expect(
    page.getByText(
      "Chưa sao chép được Markdown vì phần đang viết chưa lưu được.",
    ),
  ).toBeVisible();
  expect(await writes(page)).toEqual([]);
});

test("case 9: the close question copies the frame that holds the unsaved text and stays open", async ({
  page,
}) => {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Một", "Chữ của Một.");
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Hai", "Chữ của Hai.");
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Một" })
    .first()
    .click();
  await button(page, "Sửa ở đây").click();
  await expect(writing(page)).toHaveText("Chữ của Một.");
  await freeze(page);
  await breakSaves(page, "db.disk_full");
  await typeAtEnd(page, " Chưa lưu.");
  expect(await requestClose(page)).toBe(false);
  expect(await requestClose(page)).toBe(false);
  const dialog = closeDialog(page);
  await expect(dialog).toBeVisible();
  await expect(dialog.locator("footer button")).toHaveText([
    "Đóng và bỏ phần chưa lưu",
    "Tiếp tục viết",
  ]);
  await button(dialog, "Sao chép phần đang viết").click();
  await letSettle(page);
  await expect(dialog.getByRole("status")).toHaveText(COPIED);
  expect(await writes(page)).toEqual(["Chữ của Một. Chưa lưu."]);
  await expect(dialog).toBeVisible();

  // Kho ghi lại được trong lúc hộp còn mở: hộp không còn nói là sẽ mất chữ.
  await recover(page);
  await page.clock.runFor(60_000);
  await expect(dialog).toContainText("Phần vừa sửa đã lưu xong.");
  await expect(button(dialog, "Đóng cửa sổ")).toBeVisible();
  await button(dialog, "Tiếp tục viết").click();
  await expect(dialog).toBeHidden();
  const docs = await page.evaluate(
    (key) => JSON.parse(sessionStorage.getItem(key)).docs,
    SAMPLE_KEY,
  );
  expect(JSON.stringify(docs)).toContain("Chữ của Một. Chưa lưu.");
});

test("case 9: closing after the save went through behind the question keeps every word", async ({
  page,
}) => {
  await openChapter(page);
  await breakSaves(page, "db.disk_full");
  await typeAtEnd(page, " Chưa lưu.");
  expect(await requestClose(page)).toBe(false);
  expect(await requestClose(page)).toBe(false);
  const dialog = closeDialog(page);
  await expect(button(dialog, "Đóng và bỏ phần chưa lưu")).toBeVisible();
  await recover(page);
  await page.clock.runFor(60_000);
  await button(dialog, "Đóng cửa sổ").click();
  await expect(dialog).toBeHidden();
  // Cửa sổ đang đóng: vùng viết vẫn khóa, và lần đóng kế không hỏi lại.
  await expect(page.locator(".ProseMirror")).toHaveAttribute(
    "contenteditable",
    "false",
  );
  expect(await requestClose(page)).toBe(true);
  await page.reload();
  await expect(writing(page)).toHaveText("Nước lên chậm. Chưa lưu.");
});

// Nghiệm thu P-F28 hàng 1 (A19 hình 2e).
test("P-F28 row 1: the close question names the cause and keeps writing by default", async ({
  page,
}) => {
  await openChapter(page);
  await breakSaves(page, "db.disk_full");
  await typeAtEnd(page, " Chưa lưu.");
  expect(await requestClose(page)).toBe(false);
  expect(await requestClose(page)).toBe(false);
  const dialog = page.getByRole("dialog", {
    name: "Chưa lưu được phần đang viết",
    exact: true,
  });
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText("Ổ đĩa đã đầy.");
  // Không vừa nói giữ lại vừa nói sẽ mất.
  await expect(dialog).not.toContainText("vẫn được giữ lại");
  await expect(dialog).toContainText(/phần gõ từ \d{2}:\d{2} đến giờ sẽ mất/);
  await expect(dialog.locator("footer button")).toHaveText([
    "Đóng và bỏ phần chưa lưu",
    "Tiếp tục viết",
  ]);
  const keep = button(dialog, "Tiếp tục viết");
  await expect(keep).toBeFocused();
  // Con trỏ chuột còn ở vùng viết có thể nằm đúng trên nút, khi đó nút có nền rê (Phần 3 ca 1).
  await page.mouse.move(0, 0);
  const [danger, plain, primary, expected] = await Promise.all([
    button(dialog, "Đóng và bỏ phần chưa lưu").evaluate((el) => {
      const { color, borderTopColor, backgroundColor } = getComputedStyle(el);
      return { text: color, line: borderTopColor, fill: backgroundColor };
    }),
    button(dialog, "Sao chép phần đang viết").evaluate(
      (el) => getComputedStyle(el).color,
    ),
    keep.evaluate((el) => getComputedStyle(el).backgroundColor),
    dialog.evaluate((el) => {
      const probe = el.appendChild(document.createElement("i"));
      probe.style.backgroundColor = "var(--color-error)";
      const color = getComputedStyle(probe).backgroundColor;
      probe.remove();
      return color;
    }),
  ]);
  // Kiểu `danger` (P-F42): chữ và viền đỏ, nền trong; nút chính là ô duy nhất tô đặc.
  expect(danger).toEqual({
    text: expected,
    line: expected,
    fill: "rgba(0, 0, 0, 0)",
  });
  expect(new Set([danger.text, plain]).size).toBe(2);
  expect(primary).not.toBe(danger.fill);

  // Focus rơi khỏi hộp rồi bấm đóng lần nữa: về nút chính, không về ×.
  await page.evaluate(() => document.activeElement.blur());
  await expect(keep).not.toBeFocused();
  expect(await requestClose(page)).toBe(false);
  await expect(keep).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(writing(page)).toHaveText("Nước lên chậm. Chưa lưu.");
  await expect(writing(page)).toHaveAttribute("contenteditable", "true");
});

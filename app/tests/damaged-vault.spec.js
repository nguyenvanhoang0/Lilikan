// nhóm: settings, library
// Kho có bản làm việc hỏng: phục hồi đúng kho đó từ bản sao lưu trên máy (phiếu P-G11).
import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const VAULT = "D:\\Viết\\Kho Lilikan";
const button = (page, name) => page.getByRole("button", { name, exact: true });
const RESTORE = "Phục hồi từ bản sao lưu…";
const failedHeading = (page) =>
  page.getByRole("heading", { name: "Chưa mở được kho", exact: true });
const libraryHeading = (page) =>
  page.getByRole("heading", { name: "Thư viện", exact: true });

// Nút «Đóng» ở chân hộp; đầu hộp còn nút × cùng tên.
const closing = (dialog) => button(dialog, "Đóng").last();

async function press(page, mode, name) {
  const target = button(page, name);
  await expect(target).toBeEnabled();
  if (mode === "mouse") return target.click();
  const focused = () =>
    target.evaluate((node) => node === document.activeElement);
  for (let step = 0; step < 20 && !(await focused()); step += 1) {
    await page.keyboard.press("Tab");
  }
  await expect(target).toBeFocused();
  await page.keyboard.press("Enter");
}

// Ca 1, 9: đi hết Mục tiêu. Hộp nói bản sao lưu lúc nào và chữ viết sau đó nằm ở đâu.
for (const mode of ["mouse", "keyboard"]) {
  test(`P-G11 a damaged vault is restored in place by ${mode} (1, 9)`, async ({
    page,
  }) => {
    await page.goto("/?backup-workspace=damaged");
    await expect(failedHeading(page)).toBeVisible();
    await expect(page.getByRole("alert")).toContainText("đã hỏng hoặc mất");
    await expect(button(page, "Mở kho đang có")).toHaveCount(0);
    await press(page, mode, RESTORE);
    const dialog = page.getByRole("dialog");
    await expect(dialog.getByRole("radio")).toHaveCount(3);
    await press(page, mode, "Tiếp");
    await expect(dialog.locator("[data-replace-loss]")).toContainText(
      /chụp lúc .*nằm ở bản cũ, được cất nguyên trên máy/,
    );
    await expect(dialog.getByTitle(VAULT)).toBeVisible();
    await expect(dialog.getByLabel("Tên thư mục kho mới")).toHaveCount(0);
    await press(page, mode, "Phục hồi");
    const done = page.getByRole("dialog", { name: "Đã phục hồi" });
    await expect(done).toContainText("đúng chỗ cũ");
    // Nhật ký được nói như ở lượt phục hồi thường (P-G65).
    await expect(done.locator("dl")).toContainText(
      /Nhật ký cá nhân\s*Đã phục hồi/,
    );
    await expect(done.locator("[data-old-copy]")).toContainText("Bản cũ đã");
    await press(page, mode, "Mở thư mục");
    await closing(done).click();
    await expect(libraryHeading(page)).toBeVisible();
    await expect(page.getByText("Mùa gió chướng").first()).toBeVisible();
  });
}

// Ca 6b: tệp đang bị giữ không phải là hỏng.
test("P-G11 a held workspace offers no restore (6b)", async ({ page }) => {
  await page.goto("/?backup-workspace=busy");
  await expect(failedHeading(page)).toBeVisible();
  await expect(page.getByRole("alert")).toContainText(
    "Một chương trình khác đang giữ tệp của kho",
  );
  await expect(button(page, RESTORE)).toHaveCount(0);
  await expect(button(page, "Thử lại")).toBeVisible();
});

// Ca 6c: kho mở được mà Chương đọc lỗi. Hộp nêu tên Chương; bỏ hộp thì vẫn ở Soạn thảo.
test("P-G11 a chapter that cannot be read leads to the restore (6c)", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByText("Mùa gió chướng").first().click();
  await expect(page).toHaveURL(/#\/story\//);
  const link = page.locator("a[href*='#/studio/']").first();
  const href = await link.getAttribute("href");
  await page.goto(`/?backup-workspace=chapter${href}`);
  // Lỗi mở trang hiện hộp như mọi mã `dialog`; đóng hộp thì lối phục hồi nằm ngay dưới lỗi.
  const failed = page.getByRole("dialog", { name: "Không mở được trang này" });
  await closing(failed).click();
  const notice = page.locator("[data-damaged-chapter]");
  await expect(notice).toContainText("đã hỏng một phần");
  await button(page, RESTORE).click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await expect(dialog).toContainText("Chương đang đọc lỗi: «");
  await expect(dialog).toContainText(
    "Các Chương khác có thể vẫn đọc được ở bản cũ đã cất.",
  );
  await page.keyboard.press("Escape");
  await expect(notice).toBeVisible();

  await button(page, RESTORE).click();
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  const done = page.getByRole("dialog", { name: "Đã phục hồi" });
  await expect(done).toBeVisible();
  await closing(done).click();
  await expect(libraryHeading(page)).toBeVisible();
});

// Ca 6c, 17 §5.2 bất biến kết phiên 1, 2: khung chính đang viết «Hai», khung bên mở «Một» thì báo kho hỏng.
const paneOf = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const written = (page) => paneOf(page, "Hai").locator(".ProseMirror");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const callsOf = async (page, command) =>
  (await ipcOf(page).calls()).filter((call) => call.command === command);

async function writeBesideDamage(page) {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  let damagedDoc = "";
  for (const title of ["Một", "Hai"]) {
    await button(page, "Chương mới").click();
    await expect(page.locator(".ProseMirror")).toBeFocused();
    await page.keyboard.type(`Chữ của ${title}.`);
    await paperName(page).click();
    await page.keyboard.type(title);
    await page.keyboard.press("Enter");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
    if (title === "Hai") break;
    const [opened] = await callsOf(page, "edDocOpen");
    damagedDoc = opened.req.doc_id;
    await page.getByRole("link", { name: /^(← |Về )/ }).click();
  }
  await page.evaluate(
    ({ doc_id, folder }) => {
      const { faults } = globalThis.lilikanSample;
      for (let time = 0; time < 5; time += 1) {
        faults.push({
          command: "edDocOpen",
          code: "io.unreadable",
          match: { doc_id },
        });
        faults.push({
          command: "vaultWorkspaceCheck",
          replace: {
            state: "damaged",
            vault_folder: folder,
            backup: {
              kind: "library",
              generations: [
                {
                  id: "g1",
                  directory: "D:\\Sao lưu\\g1",
                  published_utc_ms: Date.now() - 3_600_000,
                  commit_seq: 9,
                  journal: {
                    status: "present",
                    through_utc_ms: Date.now() - 3_600_000,
                  },
                },
              ],
            },
            other_vault: false,
            workspace_lost: false,
          },
        });
      }
    },
    { doc_id: damagedDoc, folder: VAULT },
  );
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Một" })
    .first()
    .click();
  const failed = page.getByRole("dialog", { name: "Không mở được trang này" });
  await expect(page.locator("[data-damaged-chapter]")).toBeVisible();
  if (await failed.isVisible()) await closing(failed).click();
}

async function typeUnsaved(page) {
  await written(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" CHỮ VỪA GÕ");
}

async function startRestore(page) {
  await button(page, RESTORE).click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
}

const breakSaves = (page, code) =>
  page.evaluate((code) => {
    globalThis.lilikanSample.faults.push(
      ...Array.from({ length: 200 }, () => ({ command: "edDocSave", code })),
    );
  }, code);
const DISCARD = "Phục hồi và bỏ phần chưa lưu";
// Số lượt lưu gửi sau lượt phục hồi duy nhất; `null` khi chưa gửi phục hồi.
async function savesAfterRestore(page) {
  const calls = await ipcOf(page).calls();
  const sent = calls.filter((call) => call.command === "vaultBackupRestore");
  if (sent.length !== 1) return null;
  return calls
    .slice(calls.indexOf(sent[0]))
    .filter((call) => call.command === "edDocSave").length;
}
const lossDialog = (page) =>
  page.getByRole("dialog", { name: "Chưa lưu được phần đang viết" });

// `io.unreadable` làm vòng lưu dừng; `io.disk_full` để nó tự thử lại, nên bỏ phiên phải chặn cả lượt gửi sau.
for (const code of ["io.unreadable", "io.disk_full"]) {
  test(`P-G11 unsaved text beside a damaged chapter is kept until the author drops it: ${code} (6c)`, async ({
    page,
  }) => {
    await writeBesideDamage(page);
    await breakSaves(page, code);
    await typeUnsaved(page);
    await startRestore(page);

    const asked = lossDialog(page);
    await expect(asked).toContainText("sẽ bỏ phần chưa lưu");
    await button(asked, "Ở lại").click();
    await expect(written(page)).toContainText("CHỮ VỪA GÕ");
    await expect(written(page)).toHaveAttribute("contenteditable", "true");
    await expect(page.locator("[data-save-cause]")).toBeVisible();
    expect(await callsOf(page, "vaultBackupRestore")).toHaveLength(0);

    // Lối phục hồi còn đó; đóng hộp hỏi bằng Esc cũng là ở lại.
    await startRestore(page);
    await expect(asked).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(written(page)).toContainText("CHỮ VỪA GÕ");
    expect(await callsOf(page, "vaultBackupRestore")).toHaveLength(0);

    // Kho không bao giờ ghi được nữa thì vẫn có lối đi tiếp.
    await startRestore(page);
    await expect(asked).toBeVisible();
    await button(asked, DISCARD).click();
    await expect(failedHeading(page)).toBeVisible();
    await expect.poll(() => savesAfterRestore(page)).toBe(0);
  });
}

// Ca kề bên: phần không lưu được nằm ở một màn khác, bản văn vẫn ghi được thì không bị bỏ theo.
test("P-G11 dropping another screen's unsaved part still saves the text (6c)", async ({
  page,
}) => {
  await writeBesideDamage(page);
  await page.evaluate(async () => {
    const gate = await import("/src/lib/workspace/pending-saves.ts");
    gate.registerPendingSave(() => Promise.resolve("blocked"));
  });
  await typeUnsaved(page);
  await startRestore(page);
  await button(lossDialog(page), DISCARD).click();
  await expect(failedHeading(page)).toBeVisible();
  await expect.poll(() => savesAfterRestore(page)).toBe(0);
  const saves = await callsOf(page, "edDocSave");
  expect(JSON.stringify(saves.at(-1)?.req.content)).toContain("CHỮ VỪA GÕ");
});

// Cổng rời màn tự hỏi khi một phần không tự lưu được (P-F25): câu hỏi ấy là câu hỏi duy nhất, trả lời xong thì hộp đóng.
const anyQuestion = (page) =>
  page.getByRole("dialog", { name: /khi chưa lưu\?$|^Chưa lưu được phần/ });
const leaveQuestion = (page) =>
  page.getByRole("dialog", { name: "Rời màn khi chưa lưu?" });
const DROP_PART = "Bỏ phần chưa lưu";
const restoreCard = (page) => page.getByRole("region", { name: "Việc nền" });

// Một màn khác còn phần phải hỏi tác giả.
const askAboutPart = (page) =>
  page.evaluate(async () => {
    const gate = await import("/src/lib/workspace/pending-saves.ts");
    gate.registerPendingSave(() => Promise.resolve("ask"));
  });

test("P-G11 a name that cannot be saved is asked about once (6c)", async ({
  page,
}) => {
  await writeBesideDamage(page);
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.push(
      ...Array.from({ length: 50 }, () => ({
        command: "libChapterUpdate",
        code: "io.unreadable",
      })),
    );
  });
  await paperName(page).click();
  await page.keyboard.type("Tên mới");
  await startRestore(page);
  await expect(leaveQuestion(page)).toBeVisible();
  await button(leaveQuestion(page), "Ở lại").click();
  // Ở lại là ở lại: không có câu hỏi thứ hai, chưa gửi phục hồi, lối phục hồi còn đó.
  await expect(button(page, RESTORE)).toBeEnabled();
  await expect(anyQuestion(page)).toHaveCount(0);
  await expect(written(page)).toContainText("Chữ của Hai.");
  expect(await callsOf(page, "vaultBackupRestore")).toHaveLength(0);

  await startRestore(page);
  await button(leaveQuestion(page), DROP_PART).click();
  await expect(failedHeading(page)).toBeVisible();
  await expect(anyQuestion(page)).toHaveCount(0);
  await expect
    .poll(async () => (await callsOf(page, "vaultBackupRestore")).length)
    .toBe(1);
});

test("P-G11 a restore that fails after the question can be retried (6c, bất biến 2)", async ({
  page,
}) => {
  await writeBesideDamage(page);
  await askAboutPart(page);
  await ipcOf(page).fail("vaultBackupRestore", 1, "op.timeout");
  await startRestore(page);
  await button(leaveQuestion(page), DROP_PART).click();
  await expect(restoreCard(page).getByRole("alert")).toBeVisible();
  await expect(anyQuestion(page)).toHaveCount(0);
  await button(restoreCard(page), "Thử lại").click();
  await expect
    .poll(async () => (await callsOf(page, "vaultBackupRestore")).length)
    .toBe(2);
  await expect(anyQuestion(page)).toHaveCount(0);
});

// Ca kề bên: bỏ phần kia rồi mới biết bản văn cũng không lưu được. Đó là chữ khác nên hỏi tiếp, mỗi lúc một hộp.
test("P-G11 text that also cannot be saved is asked about after the part (6c)", async ({
  page,
}) => {
  await writeBesideDamage(page);
  await askAboutPart(page);
  await breakSaves(page, "io.unreadable");
  await typeUnsaved(page);
  await startRestore(page);
  await button(leaveQuestion(page), DROP_PART).click();
  await expect(lossDialog(page)).toBeVisible();
  await expect(anyQuestion(page)).toHaveCount(1);
  await button(lossDialog(page), "Ở lại").click();
  await expect(anyQuestion(page)).toHaveCount(0);
  await expect(written(page)).toContainText("CHỮ VỪA GÕ");
  await expect(written(page)).toHaveAttribute("contenteditable", "true");
  expect(await callsOf(page, "vaultBackupRestore")).toHaveLength(0);

  await startRestore(page);
  await button(leaveQuestion(page), DROP_PART).click();
  await button(lossDialog(page), DISCARD).click();
  await expect(failedHeading(page)).toBeVisible();
  await expect(anyQuestion(page)).toHaveCount(0);
  await expect.poll(() => savesAfterRestore(page)).toBe(0);
});

// Ca kề bên: Alt+F4 lúc hộp đang hỏi thay câu hỏi ấy; ở lại thì lượt phục hồi dừng, không hỏi thêm.
test("P-G11 closing the window replaces the question (6c)", async ({
  page,
}) => {
  await writeBesideDamage(page);
  await askAboutPart(page);
  await startRestore(page);
  await expect(leaveQuestion(page)).toBeVisible();
  await page.evaluate(() => {
    globalThis.closing = globalThis.lilikanSample.requestClose();
  });
  const closingWindow = page.getByRole("dialog", {
    name: "Đóng khi chưa lưu?",
  });
  await expect(closingWindow).toBeVisible();
  await expect(anyQuestion(page)).toHaveCount(1);
  await button(closingWindow, "Ở lại").click();
  await expect(anyQuestion(page)).toHaveCount(0);
  await expect(button(page, RESTORE)).toBeEnabled();
  expect(await callsOf(page, "vaultBackupRestore")).toHaveLength(0);
});

test("P-G11 the restore waits for the text being saved (6c)", async ({
  page,
}) => {
  await writeBesideDamage(page);
  await ipcOf(page).hold("edDocSave");
  await typeUnsaved(page);
  await startRestore(page);
  await expect.poll(async () => (await ipcOf(page).held()).length).toBe(1);
  // Lượt lưu chưa có kết quả: chưa rời Soạn thảo, chưa gửi phục hồi, bấm lần nữa cũng không gửi thêm.
  await expect(written(page)).toHaveAttribute("contenteditable", "false");
  await startRestore(page);
  await expect(written(page)).toContainText("CHỮ VỪA GÕ");
  expect(await callsOf(page, "vaultBackupRestore")).toHaveLength(0);

  const [{ callNumber }] = await ipcOf(page).held();
  await ipcOf(page).release("edDocSave", callNumber);
  await expect(failedHeading(page)).toBeVisible();
  await expect
    .poll(async () => (await callsOf(page, "vaultBackupRestore")).length)
    .toBe(1);
  await expect(lossDialog(page)).toHaveCount(0);
  const saves = await callsOf(page, "edDocSave");
  expect(JSON.stringify(saves.at(-1).req.content)).toContain("CHỮ VỪA GÕ");
});

// Gói hỏng: báo lỗi, màn vẫn còn «Thử lại» và lượt phục hồi quay lại đúng hộp.
test("P-G11 a failed restore keeps the way back (bất biến 2)", async ({
  page,
}) => {
  await page.goto("/?backup-workspace=damaged&backup-corrupt=1");
  await button(page, RESTORE).click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  const card = page.getByRole("region", { name: "Việc nền" });
  // P-F88, ca 1: gói vừa hỏng có nhãn, gói kế được chọn sẵn, và vẫn là lượt thay đúng kho đó.
  for (const tried of [1, 2, 3]) {
    await expect(card.getByRole("alert")).toHaveText(
      "Không đọc được bản sao lưu này.",
    );
    await expect(failedHeading(page)).toBeVisible();
    if (tried === 3) break;
    await button(card, "Chọn bản khác…").click();
    await expect(dialog.getByText("· không đọc được")).toHaveCount(tried);
    await expect(dialog.getByRole("radio").nth(tried)).toBeChecked();
    await button(dialog, "Tiếp").click();
    await expect(dialog.locator("[data-replace-loss]")).toBeVisible();
    await button(dialog, "Phục hồi").click();
  }
  // Hết gói thì tìm ở thư mục khác, cũng cho đúng kho đó.
  await expect(button(card, "Chọn bản khác…")).toHaveCount(0);
  await button(card, "Chọn thư mục khác…").click();
  await expect(card).toHaveCount(0);
  await expect(dialog.getByRole("radio")).toHaveCount(3);
  await button(dialog, "Tiếp").click();
  await expect(dialog.locator("[data-replace-loss]")).toBeVisible();
});

// Gói duy nhất hỏng, nơi tự chọn cũng không có gói nào: hộp nói vì sao và còn lối tìm tiếp.
test("P-F88 looking elsewhere for a damaged vault says when nothing is there (1)", async ({
  page,
}) => {
  await page.goto(
    "/?backup-workspace=damaged&backup-corrupt=1&backup-generations=1&backup-found=none",
  );
  await button(page, RESTORE).click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  const card = page.getByRole("region", { name: "Việc nền" });
  await button(card, "Chọn thư mục khác…").click();
  await expect(dialog.getByRole("alert")).toContainText(
    "Không thấy bản sao lưu",
  );
  await expect(card).toHaveCount(0);
  await expect(button(dialog, "Tìm ở nơi khác…")).toBeEnabled();
});

// Ca 7: nơi tự chọn có gói của kho khác hoặc chỉ có gói Truyện thì nói rõ lối ra, không phục hồi đè.
for (const [found, message] of [
  ["registered", "là của kho khác"],
  ["stories_only", "chỉ có gói của từng Truyện"],
  ["none", "Không thấy bản sao lưu"],
]) {
  test(`P-G11 a place holding ${found} is refused with a way out (7)`, async ({
    page,
  }) => {
    await page.goto(`/?backup-workspace=damaged&backup-found=${found}`);
    await button(page, RESTORE).click();
    const dialog = page.getByRole("dialog");
    await button(dialog, "Tìm ở nơi khác…").click();
    await expect(dialog.getByRole("alert")).toContainText(message);
    // Bản đã tìm thấy lúc đầu vẫn dùng được.
    await expect(dialog.getByRole("radio")).toHaveCount(3);
    await expect(button(dialog, "Tiếp")).toBeEnabled();
  });
}

// Ca 10: nơi sao lưu riêng được giữ, và tác giả được hỏi một dòng.
test("P-G11 the previous backup place is asked about (10)", async ({
  page,
}) => {
  await page.addInitScript(() => {
    sessionStorage.setItem(
      "lilikan.backup-sample",
      JSON.stringify({
        "backup.destination": "E:\\Sao luu",
        "journal.in_backup": true,
      }),
    );
  });
  await page.goto("/?backup-workspace=damaged");
  await button(page, RESTORE).click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  const asked = dialog.locator("[data-previous-destination]");
  await expect(asked).toContainText("Trước đây bạn sao lưu vào E:\\Sao luu");
  await expect(button(asked, "Chọn nơi khác…")).toBeEnabled();
  await button(asked, "Dùng tiếp").click();
  await expect(dialog).toContainText("Kho này sao lưu vào E:\\Sao luu.");
  await expect(asked).toHaveCount(0);
});

for (const width of [1000, 360]) {
  test(
    `P-G11 the restore screens fit at ${width} px`,
    { tag: width === 360 ? [] : "@lap" },
    async ({ page }, info) => {
      await page.setViewportSize({ width, height: 700 });
      await page.goto("/?backup-workspace=damaged");
      await expect(button(page, RESTORE)).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath(`gate-${width}.png`) });
      await button(page, RESTORE).click();
      const dialog = page.getByRole("dialog");
      await button(dialog, "Tiếp").click();
      await expect(button(dialog, "Phục hồi")).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath(`review-${width}.png`) });
      await button(dialog, "Phục hồi").click();
      const done = page.getByRole("dialog", { name: "Đã phục hồi" });
      await expect(closing(done)).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath(`done-${width}.png`) });
      expect(await pageWidth(page)).toBe(width);
    },
  );
}

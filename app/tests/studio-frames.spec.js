// Soạn thảo thật chạy trong tab và khung (phiếu P-B95, Bảng ca), trên bộ lệnh mẫu. Thứ tự lệnh với khung giả ở
// `edit-handover.test.js`; ở đây kiểm cùng các ca trên màn.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";
const FAULTS_KEY = "lilikan.sample.faults";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript((key) => {
    globalThis.lilikanSample = {
      faults: JSON.parse(sessionStorage.getItem(key) ?? "[]"),
      held: [],
      calls: [],
    };
    sessionStorage.removeItem(key);
  }, FAULTS_KEY);
});

const MISSING = "Không tìm thấy mục này.";
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
// Khung theo tên Doc: tên vùng là «Bản chính, đang sửa: Chương 2 · Bến» hoặc tương tự.
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const writing = (scope) => scope.getByRole("textbox", { name: "Vùng viết" });
const text = (page, title) => frame(page, title).locator(".ProseMirror");
const editable = (page, title, value) =>
  expect(text(page, title)).toHaveAttribute("contenteditable", String(value));
const chapterUrl = (page) => page.evaluate(() => location.hash);
const state = (page) =>
  page.evaluate((key) => JSON.parse(sessionStorage.getItem(key)), SAMPLE_KEY);
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const stream = async (page) =>
  (await ipcOf(page).calls()).filter(
    ({ command, req }) =>
      command === "edDocOpen" ||
      (command === "edDocSave" && req.save_kind === "session_end"),
  );

// Một Truyện có các Chương mang tên cho trước, mỗi Chương một đoạn chữ; mở Chương cuối.
async function openStory(page, ...titles) {
  // Hai mươi mốt ca chạy qua nhiều Chương: tạo bằng thao tác thật của tác giả, không dựng kho tay.
  await page.goto("/");
  await button(page, "Truyện mới").click();
  const docs = {};
  for (const title of titles) {
    await button(page, "Chương mới").click();
    await expect(writing(page)).toBeFocused();
    await page.keyboard.type(`Chữ của ${title}.`);
    await page.getByRole("heading", { level: 1 }).getByRole("button").click();
    await page.keyboard.type(title);
    await page.keyboard.press("Enter");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
    docs[title] = await chapterUrl(page);
    if (title !== titles.at(-1))
      await page.getByRole("link", { name: /^← / }).click();
  }
  await expect(writing(page)).toBeVisible();
  return docs;
}

const twoColumns = async (page) => {
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
};
const openBeside = (page, title) =>
  page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: title })
    .first()
    .click();
const takeEdit = (page, title) =>
  button(frame(page, title), "Sửa ở đây").click();

// Bản chính là Chương cuối, Chương trước ở khung bên, chưa đổi quyền.
async function openPair(page, ...before) {
  const docs = await openStory(page, ...before, "Mười một", "Mười hai");
  await twoColumns(page);
  await openBeside(page, "Mười một");
  await expect(text(page, "Mười một")).toHaveText("Chữ của Mười một.");
  return docs;
}

test("case 1: taking the edit right saves the old chapter once before the new one opens", async ({
  page,
}) => {
  await openPair(page);
  await editable(page, "Mười hai", true);
  await editable(page, "Mười một", false);
  const before = (await stream(page)).length;
  await text(page, "Mười hai").click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Vừa gõ.");
  await takeEdit(page, "Mười một");
  await editable(page, "Mười một", true);
  await editable(page, "Mười hai", false);
  const steps = (await stream(page)).slice(before);
  expect(steps.map(({ command }) => command)).toEqual([
    "edDocSave",
    "edDocOpen",
  ]);
  expect(JSON.stringify(steps[0].req.content)).toContain("Vừa gõ.");
  expect(steps[1].req).toMatchObject({ is_main_pane: true });
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Sang đây.");
  await expect(text(page, "Mười một")).toContainText("Sang đây.");

  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.goBack();
  await editable(page, "Mười một", true);
  await editable(page, "Mười hai", false);
  await expect(text(page, "Mười hai")).toContainText("Vừa gõ.");
  await expect(text(page, "Mười một")).toContainText("Sang đây.");
});

const libraryLink = (page) =>
  page.getByRole("link", { name: "Thư viện", exact: true });
const mainTitle = (page) => page.getByRole("heading", { level: 1 });
const role = (page, title) =>
  frame(page, title).locator("section > header .role");
const type = async (page, title, value) => {
  await text(page, title).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(value);
};
const openHash = (page, hash) =>
  page.evaluate((next) => {
    location.hash = next;
  }, hash);
const saved = async (page, hash) => {
  const docId = hash.split("/").at(-1);
  return JSON.stringify((await state(page)).docs[docId].content);
};
const holdEnd = (page) =>
  ipcOf(page).hold("edDocSave", undefined, { save_kind: "session_end" });
const held = async (page, count = 1) => {
  await expect.poll(async () => (await ipcOf(page).held()).length).toBe(count);
  return ipcOf(page).held();
};
const releaseAll = async (page) => {
  for (const { command, callNumber } of await ipcOf(page).held())
    await ipcOf(page).release(command, callNumber);
};
const opensOf = async (page, hash) =>
  (await stream(page)).filter(
    ({ command, req }) =>
      command === "edDocOpen" && req.doc_id === hash.split("/").at(-1),
  );
const requestClose = (page) =>
  page.evaluate(() => {
    globalThis.closeResults = [...(globalThis.closeResults ?? []), "waiting"];
    const at = globalThis.closeResults.length - 1;
    void globalThis.lilikanSample.requestClose().then((value) => {
      globalThis.closeResults[at] = value;
    });
  });
const closeResults = (page) => page.evaluate(() => globalThis.closeResults);
// Mở lại app: tải lại từ đầu, không có địa chỉ, dữ liệu mẫu còn trong tab.
const reopenApp = async (page) => {
  await page.goto("about:blank");
  await page.goto("/");
};

test("case 2: a failed save keeps the edit right and shows the error in the old frame", async ({
  page,
}) => {
  await openPair(page);
  await type(page, "Mười hai", " Chưa lưu.");
  await ipcOf(page).fail("edDocSave", undefined, "io.disk_full", {
    match: { save_kind: "session_end" },
  });
  const before = (await stream(page)).length;
  await takeEdit(page, "Mười một");
  await expect(frame(page, "Mười hai").getByRole("alert")).toBeVisible();
  await expect(frame(page, "Mười một").getByRole("alert")).toHaveCount(0);
  await editable(page, "Mười hai", true);
  await editable(page, "Mười một", false);
  expect(
    (await stream(page)).slice(before).map(({ command }) => command),
  ).toEqual(["edDocSave"]);
  await type(page, "Mười hai", " Viết tiếp.");
  await expect(text(page, "Mười hai")).toContainText("Chưa lưu. Viết tiếp.");
});

test("case 3: a destination that cannot open shows its error and the old frame saves on", async ({
  page,
}) => {
  const docs = await openPair(page);
  await type(page, "Mười hai", " Một.");
  await ipcOf(page).fail("edDocOpen", undefined, "notfound.object", {
    match: { is_main_pane: true },
  });
  await takeEdit(page, "Mười một");
  await expect(frame(page, "Mười một").getByText(MISSING)).toBeVisible();
  await editable(page, "Mười hai", true);
  await type(page, "Mười hai", " Hai.");
  await expect.poll(() => saved(page, docs["Mười hai"])).toContain("Một. Hai.");
});

test("case 4: the last request wins while the save is pending", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1900, height: 800 });
  const docs = await openStory(page, "Mười", "Mười một", "Mười hai");
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Ba cột", exact: true })
    .click();
  await openBeside(page, "Mười một");
  // Chương liền trước đã mở: bản thảo là gợi ý kế, nên Chương mười mở ở khung thứ ba qua địa chỉ.
  await openHash(page, docs["Mười một"]);
  await expect(mainTitle(page)).toHaveText("Mười một");
  await openBeside(page, "Mười");
  await editable(page, "Mười một", true);
  await type(page, "Mười một", " Vừa gõ.");
  await holdEnd(page);
  const before = (await stream(page)).length;
  await takeEdit(page, "Mười hai");
  await held(page);
  await takeEdit(page, /Mười$/);
  await takeEdit(page, /Mười$/);
  await releaseAll(page);
  await editable(page, /Mười$/, true);
  await editable(page, "Mười hai", false);
  await editable(page, "Mười một", false);
  const steps = (await stream(page)).slice(before);
  expect(steps.map(({ command }) => command)).toEqual([
    "edDocSave",
    "edDocOpen",
  ]);
  expect(docs["Mười"]).toContain(steps[1].req.doc_id);
});

test("case 5: a word still being composed is saved whole", async ({ page }) => {
  const docs = await openPair(page);
  await text(page, "Mười hai").click();
  await page.keyboard.press("Control+End");
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.imeSetComposition", {
    text: "chướng",
    selectionStart: 6,
    selectionEnd: 6,
  });
  await takeEdit(page, "Mười một");
  await editable(page, "Mười một", true);
  await expect(text(page, "Mười hai")).toContainText("Mười hai.chướng");
  expect(await saved(page, docs["Mười hai"])).toContain("Mười hai.chướng");
});

test("case 6: making a side frame the main copy moves the address without a new history entry", async ({
  page,
}) => {
  const docs = await openPair(page, "Mười");
  const entries = await page.evaluate(() => history.length);
  await button(frame(page, "Mười một"), "Đặt làm chính").click();
  await expect(role(page, "Mười một")).toHaveText("Chính");
  await expect(mainTitle(page)).toHaveText("Mười một");
  await editable(page, "Mười một", true);
  expect(await chapterUrl(page)).toBe(docs["Mười một"]);
  expect(await page.evaluate(() => history.length)).toBe(entries);

  // Tab khác thì hỏi trước.
  await page.keyboard.press("Control+t");
  await openBeside(page, "Mười");
  await button(frame(page, /Mười$/), "Đặt làm chính").click();
  await button(page.getByRole("dialog"), "Lưu và chuyển").click();
  await expect(role(page, /Mười$/)).toHaveText("Chính");
  await editable(page, /Mười$/, true);
  expect(await chapterUrl(page)).toBe(docs["Mười"]);
  expect(await page.evaluate(() => history.length)).toBe(entries);
  await page.keyboard.press("Control+1");
  await expect(role(page, "Mười một")).toHaveText("Phụ");
});

test("case 7: opening a side frame's chapter from the library goes to that frame as the main copy", async ({
  page,
}) => {
  const docs = await openPair(page);
  await libraryLink(page).click();
  await expect(mainTitle(page)).toHaveText("Thư viện");
  await openHash(page, docs["Mười một"]);
  await expect(role(page, "Mười một")).toHaveText("Chính");
  await expect(role(page, "Mười hai")).toHaveText("Phụ");
  await editable(page, "Mười một", true);
  await expect(page.getByRole("tab")).toHaveCount(1);
});

test("case 8: a chapter that is not open replaces the main copy and leaves the rest alone", async ({
  page,
}) => {
  const docs = await openPair(page, "Mười");
  await libraryLink(page).click();
  await expect(mainTitle(page)).toHaveText("Thư viện");
  await openHash(page, docs["Mười"]);
  await expect(mainTitle(page)).toHaveText("Mười");
  await editable(page, /Mười$/, true);
  await expect(frame(page, "Mười hai")).toHaveCount(0);
  await expect(role(page, "Mười một")).toHaveText("Phụ");
  await expect(page.getByRole("tab")).toHaveCount(1);
});

test("case 9: with no main copy the chapter takes the empty cell", async ({
  page,
}) => {
  const docs = await openPair(page, "Mười");
  await button(
    frame(page, "Mười hai"),
    "Đóng khung Chương 3 · Mười hai",
  ).click();
  await expect(frame(page, "Mười hai")).toHaveCount(0);
  await editable(page, "Mười một", false);
  await openHash(page, docs["Mười"]);
  await expect(role(page, /Mười$/)).toHaveText("Chính");
  await editable(page, /Mười$/, true);
  await expect(role(page, "Mười một")).toHaveText("Phụ");
  await expect(page.getByRole("tab")).toHaveCount(1);
});

test("case 10: a tab with the main copy stays when its save fails", async ({
  page,
}) => {
  await openPair(page);
  await type(page, "Mười hai", " Chưa lưu.");
  await ipcOf(page).fail("edDocSave", undefined, "io.disk_full", {
    match: { save_kind: "session_end" },
  });
  await page.keyboard.press("Control+w");
  const dialog = page.getByRole("dialog");
  await button(dialog, "Lưu và đóng tab").click();
  await expect(frame(page, "Mười hai").getByRole("alert")).toBeVisible();
  await editable(page, "Mười hai", true);
  await expect(text(page, "Mười hai")).toContainText("Chưa lưu.");
  await expect(frame(page, "Mười một")).toBeVisible();
});

test("case 11: closing the window saves the side frame that is being edited", async ({
  page,
}) => {
  const docs = await openPair(page);
  await takeEdit(page, "Mười một");
  await editable(page, "Mười một", true);
  await type(page, "Mười một", " Trước khi đóng.");
  await ipcOf(page).fail("edDocSave", undefined, "io.disk_full", {
    match: { save_kind: "session_end" },
  });
  await requestClose(page);
  await expect.poll(() => closeResults(page)).toEqual([false]);
  await editable(page, "Mười một", true);
  await requestClose(page);
  await expect(page.getByRole("dialog")).toBeVisible();
  await button(page.getByRole("dialog"), "Tiếp tục viết").click();
  await editable(page, "Mười một", true);
  // Lượt tự lưu xong thì đóng được mà không hỏi.
  await expect
    .poll(() => saved(page, docs["Mười một"]))
    .toContain("Trước khi đóng.");
  await requestClose(page);
  await expect.poll(async () => (await closeResults(page)).at(-1)).toBe(true);
});

test("case 13: every frame of a read-only vault stays read-only", async ({
  page,
}) => {
  const docs = await openStory(page, "Mười một", "Mười hai");
  await page.goto("about:blank");
  await page.goto(`/?vault=read-only${docs["Mười hai"]}`);
  await expect(mainTitle(page)).toHaveText("Mười hai");
  await twoColumns(page);
  await openBeside(page, "Mười một");
  for (const title of ["Mười hai", "Mười một"]) {
    await editable(page, title, false);
    await expect(button(frame(page, title), "Sửa ở đây")).toBeDisabled();
  }
  await expect(button(frame(page, "Mười một"), "Đặt làm chính")).toBeDisabled();
});

test("case 14: continue writing opens one tab with one frame at the last place", async ({
  page,
}) => {
  await openPair(page);
  await type(page, "Mười hai", " Cuối.");
  await expect(page.locator(".bar .status")).toHaveText("Đã lưu");
  await expect.poll(async () => (await state(page)).space_point).not.toBeNull();
  await reopenApp(page);
  await expect(writing(page)).toBeFocused();
  await expect(writing(page)).toContainText("Cuối.");
  await expect(page.getByRole("tab")).toHaveCount(1);
  await expect(page.locator("[data-frame]")).toHaveCount(1);
  await expect(page.locator("[data-frame] section > header")).toBeHidden();
  const marks = (await ipcOf(page).calls()).filter(
    ({ command }) => command === "cfgDiagMark",
  );
  expect(JSON.stringify(marks)).toContain("resume_editable");
});

test("case 15: undo survives a tab switch and becoming the main copy", async ({
  page,
}) => {
  await openPair(page);
  await takeEdit(page, "Mười một");
  await editable(page, "Mười một", true);
  await type(page, "Mười một", " Bỏ.");
  await page.keyboard.press("Control+t");
  await expect(page.getByRole("tab")).toHaveCount(2);
  await page.keyboard.press("Control+1");
  await expect(text(page, "Mười một")).toContainText("Bỏ.");
  await button(frame(page, "Mười một"), "Đặt làm chính").click();
  await expect(role(page, "Mười một")).toHaveText("Chính");
  await editable(page, "Mười một", true);
  await text(page, "Mười một").focus();
  await page.keyboard.press("Control+z");
  await expect(text(page, "Mười một")).toHaveText("Chữ của Mười một.");
});

test("case 16: hidden frames read their chapter only when shown", async ({
  page,
}) => {
  const docs = await openPair(page, "Mười");
  // Khung thứ ba ở tab khác.
  await button(frame(page, "Mười một"), "Đặt làm chính").click();
  await expect(mainTitle(page)).toHaveText("Mười một");
  await page.keyboard.press("Control+t");
  await openBeside(page, "Mười");
  await expect(text(page, /Mười$/)).toHaveText("Chữ của Mười.");
  await page.keyboard.press("Control+1");
  await libraryLink(page).click();
  await expect(mainTitle(page)).toHaveText("Thư viện");
  const before = (await opensOf(page, docs["Mười"])).length;
  await page.goBack();
  await editable(page, "Mười một", true);
  await expect(text(page, "Mười hai")).toBeVisible();
  await expect(page.getByRole("tab")).toHaveCount(2);
  expect(await opensOf(page, docs["Mười"])).toHaveLength(before);
  await page.keyboard.press("Control+2");
  await expect(text(page, /Mười$/)).toHaveText("Chữ của Mười.");
  expect(await opensOf(page, docs["Mười"])).toHaveLength(before + 1);
});

test("case 16: eight frames in four tabs come back, and only the visible ones read at once", async ({
  page,
}) => {
  test.slow();
  const titles = [..."ABCDEFGH"].map((letter) => `Bến ${letter}`);
  const docs = await openStory(page, ...titles);
  await twoColumns(page);
  // Ô trống gợi ý Chương liền trước của bản chính: đi lùi từng Chương, mỗi tab hai khung.
  for (const [step, title] of titles.slice(0, -1).reverse().entries()) {
    const newTab = step % 2 === 1;
    if (newTab) await page.keyboard.press("Control+t");
    await openBeside(page, title);
    await expect(text(page, title)).toHaveText(`Chữ của ${title}.`);
    await button(frame(page, title), "Đặt làm chính").click();
    if (newTab) await button(page.getByRole("dialog"), "Lưu và chuyển").click();
    await expect(mainTitle(page)).toHaveText(title);
    await editable(page, title, true);
  }
  await expect(page.getByRole("tab")).toHaveCount(4);
  await expect(page.locator("[data-frame]")).toHaveCount(8);

  await libraryLink(page).click();
  await expect(mainTitle(page)).toHaveText("Thư viện");
  const before = (await stream(page)).length;
  await page.goBack();
  await editable(page, "Bến A", true);
  await expect(text(page, "Bến B")).toHaveText("Chữ của Bến B.");
  await expect(page.getByRole("tab")).toHaveCount(4);
  await expect(page.locator("[data-frame]")).toHaveCount(8);
  const opened = (await stream(page))
    .slice(before)
    .map(({ req }) => req.doc_id);
  expect(opened.toSorted()).toEqual(
    [docs["Bến A"], docs["Bến B"]]
      .map((hash) => hash.split("/").at(-1))
      .toSorted(),
  );
  await expect(
    page.locator('.ProseMirror[contenteditable="true"]'),
  ).toHaveCount(1);
});

test("case 17: a side frame whose chapter is gone shows the error and can be closed", async ({
  page,
}) => {
  const docs = await openPair(page);
  await libraryLink(page).click();
  await expect(mainTitle(page)).toHaveText("Thư viện");
  await ipcOf(page).fail("edDocOpen", undefined, "notfound.object", {
    match: { is_main_pane: false },
  });
  await openHash(page, docs["Mười hai"]);
  await editable(page, "Mười hai", true);
  const gone = frame(page, "Mười một");
  await expect(gone.getByText(MISSING)).toBeVisible();
  await gone.getByRole("button", { name: /^Đóng khung/ }).click();
  await expect(gone).toHaveCount(0);
  await type(page, "Mười hai", " Vẫn viết.");
  await expect(text(page, "Mười hai")).toContainText("Vẫn viết.");
});

for (const whole of [false, true]) {
  test(`case 18: closing the edited side ${whole ? "tab" : "frame"} saves once and returns the right to the main copy`, async ({
    page,
  }) => {
    const docs = await openStory(page, "Mười một", "Mười hai");
    await page.keyboard.press("Control+t");
    await openBeside(page, "Mười một");
    await takeEdit(page, "Mười một");
    await editable(page, "Mười một", true);
    await type(page, "Mười một", " Phụ.");
    const before = (await stream(page)).length;
    if (whole) await page.keyboard.press("Control+w");
    else
      await frame(page, "Mười một")
        .getByRole("button", { name: /^Đóng khung/ })
        .click();
    await expect
      .poll(async () =>
        (await stream(page)).slice(before).map(({ command }) => command),
      )
      .toEqual(["edDocSave", "edDocOpen"]);
    expect(await saved(page, docs["Mười một"])).toContain("Phụ.");
    if (!whole) await page.keyboard.press("Control+1");
    await expect(
      page.locator('.ProseMirror[contenteditable="true"]'),
    ).toHaveText("Chữ của Mười hai.");
  });
}

test("case 19: asking for the old frame again while its save is pending stays there", async ({
  page,
}) => {
  const docs = await openPair(page);
  await type(page, "Mười hai", " Đổi ý.");
  await holdEnd(page);
  const before = (await opensOf(page, docs["Mười một"])).length;
  await takeEdit(page, "Mười một");
  await held(page);
  await takeEdit(page, "Mười hai");
  await releaseAll(page);
  await editable(page, "Mười hai", true);
  await editable(page, "Mười một", false);
  expect(await opensOf(page, docs["Mười một"])).toHaveLength(before);
  await type(page, "Mười hai", " Tiếp.");
  await expect(text(page, "Mười hai")).toContainText("Đổi ý. Tiếp.");
});

test("case 20: keeping on writing after a close request during the move leaves the right in the old frame", async ({
  page,
}) => {
  await openPair(page);
  await type(page, "Mười hai", " Đang chuyển.");
  // Lượt chốt của A bị giữ rồi lỗi, và mọi lượt gửi lại cũng lỗi.
  await ipcOf(page).fail("edDocSave", undefined, "io.disk_full", {
    hold: true,
    match: { save_kind: "session_end" },
  });
  await takeEdit(page, "Mười một");
  await held(page);
  await requestClose(page);
  await releaseAll(page);
  await expect.poll(() => closeResults(page)).toEqual([false]);
  await requestClose(page);
  await button(page.getByRole("dialog"), "Tiếp tục viết").click();
  await editable(page, "Mười hai", true);
  await editable(page, "Mười một", false);
  await type(page, "Mười hai", " Tiếp.");
  await expect(text(page, "Mười hai")).toContainText("Đang chuyển. Tiếp.");
});

// Quyết định TL 28/12: Viết tiếp theo khung đang sửa, địa chỉ vẫn theo bản chính.
for (const closed of [false, true]) {
  test(`continue writing follows the frame edited last${closed ? ", also after that frame was closed" : ""}`, async ({
    page,
  }) => {
    const docs = await openPair(page);
    await takeEdit(page, "Mười một");
    await editable(page, "Mười một", true);
    await type(page, "Mười một", " Gõ sau cùng.");
    expect(await chapterUrl(page)).toBe(docs["Mười hai"]);
    if (closed) {
      await expect(page.locator("[data-frame]")).toHaveCount(2);
      await frame(page, "Mười một")
        .getByRole("button", { name: /^Đóng khung/ })
        .click();
      await expect(page.locator("[data-frame]")).toHaveCount(1);
      await expect(page.locator(".ProseMirror")).toHaveText(
        "Chữ của Mười hai.",
      );
      await expect(page.locator(".ProseMirror")).toHaveAttribute(
        "contenteditable",
        "true",
      );
    }
    await requestClose(page);
    await expect.poll(() => closeResults(page)).toEqual([true]);
    await reopenApp(page);
    await expect(mainTitle(page)).toHaveText("Mười một");
    await expect(writing(page)).toBeFocused();
    await page.keyboard.type(" Nối.");
    await expect(writing(page)).toHaveText(
      "Chữ của Mười một. Gõ sau cùng. Nối.",
    );
    await expect(page.getByRole("tab")).toHaveCount(1);
    await expect(page.locator("[data-frame]")).toHaveCount(1);
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
}

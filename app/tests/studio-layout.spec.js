// nhóm: chinh, studio-tabs
// Soạn thảo nhớ tab và khung khi mở lại app (phiếu P-E68, Bảng ca), trên bộ lệnh mẫu. Dạng lưu và bộ ghi ở
// `saved-layout.test.js`; tệp theo kho ở `src-tauri/src/tests/layout.rs`.
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params";
import { paperName } from "./support/paper-name.js";
import { sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";
const FAULTS_KEY = "lilikan.sample.faults";
const SAMPLE_VAULT = "D:\\Viết\\Kho Lilikan";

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

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const writing = (scope) => scope.getByRole("textbox", { name: "Vùng viết" });
const text = (page, title) => frame(page, title).locator(".ProseMirror");
const editable = (page, title, value) =>
  expect(text(page, title)).toHaveAttribute("contenteditable", String(value));
const role = (page, title) =>
  frame(page, title).locator("section > header .role");
const mainTitle = (page) => page.getByRole("heading", { level: 1 });
const libraryLink = (page) =>
  page.getByRole("link", { name: "Thư viện", exact: true });
const tabs = (page) => page.locator('[data-tab-strip] [role="tab"]');
const selectedTab = (page) =>
  page.locator('[data-tab-strip] [role="tab"][aria-selected="true"]');
const chapterUrl = (page) => page.evaluate(() => location.hash);
const docOf = (hash) => hash.split("/").at(-1);
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const state = (page) =>
  page.evaluate((key) => JSON.parse(sessionStorage.getItem(key)), SAMPLE_KEY);
const change = (page, edit, arg) =>
  page.evaluate(
    ([key, source, value]) => {
      const now = JSON.parse(sessionStorage.getItem(key));
      new Function("state", "arg", source)(now, value);
      sessionStorage.setItem(key, JSON.stringify(now));
    },
    [SAMPLE_KEY, edit, arg],
  );
// Thiết lập «Khôi phục tab khi mở lại» của kho mẫu.
const setRestoreTabs = (page, value) =>
  page.evaluate(
    ([key, stored]) => sessionStorage.setItem(key, stored),
    [
      JSON.stringify([SAMPLE_KEY, SAMPLE_VAULT, "ed.restore_tabs"]),
      JSON.stringify(value),
    ],
  );
// Lỗi đặt sẵn cho lần mở app kế tiếp.
const failNextRun = (page, faults) =>
  page.evaluate(
    ([key, stored]) => sessionStorage.setItem(key, stored),
    [FAULTS_KEY, JSON.stringify(faults)],
  );
// Các tab trong bố cục đã ghi của kho đang mở đầu tiên.
const savedTabs = async (page) => {
  const [layout] = Object.values((await state(page)).layouts ?? {});
  return layout === undefined ? [] : JSON.parse(layout).tabs;
};
const commandsOf = async (page, name) =>
  (await ipcOf(page).calls()).filter(({ command }) => command === name);

const closeApp = async (page) => {
  expect(
    await page.evaluate(() => globalThis.lilikanSample.requestClose()),
  ).toBe(true);
};
// Mở lại app: tải lại từ đầu, không có địa chỉ, dữ liệu mẫu còn trong tab.
const openApp = async (page, search = "") => {
  await page.goto("about:blank");
  await page.goto(`/${search}`);
};
const reopenApp = async (page) => {
  await closeApp(page);
  await openApp(page);
};

const droppedNotice = (page) => page.getByText(/^Không mở lại/);

async function openStory(page, ...titles) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  const docs = {};
  for (const title of titles) {
    await button(page, "Chương mới").click();
    await expect(writing(page)).toBeFocused();
    await page.keyboard.type(`Chữ của ${title}.`);
    await paperName(page).click();
    await page.keyboard.type(title);
    await page.keyboard.press("Enter");
    await expect(mainTitle(page)).toHaveText(title);
    docs[title] = await chapterUrl(page);
    if (title !== titles.at(-1))
      await page.getByRole("link", { name: /^(← |Về )/ }).click();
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
const openBeside = async (page, title) => {
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: title })
    .first()
    .click();
  await expect(text(page, title)).toHaveText(`Chữ của ${title}.`);
};
const takeEdit = async (page, title) => {
  await button(frame(page, title), "Sửa ở đây").click();
  await editable(page, title, true);
};
const type = async (page, title, value) => {
  await text(page, title).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(value);
};

// Bản chính là Mười hai, Mười một ở khung bên, chưa đổi quyền.
async function openPair(page, ...before) {
  const docs = await openStory(page, ...before, "Mười một", "Mười hai");
  await twoColumns(page);
  await openBeside(page, "Mười một");
  return docs;
}

// Như Mục tiêu: ba tab, tab đầu hai khung, tab hai có Mười ba, tab ba trống. Ô trống chỉ gợi ý Chương liền trước, liền
// sau của bản chính.
async function openThreeTabs(page) {
  const docs = await openStory(page, "Mười một", "Mười hai", "Mười ba");
  await page.evaluate((hash) => (location.hash = hash), docs["Mười hai"]);
  await expect(mainTitle(page)).toHaveText("Mười hai");
  await twoColumns(page);
  await openBeside(page, "Mười một");
  await page.keyboard.press("Control+t");
  await openBeside(page, "Mười ba");
  await page.keyboard.press("Control+t");
  await page.keyboard.press("Control+1");
  await expect(tabs(page)).toHaveCount(3);
  return docs;
}

test("case 1: three tabs and both frames come back, with the caret where writing stopped", async ({
  page,
}) => {
  const docs = await openThreeTabs(page);
  await type(page, "Mười hai", " Cuối.");
  await reopenApp(page);
  await expect(tabs(page)).toHaveCount(3);
  await expect(role(page, "Mười hai")).toHaveText("Chính");
  await expect(role(page, "Mười một")).toHaveText("Phụ");
  await editable(page, "Mười hai", true);
  await editable(page, "Mười một", false);
  await expect(text(page, "Mười hai")).toBeFocused();
  await page.keyboard.type(" Nối.");
  await expect(text(page, "Mười hai")).toHaveText(
    "Chữ của Mười hai. Cuối. Nối.",
  );
  expect(await chapterUrl(page)).toBe(docs["Mười hai"]);
  const marks = await commandsOf(page, "cfgDiagMark");
  expect(JSON.stringify(marks)).toContain("resume_editable");
});

test("case 1: opening again writes nothing into the chapters", async ({
  page,
}) => {
  const docs = await openThreeTabs(page);
  await type(page, "Mười hai", " Sau cùng.");
  await closeApp(page);
  const before = (await state(page)).docs;
  await openApp(page);
  await editable(page, "Mười hai", true);
  await closeApp(page);
  const after = (await state(page)).docs;
  for (const hash of Object.values(docs))
    expect(after[docOf(hash)].content).toEqual(before[docOf(hash)].content);
});

test("case 1b: a side frame that was being edited stays a side frame and keeps the right", async ({
  page,
}) => {
  const docs = await openPair(page);
  await takeEdit(page, "Mười một");
  await type(page, "Mười một", " Gõ sau cùng.");
  await reopenApp(page);
  await expect(role(page, "Mười hai")).toHaveText("Chính");
  await expect(role(page, "Mười một")).toHaveText("Phụ");
  await editable(page, "Mười một", true);
  await editable(page, "Mười hai", false);
  await expect(text(page, "Mười một")).toBeFocused();
  await page.keyboard.type(" Nối.");
  await expect(text(page, "Mười một")).toHaveText(
    "Chữ của Mười một. Gõ sau cùng. Nối.",
  );
  expect(await chapterUrl(page)).toBe(docs["Mười hai"]);
});

test("case 1b: the right moved without typing goes back to where writing stopped (P-F39 case 11e)", async ({
  page,
}) => {
  await openPair(page);
  await type(page, "Mười hai", " Điểm ở đây.");
  await takeEdit(page, "Mười một");
  await reopenApp(page);
  await expect(role(page, "Mười hai")).toHaveText("Chính");
  await editable(page, "Mười hai", true);
  await editable(page, "Mười một", false);
  await expect(text(page, "Mười hai")).toBeFocused();
  const marks = await commandsOf(page, "cfgDiagMark");
  expect(JSON.stringify(marks)).toContain("resume_editable");
});

test("a frame the author closed does not come back, though the resume point is still there", async ({
  page,
}) => {
  const docs = await openPair(page);
  await takeEdit(page, "Mười một");
  await type(page, "Mười một", " Gõ sau cùng.");
  await frame(page, "Mười một")
    .getByRole("button", { name: /^Đóng khung/ })
    .click();
  await expect(page.locator("[data-frame]")).toHaveCount(1);
  await expect(page.locator(".ProseMirror")).toHaveAttribute(
    "contenteditable",
    "true",
  );
  // Hai lần mở liền nhau: lần sau cũng phải nhớ điểm không đổi.
  for (let run = 0; run < 2; run += 1) {
    await reopenApp(page);
    await expect(mainTitle(page)).toHaveText("Mười hai");
    await expect(writing(page)).toBeFocused();
    await expect(tabs(page)).toHaveCount(1);
    await expect(page.locator("[data-frame]")).toHaveCount(1);
  }
  expect((await state(page)).space_point.target.doc_id).toBe(
    docOf(docs["Mười một"]),
  );
});

test("saving a version in a frame and closing it does not bring the frame back", async ({
  page,
}) => {
  await openPair(page);
  await takeEdit(page, "Mười một");
  await page.locator('[data-tool-button="versions"]').click();
  const column = page.locator("[data-tool-body]");
  await button(column, "Tạo phiên bản…").click();
  await button(page.getByRole("dialog"), "Tạo phiên bản").click();
  await expect(button(column, "Tạo phiên bản…")).toBeEnabled();
  await editable(page, "Mười một", true);
  await frame(page, "Mười một")
    .getByRole("button", { name: /^Đóng khung/ })
    .click();
  await expect(page.locator("[data-frame]")).toHaveCount(1);
  await editable(page, "Mười hai", true);
  await reopenApp(page);
  await expect(writing(page)).toBeFocused();
  await expect(tabs(page)).toHaveCount(1);
  await expect(page.locator("[data-frame]")).toHaveCount(1);
});

test("a chapter written after the last layout write opens in its own tab with the right", async ({
  page,
}) => {
  const docs = await openPair(page, "Mười");
  await closeApp(page);
  // Tắt ngang: lượt lưu của Mười đã bền, lượt ghi bố cục thì chưa.
  await change(
    page,
    "state.space_point = { ...state.space_point, target: { ...state.space_point.target, doc_id: arg }, caret: null };",
    docOf(docs["Mười"]),
  );
  await openApp(page);
  await expect(tabs(page)).toHaveCount(2);
  await expect(selectedTab(page)).toContainText("Mười");
  await expect(text(page, /Mười$/)).toHaveText("Chữ của Mười.");
  await editable(page, /Mười$/, true);
  await expect(mainTitle(page)).toHaveText("Mười hai");
  expect(await chapterUrl(page)).toBe(docs["Mười hai"]);
  await page.keyboard.press("Control+1");
  await expect(role(page, "Mười hai")).toHaveText("Chính");
  await expect(role(page, "Mười một")).toHaveText("Phụ");
});

test("case 2: a chapter that is gone only takes its own frame, also in a hidden tab", async ({
  page,
}) => {
  const docs = await openThreeTabs(page);
  await type(page, "Mười hai", " Sau cùng.");
  await reopenApp(page);
  await expect(tabs(page)).toHaveCount(3);
  await closeApp(page);
  await failNextRun(
    page,
    ["Mười ba", "Mười một"].map((title) => ({
      command: "libDocPlaceGet",
      code: "notfound.archived",
      match: { doc_id: docOf(docs[title]) },
    })),
  );
  await openApp(page);
  await editable(page, "Mười hai", true);
  await expect(tabs(page)).toHaveCount(2);
  await expect(page.locator("[data-frame]")).toHaveCount(1);
  await expect(droppedNotice(page)).toHaveText(
    "Không mở lại 2 khung vì tài liệu đã vào Lưu trữ hoặc đã xóa.",
  );
  // Lần sau không còn khung nào phải bỏ nên không báo nữa.
  await reopenApp(page);
  await editable(page, "Mười hai", true);
  await expect(droppedNotice(page)).toHaveCount(0);
});

test("case 2b: a chapter that cannot be read for now keeps its frame", async ({
  page,
}) => {
  const docs = await openPair(page);
  await closeApp(page);
  await failNextRun(
    page,
    ["libDocPlaceGet", "edDocOpen"].map((command) => ({
      command,
      code: "db.busy",
      match: { doc_id: docOf(docs["Mười một"]) },
    })),
  );
  await openApp(page);
  await editable(page, "Mười hai", true);
  await expect(page.locator("[data-frame]")).toHaveCount(2);
  await expect(droppedNotice(page)).toHaveCount(0);
  await button(frame(page, "Mười một"), "Thử lại").first().click();
  await expect(text(page, "Mười một")).toHaveText("Chữ của Mười một.");
});

test("case 3: each vault has its own layout", async ({ page }) => {
  const docs = await openPair(page);
  await closeApp(page);
  // Thư mục của kho đầu không còn: chọn kho khác, kho đó chưa có bố cục.
  await openApp(page, "?backup-missing=workspace&backup-picker=other-vault");
  await button(page, "Mở kho khác…").click();
  await expect(mainTitle(page)).toHaveText("Thư viện");
  await page.evaluate((hash) => (location.hash = hash), docs["Mười một"]);
  await expect(mainTitle(page)).toHaveText("Mười một");
  await expect(page.locator("[data-frame]")).toHaveCount(1);
  await reopenApp(page);
  await expect(role(page, "Mười hai")).toHaveText("Chính");
  await expect(role(page, "Mười một")).toHaveText("Phụ");
  expect(Object.keys((await state(page)).layouts)).toHaveLength(2);
});

test("case 4: a sudden stop comes back to the last layout written", async ({
  page,
}) => {
  await openPair(page);
  await expect
    .poll(async () => (await savedTabs(page)).map(({ frames }) => frames), {
      timeout: PARAMS.luu.bo_cuc_gop_ghi + 5000,
    })
    .toEqual([[expect.anything(), expect.anything()]]);
  // Đổi thêm rồi tắt ngay, trước lượt ghi kế tiếp.
  await page.keyboard.press("Control+t");
  await openApp(page);
  await expect(tabs(page)).toHaveCount(1);
  await editable(page, "Mười hai", true);
  await expect(role(page, "Mười một")).toHaveText("Phụ");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("case 6: a layout of a newer app is left alone and the app opens as before", async ({
  page,
}) => {
  await openPair(page);
  await type(page, "Mười hai", " Cuối.");
  await closeApp(page);
  const newer = JSON.stringify({ v: 2, tabs: "?" });
  await change(
    page,
    "for (const id of Object.keys(state.layouts)) state.layouts[id] = arg;",
    newer,
  );
  await openApp(page);
  await expect(writing(page)).toBeFocused();
  await expect(tabs(page)).toHaveCount(1);
  await expect(page.locator("[data-frame]")).toHaveCount(1);
  await twoColumns(page);
  await closeApp(page);
  expect(Object.values((await state(page)).layouts)).toEqual([newer]);
});

test("case 7: a narrower window keeps the tabs and the layout chosen", async ({
  page,
}) => {
  await openThreeTabs(page);
  await closeApp(page);
  const before = await savedTabs(page);
  await page.setViewportSize({ width: 760, height: 800 });
  await openApp(page);
  await expect(writing(page).first()).toBeFocused();
  await closeApp(page);
  const layouts = (saved) =>
    saved.map(({ layout, frames }) => [layout, frames.length]);
  expect(before).toHaveLength(3);
  expect(layouts(await savedTabs(page))).toEqual(layouts(before));
  await page.setViewportSize({ width: 1440, height: 800 });
  await openApp(page);
  await expect(role(page, "Mười hai")).toHaveText("Chính");
  await expect(role(page, "Mười một")).toHaveText("Phụ");
});

test("case 8: changing the layout saves no chapter", async ({ page }) => {
  await openPair(page);
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  const before = (await commandsOf(page, "edDocSave")).length;
  for (let turn = 0; turn < 5; turn += 1) {
    await page.keyboard.press("Control+t");
    await page.keyboard.press("Control+w");
  }
  await expect
    .poll(async () => (await commandsOf(page, "edLayoutSet")).length)
    .toBeGreaterThan(0);
  expect(await commandsOf(page, "edDocSave")).toHaveLength(before);
});

test("case 9: with the setting off the app opens as before but still remembers", async ({
  page,
}) => {
  await openPair(page);
  await type(page, "Mười hai", " Cuối.");
  await closeApp(page);
  await setRestoreTabs(page, false);
  await openApp(page);
  await expect(writing(page)).toBeFocused();
  await expect(tabs(page)).toHaveCount(1);
  await expect(page.locator("[data-frame]")).toHaveCount(1);
  await twoColumns(page);
  await openBeside(page, "Mười một");
  await closeApp(page);
  await setRestoreTabs(page, true);
  await openApp(page);
  await expect(role(page, "Mười một")).toHaveText("Phụ");
});

test("case 9b: a read-only vault remembers and comes back too", async ({
  page,
}) => {
  await openPair(page);
  await closeApp(page);
  await openApp(page, "?vault=read-only");
  await expect(role(page, "Mười một")).toHaveText("Phụ");
  await editable(page, "Mười hai", false);
  await page.keyboard.press("Control+t");
  await closeApp(page);
  await openApp(page, "?vault=read-only");
  await expect(tabs(page)).toHaveCount(2);
});

test("case 10 and 11: hidden tabs are named at once and only read when shown", async ({
  page,
}) => {
  const docs = await openThreeTabs(page);
  await type(page, "Mười hai", " Sau cùng.");
  await closeApp(page);
  // Đổi tên khi tab đó không mở: tên trong tệp đã cũ.
  await change(
    page,
    "for (const chapter of state.chapters) if (chapter.doc_id === arg) chapter.title = 'Mười ba mới';",
    docOf(docs["Mười ba"]),
  );
  await openApp(page);
  await editable(page, "Mười hai", true);
  await expect(tabs(page).nth(1)).toContainText("Mười ba mới");
  const opened = (await commandsOf(page, "edDocOpen")).map(
    ({ req }) => req.doc_id,
  );
  expect(opened).not.toContain(docOf(docs["Mười ba"]));
  expect(new Set(opened)).toEqual(
    new Set([docOf(docs["Mười một"]), docOf(docs["Mười hai"])]),
  );
  await page.keyboard.press("Control+2");
  await expect(text(page, "Mười ba")).toHaveText("Chữ của Mười ba.");
});

test("after coming back, opening a chapter follows the author's click", async ({
  page,
}) => {
  const docs = await openPair(page, "Mười");
  await reopenApp(page);
  await editable(page, "Mười hai", true);
  await libraryLink(page).click();
  await expect(mainTitle(page)).toHaveText("Thư viện");
  await page.evaluate((hash) => (location.hash = hash), docs["Mười"]);
  await expect(mainTitle(page)).toHaveText("Mười");
  await expect(role(page, /Mười$/)).toHaveText("Chính");
  await expect(role(page, "Mười một")).toHaveText("Phụ");
});

// ---------- chỗ đang đọc ----------

const PARAGRAPHS = 40;
const body = (page, title) => frame(page, title).locator("[data-frame-body]");
// Tên bài trên giấy của khung không phải khung Chính.
const paperTitle = (page, title) => frame(page, title).locator(".paper h2");
// Bài dài của một Chương, ghi thẳng vào kho mẫu khi app đã đóng; mỗi đoạn có mã riêng.
const fillChapter = (page, hash, paragraphs = PARAGRAPHS) =>
  change(
    page,
    `state.docs[arg.doc].content.content = Array.from({ length: arg.paragraphs }, (_, index) => ({
      type: "paragraph",
      attrs: { id: "p" + (index + 1) },
      content: [{ type: "text", text: "Đoạn " + (index + 1) + ". " + "Chữ kể chuyện dài. ".repeat(30) }],
    }));`,
    { doc: docOf(hash), paragraphs },
  );
// Đoạn đầu tiên còn thấy ở mép trên của khung và phần đã cuộn qua của nó.
const readingAt = (page, title) =>
  body(page, title).evaluate((area) => {
    const edge = area.getBoundingClientRect().top;
    const block = [...area.querySelectorAll(".ProseMirror > [data-id]")].find(
      (item) => item.getBoundingClientRect().bottom > edge + 1,
    );
    return {
      block: block.dataset.id,
      past: Math.round(edge - block.getBoundingClientRect().top),
    };
  });
const readAt = async (page, title, id, past) => {
  await body(page, title).evaluate(
    (area, [block, offset]) => {
      const { top } = area
        .querySelector(`[data-id="${block}"]`)
        .getBoundingClientRect();
      area.scrollTop += top - area.getBoundingClientRect().top + offset;
    },
    [id, past],
  );
  await expect.poll(() => readingAt(page, title)).toEqual({ block: id, past });
  // Sự kiện cuộn tới app ở khung hình kế: máy chậm mà đóng app hay đổi màn trước đó thì app chưa biết chỗ mới.
  await page.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );
};
const expectReading = async (page, title, id, past) => {
  await expect(text(page, title).locator(`[data-id="${id}"]`)).toBeAttached();
  // Đầu giấy hiện sau chữ và đẩy chữ xuống: chờ nó rồi mới đo.
  await expect(paperTitle(page, title)).toBeVisible();
  await expect
    .poll(async () => {
      const now = await readingAt(page, title);
      return now.block === id && Math.abs(now.past - past) <= 1;
    })
    .toBe(true);
};

// Mười hai đang sửa, Mười một ở khung bên dài bốn mươi đoạn, đang đọc ở đoạn 11.
async function openReading(page) {
  const docs = await openPair(page);
  await closeApp(page);
  await fillChapter(page, docs["Mười một"]);
  await openApp(page);
  await editable(page, "Mười hai", true);
  await expect(
    text(page, "Mười một").locator('[data-id="p40"]'),
  ).toBeAttached();
  await readAt(page, "Mười một", "p11", 30);
  return docs;
}

test("case 12: a side frame comes back to the paragraph being read", async ({
  page,
}) => {
  const docs = await openReading(page);
  for (const place of ["#/library", "#/p/wiki", "#/settings"]) {
    await page.evaluate((hash) => (location.hash = hash), place);
    await expect(page.locator("[data-frame]")).toHaveCount(0);
    await page.evaluate((hash) => (location.hash = hash), docs["Mười hai"]);
    await expectReading(page, "Mười một", "p11", 30);
  }
  await reopenApp(page);
  await expectReading(page, "Mười một", "p11", 30);
  await editable(page, "Mười hai", true);
  await expect(text(page, "Mười hai")).toBeFocused();
  // Đọc tiếp ở tab ẩn rồi mở lại cũng không về chỗ cũ.
  await readAt(page, "Mười một", "p20", 0);
  await page.keyboard.press("Control+t");
  await page.keyboard.press("Control+1");
  await expectReading(page, "Mười một", "p20", 0);
});

test("case 12: a read-only vault also comes back to the paragraph being read", async ({
  page,
}) => {
  await openReading(page);
  await closeApp(page);
  await openApp(page, "?vault=read-only");
  await expectReading(page, "Mười một", "p11", 30);
  await readAt(page, "Mười một", "p25", 10);
  await closeApp(page);
  await openApp(page, "?vault=read-only");
  await expectReading(page, "Mười một", "p25", 10);
});

test("case 12: a paragraph that is gone opens the chapter at the top", async ({
  page,
}) => {
  const docs = await openReading(page);
  await closeApp(page);
  await fillChapter(page, docs["Mười một"], 10);
  await openApp(page);
  await expect(
    text(page, "Mười một").locator('[data-id="p10"]'),
  ).toBeAttached();
  await expect(paperTitle(page, "Mười một")).toBeVisible();
  expect(await body(page, "Mười một").evaluate((area) => area.scrollTop)).toBe(
    0,
  );
});

test("case 12: the frame being edited follows the caret, not the place read", async ({
  page,
}) => {
  const docs = await openStory(page, "Mười hai");
  await closeApp(page);
  await fillChapter(page, docs["Mười hai"]);
  await openApp(page);
  await editable(page, "Mười hai", true);
  await text(page, "Mười hai").locator('[data-id="p3"]').click();
  await page.keyboard.press("End");
  await page.keyboard.type(" Nối.");
  await readAt(page, "Mười hai", "p30", 0);
  await reopenApp(page);
  await expect(text(page, "Mười hai")).toBeFocused();
  await expect(
    text(page, "Mười hai").locator('[data-id="p3"]'),
  ).toBeInViewport();
});

test("the switch in Settings decides whether tabs come back", async ({
  page,
}) => {
  await openPair(page);
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  await page
    .locator("[data-settings-general] nav button")
    .filter({ hasText: "Soạn thảo" })
    .click();
  await expect(page.locator('[data-setting="restore_tabs"]')).toBeVisible();
  const toggle = page.getByRole("switch", {
    name: "Khôi phục tab khi mở lại",
    exact: true,
  });
  await expect(toggle).toHaveAttribute("aria-checked", "true");
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-checked", "false");
  await reopenApp(page);
  await expect(writing(page)).toBeFocused();
  await expect(page.locator("[data-frame]")).toHaveCount(1);
  // Tìm được trong Cài đặt, và bật lại là dùng được ngay.
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  await page.getByLabel("Tìm trong Cài đặt").fill("khoi phuc tab");
  await page.locator(".results button").click();
  await expect(toggle).toBeFocused();
  await page.keyboard.press("Space");
  await expect(toggle).toHaveAttribute("aria-checked", "true");
});

// Ca 11d đến 11g của phiếu P-F39: mở lại vào đúng Chương có lần sửa đã lưu sau cùng.
const quickOpen = async (page, title) => {
  await page.keyboard.press("Control+p");
  await page.keyboard.type(title);
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText(title);
  await page.keyboard.press("Enter");
  await expect(mainTitle(page)).toHaveText(title);
};

test("P-F39 case 11d: a chapter only looked at in the main frame gives it back after relaunch", async ({
  page,
}) => {
  const docs = await openStory(page, "Mười một", "Mười hai");
  await quickOpen(page, "Mười một");
  // Hai lần mở liền nhau: lần sau cũng như lần đầu.
  for (let run = 0; run < 2; run += 1) {
    await reopenApp(page);
    await expect(mainTitle(page)).toHaveText("Mười hai");
    await expect(writing(page)).toBeFocused();
    await expect(tabs(page)).toHaveCount(1);
    await expect(page.locator("[data-frame]")).toHaveCount(1);
    expect(await chapterUrl(page)).toBe(docs["Mười hai"]);
  }
  await page.keyboard.type("Nối. ");
  await expect(writing(page)).toContainText("Nối.");
});

test("P-F39 case 11d: looking at two chapters in a row still gives the written one back", async ({
  page,
}) => {
  await openStory(page, "Mười", "Mười một", "Mười hai");
  await quickOpen(page, "Mười một");
  await page
    .getByRole("link", { name: "Thư viện", exact: true })
    .first()
    .click();
  await expect(mainTitle(page)).toHaveText("Thư viện");
  await page.goBack();
  await expect(mainTitle(page)).toHaveText("Mười một");
  await quickOpen(page, "Mười");
  await reopenApp(page);
  await expect(mainTitle(page)).toHaveText("Mười hai");
  await expect(writing(page)).toBeFocused();
  await expect(tabs(page)).toHaveCount(1);
});

test("P-F39 case 11h: a chapter whose tab the author closed does not come back", async ({
  page,
}) => {
  const docs = await openStory(page, "Mười một", "Mười hai");
  await page.keyboard.press("Control+w");
  await button(page.locator("dialog[open]"), "Lưu và đóng tab").click();
  await expect(page.locator("[data-frame]")).toHaveCount(0);
  await page.evaluate((hash) => (location.hash = hash), docs["Mười một"]);
  await expect(mainTitle(page)).toHaveText("Mười một");
  await reopenApp(page);
  await expect(mainTitle(page)).toHaveText("Mười một");
  await expect(tabs(page)).toHaveCount(1);
  await expect(page.locator("[data-frame]")).toHaveCount(1);
});

test("P-F39 case 11e: a chapter only looked at in another tab stays there, read-only", async ({
  page,
}) => {
  await openStory(page, "Mười một", "Mười hai");
  await page.keyboard.press("Control+t");
  await openBeside(page, "Mười một");
  await expect(selectedTab(page)).toContainText("Mười một");
  await reopenApp(page);
  await expect(tabs(page)).toHaveCount(2);
  await expect(selectedTab(page)).toContainText("Mười hai");
  await expect(text(page, "Mười hai")).toBeFocused();
  await page.keyboard.press("Control+2");
  await expect(text(page, "Mười một")).toHaveText("Chữ của Mười một.");
  await editable(page, "Mười một", false);
});

test("P-F39 case 11f: once the other chapter is edited it is the one that opens", async ({
  page,
}) => {
  await openStory(page, "Mười một", "Mười hai");
  await quickOpen(page, "Mười một");
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Gõ.");
  await reopenApp(page);
  await expect(mainTitle(page)).toHaveText("Mười một");
  await expect(writing(page)).toBeFocused();
  await expect(tabs(page)).toHaveCount(1);
});

test("P-F39 case 11g: with the setting off only the chapter being written opens", async ({
  page,
}) => {
  await openStory(page, "Mười một", "Mười hai");
  await setRestoreTabs(page, false);
  await quickOpen(page, "Mười một");
  await reopenApp(page);
  await expect(mainTitle(page)).toHaveText("Mười hai");
  await expect(tabs(page)).toHaveCount(1);
});

test("P-F39 case 11g: a replaced chapter that went to the archive is not brought back", async ({
  page,
}) => {
  const docs = await openStory(page, "Mười một", "Mười hai");
  await quickOpen(page, "Mười một");
  // Lõi trả điểm về bài đang ở khung Chính, kèm lý do (P-F20).
  await closeApp(page);
  const reason = {
    code: "notfound.archived",
    retry: false,
    detail: null,
    fields: null,
  };
  const point = {
    ...(await state(page)).space_point,
    target: {
      ...(await state(page)).space_point.target,
      doc_id: docOf(docs["Mười một"]),
    },
    caret: null,
  };
  const patch = {
    point,
    reason,
    point_source: "main_pane",
    lost_archive_item: { kind: "chapter", id: "ch12" },
  };
  await failNextRun(page, [
    { command: "edResumeGet", patch },
    { command: "edResumeGet", patch },
    {
      command: "libDocPlaceGet",
      code: "notfound.archived",
      match: { doc_id: docOf(docs["Mười hai"]) },
    },
  ]);
  await openApp(page);
  await expect(mainTitle(page)).toHaveText("Mười một");
  await expect(page.locator("[data-resume-notice]")).toContainText(
    "đã vào Lưu trữ nên Lilikan mở",
  );
  await expect(tabs(page)).toHaveCount(1);
  await expect(page.locator("[data-frame]")).toHaveCount(1);
});

// nhóm: search, studio-tabs
// Kết quả Tìm kiếm mở cạnh Chương đang viết (phiếu P-F39, Bảng ca), trên bộ lệnh mẫu qua cầu Tauri giả.
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";
import { desktopShell } from "./support/search-shell.js";

const STORY = "#/story/00000000-0000-0000-0000-000000000010";
const WIDE = { width: 1440, height: 800 };
const NARROW = { width: 1100, height: 760 };
const WIDEST = { width: 1920, height: 1000 };

test.beforeEach(async ({ page }) => {
  await page.setViewportSize(WIDE);
  await page.addInitScript(installSampleHook);
  await page.addInitScript(desktopShell);
});

const railLink = (page, name) =>
  page
    .getByRole("navigation", { name: "Điều hướng chính" })
    .getByRole("link", { name, exact: true });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const title = (page) => page.getByRole("heading", { level: 1 });
const hash = (page) => page.evaluate(() => location.hash);
const query = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const frames = (page) =>
  page.locator("[data-panel]:not([inert]) [data-frame]:not([inert])");
const frameOf = (page, name) =>
  frames(page).filter({
    has: page.locator("section > header .name", { hasText: name }),
  });
const text = (page, name) => frameOf(page, name).locator(".tiptap");
const back = (page) => page.getByRole("link", { name: /đang viết$/ });
const tabs = (page) => page.locator('[data-tab-strip] [role="tab"]');
const go = (page, address) =>
  page.evaluate((next) => {
    location.hash = next;
  }, address);
const editable = (locator, value) =>
  expect(locator).toHaveAttribute("contenteditable", String(value));

async function newChapter(page, name, words) {
  await go(page, STORY);
  await expect(title(page)).toHaveText("Mùa gió chướng");
  await button(page, "Chương mới").click();
  const writing = page.locator(
    '[data-panel]:not([inert]) .tiptap[contenteditable="true"]',
  );
  await expect(writing).toBeFocused();
  await page.keyboard.type(words);
  await paperName(page).click();
  await page.keyboard.type(name);
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText(name);
  return hash(page);
}

const docOf = (address) => address.split("/").at(-1);

// Các Chương để tìm, rồi «Màu mắt» là Chương đang viết với con trỏ ngay trước «nâu».
async function setUp(page, ...others) {
  await page.goto("/");
  const docs = {};
  for (const name of others)
    docs[name] = await newChapter(page, name, `Chữ của ${name}.`);
  docs.home = await newChapter(page, "Màu mắt", "Mắt Hạnh màu nâu.");
  const writing = page.locator('.tiptap[contenteditable="true"]');
  await writing.focus();
  await page.keyboard.press("Control+End");
  for (let step = 0; step < "nâu.".length; step += 1)
    await page.keyboard.press("ArrowLeft");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  return docs;
}

// Tìm rồi mở một đoạn khớp của `address`; mỗi lượt một câu để màn không dùng lại kết quả trước.
let asked = 0;
async function openResult(page, address, found = {}) {
  await page.evaluate(
    ([doc_id, more]) => {
      window.searchFound = {
        ...window.searchFound,
        revision_id: undefined,
        old: undefined,
        ...more,
        doc_id,
      };
    },
    [docOf(address), found],
  );
  await railLink(page, "Tìm kiếm").click();
  asked += 1;
  await query(page).fill(`Hạnh ${asked}`);
  await button(
    page.getByRole("region", { name: "Xem nhanh", exact: true }),
    "Mở ở đoạn này",
  ).click();
  await expect.poll(() => hash(page)).toMatch(/^#\/studio\//);
}

const caretText = (locator) =>
  locator.evaluate(() => {
    const at = getSelection();
    return at?.anchorNode?.textContent?.slice(0, at.anchorOffset) ?? null;
  });

test("goal: by keyboard only, read the result beside the chapter and write on", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await page.evaluate((doc_id) => {
    window.searchFound = { ...window.searchFound, doc_id };
  }, docOf(docs["Sương"]));
  await page.keyboard.press("Control+Shift+f");
  await expect(query(page)).toBeFocused();
  await page.keyboard.insertText("Hạnh");
  const open = button(
    page.getByRole("region", { name: "Xem nhanh", exact: true }),
    "Mở ở đoạn này",
  );
  await expect(open).toBeVisible();
  const reached = () =>
    open.evaluate((node) => node === node.ownerDocument.activeElement);
  for (let step = 0; step < 60 && !(await reached()); step += 1)
    await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(
    frameOf(page, "Sương").locator("[data-frame-body]"),
  ).toBeFocused();
  // F6 đi vòng qua các vùng rồi về khung đang viết.
  for (let step = 0; step < 12; step += 1) {
    await page.keyboard.press("F6");
    if (
      await text(page, "Màu mắt").evaluate(
        (node) => node === node.ownerDocument.activeElement,
      )
    )
      break;
  }
  await page.keyboard.type("XX");
  await expect(text(page, "Màu mắt")).toHaveText("Mắt Hạnh màu XXnâu.");
  await expect(text(page, "Sương")).toHaveText("Chữ của Sương.");
});

test("row 5: the result opens read-only beside the chapter being written", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await openResult(page, docs["Sương"]);
  await expect(frames(page)).toHaveCount(2);
  await expect(text(page, "Sương")).toHaveText("Chữ của Sương.");
  await editable(text(page, "Sương"), false);
  await editable(text(page, "Màu mắt"), true);
  await expect(title(page)).toHaveText("Màu mắt");
  await expect.poll(() => hash(page)).toBe(docs.home);
  // Đúng đoạn khớp, và vùng chữ bên cạnh gõ tiếp được ở con trỏ cũ.
  await expect(text(page, "Sương").locator(".find-current")).toHaveText("ủa ");
  await expect(
    frameOf(page, "Sương").locator("[data-frame-body]"),
  ).toBeFocused();
  await railLink(page, "Trở lại vùng viết").click();
  await expect(text(page, "Màu mắt")).toBeFocused();
  await page.keyboard.type("XX");
  await expect(text(page, "Màu mắt")).toHaveText("Mắt Hạnh màu XXnâu.");
});

test("case 2: five results in a row keep two frames, the side one with the last", async ({
  page,
}) => {
  const names = ["Sương", "Đò", "Nắng", "Nước", "Sóng"];
  const docs = await setUp(page, ...names);
  for (const name of names) {
    await openResult(page, docs[name]);
    await expect(text(page, name)).toHaveText(`Chữ của ${name}.`);
    await expect(frames(page)).toHaveCount(2);
  }
  await expect(tabs(page)).toHaveCount(1);
  await expect(title(page)).toHaveText("Màu mắt");
});

test("row 2: a result in the chapter being written goes to the match and can go back", async ({
  page,
}) => {
  const docs = await setUp(page);
  await openResult(page, docs.home);
  await expect(frames(page)).toHaveCount(1);
  const writing = page.locator('.tiptap[contenteditable="true"]');
  await expect(writing).toBeFocused();
  await expect.poll(() => caretText(writing)).toBe("Mắt H");
  const spot = button(page, "← Về chỗ đang viết");
  await spot.click();
  await expect(writing).toBeFocused();
  await expect(spot).toHaveCount(0);
  await page.keyboard.type("XX");
  await expect(writing).toHaveText("Mắt Hạnh màu XXnâu.");
});

test("row 3: a chapter open in another tab is shown there, with a way back", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await page.keyboard.press("Control+t");
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Sương" })
    .first()
    .click();
  await expect(text(page, "Sương")).toHaveText("Chữ của Sương.");
  await page.keyboard.press("Control+1");
  await openResult(page, docs["Sương"]);
  await expect(tabs(page)).toHaveCount(2);
  await expect(tabs(page).nth(1)).toHaveAttribute("aria-selected", "true");
  await editable(text(page, "Sương"), false);
  await back(page).click();
  await expect(tabs(page).first()).toHaveAttribute("aria-selected", "true");
  await expect(page.locator(".tiptap:focus")).toHaveText("Mắt Hạnh màu nâu.");
});

test("row 1b and case 3: an old revision opens beside, and its main version changes only that frame", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await openResult(page, docs["Sương"], { old: "Chữ cũ của Sương." });
  await expect(frames(page)).toHaveCount(2);
  const side = frameOf(page, "Sương");
  await expect(side.getByText("Đang mở mốc cũ")).toBeVisible();
  await expect(side.locator(".tiptap")).toHaveText("Chữ cũ của Sương.");
  await editable(text(page, "Màu mắt"), true);
  await button(side, "Mở bản chính hiện tại").click();
  await expect(side.locator(".tiptap")).toHaveText("Chữ của Sương.");
  await expect(side.getByText("Đang mở mốc cũ")).toHaveCount(0);
  await editable(side.locator(".tiptap"), false);
  await editable(text(page, "Màu mắt"), true);
  await expect(title(page)).toHaveText("Màu mắt");
});

test("row 1b: an old revision of the chapter being written leaves its frame alone", async ({
  page,
}) => {
  const docs = await setUp(page);
  await openResult(page, docs.home, { old: "Mắt Hạnh màu đen." });
  await expect(frames(page)).toHaveCount(2);
  const old = frames(page).filter({ hasText: "Đang mở mốc cũ" });
  await expect(old.locator(".tiptap")).toHaveText("Mắt Hạnh màu đen.");
  const writing = page.locator('.tiptap[contenteditable="true"]');
  await expect(writing).toHaveText("Mắt Hạnh màu nâu.");
});

// Hàng 1b rồi hàng 8: hết chỗ thì mốc cũ của chính Chương đang viết thay chỗ nó, hai khung cùng Doc và cùng địa chỉ.
for (const way of ["the link beside the title", "the rail"]) {
  test(`rows 1b and 8: at 1100 px an old revision of the chapter being written gives way from ${way}`, async ({
    page,
  }) => {
    await page.setViewportSize(NARROW);
    const docs = await setUp(page);
    await openResult(page, docs.home, { old: "Mắt Hạnh màu đen." });
    await expect(frames(page)).toHaveCount(1);
    const writing = page.locator(".tiptap");
    await expect(writing).toHaveText("Mắt Hạnh màu đen.");
    await editable(writing, false);
    await expect(back(page)).toHaveText(/^← Về Chương \d+ đang viết$/);
    await (
      way === "the rail" ? railLink(page, "Trở lại vùng viết") : back(page)
    ).click();
    await expect(writing).toHaveText("Mắt Hạnh màu nâu.");
    await expect(writing).toBeFocused();
    await expect(back(page)).toHaveCount(0);
    await expect.poll(() => hash(page)).toBe(docs.home);
    await page.keyboard.type("XX");
    await expect(writing).toHaveText("Mắt Hạnh màu XXnâu.");
  });
}

test("row 8: without room the result takes the main frame read-only, with a way back", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  const docs = await setUp(page, "Sương");
  await openResult(page, docs["Sương"]);
  await expect(title(page)).toHaveText("Sương");
  await expect(frames(page)).toHaveCount(1);
  await editable(page.locator(".tiptap"), false);
  await expect(button(page, "Sửa ở đây")).toBeVisible();
  await back(page).click();
  await expect(title(page)).toHaveText("Màu mắt");
  await expect.poll(() => hash(page)).toBe(docs.home);
  await expect(page.locator(".tiptap")).toBeFocused();
  await page.keyboard.type("XX");
  await expect(page.locator(".tiptap")).toHaveText("Mắt Hạnh màu XXnâu.");
});

test("row 1: an old revision opened with nothing to write offers no way back", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await page.keyboard.press("Control+w");
  await button(page.locator("dialog[open]"), "Lưu và đóng tab").click();
  await expect(page.locator("[data-frame]")).toHaveCount(0);
  await openResult(page, docs["Sương"], { old: "Chữ cũ của Sương." });
  await expect(page.locator(".tiptap")).toHaveText("Chữ cũ của Sương.");
  await expect(back(page)).toHaveCount(0);
});

test("row 3: at 1100 px a result in the side frame that covers the chapter has a way back", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await quickOpen(page, "Sương", "Control+Enter");
  await expect(frames(page)).toHaveCount(2);
  await text(page, "Màu mắt").focus();
  await page.setViewportSize(NARROW);
  await openResult(page, docs["Sương"]);
  await expect(text(page, "Sương")).toHaveText("Chữ của Sương.");
  await expect(frames(page)).toHaveCount(1);
  await back(page).click();
  await expect(text(page, "Màu mắt")).toBeFocused();
  await expect(back(page)).toHaveCount(0);
});

test("row 4: at 1100 px a result that covers the chapter being written has a way back", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương", "Đò");
  await openResult(page, docs["Sương"]);
  await expect(frames(page)).toHaveCount(2);
  await expect(back(page)).toHaveCount(0);
  await page.setViewportSize(NARROW);
  await openResult(page, docs["Đò"]);
  await expect(text(page, "Đò")).toHaveText("Chữ của Đò.");
  await expect(frames(page)).toHaveCount(1);
  await expect(back(page)).toHaveText(/^← Về Chương \d+ đang viết$/);
  await back(page).click();
  await expect(text(page, "Màu mắt")).toBeFocused();
  await expect(back(page)).toHaveCount(0);
  await page.keyboard.type("XX");
  await expect(text(page, "Màu mắt")).toHaveText("Mắt Hạnh màu XXnâu.");
});

test("rows 6b and 7: a third frame at 1920 px, then the newest side frame gives way", async ({
  page,
}) => {
  await page.setViewportSize(WIDEST);
  const docs = await setUp(page, "Sương", "Đò", "Nắng", "Nước");
  for (const name of ["Sương", "Đò"]) {
    await page.keyboard.press("Control+p");
    await page.keyboard.type(name);
    await expect(
      page.locator("dialog[open] [role=option]").first(),
    ).toContainText(name);
    await page.keyboard.press("Control+Enter");
    await expect(text(page, name)).toHaveText(`Chữ của ${name}.`);
    if (name === "Sương") {
      await openResult(page, docs["Nắng"]);
      await expect(frames(page)).toHaveCount(3);
      await frameOf(page, "Nắng")
        .getByRole("button", { name: /^Đóng khung/ })
        .click();
      await expect(frames(page)).toHaveCount(2);
    }
  }
  await openResult(page, docs["Nước"]);
  await expect(frames(page)).toHaveCount(3);
  await expect(frameOf(page, "Sương")).toHaveCount(1);
  await expect(frameOf(page, "Đò")).toHaveCount(0);
  await editable(text(page, "Nước"), false);
});

test("cases 4 and 5: leaving Search goes back to the caret, and closing the side frame keeps undo", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await openResult(page, docs["Sương"]);
  await expect(text(page, "Sương")).toHaveText("Chữ của Sương.");
  await railLink(page, "Tìm kiếm").click();
  await query(page).press("Escape");
  await expect(text(page, "Màu mắt")).toBeFocused();
  await expect(frames(page)).toHaveCount(2);
  await page.keyboard.type("XX");
  await frameOf(page, "Sương")
    .getByRole("button", { name: /^Đóng khung/ })
    .click();
  await expect(frames(page)).toHaveCount(1);
  // Về đúng một khung, không để lại ô trống.
  await expect(
    page.locator("[data-panel]:not([inert]) [data-cell]"),
  ).toHaveCount(1);
  const writing = page.locator(".tiptap");
  await expect(writing).toHaveText("Mắt Hạnh màu XXnâu.");
  await writing.focus();
  await page.keyboard.press("Control+z");
  await expect(writing).toHaveText("Mắt Hạnh màu nâu.");
});

test("case 6: editing in the side frame makes it the chapter being written", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương", "Đò");
  await openResult(page, docs["Sương"]);
  await button(frameOf(page, "Sương"), "Sửa ở đây").click();
  await expect(text(page, "Sương")).toBeFocused();
  await editable(text(page, "Màu mắt"), false);
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Thêm.");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  // Khung đã nhận quyền sửa thì không còn là khung của Tìm kiếm.
  await openResult(page, docs["Đò"]);
  await expect(text(page, "Đò")).toHaveText("Chữ của Đò.");
  await editable(text(page, "Sương"), true);
  await expect(text(page, "Sương")).toHaveText("Chữ của Sương. Thêm.");
});

test("case 9: a result whose chapter is gone fails in the side frame only", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await sampleIpc(page.evaluate.bind(page)).fail(
    "edDocOpen",
    undefined,
    "notfound.object",
    { match: { doc_id: docOf(docs["Sương"]) } },
  );
  await openResult(page, docs["Sương"]);
  await expect(frames(page)).toHaveCount(2);
  await expect(page.getByText("Không tìm thấy mục này")).toBeVisible();
  await editable(text(page, "Màu mắt"), true);
  await text(page, "Màu mắt").focus();
  await page.keyboard.type("XX");
  await expect(text(page, "Màu mắt")).toHaveText("Mắt Hạnh màu XXnâu.");
});

test("case 10: with no empty cell at 1100 px the ways back to a main frame stand in the tab row", async ({
  page,
}) => {
  await setUp(page, "Sương");
  await page.keyboard.press("Control+p");
  await page.keyboard.type("Sương");
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText("Sương");
  await page.keyboard.press("Control+Enter");
  await expect(frames(page)).toHaveCount(2);
  await page.setViewportSize(NARROW);
  const strip = page.locator("[data-tab-strip]");
  await expect(strip.getByRole("button", { name: /^Viết tiếp/ })).toHaveCount(
    0,
  );
  await page
    .locator("[data-frame] [aria-label^='Đóng khung'][aria-label*='Màu mắt']")
    .evaluate((node) => node.click());
  await expect(title(page)).toHaveText("Chưa có tài liệu đang mở");
  await expect(button(strip, "Chọn Chương…")).toBeVisible();
  await strip.getByRole("button", { name: /^Viết tiếp/ }).click();
  await expect(title(page)).toHaveText("Màu mắt");
  await expect(button(strip, "Chọn Chương…")).toHaveCount(0);
});

async function quickOpen(page, name, keys = "Enter") {
  await page.keyboard.press("Control+p");
  await page.keyboard.type(name);
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText(name);
  await page.keyboard.press(keys);
  await expect(page.locator("dialog[open]")).toHaveCount(0);
}

test("case 11: quick open from an empty tab fills that tab and leaves the other alone", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await page.keyboard.press("Control+t");
  await quickOpen(page, "Sương");
  await expect(tabs(page).nth(1)).toHaveAttribute("aria-selected", "true");
  await expect(text(page, "Sương")).toHaveText("Chữ của Sương.");
  await editable(text(page, "Sương"), false);
  await expect.poll(() => hash(page)).toBe(docs.home);
  await page.keyboard.press("Control+1");
  await expect(page.locator(".tiptap[contenteditable=true]")).toHaveText(
    "Mắt Hạnh màu nâu.",
  );
});

test("case 11b: a chapter opened over the one being written has a way back until it is edited", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await expect(back(page)).toHaveCount(0);
  await quickOpen(page, "Sương");
  await expect(title(page)).toHaveText("Sương");
  await expect(back(page)).toHaveAttribute("href", docs.home);
  await expect(back(page)).toHaveText(/^← Về Chương \d+ đang viết$/);
  await expect(railLink(page, "Trở lại vùng viết")).toHaveAttribute(
    "href",
    docs.home,
  );
  await page.setViewportSize(NARROW);
  await expect(back(page)).toBeVisible();
  await page.locator(".tiptap").focus();
  await page.keyboard.type("Sửa ");
  await expect(back(page)).toHaveCount(0);
});

test("case 11b: the story page also leaves a way back, a new chapter does not", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await go(page, STORY);
  await expect(title(page)).toHaveText("Mùa gió chướng");
  await go(page, docs["Sương"]);
  await expect(title(page)).toHaveText("Sương");
  await expect(back(page)).toHaveAttribute("href", docs.home);
  await go(page, STORY);
  await expect(title(page)).toHaveText("Mùa gió chướng");
  await button(page, "Chương mới").click();
  await expect(page.locator('.tiptap[contenteditable="true"]')).toBeFocused();
  await expect(back(page)).toHaveCount(0);
});

test("row 8 and case 7: narrowing keeps both frames, and a side frame being edited keeps the right", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương", "Đò");
  await openResult(page, docs["Sương"]);
  await button(frameOf(page, "Sương"), "Sửa ở đây").click();
  await editable(text(page, "Sương"), true);
  await text(page, "Sương").press("Control+End");
  await page.keyboard.type(" Thêm.");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  await page.setViewportSize(NARROW);
  await expect(frames(page)).toHaveCount(1);
  await openResult(page, docs["Đò"]);
  await expect(title(page)).toHaveText("Đò");
  await back(page).click();
  await expect(page.locator(".tiptap:focus")).toHaveText(
    "Chữ của Sương. Thêm.",
  );
});

test("case 8: a save that fails keeps the author in the editor", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương");
  await sampleIpc(page.evaluate.bind(page)).fail(
    "edDocSave",
    undefined,
    "vault.read_only",
  );
  await page.keyboard.type("XX");
  await expect(page.locator("[data-save-cause]")).toBeVisible();
  await railLink(page, "Tìm kiếm").click();
  await expect.poll(() => hash(page)).toBe(docs.home);
  await expect(text(page, "Màu mắt").or(page.locator(".tiptap"))).toContainText(
    "XX",
  );
});

test("row 8: from another page the way back also gives the main frame back", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  const docs = await setUp(page, "Sương");
  await openResult(page, docs["Sương"]);
  await editable(page.locator(".tiptap"), false);
  await railLink(page, "Thư viện").click();
  await railLink(page, "Trở lại vùng viết").click();
  await expect(title(page)).toHaveText("Màu mắt");
  await expect(page.locator(".tiptap")).toBeFocused();
});

// Hai ca gộp với P-F89: phiên viết mở lại hay bài đổi ngữ cảnh thì mốc cũ đang xem vẫn là mốc cũ.
test("row 8: a new draft that fails keeps the old revision on screen, with a way back", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  const docs = await setUp(page);
  await openResult(page, docs.home, { old: "Mắt Hạnh màu đen." });
  const shown = page.locator(".tiptap");
  await expect(shown).toHaveText("Mắt Hạnh màu đen.");
  const ipc = sampleIpc((run, arg) => page.evaluate(run, arg));
  await ipc.fail("edDocCreate", undefined, "db.busy");
  await page.keyboard.press("Control+n");
  await expect(button(page, "Thử lại")).toBeVisible();
  await expect(page.getByText("Đang mở mốc cũ")).toBeVisible();
  await expect(shown).toHaveText("Mắt Hạnh màu đen.");
  await editable(shown, false);
  await back(page).click();
  await expect(shown).toHaveText("Mắt Hạnh màu nâu.");
  await expect(shown).toBeFocused();
  await page.keyboard.type("XX");
  await expect(shown).toHaveText("Mắt Hạnh màu XXnâu.");
});

test("row 4: at 1100 px a new draft that fails goes back to the chapter being written", async ({
  page,
}) => {
  const docs = await setUp(page, "Sương", "Đò");
  await openResult(page, docs["Sương"]);
  await expect(frames(page)).toHaveCount(2);
  await page.setViewportSize(NARROW);
  await openResult(page, docs["Đò"]);
  await expect(text(page, "Đò")).toHaveText("Chữ của Đò.");
  await expect(back(page)).toBeVisible();
  const ipc = sampleIpc((run, arg) => page.evaluate(run, arg));
  await ipc.fail("edDocCreate", undefined, "db.busy");
  await page.keyboard.press("Control+n");
  await expect(button(page, "Thử lại")).toBeVisible();
  await expect(text(page, "Màu mắt")).toBeFocused();
  await page.keyboard.type("XX");
  await expect(text(page, "Màu mắt")).toHaveText("Mắt Hạnh màu XXnâu.");
});

test("row 1b: a draft moved into a Story is written on beside its old revision, which stays old", async ({
  page,
}) => {
  await setUp(page);
  await go(page, "#/library");
  const draft = page.getByRole("link", { name: "Ghi chép về Bến Gió" });
  const address = await draft.first().getAttribute("href");
  const context_id = address.split("/").at(-2);
  await go(page, address);
  const writing = page.locator('.tiptap[contenteditable="true"]');
  await expect(title(page)).toHaveText("Ghi chép về Bến Gió");
  await writing.focus();
  await page.keyboard.press("Control+Home");
  await page.keyboard.type("Mới. ");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  await openResult(page, address, { old: "Chữ cũ của nháp.", context_id });
  await expect(frames(page)).toHaveCount(2);
  const old = frames(page).filter({ hasText: "Đang mở mốc cũ" });
  await expect(old.locator(".tiptap")).toHaveText("Chữ cũ của nháp.");

  await button(page, "Lệnh của tài liệu").click();
  await page.getByRole("menuitem", { name: "Dời vào Truyện…" }).click();
  const dialog = page.getByRole("dialog", { name: /«/ });
  await dialog.getByRole("button", { name: /^Truyện:/ }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).click();
  await button(dialog, "Tiếp").click();
  await dialog.getByRole("button", { name: /^Dời vào/ }).click();
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => hash(page)).not.toContain(context_id);

  await expect(writing).toBeFocused();
  await page.keyboard.type("Tiếp. ");
  await expect(writing).toContainText("Mới. Tiếp. ");
  await expect(old.locator(".tiptap")).toHaveText("Chữ cũ của nháp.");
  await editable(old.locator(".tiptap"), false);
  await button(old, "Mở bản chính hiện tại").click();
  await editable(writing, true);
  await expect(page.getByRole("alert")).toHaveCount(0);
});

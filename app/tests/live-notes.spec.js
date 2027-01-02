// Ghi chú gắn đoạn trên Soạn thảo thật (phiếu P-G01, Bảng ca), chạy trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { THEMES } from "./support/border-contrast.js";
import { contrast } from "./support/contrast.js";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const LINES = [
  "Qua đầu cầu, mùi dầu đèn còn vương.",
  "Hạnh nghe tiếng tre gõ vào nhau, khô khốc.",
  "Khói bay ngang sân.",
];
const PICKED = "tiếng tre gõ vào nhau";
const BODY = "xem lại mùi dầu đèn ở cảnh đầu cầu";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const editor = (page) => page.locator(".ProseMirror").first();
const tool = (page) => page.locator('[data-tool-button="notes"]');
const count = (page) => tool(page).locator("[data-rail-count]");
const panel = (page) => page.getByRole("region", { name: "Ghi chú" });
const field = (page) =>
  panel(page).getByRole("textbox", { name: "Ghi chú mới" });
const rows = (page) => panel(page).getByRole("listitem");
const places = (page) => rows(page).locator("small");
const add = (page) => button(panel(page), "Thêm");
const marks = (page) => page.locator("[data-note-mark]");
const bar = (page) => page.locator("[data-selection-bar]");
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const sent = async (page, command) =>
  (await ipc(page).calls()).filter((call) => call.command === command);
const menu = async (page, row, item) => {
  await row.getByRole("button", { name: /^Lệnh của ghi chú/ }).click();
  await page.getByRole("menuitem", { name: item }).click();
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
});

async function write(page, lines) {
  for (const [index, line] of lines.entries()) {
    if (index > 0) await page.keyboard.press("Enter");
    await page.keyboard.insertText(line);
  }
}

async function newChapter(page, title, lines = LINES) {
  await button(page, "Chương mới").click();
  await expect(editor(page)).toBeFocused();
  await write(page, lines);
  await paperName(page).click();
  await page.keyboard.type(title);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
}

async function openChapter(page, lines = LINES) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Cầu", lines);
}

// Bôi `words` trong đoạn thứ `number`; không có `words` thì đặt con trỏ đầu đoạn.
async function select(page, number, words = "") {
  await editor(page).focus();
  await editor(page).evaluate(
    (root, [at, text]) => {
      const node = root.querySelectorAll("p")[at - 1].firstChild;
      const start = node.textContent.indexOf(text);
      document
        .getSelection()
        .setBaseAndExtent(node, start, node, start + text.length);
    },
    [number, words],
  );
}

async function noteOnWords(page, body = BODY) {
  await select(page, 2, PICKED);
  await button(bar(page), "Ghi chú").click();
  await expect(field(page)).toBeFocused();
  await page.keyboard.insertText(body);
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(rows(page).filter({ hasText: body })).toHaveCount(1);
}

const saved = (page) =>
  expect(page.locator("[data-status-bar]")).toContainText("Đã lưu");
const paragraphs = (page) => editor(page).locator("p");

// Ca 1, 11, 12 và Mục tiêu.
test("the goal: note the selected words, edit around them, find the place, finish, reopen", async ({
  page,
}) => {
  await openChapter(page);
  const words = async () =>
    (await page.locator("[data-status-bar]").innerText()).match(
      /\d+ tiếng/,
    )?.[0];
  const before = await words();
  await select(page, 2, PICKED);
  await button(bar(page), "Ghi chú").click();
  await expect(field(page)).toBeFocused();
  await expect(panel(page)).toContainText(
    `Gắn vào vùng chọn “${PICKED}” · đoạn 2`,
  );
  await page.keyboard.insertText(BODY);
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(rows(page)).toHaveCount(1);
  await expect(field(page)).toHaveValue("");
  await expect(rows(page)).toContainText(BODY);
  await expect(rows(page)).toContainText(`“${PICKED}”`);
  await expect(places(page)).toHaveText(["Đoạn 2"]);
  await expect(count(page)).toHaveText("1");
  await expect(marks(page)).toHaveCount(1);
  // Bất biến 1: bản văn, số tiếng không đổi.
  await expect(paragraphs(page)).toHaveText(LINES);
  expect(await words()).toBe(before);

  // Sửa quanh đó: thêm chữ phía trước, rồi Enter ngay trước vùng đã bôi.
  await select(page, 2, "Hạnh");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.insertText("Đêm đó ");
  await select(page, 2, PICKED);
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Enter");
  await expect(places(page)).toHaveText(["Đoạn 3"]);
  await expect(paragraphs(page).nth(2)).toHaveText(/^tiếng tre/);
  await saved(page);
  await expect(places(page)).toHaveText(["Đoạn 3"]);

  // Bấm dấu thì bảng mở đúng dòng; tới chỗ gắn thì con trỏ ở đầu vùng.
  await tool(page).click();
  await expect(panel(page)).toHaveCount(0);
  await marks(page).click();
  await expect(rows(page).first()).toBeFocused();
  await menu(page, rows(page).first(), "Tới chỗ gắn ghi chú");
  await expect(editor(page)).toBeFocused();
  await page.keyboard.insertText("X");
  await expect(paragraphs(page).nth(2)).toHaveText(/^Xtiếng tre/);
  await page.keyboard.press("Backspace");

  await button(rows(page).first(), "Xong").click();
  await expect(rows(page).first()).toHaveAttribute("data-done", "true");
  await expect(rows(page).locator("p")).toHaveCSS(
    "text-decoration-line",
    "line-through",
  );
  await expect(count(page)).toHaveCount(0);
  await expect(marks(page)).toHaveCount(0);

  await saved(page);
  await page.reload();
  await expect(editor(page)).toBeVisible();
  if ((await panel(page).count()) === 0) await tool(page).click();
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).first()).toHaveAttribute("data-done", "true");
  await expect(places(page)).toHaveText(["Đoạn 3"]);
});

// Ca 2, 3.
test("without a selection the note goes to the caret paragraph, or to the whole document", async ({
  page,
}) => {
  await openChapter(page);
  await select(page, 2);
  await tool(page).click();
  await expect(panel(page)).toContainText("Gắn vào đoạn 2");
  await field(page).fill("đoạn này chậm");
  await add(page).click();
  await expect(rows(page)).toHaveCount(1);
  await expect(field(page)).toBeFocused();
  await field(page).fill("viết lại cả Chương");
  await panel(page)
    .getByRole("checkbox", { name: "Cho cả bài, không gắn đoạn" })
    .check();
  await expect(panel(page)).toContainText("Ghi chú cho cả bài");
  await add(page).click();
  await expect(places(page)).toHaveText(["Cả bài", "Đoạn 2"]);

  // Viết lại cả đoạn thì ghi chú vẫn ở đoạn đó.
  await paragraphs(page).nth(1).click({ clickCount: 3 });
  await page.keyboard.insertText("Câu hoàn toàn khác.");
  await saved(page);
  await expect(paragraphs(page).nth(1)).toHaveText("Câu hoàn toàn khác.");
  await expect(places(page)).toHaveText(["Cả bài", "Đoạn 2"]);
});

// Ca 4a, 4c.
test("changed words say so, undo brings them back, and a lost note can be relinked", async ({
  page,
}) => {
  await openChapter(page);
  await noteOnWords(page);
  await select(page, 2, PICKED);
  await page.keyboard.insertText("gì đó");
  await expect(places(page)).toHaveText(["Đoạn 2 · chữ đã đổi"]);
  await expect(rows(page)).toContainText(`“${PICKED}”`);
  await page.keyboard.press("ControlOrMeta+z");
  await expect(places(page)).toHaveText(["Đoạn 2"]);

  // Mất cả đoạn.
  await select(page, 2, LINES[1]);
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Backspace");
  await expect(paragraphs(page)).toHaveCount(2);
  await expect(places(page)).toHaveText(["Cần gắn lại"]);
  const relink = button(rows(page).first(), "Gắn lại");
  await expect(relink).toBeDisabled();
  await expect(rows(page)).toContainText(
    "Bôi chỗ mới trong bài rồi bấm Gắn lại.",
  );
  await select(page, 2, "Khói bay");
  await relink.click();
  await expect(places(page)).toHaveText(["Đoạn 2"]);
  await expect(rows(page)).toContainText("“Khói bay”");
  await expect(relink).toHaveCount(0);
});

// Ca 5.
test("a note can be edited, removed, and brought back from the toast", async ({
  page,
}) => {
  await openChapter(page);
  await noteOnWords(page);
  await menu(page, rows(page).first(), "Sửa");
  const edit = panel(page).getByRole("textbox", { name: /^Sửa ghi chú/ });
  await expect(edit).toBeFocused();
  await edit.fill("đổi mùi đèn");
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(rows(page).locator("p")).toHaveText("đổi mùi đèn");
  await button(rows(page).first(), "Xong").click();
  await expect(rows(page).first()).toHaveAttribute("data-done", "true");

  await menu(page, rows(page).first(), "Xóa");
  await expect(rows(page)).toHaveCount(0);
  await expect(field(page)).toBeFocused();
  await expect(page.getByText("Đã xóa ghi chú")).toBeVisible();
  await button(page, "Hoàn tác").last().click();
  await expect(rows(page).locator("p")).toHaveText("đổi mùi đèn");
  await expect(rows(page).first()).toHaveAttribute("data-done", "true");
  const [{ req: removed }] = await sent(page, "edNoteRemove");
  const [{ req: restored }] = await sent(page, "edNoteRestore");
  expect(restored.note_id).toBe(removed.note_id);
});

// Ca 9: kho chỉ đọc.
test("a read-only vault shows the notes, every command is dimmed with a reason", async ({
  page,
}) => {
  await openChapter(page);
  await noteOnWords(page);
  await saved(page);
  await page.evaluate(() => {
    location.assign(`/?vault=read-only${location.hash}`);
  });
  await expect(editor(page)).toHaveAttribute("contenteditable", "false");
  await expect(marks(page)).toHaveCount(1);
  if ((await panel(page).count()) === 0) await tool(page).click();
  await expect(rows(page)).toHaveCount(1);
  await expect(panel(page)).toContainText("Kho đang mở chỉ đọc");
  await expect(field(page)).toHaveCount(0);
  await expect(button(rows(page).first(), "Xong")).toBeDisabled();
  await rows(page)
    .getByRole("button", { name: /^Lệnh của ghi chú/ })
    .click();
  for (const name of ["Sửa", "Xóa"])
    await expect(page.getByRole("menuitem", { name })).toHaveAttribute(
      "aria-disabled",
      "true",
    );
});

// Ca 9: khung xem mốc cũ của cùng Chương cạnh khung viết; khung chỉ đọc của Chương khác.
test("a frame that is not being edited shows its notes and says how to add one", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1900, height: 900 });
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Thư", ["Lá thư cũ.", "Mực đã phai."]);
  await select(page, 2, "Mực");
  await button(bar(page), "Ghi chú").click();
  await page.keyboard.insertText("mực gì?");
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(rows(page)).toHaveCount(1);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Cầu");
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Thư" })
    .first()
    .click();
  const side = page
    .locator("[data-frame]:not([inert])")
    .filter({ hasText: "Lá thư cũ." });
  await expect(side.locator("[data-note-mark]")).toHaveCount(1);
  await side.getByText("Lá thư cũ.").click();
  if ((await panel(page).count()) === 0) await tool(page).click();
  await expect(rows(page)).toContainText("mực gì?");
  await field(page).fill("thêm nữa");
  await expect(add(page)).toBeDisabled();
  await expect(panel(page)).toContainText("Bấm «Sửa ở đây»");
  // Chữ gõ dở ở nguyên bài của nó.
  await page
    .locator("[data-frame]:not([inert])")
    .filter({ hasText: LINES[2] })
    .getByText(LINES[2])
    .click();
  await expect(panel(page)).toContainText("Chưa có ghi chú");
  await expect(field(page)).toHaveValue("");
  await side.getByText("Lá thư cũ.").click();
  await expect(field(page)).toHaveValue("thêm nữa");
});

// Ca 7, 9: xem mốc cũ cạnh khung viết thì cột vẫn là ghi chú của bản đang viết.
test("looking at an old revision keeps the notes of the text being written", async ({
  page,
}) => {
  await openChapter(page);
  await noteOnWords(page);
  await page.locator('[data-tool-button="versions"]').click();
  await button(page, "Tạo phiên bản…").click();
  await button(page.getByRole("dialog"), "Tạo phiên bản").click();
  await page
    .locator("[data-version]")
    .filter({ hasText: "v1" })
    .getByRole("button", { name: "Mở ở khung Phụ" })
    .click();
  const old = page.locator("[data-pane-text]");
  await expect(old).toContainText(PICKED);
  await old.click();
  await tool(page).click();
  await expect(rows(page)).toContainText(BODY);
  await expect(places(page)).toHaveText(["Đoạn 2"]);
  await expect(count(page)).toHaveText("1");
  await menu(page, rows(page).first(), "Tới chỗ gắn ghi chú");
  await page.keyboard.insertText("X");
  await expect(paragraphs(page).nth(1)).toHaveText(
    `Hạnh nghe X${PICKED}, khô khốc.`,
  );
});

// Ca 10: lõi đã ghi mà mất phản hồi.
test("pressing Add again after a lost answer makes one note", async ({
  page,
}) => {
  await openChapter(page);
  await select(page, 2);
  await tool(page).click();
  await field(page).fill("một lần thôi");
  await ipc(page).fail("edNoteAdd", 1, "op.timeout", { after: true });
  await add(page).click();
  await expect(panel(page).locator("[data-presentation]")).toBeVisible();
  await expect(field(page)).toHaveValue("một lần thôi");
  await add(page).click();
  await expect(rows(page)).toHaveCount(1);
  await expect(panel(page).locator("[data-presentation]")).toHaveCount(0);
  const calls = await sent(page, "edNoteAdd");
  expect(new Set(calls.map(({ req }) => req.op_id)).size).toBe(1);
  await page.reload();
  await expect(count(page)).toHaveText("1");
});

// Duyệt vòng 1: lượt đầu đã ghi mà mất phản hồi, rồi tác giả sang đoạn khác và viết ghi chú khác.
for (const wholeDoc of [false, true]) {
  const where = wholeDoc ? "the whole document" : "another paragraph";
  test(`adding for ${where} after a lost answer puts the note there`, async ({
    page,
  }) => {
    await openChapter(page);
    await tool(page).click();
    await paragraphs(page).nth(0).click();
    await expect(panel(page)).toContainText("Gắn vào đoạn 1");
    await field(page).fill("cho đoạn một");
    await ipc(page).fail("edNoteAdd", 1, "op.timeout", { after: true });
    await add(page).click();
    await expect(panel(page).locator("[data-presentation]")).toBeVisible();

    await field(page).fill("");
    await paragraphs(page).nth(2).click();
    await expect(panel(page)).toContainText("Gắn vào đoạn 3");
    await field(page).fill("cho đoạn ba");
    if (wholeDoc) await panel(page).getByRole("checkbox").check();
    await add(page).click();
    await expect(field(page)).toHaveValue("");
    await expect(rows(page)).toHaveCount(1);
    await expect(rows(page)).toContainText("cho đoạn ba");
    const place = wholeDoc ? "Cả bài" : "Đoạn 3";
    await expect(places(page)).toHaveText([place]);
    await page.reload();
    await expect(count(page)).toHaveText("1");
    await tool(page).click();
    await expect(places(page)).toHaveText([place]);
  });
}

// Duyệt vòng 1: bôi nhiều đoạn thì nhãn chỗ gắn không đẩy nút Thêm khỏi màn.
test("a long selection keeps the Add button in view", async ({ page }) => {
  await openChapter(
    page,
    Array.from({ length: 30 }, () => LINES.join(" ").repeat(3)),
  );
  await editor(page).focus();
  await page.keyboard.press("ControlOrMeta+a");
  await button(bar(page), "Ghi chú").click();
  await expect(field(page)).toBeFocused();
  await expect(panel(page)).toContainText("Gắn vào vùng chọn");
  await expect(add(page)).toBeInViewport({ ratio: 1 });
});

// Ca 11.
test("the filter and the badge count the notes that are not done", async ({
  page,
}) => {
  await openChapter(page);
  await paragraphs(page).first().click();
  await tool(page).click();
  for (const body of ["một", "hai", "ba"]) {
    await field(page).fill(body);
    await add(page).click();
    await expect(rows(page).filter({ hasText: body })).toHaveCount(1);
  }
  await expect(count(page)).toHaveText("3");
  await button(rows(page).filter({ hasText: "hai" }), "Xong").click();
  await expect(count(page)).toHaveText("2");
  await panel(page).getByRole("radio", { name: "Chưa xong (2)" }).check();
  await expect(rows(page).locator("p")).toHaveText(["một", "ba"]);
  // Xong một dòng khi đang lọc: dòng mất, focus sang dòng kế.
  await button(rows(page).filter({ hasText: "một" }), "Xong").click();
  await expect(rows(page).locator("p")).toHaveText(["ba"]);
  await expect(
    rows(page).getByRole("button", { name: /^Lệnh của ghi chú/ }),
  ).toBeFocused();
  await panel(page).getByRole("radio", { name: "Tất cả" }).check();
  await expect(rows(page)).toHaveCount(3);
});

// Ca 13: đóng cửa sổ, đổi màn, đổi Chương.
test("words being typed are asked about once on every way out", async ({
  page,
}) => {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Thư", ["Lá thư cũ."]);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Cầu");
  await saved(page);
  await select(page, 2);
  await tool(page).click();
  await field(page).fill("đang gõ dở");
  await field(page).press("Home");
  const questions = page.getByRole("dialog", { name: /khi chưa lưu\?$/ });
  const stays = async () => {
    await expect(questions).toHaveCount(1);
    await button(questions, "Ở lại").click();
    await expect(questions).toHaveCount(0);
    await expect(field(page)).toBeFocused();
    await expect(field(page)).toHaveValue("đang gõ dở");
    expect(await field(page).evaluate((area) => area.selectionStart)).toBe(0);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Cầu");
  };
  await page.evaluate(() => {
    globalThis.closing = globalThis.lilikanSample.requestClose();
  });
  await stays();
  expect(await page.evaluate(() => globalThis.closing)).toBe(false);
  await page.evaluate(() => {
    location.hash = "#/library";
  });
  await stays();
  const openOther = async () => {
    await page.keyboard.press("ControlOrMeta+p");
    await page.keyboard.insertText("Thư");
    await page
      .locator("dialog[open] [role=option]")
      .filter({ hasText: "Thư" })
      .first()
      .click();
  };
  await openOther();
  await stays();
  await openOther();
  await button(questions, "Bỏ phần chưa lưu").click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư");
  await expect(field(page)).toHaveValue("");
});

test("the command palette writes a note for the selected words", async ({
  page,
}) => {
  await openChapter(page);
  await select(page, 2, PICKED);
  await page.keyboard.press("ControlOrMeta+Shift+p");
  await page.keyboard.insertText("ghi chu cho");
  await page
    .getByRole("option", { name: /Ghi chú cho vùng chọn/ })
    .first()
    .click();
  await expect(field(page)).toBeFocused();
  await expect(panel(page)).toContainText(`“${PICKED}”`);
});

// Hình học: dấu đứng ngang dòng đầu đoạn, không chạm chữ, ở hai bề rộng của miền.
for (const width of [1100, 1440]) {
  test(`the margin mark sits beside its paragraph at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openChapter(page);
    await noteOnWords(page);
    const mark = await marks(page).boundingBox();
    const block = await paragraphs(page).nth(1).boundingBox();
    expect(mark.x + mark.width).toBeLessThanOrEqual(block.x + 0.5);
    expect(Math.abs(mark.y - block.y)).toBeLessThanOrEqual(2);
    const frame = await page.locator("[data-frame-body]").first().boundingBox();
    expect(mark.x).toBeGreaterThanOrEqual(frame.x);
  });
}

test("the badge and the mark stay readable in every theme", async ({
  page,
}) => {
  await openChapter(page);
  await noteOnWords(page);
  await expect(marks(page)).toHaveCount(1);
  const colors = (locator) =>
    locator.evaluate((element) => {
      let parent = element;
      const clear = (color) => color === "rgba(0, 0, 0, 0)";
      while (clear(getComputedStyle(parent).backgroundColor))
        parent = parent.parentElement;
      const { color } = getComputedStyle(element);
      return [color, getComputedStyle(parent).backgroundColor];
    });
  for (const { theme, colorScheme } of THEMES) {
    await page.emulateMedia({ colorScheme });
    await page.evaluate((name) => {
      document.documentElement.dataset.theme = name;
    }, theme);
    const ratio = async (locator) => {
      const [color, background] = await colors(locator);
      return contrast(
        color,
        background
          .match(/[\d.]+/g)
          .slice(0, 3)
          .map(Number),
      );
    };
    expect(await ratio(count(page)), theme).toBeGreaterThanOrEqual(4.5);
    expect(await ratio(marks(page)), theme).toBeGreaterThanOrEqual(3);
  }
});

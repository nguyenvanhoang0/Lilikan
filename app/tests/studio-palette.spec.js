// nhóm: command-palette, studio-tabs
// Bảng lệnh và Mở nhanh trong Soạn thảo thật (phiếu P-B96), trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { isWorkingProbe, sampleIpc } from "./support/sample-ipc.js";
import { paperName } from "./support/paper-name.js";

const SAMPLE_KEY = "lilikan.sample";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(() => {
    globalThis.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const palette = (page, name = "Mở nhanh") =>
  page.getByRole("dialog", { name, exact: true });
const anyPalette = (page) => page.locator("dialog[open] [role=combobox]");
const rows = (page) => page.locator("dialog[open] [role=option]");
const row = (page, name, menu) =>
  rows(page).filter({ hasText: new RegExp(`^\\s*${name}\\s+${menu}`, "u") });
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const writing = (page) =>
  page.locator("[data-frame]:not([inert]) .ProseMirror").first();
const title = (page) => page.getByRole("heading", { level: 1 });
const saved = (page) => page.locator("[data-status-save]");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const quickOpen = async (page) => {
  await page.keyboard.press("Control+p");
  await expect(palette(page)).toBeVisible();
  await expect(palette(page)).not.toContainText("Đang tải…");
};
const runCommand = async (page, typed) => {
  await page.keyboard.press("Control+Shift+P");
  await expect(palette(page, "Bảng lệnh")).toBeVisible();
  await page.keyboard.type(`>${typed}`);
  await page.keyboard.press("Enter");
};

// Một Truyện có `count` Chương; mở Chương `at`. Chương đầu tạo bằng thao tác thật, phần còn lại nhân từ nó.
async function openStory(page, count, at, { query = "", titles = {} } = {}) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await button(page, "Chương mới").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Chữ đầu.");
  await expect(saved(page)).toContainText("Đã lưu trên máy");
  const hash = await page.evaluate(
    ({ key, count, at, titles }) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      const first = state.chapters.at(-1);
      const sample = state.docs[first.doc_id];
      const make = (value, doc) => {
        const copy = structuredClone(sample);
        // Sổ phiên bản giữ cả chữ của các mốc trong ngày: nhân 3.000 lần thì tràn sessionStorage. Bỏ sổ thì bộ
        // lệnh mẫu coi là Doc một phiên bản.
        delete copy.versions;
        copy.content.content[0].content = [
          { type: "text", text: `Chữ của Chương ${value}.` },
        ];
        state.docs[doc] = copy;
      };
      const base = location.hash;
      state.chapters.pop();
      for (let no = 1; no <= count; no += 1) {
        const doc = no === 1 ? first.doc_id : crypto.randomUUID();
        state.chapters.push({
          ...first,
          chapter_id: no === 1 ? first.chapter_id : crypto.randomUUID(),
          doc_id: doc,
          title: titles[no] ?? `Tên ${no}`,
          position_no: no,
          chapter_no: no,
          sort_key: String(no).padStart(6, "0"),
        });
        make(no, doc);
      }
      state.doc_points = {};
      state.space_point = null;
      state.recent = [];
      sessionStorage.setItem(key, JSON.stringify(state));
      return base.replace(
        first.doc_id,
        state.chapters.at(at - count - 1).doc_id,
      );
    },
    { key: SAMPLE_KEY, count, at, titles },
  );
  // Rời trang trước khi mẫu cũ kịp ghi đè.
  const seeded = await page.evaluate(
    (key) => sessionStorage.getItem(key),
    SAMPLE_KEY,
  );
  await page.goto("about:blank");
  await page.addInitScript(
    ([key, value]) => {
      if (sessionStorage.getItem("seeded")) return;
      sessionStorage.setItem("seeded", "1");
      sessionStorage.setItem(key, value);
    },
    [SAMPLE_KEY, seeded],
  );
  await page.goto(`/${query}${hash}`);
  await expect(title(page)).toHaveText(titles[at] ?? `Tên ${at}`);
  await expect(writing(page)).toContainText(`Chữ của Chương ${at}.`);
  return hash;
}

async function besideChapter(page, name) {
  await runCommand(page, "hai cot");
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: name })
    .first()
    .click();
  await expect(frame(page, name).locator(".ProseMirror")).toBeVisible();
}

test("a chapter number opens it after one save of the text just typed", async ({
  page,
}) => {
  await openStory(page, 14, 12);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Vừa gõ.");
  await quickOpen(page);
  const before = (await ipcOf(page).calls()).length;
  await page.keyboard.type("11");
  await expect(rows(page).first()).toContainText("Chương 11 · Tên 11");
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText("Tên 11");
  await expect(writing(page)).toContainText("Chữ của Chương 11.");
  await expect(writing(page)).toBeFocused();
  const calls = (await ipcOf(page).calls())
    .slice(before)
    .filter(
      ({ command, req }) =>
        command === "edDocSave" ||
        (command === "edDocOpen" && !isWorkingProbe(req)),
    );
  // Phiên chưa lưu lượt nào: chữ đi một lượt, rồi lượt chỉ gắn mốc cuối phiên (P-F44).
  expect(
    calls.map(({ command, req }) =>
      command === "edDocSave" ? req.save_kind : command,
    ),
  ).toEqual(["auto", "session_end", "edDocOpen"]);
  expect(JSON.stringify(calls[0].req.content)).toContain("Vừa gõ.");
});

test("choosing two columns changes the tab and gives the caret back", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.press("ArrowLeft");
  await runCommand(page, "hai cot");
  await expect(anyPalette(page)).toHaveCount(0);
  await expect(page.locator("[data-cell]")).toHaveCount(2);
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("X");
  await expect(writing(page)).toHaveText("Chữ của Chương 2X.");
});

test("Enter on the empty box goes back to the resume place, still there after a restart", async ({
  page,
}) => {
  await openStory(page, 5, 4);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Dở dang.");
  await expect(saved(page)).toContainText("Đã lưu trên máy");
  await page.goto("about:blank");
  await page.goto("/");
  await expect(writing(page)).toContainText("Dở dang.");
  await quickOpen(page);
  await expect(rows(page).first()).toContainText(
    "Viết tiếp · Chương 4 · Tên 4",
  );
  await expect(rows(page).first()).toContainText("máy này");
  await expect(
    palette(page).getByRole("group", { name: "Gần đây" }).getByRole("option"),
  ).toContainText(["Chương 4 · Tên 4"]);
  await page.keyboard.press("Enter");
  await expect(anyPalette(page)).toHaveCount(0);
  await expect(writing(page)).toBeFocused();
  await expect(title(page)).toHaveText("Tên 4");
});

test("a failed save keeps the chapter, its text and shows the error", async ({
  page,
}) => {
  await openStory(page, 3, 3);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await ipcOf(page).fail("edDocSave", undefined, "io.disk_full");
  await page.keyboard.type(" Chưa lưu.");
  await quickOpen(page);
  await page.keyboard.type("1");
  await page.keyboard.press("Enter");
  await expect(page.locator("[data-frame]").getByRole("alert")).toBeVisible();
  await expect(title(page)).toHaveText("Tên 3");
  await expect(writing(page)).toContainText("Chưa lưu.");
});

test("bold applies to the selected text and one undo takes it back", async ({
  page,
}) => {
  await openStory(page, 1, 1);
  await writing(page).click();
  await page.keyboard.press("Home");
  for (let step = 0; step < 3; step += 1)
    await page.keyboard.press("Shift+ArrowRight");
  await runCommand(page, "dam");
  await expect(writing(page).locator("strong")).toHaveText("Chữ");
  await runCommand(page, "hoan tac");
  await expect(writing(page).locator("strong")).toHaveCount(0);
  await expect(writing(page)).toHaveText("Chữ của Chương 1.");
  await page.keyboard.press("End");
  await runCommand(page, "dau sao");
  await expect(writing(page)).toHaveText("Chữ của Chương 1.✦");
});

test("with the focus in a read-only frame, inserts go to the edited frame and only replacing is dimmed", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await besideChapter(page, "Tên 1");
  await frame(page, "Tên 1").locator("[data-frame-body]").focus();
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">tim va thay");
  await expect(rows(page).first()).toHaveAttribute("aria-disabled", "true");
  await expect(rows(page).first()).toContainText("Khung chỉ xem");
  await page.keyboard.press("Enter");
  await expect(anyPalette(page)).toBeVisible();
  // Lệnh chèn vào khung đang sửa, như nút trên thanh.
  await anyPalette(page).fill(">dau sao");
  await page.keyboard.press("Enter");
  await expect(frame(page, "Tên 2").locator(".ProseMirror")).toContainText("✦");
  await expect(frame(page, "Tên 1").locator(".ProseMirror")).not.toContainText(
    "✦",
  );
  await frame(page, "Tên 1").locator("[data-frame-body]").focus();
  await page.keyboard.press("Control+Shift+P");
  await anyPalette(page).fill(">mot khung");
  await page.keyboard.press("Enter");
  await expect(page.locator("[data-cell]")).toHaveCount(1);
  await runCommand(page, "hai cot");

  await frame(page, "Tên 1").locator("[data-frame-body]").focus();
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">doi ten");
  await expect(rows(page)).toHaveCount(2);
  await row(page, "Đổi tên", "⋯ tài liệu").click();
  await page.keyboard.type("Tên mới");
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText("Tên mới");
});

test("a side frame can become the main copy or change places from the palette", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await runCommand(page, "dua vao khung chinh");
  await expect(anyPalette(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await besideChapter(page, "Tên 1");
  await frame(page, "Tên 1").locator("[data-frame-body]").focus();
  await runCommand(page, "doi cho");
  await expect(frame(page, "Tên 1")).toHaveAttribute("data-cell", "0");
  await frame(page, "Tên 1").locator("[data-frame-body]").focus();
  await runCommand(page, "dua vao khung chinh");
  await expect(title(page)).toHaveText("Tên 1");
});

test("moving frames is offered only for the tab on screen", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await besideChapter(page, "Tên 1");
  await runCommand(page, "tab soan thao moi");
  await runCommand(page, "hai cot");
  // Tab mới chưa có khung nào: khung đang sửa vẫn ở tab đầu, đang ẩn.
  await expect(
    page.locator("[data-panel]:not([inert]) [data-cell]"),
  ).toHaveCount(2);
  for (const name of ["Đổi chỗ", "Đưa vào khung Chính"]) {
    await page.keyboard.press("Control+Shift+P");
    await page.keyboard.type(`>${name}`);
    await expect(rows(page).filter({ hasText: name })).toHaveCount(0);
    await page.keyboard.press("Escape");
  }
});

test("a read-only vault dims the document name with its reason, not the tab name", async ({
  page,
}) => {
  await openStory(page, 2, 2, { query: "?vault=read-only" });
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">dam");
  await expect(rows(page).first()).toContainText("Kho chỉ đọc");
  await anyPalette(page).fill(">doi ten");
  await expect(row(page, "Đổi tên", "⋯ tài liệu")).toContainText("Kho chỉ đọc");
  await expect(row(page, "Đổi tên", "⋯ tài liệu")).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await row(page, "Đổi tên tab", "＋ tab").click();
  await page.keyboard.type("Bàn viết");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("tab")).toContainText("Bàn viết");
  // Ctrl+H của khung chỉ xem không mở thanh; Ctrl+F vẫn mở.
  await page.keyboard.press("Control+h");
  await expect(page.locator("[data-frame] input")).toHaveCount(0);
  await page.keyboard.press("Control+f");
  await expect(page.locator("[data-frame] input")).toHaveCount(1);
});

test("three thousand chapters: fast typing keeps every letter", async ({
  page,
}) => {
  await openStory(page, 3000, 12);
  await page.keyboard.press("Control+p");
  // Gõ ngay khi danh sách còn đang đọc.
  await page.keyboard.type("chuong 2999 ten hai chin");
  await expect(anyPalette(page)).toHaveValue("chuong 2999 ten hai chin");
  await anyPalette(page).fill("");
  await page.keyboard.type("2999");
  await expect(rows(page)).toHaveCount(1);
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText("Tên 2999");
});

test("a chapter renamed a moment ago shows its new name", async ({ page }) => {
  await openStory(page, 2, 2);
  await ipcOf(page).hold("libChapterUpdate");
  await paperName(page).click();
  await page.keyboard.type("Bến mới");
  // Chưa bấm Enter: mở khung làm ô tên mất focus nên tên được lưu. Lượt lưu còn chạy thì danh sách phải chờ nó.
  await page.keyboard.press("Control+p");
  await expect.poll(() => ipcOf(page).held()).toHaveLength(1);
  await expect(palette(page)).toContainText("Đang tải…");
  const [{ command, callNumber }] = await ipcOf(page).held();
  await ipcOf(page).release(command, callNumber);
  await expect(palette(page)).not.toContainText("Đang tải…");
  await page.keyboard.type("ben moi");
  await expect(rows(page).first()).toContainText("Chương 2 · Bến mới");
});

for (const [name, keys, opened] of [
  ["runs on the first row once the list is read", [], "Tên 1"],
  ["is dropped when the query changes", ["2", "Backspace"], "Tên 3"],
  ["is dropped when the palette closes", ["Escape"], "Tên 3"],
])
  test(`Enter while the list is loading ${name}`, async ({ page }) => {
    await openStory(page, 3, 3);
    await ipcOf(page).hold("libChapterList");
    await page.keyboard.press("Control+p");
    await expect.poll(() => ipcOf(page).held()).toHaveLength(1);
    await page.keyboard.type("1");
    await page.keyboard.press("Enter");
    await expect(anyPalette(page)).toBeVisible();
    for (const key of keys) await page.keyboard.press(key);
    const [{ command, callNumber }] = await ipcOf(page).held();
    await ipcOf(page).release(command, callNumber);
    if (keys.length === 0) await expect(anyPalette(page)).toHaveCount(0);
    else if (keys[0] !== "Escape")
      await expect(rows(page).first()).toContainText("Chương 1 · Tên 1");
    await expect(title(page)).toHaveText(opened);
  });

test("Enter while loading does not run when a list fails to load", async ({
  page,
}) => {
  await openStory(page, 3, 3);
  await ipcOf(page).fail("libStoryGet", undefined, "db.busy");
  await ipcOf(page).hold("libChapterList");
  await page.keyboard.press("Control+p");
  await expect.poll(() => ipcOf(page).held()).toHaveLength(1);
  await page.keyboard.type("1");
  await page.keyboard.press("Enter");
  const [{ command, callNumber }] = await ipcOf(page).held();
  await ipcOf(page).release(command, callNumber);
  await expect(palette(page).getByText("Kho đang bận.")).toBeVisible();
  await expect(rows(page).first()).toContainText("Chương 1 · Tên 1");
  await expect(title(page)).toHaveText("Tên 3");
});

test("a list that cannot be read shows the error, keeps the commands and can be retried", async ({
  page,
}) => {
  await openStory(page, 3, 3);
  await ipcOf(page).fail("libStoryGet", undefined, "db.busy");
  await quickOpen(page);
  await expect(palette(page).getByText("Kho đang bận.")).toBeVisible();
  await page.keyboard.type("2");
  await expect(rows(page).first()).toContainText("Chương 2 · Tên 2");
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">mot khung");
  await expect(rows(page)).toHaveCount(1);
  await page.keyboard.press("Control+p");
  await page.keyboard.press("Tab");
  await expect(button(palette(page), "Thử lại")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(palette(page).getByText("Kho đang bận.")).toHaveCount(0);
  await expect(anyPalette(page)).toBeFocused();
});

test("the two keys stay quiet behind a dialog or a word being composed, and never print", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  const press = (more = {}) =>
    writing(page).evaluate(
      (node, init) =>
        node.dispatchEvent(
          new KeyboardEvent("keydown", {
            key: "p",
            ctrlKey: true,
            bubbles: true,
            cancelable: true,
            ...init,
          }),
        ),
      more,
    );
  expect(await press({ isComposing: true })).toBe(false);
  await expect(anyPalette(page)).toHaveCount(0);
  await page.keyboard.press("Control+w");
  const question = page.locator("dialog[open]");
  await expect(question).toHaveCount(1);
  expect(await press()).toBe(false);
  await expect(anyPalette(page)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(question).toHaveCount(0);
  await page.goto("/");
  await expect(button(page, "+ Tạo Truyện")).toBeVisible();
  await page.keyboard.press("Control+Shift+P");
  await expect(anyPalette(page)).toHaveCount(0);
});

test("the tag prefix finds nothing and is not offered", async ({ page }) => {
  await openStory(page, 2, 2);
  await quickOpen(page);
  await expect(palette(page)).toContainText("Esc đóng · > lệnh");
  await expect(palette(page)).not.toContainText("# thẻ");
  await anyPalette(page).fill("#ten");
  await expect(rows(page)).toHaveCount(0);
  await expect(palette(page)).toContainText("Không có kết quả khớp.");
});

test("a screen command leaves the studio and quick open starts from the palette", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await runCommand(page, "mo nhanh");
  await expect(palette(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(writing(page)).toBeFocused();
  await runCommand(page, "cac man");
  await expect
    .poll(() => page.evaluate(() => location.hash))
    .toMatch(/^#\/p\//);
});

test("the palette stays inside a narrow window and does not move the page", async ({
  page,
}) => {
  await page.setViewportSize({ width: 840, height: 700 });
  await openStory(page, 2, 2);
  const before = await writing(page).boundingBox();
  await quickOpen(page);
  const box = await palette(page).boundingBox();
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(840);
  expect(await writing(page).boundingBox()).toEqual(before);
});

test("a tab without an edited frame dims formatting", async ({ page }) => {
  await openStory(page, 2, 2);
  await runCommand(page, "tab soan thao moi");
  await expect(page.getByRole("tab")).toHaveCount(2);
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">dam");
  await expect(rows(page).first()).toHaveAttribute("aria-disabled", "true");
  await expect(rows(page).first()).toContainText("Khung chỉ xem");
});

// ---------- mở Chương bất kỳ ở khung phụ (phiếu P-E84) ----------

const PICK = "Chọn Chương khác…";
const HINT = "Ctrl+Enter mở ở khung phụ";
const NO_ROOM = "Không đủ chỗ để mở thêm khung";
// «Tên 1» không được khớp «Tên 12».
const pane = (page, number) => frame(page, new RegExp(`Tên ${number}$`, "u"));
const paneText = (page, number) => pane(page, number).locator(".ProseMirror");
const cells = (page) =>
  page.locator("[data-panel]:not([inert]) [data-cell][data-frame]");
const saves = async (page) =>
  (await ipcOf(page).calls()).filter(({ command }) => command === "edDocSave")
    .length;
const quickBeside = async (page, number) => {
  await quickOpen(page);
  await page.keyboard.type(String(number));
  await expect(rows(page).first()).toContainText(`Chương ${number} · `);
  await page.keyboard.press("Control+Enter");
  await expect(anyPalette(page)).toHaveCount(0);
};
const showsBeside = async (page, number) => {
  await expect(paneText(page, number)).toHaveText(`Chữ của Chương ${number}.`);
  await expect(paneText(page, number)).toHaveAttribute(
    "contenteditable",
    "false",
  );
  await expect(pane(page, number).locator("[data-frame-body]")).toBeFocused();
};

test("P-E84 case 1: the empty cell offers any chapter, by keyboard alone", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openStory(page, 85, 80);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  for (let step = 0; step < 3; step += 1)
    await page.keyboard.press("ArrowLeft");
  await runCommand(page, "hai cot");
  await page.keyboard.press("F6");
  const pick = button(page, PICK);
  for (let step = 0; step < 2; step += 1) await page.keyboard.press("Tab");
  await expect(pick).toBeFocused();
  // Cả ba nút nằm trong ô trống, không tràn sang khung Chính.
  const cell = await page.locator('[data-cell="1"]').boundingBox();
  for (const opener of await page.locator(".openers button").all()) {
    const box = await opener.boundingBox();
    expect(box.x).toBeGreaterThanOrEqual(cell.x);
    expect(box.x + box.width).toBeLessThanOrEqual(cell.x + cell.width);
  }
  await page.keyboard.press("Enter");
  await expect(palette(page)).not.toContainText("Đang tải…");
  // Ở lối này Enter và Ctrl+Enter như nhau nên không có gì để gợi ý.
  await expect(palette(page)).not.toContainText(HINT);
  await page.keyboard.press("Escape");
  await expect(pick).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(palette(page)).not.toContainText("Đang tải…");
  await page.keyboard.type("12");
  await page.keyboard.press("Enter");
  await showsBeside(page, 12);
  await expect(cells(page)).toHaveCount(2);
  await expect(title(page)).toHaveText("Tên 80");
  await page.keyboard.press("Shift+F6");
  await expect(paneText(page, 80)).toBeFocused();
  await page.keyboard.type("X");
  await expect(paneText(page, 80)).toHaveText("Chữ của Chương X80.");

  // Lần Ctrl+P sau là Mở nhanh thường: Enter lại mở ở khung Chính.
  await quickOpen(page);
  await expect(palette(page)).toContainText(HINT);
  await page.keyboard.type("3");
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText("Tên 3");
  await expect(cells(page)).toHaveCount(2);
});

test("P-E84 leaving the empty cell's list for the command palette forgets the cell", async ({
  page,
}) => {
  await openStory(page, 14, 12);
  await runCommand(page, "hai cot");
  await button(page, PICK).click();
  await page.keyboard.press("Control+Shift+P");
  await expect(palette(page, "Bảng lệnh")).toBeVisible();
  await expect(palette(page, "Bảng lệnh")).not.toContainText("Đang tải…");
  await page.keyboard.type("Tên 3");
  await expect(rows(page).first()).toContainText("Chương 3 · Tên 3");
  await page.keyboard.press("Enter");
  await expect(title(page)).toHaveText("Tên 3");
});

test("P-E84 case 2, 4: Ctrl+Enter opens beside once, then goes to that frame", async ({
  page,
}) => {
  await openStory(page, 85, 80);
  await quickBeside(page, 12);
  await showsBeside(page, 12);
  await expect(cells(page)).toHaveCount(2);
  await expect(title(page)).toHaveText("Tên 80");
  await expect(paneText(page, 80)).toHaveAttribute("contenteditable", "true");

  await paneText(page, 80).click();
  await quickBeside(page, 12);
  await showsBeside(page, 12);
  await expect(cells(page)).toHaveCount(2);
  await quickBeside(page, 80);
  await expect(paneText(page, 80)).toBeFocused();
  await expect(cells(page)).toHaveCount(2);
});

test("P-E84 Ctrl+Enter while the list is loading still opens beside", async ({
  page,
}) => {
  await openStory(page, 14, 12);
  await ipcOf(page).hold("libChapterList");
  await page.keyboard.press("Control+p");
  await expect.poll(() => ipcOf(page).held()).toHaveLength(1);
  await page.keyboard.type("3");
  await page.keyboard.press("Control+Enter");
  await expect(anyPalette(page)).toBeVisible();
  const [{ command, callNumber }] = await ipcOf(page).held();
  await ipcOf(page).release(command, callNumber);
  await showsBeside(page, 3);
  await expect(title(page)).toHaveText("Tên 12");
});

test("P-E84 in the command palette Ctrl+Enter opens a chapter beside and runs a command as Enter does", async ({
  page,
}) => {
  await openStory(page, 14, 12);
  await page.keyboard.press("Control+Shift+P");
  await expect(palette(page, "Bảng lệnh")).not.toContainText("Đang tải…");
  await page.keyboard.type("Tên 3");
  await expect(rows(page).first()).toContainText("Chương 3 · Tên 3");
  await page.keyboard.press("Control+Enter");
  await showsBeside(page, 3);
  await expect(title(page)).toHaveText("Tên 12");
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">mot khung");
  await page.keyboard.press("Control+Enter");
  await expect(page.locator("[data-cell]")).toHaveCount(1);
});

test("P-E84 case 3: a window too narrow for two columns asks first", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await openStory(page, 14, 12);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await quickBeside(page, 3);
  const asked = page.getByRole("dialog", { name: NO_ROOM });
  await expect(asked).toContainText(
    "Vùng viết hiện tại không đủ rộng cho khung Phụ.",
  );
  await page.keyboard.press("Escape");
  await expect(asked).toHaveCount(0);
  await expect(cells(page)).toHaveCount(1);
  await expect(title(page)).toHaveText("Tên 12");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("X");
  await expect(writing(page)).toHaveText("Chữ của Chương 12.X");
});

for (const sideEdits of [false, true]) {
  const held = sideEdits ? "edited" : "read-only";
  // Ca 5 khi khung phụ chỉ đọc, ca 6 khi nó giữ quyền sửa.
  const setUp = async (page, height, width) => {
    await page.setViewportSize({ width, height });
    await openStory(page, 85, 80);
    await quickBeside(page, 79);
    await showsBeside(page, 79);
    if (sideEdits) {
      await button(pane(page, 79), "Sửa ở đây").click();
      await expect(paneText(page, 79)).toHaveAttribute(
        "contenteditable",
        "true",
      );
      await expect(paneText(page, 79)).toBeFocused();
    }
    return saves(page);
  };

  test(`P-E84 case ${sideEdits ? 6 : 5}: with room, a third frame joins the ${held} side frame`, async ({
    page,
  }) => {
    const before = await setUp(page, 900, 1440);
    await quickBeside(page, 12);
    await showsBeside(page, 12);
    await expect(cells(page)).toHaveCount(3);
    await expect(paneText(page, 79)).toHaveAttribute(
      "contenteditable",
      String(sideEdits),
    );
    await expect(title(page)).toHaveText("Tên 80");
    expect(await saves(page)).toBe(before);
  });

  test(`P-E84 case ${sideEdits ? 6 : 5}: without room it asks before touching the ${held} side frame`, async ({
    page,
  }) => {
    const before = await setUp(page, 600, 1280);
    await quickBeside(page, 12);
    const asked = page.getByRole("dialog", { name: NO_ROOM });
    await expect(asked).toBeVisible();
    await expect(cells(page)).toHaveCount(2);
    const replace = button(asked, "Thay khung Phụ đang mở");
    if (sideEdits) {
      await expect(replace).toBeDisabled();
      await expect(asked).toContainText(
        "Không thay được khung Phụ đang mở vì bạn đang sửa ở khung đó.",
      );
      await button(asked, "Hủy").click();
      await expect(paneText(page, 79)).toBeFocused();
      await expect(cells(page)).toHaveCount(2);
    } else {
      await replace.click();
      await showsBeside(page, 12);
      await expect(pane(page, 79)).toHaveCount(0);
    }
    await expect(title(page)).toHaveText("Tên 80");
    expect(await saves(page)).toBe(before);
  });
}

// Khung xếp chồng cần 496 px. Bảng Mở nhanh từng ăn 16 px của vùng khung lúc đang mở, nên vùng cao hơn mức này dưới
// 16 px thì bị báo thiếu chỗ (P-F01).
test("P-F01 a third frame joins when the area is just tall enough", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openStory(page, 14, 12);
  await quickBeside(page, 3);
  await showsBeside(page, 3);
  const area = page.locator("[data-panel]:not([inert])");
  const height = () => area.evaluate((node) => node.clientHeight);
  await page.setViewportSize({
    width: 1440,
    height: 900 + 503 - (await height()),
  });
  await expect.poll(height).toBe(503);
  await quickBeside(page, 5);
  await showsBeside(page, 5);
  await expect(cells(page)).toHaveCount(3);
});

test("P-E84 case 7: beside a Library draft the cell offers the Library's other drafts", async ({
  page,
}) => {
  await page.goto("/?sample=empty");
  await button(page, "Tạo nháp").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Nước lên.");
  await expect(saved(page)).toContainText("Đã lưu trên máy");
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await button(page, "+ Tạo nháp").click();
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type("Nước ròng.");
  await expect(saved(page)).toContainText("Đã lưu trên máy");
  await runCommand(page, "hai cot");
  await expect(button(page, PICK)).toHaveCount(0);
  await button(page, "Chọn bản thảo khác…").click();
  await expect(palette(page)).not.toContainText("Đang tải…");
  await page.keyboard.type("nuoc len");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).first()).toContainText("Tài liệu");
  await page.keyboard.press("Enter");
  await expect(cells(page)).toHaveCount(2);
  const side = frame(page, "Nước lên.");
  await expect(side.locator(".ProseMirror")).toHaveText("Nước lên.");
  await expect(side.locator(".ProseMirror")).toHaveAttribute(
    "contenteditable",
    "false",
  );
  await expect(title(page)).toHaveText("Nước ròng.");
});

// ---------- tìm ra chức năng (phiếu P-F70) ----------

for (const [typed, address] of [
  ["thư viện", "#/library"],
  ["tim kiem", "#/search"],
  ["cài đặt", "#/settings"],
  ["phim tat", "#/settings/keys"],
  ["sao lưu", "#/settings/data"],
  ["tro giup", "#/settings/help"],
  ["lưu trữ", "#/library?tab=archive"],
])
  test(`P-F70 case 1, 3: «${typed}» saves the last words, then opens ${address}`, async ({
    page,
  }) => {
    await openStory(page, 2, 2);
    await writing(page).click();
    await page.keyboard.press("Control+End");
    await page.keyboard.type(" Vừa gõ.");
    await page.keyboard.press("Control+Shift+P");
    await page.keyboard.type(typed);
    await page.keyboard.press("Enter");
    await expect.poll(() => page.evaluate(() => location.hash)).toBe(address);
    await expect(page.locator("[data-frame]")).toHaveCount(0);
    const saves = (await ipcOf(page).calls()).filter(
      ({ command }) => command === "edDocSave",
    );
    expect(JSON.stringify(saves.at(-1).req.content)).toContain("Vừa gõ.");
    if (address.startsWith("#/settings/")) {
      const group = { keys: "Phím tắt", data: "Dữ liệu", help: "Trợ giúp" };
      await expect(
        page.locator("[data-settings-sidebar] [aria-current=page]"),
      ).toContainText(group[address.split("/").at(-1)]);
    }
  });

test("P-F70 case 1c: the palette opens the Phiên bản column and names a new planned scene", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await runCommand(page, "so sanh");
  await expect(page.locator('[data-tool-button="versions"]')).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await runCommand(page, "canh du kien");
  const name = page.locator("[data-scene-panel] input");
  await expect(name).toBeFocused();
  await page.keyboard.type("Qua cầu");
  await page.keyboard.press("Enter");
  await expect(page.locator("[data-scene-panel]")).toContainText("Qua cầu");
});

test("P-F70 case 1c: «gắn cảnh» opens the scene form for the paragraph being written", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await writing(page).click();
  await runCommand(page, "gan canh");
  const form = page.getByRole("dialog");
  await expect(form).toContainText("Tạo cảnh");
  await expect(form.getByRole("textbox").first()).toHaveValue(
    /^Chữ của Chương 2/,
  );
  await page.keyboard.press("Escape");
  await expect(writing(page)).toBeFocused();
});

test("P-F70 case 1c: «gắn cảnh» on an empty paragraph says why no form opens", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await writing(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.press("Enter");
  await runCommand(page, "gan canh");
  const notice = page.getByText("Đoạn có con trỏ chưa có chữ.");
  await expect(notice).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await writing(page).click();
  await page.keyboard.type("Nước lên.");
  await expect(notice).toHaveCount(0);
});

test("P-F70 case 1c, 4: without Timeline its commands are gone", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const off = { value: false, source: { kind: "catalog" } };
    const patch = { features: { "tl.lin": off, "lang.term": off } };
    for (let index = 0; index < 5; index += 1)
      globalThis.lilikanSample.faults.push({ command: "cfgScopeGet", patch });
  });
  await openStory(page, 2, 2);
  await expect(page.locator('[data-tool-button="versions"]')).toBeVisible();
  await expect(page.locator('[data-tool-button="scene-panel"]')).toHaveCount(0);
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">canh du kien");
  await expect(palette(page, "Bảng lệnh")).toContainText(
    "Không có kết quả khớp.",
  );
});

test("P-F70 case 4: a read-only vault dims the planned scene with its reason", async ({
  page,
}) => {
  await openStory(page, 2, 2, { query: "?vault=read-only" });
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">canh du kien");
  await expect(rows(page).first()).toContainText("Kho chỉ đọc");
});

test("P-F70 case 1e, 2: a resting mouse lights no second row, a moving one takes the choice", async ({
  page,
}) => {
  await openStory(page, 2, 2);
  await page.keyboard.press("Control+Shift+P");
  await page.keyboard.type(">");
  expect(await rows(page).count()).toBeGreaterThan(20);
  const lit = () =>
    rows(page).evaluateAll((all) => {
      const plain = "rgba(0, 0, 0, 0)";
      return all
        .filter((row) => getComputedStyle(row).backgroundColor !== plain)
        .map((row) => row.dataset.row);
    });
  const third = await rows(page).nth(3).boundingBox();
  await page.mouse.move(third.x + 40, third.y + 10);
  await page.mouse.move(third.x + 44, third.y + 12);
  expect(await lit()).toEqual(["3"]);
  // Đi quá mép dưới để danh sách cuộn dưới con chuột đứng yên.
  for (let step = 0; step < 15; step += 1)
    await page.keyboard.press("ArrowDown");
  await page.waitForTimeout(200);
  expect(await lit()).toEqual(["18"]);
  await expect(rows(page).nth(18)).toHaveAttribute("aria-selected", "true");
});

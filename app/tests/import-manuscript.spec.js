import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Nhập bản thảo từ tệp, chạy qua cầu mẫu cùng kiểu (phiếu P-F66). Bộ tách của cầu mẫu được so với lõi thật ở
// `sample-manuscript.test.js`; luật của hàng và câu số Chương ở `manuscript.test.js`.

const button = (root, name) => root.getByRole("button", { name, exact: true });
const heading = (page) => page.getByRole("heading", { level: 1 });
const card = (page) => page.getByRole("region", { name: "Việc nền" });
const toast = (page) => page.locator("[data-toast]");
const list = (page) => page.getByRole("grid", { name: "Các Chương sẽ nhập" });
const rows = (page) => list(page).getByRole("row");
const rowAt = (page, index) => page.locator(`[data-line="row-${index}"]`);
const notes = (page) => page.locator("[data-number-notes]");
const combo = (page, name) => page.getByRole("combobox", { name, exact: true });

const SCREEN = "/#/p/import-manuscript";
const PREVIEW = "Nhập bản thảo · xem trước";
const PATH = "D:\\Bản thảo\\Mùa gió chướng.docx";

const book = (from, to, text = "Nước lên.") =>
  Array.from(
    { length: to - from + 1 },
    (_, at) => `# Chương ${from + at}: Bến ${from + at}\n\n${text}\n\n`,
  ).join("");

const md = (name) => `D:\\Bản thảo\\${name}`;

async function open(page, { url = SCREEN, manuscripts, faults = [] } = {}) {
  await page.addInitScript(
    ([list, files]) => {
      window.lilikanSample = {
        faults: list,
        held: [],
        calls: [],
        ...(files ? { manuscripts: files } : {}),
      };
    },
    [faults, manuscripts],
  );
  await page.goto(url);
  const ipc = sampleIpc((run, arg) => page.evaluate(run, arg));
  return {
    ...ipc,
    requests: async (command) =>
      (await ipc.calls())
        .filter((call) => call.command === command)
        .map(({ req }) => req),
  };
}

async function choose(page, name, option) {
  await combo(page, name).click();
  await page
    .getByRole("listbox", { name, exact: true })
    .getByRole("option", { name: option })
    .click();
}

async function rowMenu(page, index, item) {
  await rowAt(page, index)
    .getByRole("button", { name: /^Lệnh của/ })
    .click();
  await page.getByRole("menuitem", { name: item, exact: true }).click();
}

const filled = (label) => ({
  files: [{ path: PATH, sha256: "a".repeat(64) }],
  status: "ready",
  split: { by: "heading", level: 1 },
  options: [
    { split: { by: "heading", level: 1 }, chapters: 2 },
    { split: { by: "whole" }, chapters: 1 },
  ],
  volumes: [],
  volumes_dropped: false,
  chapters: [1, 2].map((number) => ({
    file: 0,
    volume: null,
    title: `Bến ${number}`,
    kind: "main",
    source_number: String(number),
    words: 12,
    excerpt: "Nước lên.",
    selected: true,
    title_exists: false,
    unplaced: false,
  })),
  numbers: [],
  losses: [],
  has_blank_paragraphs: false,
  suggest_drop_blank: false,
  drop_blank_paragraphs: false,
  quote_style: null,
  ...label,
});

test("case 1, 8: an empty library to the last imported chapter, by keyboard only", async ({
  page,
}) => {
  const ipc = await open(page, { url: "/?sample=empty#/library" });
  const entry = button(page, "Nhập bản thảo…");
  await entry.focus();
  await page.keyboard.press("Enter");
  // Hộp chọn tệp là của hệ điều hành; cầu mẫu trả luôn một tệp 60 Chương.
  await expect(heading(page)).toHaveText(PREVIEW);
  await expect(heading(page)).toBeFocused();
  await expect(page.getByRole("main")).toContainText("Mùa gió chướng.md");
  await expect(list(page)).toHaveAttribute("aria-rowcount", "60");
  await expect(rowAt(page, 0)).toContainText("Chương 1");
  await expect(rowAt(page, 0)).toContainText("Đò số 1 ghé cồn Phụng.");

  await rowAt(page, 0).focus();
  await page.keyboard.press("ArrowDown");
  await expect(rowAt(page, 1)).toBeFocused();
  await page.keyboard.press("F2");
  await page.keyboard.type("Bến Sỏi");
  await page.keyboard.press("Enter");
  await expect(rowAt(page, 1)).toBeFocused();
  await expect(rowAt(page, 1)).toContainText("Bến Sỏi");

  await button(page, "Nhập 60 Chương").focus();
  await page.keyboard.press("Enter");
  await expect(heading(page)).toContainText("Mùa gió chướng");
  await expect(page).toHaveURL(/#\/library\/|#\/story\//);
  await expect(toast(page)).toContainText("Đã nhập 60 Chương");
  await expect(page.getByRole("main")).toContainText("Bến Sỏi");

  const [sent] = await ipc.requests("vaultFileImport");
  expect(sent).toMatchObject({
    split: { by: "heading", level: 1 },
    order: [],
    volume_titles: [],
    destination: {
      kind: "new_story",
      title: "Mùa gió chướng",
      first_chapter_no: 1,
    },
  });
  expect(sent.edits).toEqual([
    {
      chapter: 1,
      title: "Bến Sỏi",
      kind: null,
      selected: null,
      merge_into_previous: false,
    },
  ]);

  await button(toast(page), "Mở Chương cuối").focus();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#\/studio/);
  await expect(page.locator(".ProseMirror")).toContainText(
    "Đò số 60 ghé cồn Phụng.",
  );
});

test("case 8: discarding an import empties the open story page", async ({
  page,
}) => {
  const ipc = await open(page, { manuscripts: { [md("Ba.md")]: book(1, 3) } });
  await button(page, "Nhập 3 Chương").click();
  await expect(page.getByRole("main")).toContainText("Bến 3");
  await button(toast(page), "Bỏ lượt nhập này").click();
  await expect(toast(page)).toContainText("Đã bỏ lượt nhập");
  await expect(page.getByRole("main")).not.toContainText("Bến 3");
  const [imported] = await ipc.requests("vaultFileImport");
  const [discarded] = await ipc.requests("vaultFileImportDiscard");
  expect(discarded.import_id).toBe(imported.op_id);
  await button(toast(page), "Xem trong Lưu trữ").click();
  await expect(page.getByRole("main")).toContainText("Bến 3");
});

for (const [code, sentence, again] of [
  ["conflict.state", /có Chương đã sửa chữ/, false],
  ["conflict.edit_rights", /đang mở để viết/, true],
  ["notfound.archived", /đã ở Lưu trữ từ trước/, false],
  ["db.busy", /Chưa bỏ được lượt nhập/, true],
])
  test(`a discard refused with ${code} says why`, async ({ page }) => {
    const ipc = await open(page, {
      manuscripts: { [md("Ba.md")]: book(1, 3) },
      faults: [{ command: "vaultFileImportDiscard", callNumber: 1, code }],
    });
    await button(page, "Nhập 3 Chương").click();
    await button(toast(page), "Bỏ lượt nhập này").click();
    await expect(toast(page)).toContainText(sentence);
    const retry = button(toast(page), "Bỏ lượt nhập này");
    await expect(retry).toHaveCount(again ? 1 : 0);
    if (!again) return;
    await retry.click();
    await expect(toast(page)).toContainText("Đã bỏ lượt nhập");
    const sent = await ipc.requests("vaultFileImportDiscard");
    expect(sent[1].op_id).toBe(sent[0].op_id);
  });

test("case 2, 2b: changing how the file is split never asks for the file again", async ({
  page,
}) => {
  const text =
    "# Chương 1: Một\n\nPhần thứ 1\n\nA.\n\n# Chương 2: Hai\n\nPhần thứ 2\n\nB.\n";
  const ipc = await open(page, { manuscripts: { [md("Gió.md")]: text } });
  await expect(rows(page)).toHaveCount(2);
  await rowAt(page, 1)
    .getByRole("button", { name: "Hai", exact: true })
    .click();
  await page.keyboard.type("Đã sửa");
  await page.keyboard.press("Enter");

  await choose(page, "Tách Chương theo", "Cả tệp là một Chương · 1 Chương");
  await expect(rows(page)).toHaveCount(1);
  await choose(page, "Tách Chương theo", "Đề mục cấp 1 · 2 Chương");
  await expect(rows(page)).toHaveCount(2);

  await choose(page, "Tách Chương theo", "Dòng bắt đầu bằng…");
  const field = page.getByRole("textbox", { name: "Dòng bắt đầu bằng" });
  await expect(field).toBeFocused();
  // Ô còn trống thì danh sách cũ vẫn đó nhưng chưa nhập được.
  await expect(rows(page)).toHaveCount(2);
  await expect(button(page, "Nhập 2 Chương")).toBeDisabled();
  await field.pressSequentially("Phần thứ 1");
  // Chữ đầu dòng và số của nó là nhãn, không phải tên Chương.
  await expect(rows(page)).toHaveCount(3);
  await expect(rowAt(page, 2)).toContainText("Chương 2");
  await expect(rowAt(page, 2)).toContainText("B.");
  await field.fill("Hồi");
  await expect(page.getByRole("main")).toContainText(
    "Không có dòng nào bắt đầu như vậy.",
  );
  await expect(button(page, "Nhập")).toBeDisabled();
  const picks = (await ipc.requests("vaultFileImportPreview")).filter(
    ({ paths }) => paths === null,
  );
  expect(picks).toHaveLength(1);
});

test("case 2: a renamed chapter keeps its name when it is still there", async ({
  page,
}) => {
  const ipc = await open(page, { manuscripts: { [md("Gió.md")]: book(1, 3) } });
  await rowAt(page, 1)
    .getByRole("button", { name: "Bến 2", exact: true })
    .click();
  await page.keyboard.type("Đã sửa");
  await page.keyboard.press("Enter");
  await choose(page, "Tách Chương theo", /^Dòng «Chương …»/);
  await expect
    .poll(async () => (await ipc.requests("vaultFileImportPreview")).length)
    .toBe(2);
  await expect(rowAt(page, 1)).toContainText("Đã sửa");
});

test("case 2b: fast typing ends on the last prefix, without overlapping reads", async ({
  page,
}) => {
  const ipc = await open(page, {
    manuscripts: { [md("Gió.md")]: "Hồi 1\n\nA.\n\nHồi 2\n\nB.\n" },
    faults: [{ command: "vaultFileImportPreview", callNumber: 2, hold: true }],
  });
  await choose(page, "Tách Chương theo", "Dòng bắt đầu bằng…");
  const field = page.getByRole("textbox", { name: "Dòng bắt đầu bằng" });
  await field.pressSequentially("Hồi");
  await expect.poll(async () => (await ipc.held()).length).toBe(1);
  expect(await ipc.requests("vaultFileImportPreview")).toHaveLength(2);
  await ipc.release("vaultFileImportPreview", 2);
  await expect(rows(page)).toHaveCount(2);
  const sent = await ipc.requests("vaultFileImportPreview");
  expect(sent).toHaveLength(3);
  expect(sent[2].split).toEqual({ by: "line_prefix", prefix: "Hồi" });
  await expect(button(page, "Nhập 2 Chương")).toBeEnabled();
});

test("case 2b: several files can each become one chapter", async ({ page }) => {
  await open(page, {
    manuscripts: { [md("1.md")]: book(1, 2), [md("2.md")]: book(3, 4) },
  });
  await expect(page.getByRole("main")).toContainText("2 tệp");
  await choose(page, "Tách Chương theo", "Mỗi tệp một Chương · 2 Chương");
  await expect(button(page, "Nhập 2 Chương")).toBeVisible();
});

test("case 2c, 2c2, 2c4: numbers follow the destination and the edits", async ({
  page,
}) => {
  await open(page, { manuscripts: { [md("Tiếp.md")]: book(41, 60) } });
  const first = page.getByRole("textbox", { name: "Số của Chương đầu tiên" });
  await expect(first).toHaveValue("41");
  await expect(rowAt(page, 0)).toContainText("Chương 41");
  await expect(notes(page)).toBeEmpty();
  await first.fill("1");
  await expect(notes(page)).toHaveText(
    "Trong tệp là Chương 41–60, vào Lilikan thành Chương 1–20.",
  );
  await rowMenu(page, 1, "Bỏ");
  await expect(notes(page)).toContainText("thành Chương 1–19.");
  await expect(notes(page)).toContainText("sau Chương 41 là Chương 43");
  await first.fill("một");
  await expect(page.getByRole("main")).toContainText("từ 0 đến 99.999");
  await expect(button(page, "Nhập 19 Chương")).toBeDisabled();

  // Đích là Truyện đang có: số nối tiếp Chương cuối.
  await choose(page, "Đưa vào", "Mùa gió chướng");
  await expect(first).toHaveCount(0);
  await choose(page, "Chỗ đặt", "Cuối Truyện");
  await expect(notes(page)).toContainText(/vào Lilikan thành Chương \d+–\d+\./);
});

test("case 2c2: inserting into the middle names the chapters that move", async ({
  page,
}) => {
  await open(page, { manuscripts: { [md("Gió.md")]: book(1, 2) } });
  await choose(page, "Đưa vào", "Mùa gió chướng");
  await button(page, "Nhập 2 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 2 Chương");
  await button(page, "Lệnh của Truyện").click();
  await page.getByRole("menuitem", { name: "Nhập bản thảo…" }).click();
  await choose(page, "Chỗ đặt", /^Quyển 1/);
  await expect(notes(page)).toContainText(
    /Chương (\d+)–\d+ đang có trong Truyện thành Chương \d+–\d+\./,
  );
});

test("case 2c3, 2d, 8c: the volumes of the files are shown, renamed and kept", async ({
  page,
}) => {
  const ipc = await open(page, {
    manuscripts: {
      [md("1 Mùa mưa.md")]: book(1, 3),
      [md("2 Mùa nắng.md")]: book(1, 2),
    },
  });
  const second = page.locator('[data-line="volume-1"]');
  await expect(second).toContainText("Quyển 2 · 2 Mùa nắng");
  await expect(notes(page)).toHaveText("Quyển 2: Chương 1–2 thành Chương 4–5.");
  await second.getByRole("button").click();
  await page.keyboard.type("Mùa gặt");
  await page.keyboard.press("Enter");
  await expect(second).toContainText("Quyển 2 · Mùa gặt");

  await choose(page, "Đưa vào", "Mùa gió chướng");
  await combo(page, "Chỗ đặt").click();
  await expect(
    page.getByRole("option", { name: "Quyển mới theo tệp" }),
  ).toBeVisible();
  await page.getByRole("option", { name: /^Quyển 1/ }).click();
  await expect(page.getByRole("main")).toContainText("Bỏ cấp Quyển của tệp");
  await expect(second).toHaveCount(0);
  await choose(page, "Chỗ đặt", "Quyển mới theo tệp");
  await button(page, "Nhập 5 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 5 Chương");
  const [sent] = await ipc.requests("vaultFileImport");
  expect(sent.volume_titles).toEqual([null, "Mùa gặt"]);
  expect(sent.destination).toMatchObject({ kind: "new_volume", title: null });
  await expect(page.getByRole("main")).toContainText("Mùa gặt");
});

test("case 2c6: the quotes of the file are offered to a new story only", async ({
  page,
}) => {
  const ipc = await open(page, {
    manuscripts: { [md("Lời.md")]: book(1, 2, '"Về thôi!" Hạnh nói.') },
  });
  const quotes = page.getByRole("radiogroup", { name: "Kiểu ngoặc kép" });
  await expect(quotes.getByRole("radio", { name: "Thẳng" })).toBeChecked();
  await choose(page, "Đưa vào", "Mùa gió chướng");
  await expect(quotes).toHaveCount(0);
  await expect(page.getByRole("main")).toContainText(
    "Tệp dùng ngoặc kép thẳng, Truyện này đang dùng ngoặc cong.",
  );
  await choose(page, "Đưa vào", "Truyện mới");
  await button(page, "Nhập 2 Chương").click();
  await expect(toast(page)).toBeVisible();
  const [sent] = await ipc.requests("vaultFileImport");
  expect(sent.destination.quote_style).toBe("straight");
});

test("case 3, 3b: a row is merged, moved, dropped and taken back", async ({
  page,
}) => {
  const ipc = await open(page, { manuscripts: { [md("Gió.md")]: book(1, 4) } });
  await rowMenu(page, 2, "Gộp vào Chương trước");
  await expect(rowAt(page, 2)).toHaveCount(0);
  await expect(rowAt(page, 1)).toContainText("gộp 1 Chương");
  await expect(rowAt(page, 1)).toBeFocused();
  await rowMenu(page, 1, "Lên một chỗ");
  await expect(rows(page).first()).toContainText("Bến 2");
  await expect(rowAt(page, 1)).toBeFocused();

  // Chuột phải cũng mở menu đó; hàng đã bỏ mờ đi và có «Lấy lại».
  await rowAt(page, 3).click({ button: "right", position: { x: 40, y: 20 } });
  await page.getByRole("menuitem", { name: "Bỏ", exact: true }).click();
  await expect(rowAt(page, 3)).toContainText("đã bỏ");
  await expect(button(page, "Nhập 2 Chương")).toBeVisible();
  await button(rowAt(page, 3), "Lấy lại").click();
  await expect(rowAt(page, 3)).toContainText("Chương 3");

  await rowAt(page, 3).focus();
  await page.keyboard.press("Enter");
  await expect(rowAt(page, 3)).toHaveAttribute("aria-expanded", "true");
  await rowAt(page, 3).dblclick({ position: { x: 40, y: 20 } });
  await expect(rowAt(page, 3)).toHaveAttribute("aria-expanded", "false");

  await button(page, "Nhập 3 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 3 Chương");
  const [sent] = await ipc.requests("vaultFileImport");
  expect(sent.order).toEqual([1, 2, 0, 3]);
  expect(sent.edits).toMatchObject([{ chapter: 2, merge_into_previous: true }]);
  await expect(page.getByRole("main")).toContainText("Bến 2");
});

test("case 3c: several rows are picked with the mouse, then only they are imported", async ({
  page,
}) => {
  const ipc = await open(page);
  const bar = page.locator("[data-chosen]");
  const at = { position: { x: 40, y: 20 } };
  await rowAt(page, 0).click(at);
  await expect(bar).toHaveCount(0);
  await rowAt(page, 4).click({ ...at, modifiers: ["Shift"] });
  await expect(button(bar, "Chỉ nhập 5 Chương này")).toBeVisible();
  await expect(rowAt(page, 3)).toHaveAttribute("aria-selected", "true");
  // Giữ Ctrl mà bấm trúng tên thì vẫn là chọn hàng, không mở ô sửa.
  await rowAt(page, 2)
    .getByRole("button", { name: "Bến 3", exact: true })
    .click({ modifiers: ["Control"] });
  await expect(page.getByRole("textbox", { name: /^Đổi tên/ })).toHaveCount(0);
  await expect(rowAt(page, 2)).toHaveAttribute("aria-selected", "false");
  await button(bar, "Chỉ nhập 4 Chương này").click();
  await expect(bar).toHaveCount(0);
  await expect(rowAt(page, 2)).toContainText("đã bỏ");
  await expect(rowAt(page, 4)).toContainText("Chương 4");
  await button(page, "Nhập 4 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 4 Chương");
  const [sent] = await ipc.requests("vaultFileImport");
  expect(sent.edits).toHaveLength(56);
  expect(sent.edits.every(({ selected }) => selected === false)).toBe(true);
});

test("case 3c: the keyboard picks the same rows, and takes all of them back", async ({
  page,
}) => {
  await open(page, { manuscripts: { [md("Gió.md")]: book(1, 6) } });
  await rowAt(page, 1).focus();
  await page.keyboard.press("Shift+ArrowDown");
  await page.keyboard.press("Shift+ArrowDown");
  await page.keyboard.press("Control+ArrowDown");
  await page.keyboard.press("Control+ArrowDown");
  await expect(rowAt(page, 5)).toBeFocused();
  await page.keyboard.press("Space");
  const bar = page.locator("[data-chosen]");
  await button(bar, "Bỏ 4 Chương").focus();
  await page.keyboard.press("Enter");
  await expect(button(page, "Nhập 2 Chương")).toBeVisible();
  // Nút vừa bấm biến mất thì focus về danh sách.
  await expect(list(page).locator(":focus")).toHaveCount(1);
  await page.keyboard.press("Control+a");
  await button(bar, "Chỉ nhập 6 Chương này").click();
  await expect(button(page, "Nhập 6 Chương")).toBeVisible();
  await page.keyboard.press("Control+a");
  await expect(bar).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(bar).toHaveCount(0);
});

test("case 4, 4b: the second import names the chapters the story already has", async ({
  page,
}) => {
  const ipc = await open(page, {
    manuscripts: {
      [md("Gió.md")]: `# Chương 1\n\nX.\n\n${book(2, 6)}`,
    },
  });
  const known = page.locator("[data-known]");
  await rowAt(page, 0).click({ position: { x: 40, y: 20 } });
  await rowAt(page, 2).click({
    position: { x: 40, y: 20 },
    modifiers: ["Shift"],
  });
  await button(page, "Chỉ nhập 3 Chương này").click();
  await expect(known).toHaveCount(0);
  await button(page, "Nhập 3 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 3 Chương");

  // Truyện vừa tạo chưa chia Quyển: chọn sẵn «Cuối Truyện».
  await button(page, "Lệnh của Truyện").click();
  await page.getByRole("menuitem", { name: "Nhập bản thảo…" }).click();
  await expect(combo(page, "Chỗ đặt")).toContainText("Cuối Truyện");
  await expect(known).toContainText("3 Chương có thể đã có trong Truyện.");
  await expect(rowAt(page, 0)).toContainText("có thể đã có");
  // Chỉ báo, không tự bỏ.
  await expect(button(page, "Nhập 6 Chương")).toBeVisible();
  await button(known, "Bỏ 3 Chương này").click();
  await expect(known).toHaveCount(0);
  await expect(list(page).locator(":focus")).toHaveCount(1);
  await expect(rowAt(page, 3)).toContainText("Chương 4");
  await expect(notes(page)).toBeEmpty();
  await button(page, "Nhập 3 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 3 Chương");
  const sent = await ipc.requests("vaultFileImport");
  expect(sent[1].destination.kind).toBe("story_end");
});

test("case 4c: a second volume that restarts from one is not taken for the first", async ({
  page,
}) => {
  const untitled = (text) =>
    Array.from(
      { length: 30 },
      (_, at) => `# Chương ${at + 1}\n\n${text} ${at + 1}.\n\n`,
    ).join("");
  await open(page, {
    manuscripts: { [md("Quyển một.md")]: untitled("Gió về bến") },
  });
  await button(page, "Nhập 30 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 30 Chương");

  await page.evaluate(
    ([path, text]) => {
      window.lilikanSample.manuscripts = { [path]: text };
    },
    [md("Quyển hai.md"), untitled("Nắng lên đồi")],
  );
  await button(page, "Lệnh của Truyện").click();
  await page.getByRole("menuitem", { name: "Nhập bản thảo…" }).click();
  await expect(button(page, "Nhập 30 Chương")).toBeEnabled();
  await expect(rowAt(page, 0)).toContainText("Nắng lên đồi 1.");
  await expect(rowAt(page, 0)).not.toContainText("có thể đã có");
  await expect(page.locator("[data-known]")).toHaveCount(0);
});

test("case 4d: a file with volumes keeps them in a story that has none", async ({
  page,
}) => {
  const ipc = await open(page, {
    manuscripts: { [md("Gió.md")]: book(1, 2) },
  });
  await button(page, "Nhập 2 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 2 Chương");
  await page.evaluate(
    ([path, text]) => {
      window.lilikanSample.manuscripts = { [path]: text };
    },
    [
      md("Bộ.md"),
      "# Quyển 1: Mưa\n\n## Chương 3: Ba\n\nA.\n\n## Chương 4: Bốn\n\nB.\n",
    ],
  );
  await button(page, "Lệnh của Truyện").click();
  await page.getByRole("menuitem", { name: "Nhập bản thảo…" }).click();
  await expect(combo(page, "Chỗ đặt")).toContainText("Quyển mới theo tệp");
  await expect(page.getByRole("main")).not.toContainText(
    "Bỏ cấp Quyển của tệp",
  );
  // Cách tách không còn Quyển thì lại là «Cuối Truyện».
  await choose(page, "Tách Chương theo", /^Cả tệp là một Chương/);
  await expect(combo(page, "Chỗ đặt")).toContainText("Cuối Truyện");
  await choose(page, "Tách Chương theo", /^Đề mục cấp 2/);
  await button(page, "Nhập 2 Chương").click();
  await expect(page.getByRole("main")).toContainText("Mưa");
  const sent = await ipc.requests("vaultFileImport");
  expect(sent[1].destination).toMatchObject({
    kind: "new_volume",
    title: null,
  });
});

test("case 3e: an exported chapter without a place says why it is last", async ({
  page,
}) => {
  await open(page, {
    manuscripts: {
      [md("001-Một.md")]: "# Chương 1: Một\n\nA.\n",
      [md("002-Hai.md")]: "# Chương 2: Hai\n\nB.\n",
      [md("KS-Khúc giữa.md")]: "# Khúc giữa\n\nGiữa.\n",
    },
  });
  await expect(rows(page)).toContainText(["Một", "Hai", "Khúc giữa"]);
  const note = page.locator("[data-unplaced]");
  await expect(note).toHaveText(
    "1 Chương không số đặt ở cuối vì tên tệp không ghi vị trí: Khúc giữa.",
  );
  await rowMenu(page, 2, "Lên một chỗ");
  await expect(rows(page)).toContainText(["Một", "Khúc giữa", "Hai"]);
  await expect(note).toBeEmpty();
});

test("case 3d: a folder exported by Lilikan comes back in order", async ({
  page,
}) => {
  await open(page, {
    manuscripts: {
      [md("001-Một.md")]: "# Chương 1: Một\n\nA.\n",
      [md("KS-Mở đầu.md")]: "# Mở đầu\n\nTối.\n",
      [md("KS-Vĩ thanh.md")]: "# Vĩ thanh\n\nHết.\n",
      [md("LT-Cũ.md")]: "# Cũ\n\nCũ.\n",
    },
  });
  await expect(rows(page)).toContainText(["Mở đầu", "Một", "Vĩ thanh", "Cũ"]);
  await expect(rows(page).first()).toContainText("không số");
  await expect(rows(page).last()).toContainText("đã bỏ");
  await expect(button(page, "Nhập 3 Chương")).toBeVisible();
});

test("case 3: Esc leaves the name alone and an unfinished Vietnamese word is not sent", async ({
  page,
}) => {
  await open(page, { manuscripts: { [md("Gió.md")]: book(1, 2) } });
  await rowAt(page, 0)
    .getByRole("button", { name: "Bến 1", exact: true })
    .click();
  const field = page.getByRole("textbox", { name: "Đổi tên Bến 1" });
  await field.fill("Khác");
  await field.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await expect(field).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(rowAt(page, 0)).toContainText("Bến 1");
  await expect(rowAt(page, 0)).toBeFocused();
});

test("case 3b, 8d, 8e: front matter and unnumbered chapters can change side", async ({
  page,
}) => {
  const ipc = await open(page, {
    manuscripts: {
      [md("Gió.md")]:
        `Lời đầu.\n\n# Mở đầu\n\nTối.\n\n${book(1, 2)}# Vĩ thanh\n\nHết.\n`,
    },
  });
  await expect(rowAt(page, 0)).toContainText("Phần đầu");
  await expect(rowAt(page, 0)).toContainText("vào Bản thảo");
  await expect(rowAt(page, 1)).toContainText("không số");
  await expect(rowAt(page, 2)).toContainText("Chương 1");
  await expect(button(page, "Nhập 4 Chương và 1 bản thảo")).toBeVisible();
  await rowMenu(page, 1, "Thành Chương thường");
  await expect(rowAt(page, 2)).toContainText("Chương 2");
  await rowMenu(page, 1, "Không đánh số");
  await expect(rowAt(page, 2)).toContainText("Chương 1");
  await rowMenu(page, 0, "Thành Chương thường");
  await expect(rowAt(page, 0)).toContainText("Chương 1");
  await button(page, "Nhập 5 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 5 Chương");
  const [sent] = await ipc.requests("vaultFileImport");
  expect(sent.edits).toMatchObject([{ chapter: 0, kind: "main" }]);
});

test("case 4, 6b, 8b: opened from a story, it stays the destination", async ({
  page,
}) => {
  await open(page, {
    url: "/#/library",
    manuscripts: { [md("Gió.md")]: book(1, 2) },
  });
  await page
    .getByRole("link", { name: /Mùa gió chướng/ })
    .first()
    .click();
  await button(page, "Lệnh của Truyện").click();
  await page.getByRole("menuitem", { name: "Nhập bản thảo…" }).click();
  await expect(heading(page)).toHaveText(PREVIEW);
  await expect(combo(page, "Đưa vào")).toContainText("Mùa gió chướng");
  await expect(combo(page, "Chỗ đặt")).toContainText("Quyển mới");
  await expect(page.getByRole("main")).toContainText(
    "Chưa nhập được bản dịch vào Chương đang có.",
  );
  await expect(page.getByRole("main")).toContainText(
    "mở Chương, tạo phiên bản rồi dán vào.",
  );
  await expect(page.getByRole("textbox", { name: "Tên Truyện" })).toHaveCount(
    0,
  );
  await choose(page, "Đưa vào", "Truyện mới");
  await expect(page.getByRole("textbox", { name: "Tên Truyện" })).toHaveValue(
    "Gió",
  );
  await expect(combo(page, "Ngôn ngữ")).toBeVisible();
});

test("case 5: what is lost fits one line and opens to the full list", async ({
  page,
}) => {
  const losses = [
    { kind: "image", count: 12 },
    { kind: "comment", count: 3 },
    { kind: "table", count: 2 },
    { kind: "footnote", count: 1 },
    { kind: "number_label", count: 60 },
  ];
  await open(page, {
    faults: [
      {
        command: "vaultFileImportPreview",
        callNumber: 1,
        replace: filled({ losses }),
      },
    ],
  });
  const line = page.locator("[data-losses]");
  await expect(line).toContainText("Không giữ được: 12 ảnh, 3 bình luận");
  await expect(line).not.toContainText("chú thích");
  await button(line, "Xem đủ").click();
  await expect(line).toContainText("1 chú thích");
  await expect(line).not.toContainText("60");
});

test("case 5: nothing lost, no line", async ({ page }) => {
  await open(page);
  await expect(rows(page).first()).toBeVisible();
  await expect(page.locator("[data-losses]")).toHaveCount(0);
});

test("case 5b: the blank line box follows the suggestion and redraws the excerpt", async ({
  page,
}) => {
  const ipc = await open(page, {
    manuscripts: {
      [md("Gõ tay.txt")]: "Chương 1: Một\nA.\n\nB.\nChương 2: Hai\nC.\n\nD.\n",
    },
  });
  const box = page.getByRole("checkbox", {
    name: "Bỏ dòng trống giữa các đoạn",
  });
  await expect(box).toBeChecked();
  await rowAt(page, 0).focus();
  await page.keyboard.press("Enter");
  const excerpt = rowAt(page, 0).getByRole("gridcell").last();
  await expect(excerpt).toHaveText(/^\s*A\.\nB\.\s*$/, { useInnerText: true });
  await box.uncheck();
  await expect(excerpt).toHaveText(/^\s*A\.\n\nB\.\s*$/, {
    useInnerText: true,
  });
  const sent = await ipc.requests("vaultFileImportPreview");
  expect(sent[1].drop_blank_paragraphs).toBe(false);
});

for (const [code, reason, sentence] of [
  ["io.legacy_encoding", null, /bảng mã cũ/],
  ["io.unreadable", "legacy_doc", /\.docx/],
  ["io.unreadable", "encrypted", /mật khẩu/],
  ["io.unreadable", "wrong_format", /tệp hỏng/],
])
  test(`case 6: ${reason ?? code} says what to do and offers another file`, async ({
    page,
  }) => {
    await open(page, {
      faults: [
        {
          command: "vaultFileImportPreview",
          callNumber: 1,
          code,
          ...(reason ? { detail: JSON.stringify({ reason }) } : {}),
        },
      ],
    });
    await expect(page.getByRole("alert")).toContainText(sentence);
    await button(page, "Chọn tệp khác…").click();
    await expect(heading(page)).toHaveText(PREVIEW);
  });

test("case 6c: one broken file among twelve is named, when chosen and when read again", async ({
  page,
}) => {
  const files = Object.fromEntries(
    Array.from({ length: 12 }, (_, at) => [
      md(`Bến ${String(at + 1).padStart(2, "0")}.txt`),
      at === 6 ? "\0" : "Nước lên.",
    ]),
  );
  await open(page, { manuscripts: files });
  const alert = page.getByRole("alert");
  await expect(alert).toContainText("«Bến 07.txt»: Không đọc được tệp này");
  const write = (name, text) =>
    page.evaluate(
      ([path, next]) => {
        window.lilikanSample.manuscripts[path] = next;
      },
      [md(name), text],
    );
  await write("Bến 07.txt", "Nước ròng.");
  await button(page, "Chọn tệp khác…").click();
  await expect(list(page)).toHaveAttribute("aria-rowcount", "12");
  await expect(alert).toHaveCount(0);

  // Tệp hỏng sau khi xem trước: lượt đọc lại cũng nói tệp nào.
  await write("Bến 03.txt", "\0");
  await choose(page, "Tách Chương theo", "Dòng bắt đầu bằng…");
  await page
    .getByRole("textbox", { name: "Dòng bắt đầu bằng" })
    .pressSequentially("N");
  await expect(alert).toContainText("«Bến 03.txt»:");
});

test("a broken second file leaves the first one and its edits alone", async ({
  page,
}) => {
  await open(page, {
    manuscripts: { [md("Gió.md")]: book(1, 3) },
    faults: [
      {
        command: "vaultFileImportPreview",
        callNumber: 2,
        code: "io.legacy_encoding",
      },
    ],
  });
  await rowMenu(page, 1, "Bỏ");
  await button(page, "Chọn tệp khác…").click();
  await expect(page.getByRole("alert")).toContainText("bảng mã cũ");
  await expect(rowAt(page, 1)).toContainText("đã bỏ");
  await expect(button(page, "Nhập 2 Chương")).toBeEnabled();
});

test("cancelling the file dialog goes back where the author was", async ({
  page,
}) => {
  await open(page, {
    url: "/#/library",
    faults: [{ command: "vaultManuscriptPick", callNumber: 1, replace: null }],
  });
  await button(page, "Lệnh của Thư viện").click();
  await page.getByRole("menuitem", { name: "Nhập bản thảo…" }).click();
  await expect(page).toHaveURL(/#\/library$/);
  await expect(heading(page)).toHaveText("Thư viện");
});

test("case 7: the running job survives leaving the screen and can be cancelled", async ({
  page,
}) => {
  const ipc = await open(page, {
    url: "/#/library",
    manuscripts: { [md("Gió.md")]: book(1, 2) },
    faults: [{ command: "vaultJobStatus", callNumber: 2, hold: true }],
  });
  await button(page, "Lệnh của Thư viện").click();
  await page.getByRole("menuitem", { name: "Nhập bản thảo…" }).click();
  await button(page, "Nhập 2 Chương").click();
  await expect(card(page)).toContainText("Đang nhập 2 mục");
  await expect.poll(async () => (await ipc.held()).length).toBe(1);
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(heading(page)).toHaveText("Thư viện");
  await page.evaluate(() => (location.hash = "#/p/import-manuscript"));
  await expect(card(page)).toContainText("Đang nhập 2 mục");
  await expect(rowAt(page, 0)).toBeVisible();
  await button(card(page), "Hủy").click();
  await ipc.release("vaultJobStatus", 2);
  await expect(card(page)).toContainText("Chưa có Chương nào được ghi.");
  await button(card(page), "Chạy lại").click();
  await expect(toast(page)).toContainText("Đã nhập 2 Chương");
  const sent = await ipc.requests("vaultFileImport");
  expect(sent[1].op_id).not.toBe(sent[0].op_id);
});

test("case 7: a job that ends elsewhere does not pull the author away", async ({
  page,
}) => {
  const ipc = await open(page, {
    manuscripts: { [md("Gió.md")]: book(1, 2) },
    faults: [{ command: "vaultJobStatus", callNumber: 1, hold: true }],
  });
  await button(page, "Nhập 2 Chương").click();
  await expect(card(page)).toBeVisible();
  await page.evaluate(() => (location.hash = "#/search"));
  await ipc.release("vaultJobStatus", 1);
  await expect(toast(page)).toContainText("Đã nhập 2 Chương");
  await expect(page).toHaveURL(/#\/search/);
});

test("edits wait for the author when the screen is left half way", async ({
  page,
}) => {
  await open(page, { manuscripts: { [md("Gió.md")]: book(1, 3) } });
  await rowMenu(page, 1, "Bỏ");
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(heading(page)).toHaveText("Thư viện");
  await page.evaluate(() => (location.hash = "#/p/import-manuscript"));
  await expect(rowAt(page, 1)).toContainText("đã bỏ");
});

test("opening the screen from a story points the waiting file at that story", async ({
  page,
}) => {
  await open(page, { manuscripts: { [md("Gió.md")]: book(1, 3) } });
  await rowMenu(page, 1, "Bỏ");
  await expect(combo(page, "Đưa vào")).toContainText("Truyện mới");
  await page.evaluate(() => (location.hash = "#/library"));
  await page
    .getByRole("link", { name: /Mùa gió chướng/ })
    .first()
    .click();
  await button(page, "Lệnh của Truyện").click();
  await page.getByRole("menuitem", { name: "Nhập bản thảo…" }).click();
  await expect(combo(page, "Đưa vào")).toContainText("Mùa gió chướng");
  await expect(rowAt(page, 1)).toContainText("đã bỏ");
});

test("case 9: a file changed after the preview is read again with the edits kept", async ({
  page,
}) => {
  const ipc = await open(page, { manuscripts: { [md("Gió.md")]: book(1, 2) } });
  await rowAt(page, 1)
    .getByRole("button", { name: "Bến 2", exact: true })
    .click();
  await page.keyboard.type("Đã sửa");
  await page.keyboard.press("Enter");
  await page.evaluate(
    ([path, text]) => {
      window.lilikanSample.manuscripts[path] = text;
    },
    [md("Gió.md"), `# Chương 0: Mới\n\nX.\n\n${book(1, 2)}`],
  );
  await button(page, "Nhập 2 Chương").click();
  await expect(page.locator("[data-changed]")).toContainText("Tệp đã đổi");
  await expect(rows(page)).toHaveCount(3);
  await expect(rowAt(page, 2)).toContainText("Đã sửa");
  await button(page, "Nhập 3 Chương").click();
  await expect(toast(page)).toContainText("Đã nhập 3 Chương");
  expect(await ipc.requests("vaultFileImport")).toHaveLength(2);
});

test("case 10: 3,000 chapters scroll with a handful of rows drawn", async ({
  page,
}) => {
  await open(page, { manuscripts: { [md("Dài.md")]: book(1, 3000) } });
  await expect(button(page, "Nhập 3.000 Chương")).toBeVisible();
  expect(await rows(page).count()).toBeLessThan(20);
  await rowAt(page, 0).focus();
  await page.keyboard.press("End");
  await expect(rowAt(page, 2999)).toBeFocused();
  await expect(rowAt(page, 2999)).toBeInViewport();
  expect(await rows(page).count()).toBeLessThan(20);
});

test("case 11: a read-only vault dims every entry and says why", async ({
  page,
}) => {
  const ipc = await open(page, { url: "/?vault=read-only#/library" });
  await button(page, "Lệnh của Thư viện").click();
  const entry = page.getByRole("menuitem", { name: /^Nhập bản thảo…/ });
  await expect(entry).toHaveAttribute("aria-disabled", "true");
  await expect(entry).toContainText("chỉ đọc");
  await page.goto("/?vault=read-only#/settings/data");
  await expect(button(page, "Nhập bản thảo…")).toBeDisabled();
  await page.goto("/?vault=read-only#/p/import-manuscript");
  await expect(button(page, "Chọn tệp khác…")).toBeDisabled();
  expect(await ipc.requests("vaultFileImportPreview")).toHaveLength(0);
});

test("the entry in Settings opens the same screen", async ({ page }) => {
  await open(page, { url: "/#/settings/data" });
  await button(page, "Nhập bản thảo…").click();
  await expect(heading(page)).toHaveText(PREVIEW);
});

for (const width of [1100, 1440])
  test(`the preview fits a ${width} px window`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    const long = "Tên Chương rất dài ".repeat(9).trim();
    await open(page, {
      manuscripts: {
        [md("Dài.md")]:
          `# Chương 1: ${long}\n\n${"Chữ dài. ".repeat(40)}\n\n${book(2, 20)}`,
      },
    });
    await expect(rows(page).first()).toBeVisible();
    const overflow = await page.evaluate(
      () =>
        document.documentElement.scrollWidth -
        document.documentElement.clientWidth,
    );
    expect(overflow).toBeLessThanOrEqual(0);
    const frame = await list(page).boundingBox();
    const dots = await rowAt(page, 0)
      .getByRole("button", { name: /^Lệnh của/ })
      .boundingBox();
    expect(dots.x + dots.width).toBeLessThanOrEqual(frame.x + frame.width);
    // Hàng nút dính đáy: nút nhập luôn trong cửa sổ.
    await expect(button(page, "Nhập 20 Chương")).toBeInViewport();
  });

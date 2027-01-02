// nhóm: tool-rail, scene-forms, transfer
// Cột công cụ nhớ chỗ, không bóp vùng viết; cột Timeline sửa, xóa được cảnh (phiếu P-F14). Số trong tên ca là hàng của
// Bảng ca.
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";
const PATCH_KEY = "lilikan.sample.patch";
const LINES = ["Đoạn một.", "Hạnh bước lên cầu.", "Gió thổi.", "Trời mưa."];

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(
    ([from, to]) => {
      const patched = sessionStorage.getItem(from);
      if (patched !== null) sessionStorage.setItem(to, patched);
      sessionStorage.removeItem(from);
      globalThis.lilikanSample = { faults: [], held: [], calls: [] };
    },
    [PATCH_KEY, SAMPLE_KEY],
  );
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const column = (page) => page.locator("[data-tool-body]");
const scenes = (page) => column(page).locator("[data-scene]");
const marks = (page) => page.locator("[data-scene-passage]");
const text = (page) => page.locator(".ProseMirror").first();
const dialog = (page) => page.getByRole("dialog");
const tool = (page) => page.locator('[data-tool-button="scene-panel"]');
const aside = (page) => page.locator("aside:has([data-tool-button])");
const grip = (page) => page.getByRole("separator", { name: "Đổi bề rộng cột" });
const addPlan = (page) => button(column(page), "Cảnh dự kiến");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const sent = async (page, name) =>
  (await ipcOf(page).calls()).filter(({ command }) => command === name);

async function patchVault(page, patch) {
  await page.evaluate(
    ([from, to, run]) => {
      const state = JSON.parse(sessionStorage.getItem(from));
      new Function("state", `(${run})(state)`)(state);
      sessionStorage.setItem(to, JSON.stringify(state));
    },
    [SAMPLE_KEY, PATCH_KEY, patch.toString()],
  );
  await page.reload();
  await expect(text(page)).toBeVisible();
}

// Tắt Timeline ở Truyện chứa Chương mang tên này.
async function turnTimelineOff(page, title) {
  const run = `(state) => {
    const { story_id } = state.chapters.find((row) => row.title === ${JSON.stringify(title)});
    state.tools ??= { rows: {}, received: {}, turns: [] };
    state.tools.rows[story_id] = { modules: { m04_tl: "off" }, features: {}, kit: null };
  }`;
  await patchVault(page, { toString: () => run });
}

async function newChapter(page, title, lines) {
  await button(page, "Chương mới").click();
  await expect(text(page)).toBeFocused();
  for (const [index, line] of lines.entries()) {
    if (index > 0) await page.keyboard.press("Enter");
    if (line) await page.keyboard.insertText(line);
  }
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

// Chương 1 «Thư» rồi Chương 2 «Cầu» đang mở.
async function openTwo(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Thư", ["Lá thư cũ.", "Mực đã phai."]);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Cầu", LINES);
}

async function selectLines(page, first, last) {
  await text(page).focus();
  await text(page).evaluate(
    (root, [a, b]) => {
      const blocks = root.querySelectorAll("p");
      const end = blocks[b - 1].firstChild;
      document
        .getSelection()
        .setBaseAndExtent(blocks[a - 1].firstChild, 0, end, end.length);
    },
    [first, last],
  );
}

async function makeScene(page, first, last, name) {
  await selectLines(page, first, last);
  await button(
    page.locator("[data-selection-bar]"),
    "Tạo cảnh từ vùng chọn…",
  ).click();
  if (name) await dialog(page).getByRole("textbox").fill(name);
  await button(dialog(page), "Tạo cảnh").click();
  await expect(dialog(page)).toBeHidden();
}

// Cảnh dự kiến với tóm tắt và loại có sẵn trong kho.
async function plannedScene(page, summary, type = null) {
  await openChapter(page);
  await tool(page).click();
  await addPlan(page).click();
  await expect(scenes(page)).toHaveCount(1);
  const run = `(state) => {
    Object.assign(state.timelineBook.scenes.find(({ title }) => title === "Cảnh dự kiến 1"), {
      title: "Bến đò", summary: ${JSON.stringify(summary)}, type_code: ${JSON.stringify(type)},
    });
  }`;
  await patchVault(page, { toString: () => run });
  await tool(page).click();
  await expect(scenes(page)).toContainText("Bến đò");
}

const more = (page, name = "Bến đò") =>
  button(column(page), `Lệnh cho cảnh ${name}`);
const item = (page, name) => page.getByRole("menuitem", { name, exact: true });

test("11 a planned scene shows its summary, three lines until clicked", async ({
  page,
}) => {
  await plannedScene(page, "Hạnh chờ đò. ".repeat(40).trim());
  const summary = column(page).locator("[data-scene-summary]");
  await expect(summary).toContainText("Hạnh chờ đò.");
  await expect(scenes(page)).not.toContainText("Chưa có văn bản");
  const lines = () =>
    summary.evaluate((node) =>
      Math.round(
        node.getBoundingClientRect().height /
          parseFloat(getComputedStyle(node).lineHeight),
      ),
    );
  expect(await lines()).toBe(3);
  await summary.click();
  expect(await lines()).toBeGreaterThan(5);
  await expect(summary).toHaveAttribute("aria-expanded", "true");
});

test("3 renaming from the column keeps the summary and the type, and can be undone", async ({
  page,
}) => {
  await plannedScene(page, "Chờ chuyến cuối.", "rest");
  await more(page).click();
  await item(page, "Xóa cảnh…").click();
  await expect(dialog(page)).not.toContainText("Chữ trong Chương");
  await button(dialog(page), "Hủy").click();
  await more(page).click();
  await item(page, "Sửa cảnh…").click();
  await dialog(page).getByLabel("Tên").fill("Bến cũ");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(dialog(page)).toBeHidden();
  await expect(scenes(page)).toContainText("Bến cũ");
  const [{ req }] = await sent(page, "tlSceneUpdate");
  expect(req).toMatchObject({
    title: "Bến cũ",
    summary: "Chờ chuyến cuối.",
    type_code: "rest",
  });
  await button(page, "Hoàn tác").last().click();
  await expect(scenes(page)).toContainText("Bến đò");
  await expect(scenes(page)).toContainText("Chờ chuyến cuối.");
});

test("3 right click and Shift+F10 open the same menu; deleting asks and can be undone", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page, 2, 3);
  await tool(page).click();
  await scenes(page).click({ button: "right" });
  await expect(item(page, "Sửa cảnh…")).toBeVisible();
  await expect(item(page, "Gắn thời gian…")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await scenes(page).focus();
  await page.keyboard.press("Shift+F10");
  await item(page, "Xóa cảnh…").click();
  await expect(dialog(page)).toContainText("Xóa cảnh «Hạnh bước lên cầu»?");
  await expect(dialog(page)).toContainText("Chữ trong Chương giữ nguyên.");
  await button(dialog(page), "Xóa cảnh").click();
  await expect(scenes(page)).toHaveCount(0);
  await expect(column(page).locator("[data-scene-column]")).toBeFocused();
  await expect(text(page)).toContainText("Hạnh bước lên cầu.");
  await button(page, "Hoàn tác").last().click();
  await expect(scenes(page)).toHaveCount(1);
});

test("3 a refused save keeps the dialog and the typed name", async ({
  page,
}) => {
  await plannedScene(page, null);
  await ipcOf(page).fail("tlSceneUpdate", 1, "storage.full");
  await more(page).click();
  await item(page, "Sửa cảnh…").click();
  await dialog(page).getByLabel("Tên").fill("Bến cũ");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(dialog(page).getByLabel("Tên")).toHaveValue("Bến cũ");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(scenes(page)).toContainText("Bến cũ");
});

test("4 a new planned scene opens its name; Enter saves, undo still drops the scene", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await addPlan(page).click();
  const name = scenes(page).getByRole("textbox");
  await expect(name).toBeFocused();
  await expect(name).toHaveValue("Cảnh dự kiến 1");
  await page.keyboard.type("Qua đò");
  await page.keyboard.press("Enter");
  await expect(scenes(page)).toHaveText(/Qua đò\s*Chưa có văn bản/);
  await button(page, "Hoàn tác").last().click();
  await expect(scenes(page)).toHaveCount(0);
});

test("4 leaving the name saves it, Escape keeps the temporary one", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await addPlan(page).click();
  await expect(scenes(page).getByRole("textbox")).toBeFocused();
  await page.keyboard.type("Qua đò");
  await text(page).click();
  await expect(scenes(page)).toContainText("Qua đò");
  await addPlan(page).click();
  await expect(scenes(page).getByRole("textbox")).toBeFocused();
  await page.keyboard.type("Bỏ đi");
  await page.keyboard.press("Escape");
  await expect(scenes(page).nth(1)).toContainText("Cảnh dự kiến 2");
  await expect(scenes(page).getByRole("textbox")).toHaveCount(0);
  expect(await sent(page, "tlSceneUpdate")).toHaveLength(1);
});

test("4 undo pressed while the name is open drops the scene after the rename", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await addPlan(page).click();
  await expect(scenes(page).getByRole("textbox")).toBeFocused();
  await page.keyboard.type("Qua đò");
  await button(page, "Hoàn tác").last().click();
  await expect(scenes(page)).toHaveCount(0);
  const order = (await ipcOf(page).calls())
    .map(({ command }) => command)
    .filter((name) => /^tlScene(Update|Archive)$/.test(name));
  expect(order).toEqual(["tlSceneUpdate", "tlSceneArchive"]);
});

test("5 the create dialog offers the type and the edit dialog shows it", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await selectLines(page, 2, 3);
  await button(
    page.locator("[data-selection-bar]"),
    "Tạo cảnh từ vùng chọn…",
  ).click();
  const type = dialog(page).getByRole("combobox", { name: "Loại cảnh" });
  await expect(type).toContainText("Hành động");
  await type.click();
  await page.getByRole("option", { name: "Đối thoại", exact: true }).click();
  await button(dialog(page), "Tạo cảnh").click();
  await expect(scenes(page)).toContainText("Đoạn 2–3 · Đối thoại");
  await more(page, "Hạnh bước lên cầu").click();
  await item(page, "Sửa cảnh…").click();
  await expect(type).toContainText("Đối thoại");
  await type.click();
  await page.getByRole("option", { name: "Hồi tưởng", exact: true }).click();
  await button(dialog(page), "Lưu cảnh").click();
  await expect(scenes(page)).toContainText("Đoạn 2–3 · Hồi tưởng");
});

test("5 the Timeline tab saves a change of type alone", async ({ page }) => {
  await plannedScene(page, null);
  const story = await page.evaluate(
    (key) =>
      JSON.parse(sessionStorage.getItem(key)).chapters.find(
        ({ title }) => title === "Cầu",
      ).story_id,
    SAMPLE_KEY,
  );
  await page.goto(`/#/p/timeline?${new URLSearchParams({ story })}`);
  // Soạn thảo còn lưu rồi mới rời, và cột của nó có nút ⋯ cùng tên.
  await expect(text(page)).toHaveCount(0);
  await button(page, "Lệnh cho cảnh Bến đò").click();
  await item(page, "Sửa cảnh…").click();
  const type = dialog(page).getByRole("combobox", { name: "Loại cảnh" });
  await expect(type).toContainText("Không đặt loại");
  await type.click();
  await page.getByRole("option", { name: "Hồi tưởng", exact: true }).click();
  await button(dialog(page), "Lưu cảnh").click();
  await expect(dialog(page)).toBeHidden();
  const [{ req }] = await sent(page, "tlSceneUpdate");
  expect(req).toMatchObject({ title: "Bến đò", type_code: "flashback" });
});

test("6 another chapter's column says so and leads back", async ({ page }) => {
  await openTwo(page);
  await tool(page).click();
  const counts = column(page).locator("[data-scene-counts]");
  const note = column(page).locator("[data-scene-elsewhere]");
  await expect(counts).toHaveText("Cầu · 0 cảnh · 4 đoạn");
  await expect(note).toHaveCount(0);
  await button(column(page), "Chương trước").click();
  await expect(note).toContainText(
    "Đang xem cột Chương 1 · khung viết vẫn ở Chương 2.",
  );
  await expect(counts).toHaveText("Thư · 0 cảnh · 2 đoạn");
  await button(column(page), "Về chương đang viết").click();
  await expect(note).toHaveCount(0);
  await expect(counts).toHaveText("Cầu · 0 cảnh · 4 đoạn");
  await expect(column(page).locator(":focus")).toHaveCount(1);
});

test("7 unbound paragraphs stand in their place, skip blank ones, and make a scene", async ({
  page,
}) => {
  await openChapter(page, [...LINES, "", "Chiều.", "Tối.", ""]);
  await makeScene(page, 2, 3);
  await tool(page).click();
  const rows = column(page).getByRole("listitem");
  await expect(rows).toHaveCount(3);
  await expect(rows.nth(0)).toContainText("Chưa gắn cảnh · đoạn 1");
  await expect(rows.nth(1)).toContainText("Hạnh bước lên cầu");
  await expect(rows.nth(2)).toContainText("Chưa gắn cảnh · đoạn 4–7");
  await rows
    .nth(2)
    .getByRole("button", { name: /^Chưa gắn cảnh/ })
    .click();
  await expect(marks(page)).toHaveCount(4);
  await button(rows.nth(2), "Tạo cảnh từ các đoạn này").click();
  await expect(dialog(page).locator("[data-scene-anchor]")).toHaveText(
    "Bản văn · Chương 1, đoạn 4–7",
  );
  await button(dialog(page), "Tạo cảnh").click();
  await expect(scenes(page)).toHaveCount(2);
  await expect(rows).toHaveCount(3);
  await expect(marks(page)).toHaveCount(0);
});

test("7 the command needs the frame that edits the chapter; blank text makes no row", async ({
  page,
}) => {
  await openTwo(page);
  await tool(page).click();
  const make = button(column(page), "Tạo cảnh từ các đoạn này");
  await expect(make).toBeVisible();
  await button(column(page), "Chương trước").click();
  await expect(column(page)).toContainText("Chưa gắn cảnh · đoạn 1–2");
  await expect(make).toHaveCount(0);
  await button(column(page), "Về chương đang viết").click();
  await text(page).focus();
  await page.keyboard.press("Control+A");
  await page.keyboard.press("Delete");
  await expect(column(page).locator("[data-scene-gap]")).toHaveCount(0);
});

test("8 focus goes to the top of the column after a retry", async ({
  page,
}) => {
  await openChapter(page);
  const reads = (await sent(page, "tlChapterScenesGet")).length;
  await ipcOf(page).fail("tlChapterScenesGet", reads + 1, "db.busy", {
    retry: true,
  });
  await tool(page).click();
  await button(column(page), "Thử lại").click();
  await expect(addPlan(page)).toBeVisible();
  await expect(column(page).locator("[data-scene-column]")).toBeFocused();
});

for (const width of [280, 420])
  test(
    `9 one 16 px margin and a one-line header at ${width} px`,
    { tag: width === 280 ? [] : "@lap" },
    async ({ page }) => {
      await openTwo(page);
      await tool(page).click();
      if (width === 420) await grip(page).press("End");
      const frame = await column(page).boundingBox();
      expect(Math.round(frame.width)).toBeGreaterThanOrEqual(width - 2);
      const left = await button(column(page), "Chương trước").boundingBox();
      const right = await addPlan(page).boundingBox();
      expect(Math.round(left.x - frame.x)).toBe(16);
      expect(Math.round(frame.x + frame.width - right.x - right.width)).toBe(
        16,
      );
      expect(Math.abs(left.y - right.y)).toBeLessThan(2);
      // Nhãn của lệnh ở dải chưa gắn cảnh không bị cắt.
      const cut = await button(
        column(page),
        "Tạo cảnh từ các đoạn này",
      ).evaluate((node) =>
        [node, ...node.querySelectorAll("*")].some(
          (part) => part.scrollWidth > part.clientWidth + 1 && part.clientWidth,
        ),
      );
      expect(cut).toBeFalsy();
      expect(
        await column(page).evaluate(
          (node) => node.scrollWidth - node.clientWidth,
        ),
      ).toBe(0);
    },
  );

test("10 picking the marked scene again clears it; the bar stands below the list", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page, 2, 3, "Hiên nhà");
  await tool(page).click();
  await scenes(page).click();
  const bar = column(page).locator("[data-scene-marking]");
  await expect(bar).toContainText("Đang tô đoạn 2–3 · Hiên nhà");
  const list = column(page).getByRole("list", { name: "Cảnh của Chương" });
  // Ở đáy cột, trên chỗ chừa sẵn (P-F79 đổi hàng 10 của P-F14).
  const { y, height } = await list.boundingBox();
  expect((await bar.boundingBox()).y).toBeGreaterThanOrEqual(y + height);
  await scenes(page).click();
  await expect(marks(page)).toHaveCount(0);
  await expect(bar).toHaveCount(0);
});

test("1 the column, its width and hidden buttons survive leaving the Studio", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  for (let press = 0; press < 5; press += 1)
    await grip(page).press("ArrowLeft");
  await expect(grip(page)).toHaveAttribute("aria-valuenow", "330");
  await page.getByRole("button", { name: "Sắp xếp và ẩn" }).click();
  const before = await page.locator("[data-tool-button]").count();
  await page
    .locator('[data-tool="versions"]')
    .getByLabel(/^Hiện /)
    .click();
  await expect(page.locator("[data-tool-button]")).toHaveCount(before - 1);
  await page.keyboard.press("Escape");
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await expect(tool(page)).toHaveCount(0);
  await page.goBack();
  await expect(addPlan(page)).toBeVisible();
  await expect(grip(page)).toHaveAttribute("aria-valuenow", "330");
  await expect(page.locator("[data-tool-button]")).toHaveCount(before - 1);
});

// Soạn thảo sát mép (phiếu P-F63) nên vùng viết rộng thêm 64 px: ở 1.100 px cột mặc định nay đứng cạnh, ở `COVERED`
// thì vùng viết còn 539 px như Bảng ca của P-F14.
const COVERED = 1036;

test("2 at 1100 px the column stands beside a page of at least 560 px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 800 });
  await openChapter(page);
  await tool(page).click();
  await expect(addPlan(page)).toBeVisible();
  await expect(aside(page)).not.toHaveAttribute("data-tool-overlay");
  const area = await page
    .locator("[data-panel]:not([inert]) [data-frame]")
    .boundingBox();
  expect(area.width).toBeGreaterThanOrEqual(560);
  const panel = await column(page).boundingBox();
  expect(area.x + area.width).toBeLessThanOrEqual(panel.x + 1);
});

test("2 in a narrower window the column covers the page instead of squeezing it", async ({
  page,
}) => {
  await page.setViewportSize({ width: COVERED, height: 800 });
  await openChapter(page, ["Nước dâng dưới chân cầu. ".repeat(30), "Hết."]);
  const size = async () => {
    const { width, height } = await text(page)
      .locator("p")
      .first()
      .boundingBox();
    return { width, height };
  };
  const before = await size();
  await tool(page).click();
  await expect(addPlan(page)).toBeVisible();
  expect(await size()).toEqual(before);
  await expect(aside(page)).toHaveAttribute("data-tool-overlay", "true");
  const panel = await column(page).boundingBox();
  const rail = await page.locator("nav:has([data-tool-button])").boundingBox();
  expect(Math.abs(panel.x + panel.width - rail.x)).toBeLessThan(2);
  await addPlan(page).focus();
  await page.keyboard.press("Escape");
  await expect(column(page)).toHaveCount(0);
  await expect(tool(page)).toBeFocused();
});

test("2 Escape goes to the find bar first, then closes the covering column", async ({
  page,
}) => {
  await page.setViewportSize({ width: COVERED, height: 800 });
  await openChapter(page);
  await tool(page).click();
  await text(page).focus();
  await page.keyboard.press("Control+F");
  await page.keyboard.type("Hạnh");
  await page.keyboard.press("Escape");
  await expect(addPlan(page)).toBeVisible();
  await text(page).focus();
  await page.keyboard.press("Escape");
  await expect(column(page)).toHaveCount(0);
  await expect(tool(page)).toBeFocused();
});

for (const width of [900, COVERED])
  for (const open of [false, true])
    test(`2 at ${width} px the export card stays clickable with the column ${open ? "open" : "closed"}`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: 800 });
      await openChapter(page);
      if (open) {
        await tool(page).click();
        await expect(aside(page)).toHaveAttribute("data-tool-overlay", "true");
      }
      await button(page, "Lệnh của tài liệu").click();
      await item(page, "Xuất Markdown…").click();
      const card = page.getByRole("region", { name: "Việc nền" });
      await expect(card).toContainText("Xong");
      await button(card, "Thu gọn thẻ việc nền").click({ timeout: 5000 });
      await page.getByRole("button", { name: /^Xuất Markdown · / }).click();
      await button(card, "Đóng").click({ timeout: 5000 });
      await expect(card).toHaveCount(0);
      await expect(column(page)).toHaveCount(open ? 1 : 0);
    });

test("2 the covering column stays above the find bar of the page", async ({
  page,
}) => {
  await page.setViewportSize({ width: 900, height: 800 });
  await openChapter(page);
  await tool(page).click();
  await text(page).focus();
  await page.keyboard.press("Control+F");
  const find = await page.locator(".find-bar").boundingBox();
  const panel = await column(page).boundingBox();
  expect(find.x + find.width).toBeGreaterThan(panel.x);
  const onTop = await aside(page).evaluate(
    (node, [x, y]) => node.contains(document.elementFromPoint(x, y)),
    [panel.x + panel.width / 2, find.y + find.height / 2],
  );
  expect(onTop).toBe(true);
});

test("2 a wide window keeps the column beside the page, and Escape does not close it", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await expect(aside(page)).not.toHaveAttribute("data-tool-overlay");
  await text(page).focus();
  await page.keyboard.press("Escape");
  await expect(addPlan(page)).toBeVisible();
});

test("12 a story with Timeline off has no Timeline button, and its open column closes", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await expect(addPlan(page)).toBeVisible();
  await turnTimelineOff(page, "Cầu");
  await expect(tool(page)).toHaveCount(0);
  await expect(page.locator("[data-tool-button]")).not.toHaveCount(0);
  await expect(column(page)).toHaveCount(0);
});

test("1 each tab remembers its own open tool", async ({ page }) => {
  await openChapter(page);
  await tool(page).click();
  await expect(addPlan(page)).toBeVisible();
  await page.keyboard.press("Control+T");
  await expect(page.getByRole("tab")).toHaveCount(2);
  await expect(column(page)).toHaveCount(0);
  await page.getByRole("tab").first().click();
  await expect(addPlan(page)).toBeVisible();
});

test("1 a row picked in the column of a chapter open in another tab brings the column along", async ({
  page,
}) => {
  await openTwo(page);
  await tool(page).click();
  await page.keyboard.press("Control+T");
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Thư" })
    .first()
    .click();
  await expect(
    page.locator("[data-panel]:not([inert]) .ProseMirror"),
  ).toContainText("Lá thư cũ.");
  await page.getByRole("tab").first().click();
  await button(column(page), "Chương trước").click();
  await column(page)
    .getByRole("button", { name: /^Chưa gắn cảnh/ })
    .click();
  await expect(page.getByRole("tab").nth(1)).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(marks(page)).toHaveCount(2);
  await expect(addPlan(page)).toBeVisible();
});

test("12 the rail follows the story being written", async ({ page }) => {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Thư", ["Lá thư cũ."]);
  const letter = new URL(page.url()).hash;
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Cầu", LINES);
  const bridge = new URL(page.url()).hash;
  await turnTimelineOff(page, "Thư");
  await tool(page).click();
  await expect(addPlan(page)).toBeVisible();
  const open = (hash) =>
    page.evaluate((next) => {
      globalThis.location.hash = next;
    }, hash);
  await open(letter);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư");
  await expect(tool(page)).toHaveCount(0);
  await expect(column(page)).toHaveCount(0);
  await open(bridge);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Cầu");
  await expect(tool(page)).toBeVisible();
});

test("the large window has the same commands as the column", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await button(aside(page), "Lệnh của bảng Timeline").click();
  await page.getByRole("menuitem").first().click();
  const large = dialog(page);
  await button(large, "Tạo cảnh từ các đoạn này").click();
  await expect(large.locator("[data-scene-anchor]")).toHaveText(
    "Bản văn · Chương 1, đoạn 1–4",
  );
  await button(large, "Tạo cảnh").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(scenes(page)).toContainText("Đoạn 1–4");
});

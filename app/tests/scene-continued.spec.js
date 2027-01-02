// Cảnh còn tiếp ở Chương sau: cột Timeline của Soạn thảo và trang Timeline (phiếu P-K46), chạy trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const LINES = [
  "Hạnh nhóm bếp.",
  "Khói bay lên mái.",
  "Ông Sáu ngồi đợi.",
  "Nồi cơm sôi.",
  "Mưa ngoài hiên.",
  "Ghe về tới bến.",
];
// Bộ mẫu đánh số lại cả Truyện khi chia, nên Chương đem chia thành Chương 2.
const ROW = "Bếp · tiếp từ Chương 2";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const item = (page, name) => page.getByRole("menuitem", { name, exact: true });
const panel = (page) => page.locator("[data-scene-panel]");
const entries = (page) => panel(page).locator("[data-scene]");
const marks = (page) => page.locator("[data-scene-passage]");
const rest = (page) => page.locator("[data-continued]");
const dialog = (page) => page.getByRole("dialog");
const menu = (row) => row.locator('button[aria-haspopup="menu"]');
const undo = (page) => button(page, "Hoàn tác").last();
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const sent = async (page, name) =>
  (await ipcOf(page).calls()).filter(({ command }) => command === name);

// Một Chương gồm sáu đoạn, mỗi cảnh phủ trọn các đoạn đã cho, rồi chia bằng `libChapterSplit` trước các đoạn ở `cuts`.
async function open(page, { scenes, cuts = [4], archive = false, query = "" }) {
  await page.addInitScript(() => {
    globalThis.lilikanSample = { calls: [], held: [], faults: [] };
  });
  await page.route("**/blank", (route) =>
    route.fulfill({ contentType: "text/html", body: "" }),
  );
  await page.goto("/blank");
  await page.evaluate(
    async ({ lines, scenes, cuts, archive, story_id }) => {
      const { sampleCommands } =
        await import("/src/lib/bridge/sample-commands.ts");
      const commands = sampleCommands(sessionStorage, {
        empty: false,
        failLibraryWith: null,
        chapters: 4,
      });
      const list = async () =>
        (
          await commands.libChapterList({
            story_id,
            context_id: null,
            scope: "story",
            volume_id: null,
          })
        ).chapters;
      const first = (await list()).find(({ chapter_no }) => chapter_no === 1);
      const context_id = "00000000-0000-0000-0000-000000000011";
      const read = (doc_id) =>
        commands.edDocOpen({
          context_id,
          doc_id,
          pane_id: "seed",
          is_main_pane: true,
          workspace_key: null,
          continue_writing: false,
        });
      const { doc_id } = first;
      const { revision_id } = await commands.edDocSave({
        op_id: crypto.randomUUID(),
        context_id,
        doc_id,
        pane_id: "seed",
        expected_rev: (await read(doc_id)).revision_id,
        save_kind: "manual",
        content: {
          type: "doc",
          content: lines.map((text, index) => ({
            type: "paragraph",
            attrs: { id: `p${index + 1}` },
            content: [{ type: "text", text }],
          })),
        },
      });
      for (const [title, from, to] of scenes)
        await commands.tlSceneCreateFromText({
          op_id: crypto.randomUUID(),
          context_id,
          doc_id,
          revision_id,
          start: { paragraph_id: `p${from}`, offset: 0 },
          end: { paragraph_id: `p${to}`, offset: lines[to - 1].length },
          timeline_name: "Mạch",
          fields: { title, type_code: "dialogue" },
        });
      let doc = doc_id;
      for (const paragraph of cuts) {
        const made = await commands.libChapterSplit({
          op_id: crypto.randomUUID(),
          context_id,
          doc_id: doc,
          expected_rev: (await read(doc)).revision_id,
          paragraph_id: `p${paragraph}`,
          offset: 0,
        });
        await commands.libChapterUpdate({
          op_id: crypto.randomUUID(),
          story_id,
          chapter_id: made.second_chapter_id,
          title: `Nửa sau ${paragraph}`,
        });
        doc = made.second_doc_id;
      }
      // Bỏ cảnh dự kiến của bộ mẫu để cột chỉ còn cảnh của ca thử.
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const book = state.timelineBook;
      book.scenes = book.scenes.filter(({ parts }) => parts);
      if (archive)
        state.chapters.find(
          ({ chapter_id }) => chapter_id === first.chapter_id,
        ).archived = true;
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { lines: LINES, scenes, cuts, archive, story_id: STORY },
  );
  await page.goto(`/?chapters=4${query}#/p/timeline?story=${STORY}`);
  await expect(page.locator("[data-timeline-title]")).toBeVisible();
  await expect(rest(page).first()).toBeVisible();
}

// Từ trang Timeline mở Chương trong Soạn thảo, rồi mở cột Timeline cạnh bài.
async function openColumn(page, title) {
  await page
    .locator("[data-chapter]")
    .filter({ hasText: title })
    .locator("[data-open]")
    .click();
  await page.locator('[data-tool-button="scene-panel"]').click();
  await expect(entries(page).first()).toBeVisible();
}

// Ca 1, 7.
test("the next chapter says the scene goes on, in the column and on the page", async ({
  page,
}) => {
  await open(page, { scenes: [["Bếp", 1, 6]] });
  await expect(rest(page)).toHaveCount(1);
  await expect(rest(page).locator("b")).toHaveText(ROW);
  // Đứng ngay dưới Chương sau, không đánh số, không thành cảnh thứ hai.
  await expect(page.locator("[data-chapter] + [data-continued]")).toHaveCount(
    1,
  );
  await expect(
    page.locator("[data-scene] b").filter({ hasText: "Bếp" }),
  ).toHaveText(["2.1 · Bếp"]);
  await rest(page).locator("[data-open]").click();
  await expect(
    dialog(page).getByRole("textbox", { name: "Tên", exact: true }),
  ).toHaveValue("Bếp");
  await button(dialog(page), "Hủy").click();

  await openColumn(page, "Nửa sau 4");
  await expect(entries(page)).toHaveCount(1);
  await expect(entries(page).locator("b")).toHaveText(ROW);
  await expect(panel(page)).not.toContainText("Chưa gắn cảnh");
  await expect(panel(page)).not.toContainText("chưa có cảnh");
  await expect(panel(page).locator("[data-scene-counts]")).toContainText(
    "0 cảnh · 3 đoạn",
  );
  await entries(page).click();
  await expect(marks(page)).toHaveText(LINES.slice(3));
  await menu(panel(page).locator("li")).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Sửa cảnh…",
    "Tách thành cảnh riêng…",
  ]);
});

// Ca 2, 3.
test("the rest stands before the next scene and names the first chapter", async ({
  page,
}) => {
  await open(page, {
    scenes: [
      ["Bếp", 1, 5],
      ["Bến", 6, 6],
    ],
    cuts: [3, 5],
  });
  await expect(rest(page).locator("b")).toHaveText([ROW, ROW]);
  await openColumn(page, "Nửa sau 5");
  await expect(entries(page).locator("b")).toHaveText([ROW, "Bến"]);
  await expect(panel(page).locator("[data-scene-gap]")).toHaveCount(0);
  await expect(panel(page).locator("[data-scene-counts]")).toContainText(
    "1 cảnh · 2 đoạn",
  );
});

// Ca 4.
test("the row stays when the first chapter is archived", async ({ page }) => {
  await open(page, { scenes: [["Bếp", 1, 6]], archive: true });
  await expect(rest(page).locator("b")).toHaveText("Bếp · phần đầu ở Lưu trữ");
});

// Ca 8 ở cột, chỉ bằng bàn phím: tách, đặt tên ngay, một Hoàn tác trả lại dòng «tiếp từ».
test("splitting from the column asks for a name and undoes in one step", async ({
  page,
}) => {
  await open(page, { scenes: [["Bếp", 1, 6]] });
  await openColumn(page, "Nửa sau 4");
  await entries(page).focus();
  await page.keyboard.press("Tab");
  await expect(menu(panel(page).locator("li"))).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(item(page, "Sửa cảnh…")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  const name = panel(page).getByRole("textbox");
  await expect(name).toBeFocused();
  await expect(name).toHaveValue("");
  await page.keyboard.type("Mưa");
  await page.keyboard.press("Enter");
  await expect(entries(page).locator("b")).toHaveText("Mưa");
  await expect(entries(page)).toContainText("Đoạn 1–3");
  await expect(panel(page).locator("[data-scene-counts]")).toContainText(
    "1 cảnh",
  );
  await undo(page).click();
  await expect(entries(page).locator("b")).toHaveText(ROW);
  const [split] = await sent(page, "tlScenePartSplit");
  const [back] = await sent(page, "tlScenePartSplitUndo");
  expect(back.req.target_op_id).toBe(split.req.op_id);
});

// Ca 8: để trống tên thì cảnh vẫn có, lần sau vẫn sửa được.
test("the new scene may stay without a name", async ({ page }) => {
  await open(page, { scenes: [["Bếp", 1, 6]] });
  await openColumn(page, "Nửa sau 4");
  await menu(panel(page).locator("li")).click();
  await item(page, "Tách thành cảnh riêng…").click();
  await expect(panel(page).getByRole("textbox")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(panel(page).getByRole("textbox")).toHaveCount(0);
  await expect(entries(page)).toHaveCount(1);
  await expect(entries(page).locator("b")).not.toContainText("Bếp");
  expect(await sent(page, "tlSceneUpdate")).toHaveLength(0);
});

// Ca 8 ở trang Timeline: đặt tên ở hộp cảnh xong, nút Hoàn tác vẫn là của cả lượt tách.
test("naming on the page keeps the undo of the split", async ({ page }) => {
  await open(page, { scenes: [["Bếp", 1, 6]] });
  await menu(rest(page)).click();
  await item(page, "Tách thành cảnh riêng…").click();
  const name = dialog(page).getByRole("textbox", { name: "Tên", exact: true });
  await expect(name).toHaveValue("");
  await name.fill("Mưa");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(dialog(page)).toBeHidden();
  await expect(rest(page)).toHaveCount(0);
  const made = page.locator("[data-scene]").filter({ hasText: "Mưa" });
  await expect(made.locator("b")).toHaveText("3.1 · Mưa");
  await expect(menu(made)).toBeFocused();
  await undo(page).click();
  await expect(rest(page).locator("b")).toHaveText(ROW);
  await expect(made).toHaveCount(0);
});

// Ca 8: bỏ hộp đặt tên thì cảnh ở lại không tên, focus tới nó.
test("leaving the name box keeps the new scene", async ({ page }) => {
  await open(page, { scenes: [["Bếp", 1, 6]] });
  await menu(rest(page)).click();
  await item(page, "Tách thành cảnh riêng…").click();
  await button(dialog(page), "Hủy").click();
  const made = page.locator("[data-scene]").filter({ hasText: "3.1" });
  await expect(made).toHaveCount(1);
  await expect(menu(made)).toBeFocused();
  await undo(page).click();
  await expect(rest(page).locator("b")).toHaveText(ROW);
});

// MHT-06: lượt tách chưa rõ kết quả thì bấm lại gửi cùng `op_id`.
for (const place of ["column", "page"])
  test(`a split that failed is sent again from the ${place}`, async ({
    page,
  }) => {
    await open(page, { scenes: [["Bếp", 1, 6]] });
    if (place === "column") await openColumn(page, "Nửa sau 4");
    const row = place === "column" ? panel(page).locator("li") : rest(page);
    await ipcOf(page).fail("tlScenePartSplit", 1, "op.timeout");
    for (let turn = 1; turn <= 2; turn += 1) {
      await menu(row).click();
      await item(page, "Tách thành cảnh riêng…").click();
      await expect
        .poll(async () => (await sent(page, "tlScenePartSplit")).length)
        .toBe(turn);
      if (turn === 1) {
        await expect(page.locator("[data-toast]")).toContainText(
          "mất quá nhiều thời gian",
        );
        await expect(row.locator("b")).toHaveText(ROW);
      }
    }
    await expect(
      place === "column"
        ? panel(page).getByRole("textbox")
        : dialog(page).getByRole("textbox", { name: "Tên", exact: true }),
    ).toBeVisible();
    const [one, two] = await sent(page, "tlScenePartSplit");
    expect(two.req.op_id).toBe(one.req.op_id);
  });

// Kho chỉ đọc: đọc được dòng, không có lệnh ghi.
test("a read only vault shows the row without commands", async ({ page }) => {
  await open(page, { scenes: [["Bếp", 1, 6]], query: "&vault=read-only" });
  await expect(rest(page).locator("b")).toHaveText(ROW);
  await expect(
    rest(page).getByRole("button", { name: /^Lệnh cho cảnh/ }),
  ).toBeDisabled();
  await openColumn(page, "Nửa sau 4");
  await expect(entries(page).locator("b")).toHaveText(ROW);
  await expect(menu(panel(page).locator("li"))).toHaveCount(0);
});

// Tên dài ở hai cỡ cửa sổ của Miền hỗ trợ: dòng không tràn, chữ nhạt hơn cảnh của chính Chương.
for (const width of [1100, 1440])
  test(`a long name stays inside its row at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    const long = "Bếp lửa nhà ông Sáu trong đêm nước lớn ".repeat(4).trim();
    await open(page, {
      scenes: [
        [long, 1, 5],
        ["Bến", 6, 6],
      ],
    });
    const fits = (row) =>
      row.evaluate((node) => {
        const box = node.getBoundingClientRect();
        return [...node.querySelectorAll("b, button, small")].every((part) => {
          const inner = part.getBoundingClientRect();
          return inner.left >= box.left - 1 && inner.right <= box.right + 1;
        });
      });
    const color = (row) =>
      row.locator("b").evaluate((node) => getComputedStyle(node).color);
    expect(await fits(rest(page))).toBe(true);
    expect(await color(rest(page))).not.toBe(
      await color(page.locator("[data-scene]").filter({ hasText: "Bến" })),
    );
    await openColumn(page, "Nửa sau 4");
    const rows = panel(page).locator("li");
    expect(await fits(rows.first())).toBe(true);
    expect(await color(rows.first())).not.toBe(await color(rows.last()));
  });

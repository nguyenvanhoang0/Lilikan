// nhóm: scene-forms, tool-rail
// Cảnh ở nơi đang viết trên Soạn thảo thật (phiếu P-B48), chạy trên bộ lệnh mẫu.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";
import { paperName } from "./support/paper-name.js";

const SAMPLE_KEY = "lilikan.sample";
// Rời trang thì Soạn thảo còn lưu lần cuối, nên kho đã sửa chỉ đặt vào lúc trang mới nạp.
const PATCH_KEY = "lilikan.sample.patch";
const FAULTS_KEY = "lilikan.sample.faults";
const OFF = "Tính năng này đang tắt";
const LINES = ["Đoạn một.", "Hạnh bước lên cầu.", "Gió thổi.", "Trời mưa."];

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(
    ([from, to]) => {
      const patched = sessionStorage.getItem(from);
      if (patched !== null) sessionStorage.setItem(to, patched);
      sessionStorage.removeItem(from);
    },
    [PATCH_KEY, SAMPLE_KEY],
  );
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
const panel = (page) => page.locator("[data-scene-panel]");
const scenes = (page) => page.locator("[data-scene]");
const marks = (page) => page.locator("[data-scene-passage]");
const bar = (page) => page.locator("[data-selection-bar]");
const openBar = (page) => button(bar(page), "Tạo cảnh từ vùng chọn…");
const dialog = (page) => page.getByRole("dialog");
const nameField = (page) => dialog(page).getByRole("textbox");
const confirm = (page) => button(dialog(page), "Tạo cảnh");
const tool = (page) => page.locator('[data-tool-button="scene-panel"]');
const addPlan = (page) => button(panel(page), "Cảnh dự kiến");
const frame = (page, title) =>
  page.locator("[data-frame]:not([inert])").filter({
    has: page.locator("section > header .name", { hasText: title }),
  });
const text = (scope) => scope.locator(".ProseMirror");
const ipcOf = (page) => sampleIpc(page.evaluate.bind(page));
const sent = async (page, ...commands) =>
  (await ipcOf(page).calls()).filter(({ command }) =>
    commands.includes(command),
  );

// Sửa kho mẫu rồi tải lại trang, như khi nơi khác đã đổi kho.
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
  await expect(text(page).first()).toBeVisible();
}

async function write(page, lines) {
  for (const [index, line] of lines.entries()) {
    if (index > 0) await page.keyboard.press("Enter");
    if (line) await page.keyboard.insertText(line);
  }
}

// Chương mới mang tên và các đoạn cho trước, mở trong Soạn thảo.
async function newChapter(page, title, lines) {
  await button(page, "Chương mới").click();
  await expect(text(page)).toBeFocused();
  await write(page, lines);
  await paperName(page).click();
  await page.keyboard.type(title);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
}

async function openChapter(page, lines = LINES, query = "") {
  await page.goto(`/${query}`);
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Cầu", lines);
}

// Hai Chương: «Thư» ở khung bên, «Cầu» là bản chính đang sửa.
async function openPair(page) {
  // Đủ rộng để mở cột công cụ mà hai khung vẫn cùng hiện.
  await page.setViewportSize({ width: 1900, height: 800 });
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Thư", ["Lá thư cũ.", "Mực đã phai."]);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Cầu", LINES);
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page
    .locator("[data-panel]:not([inert]) .openers button", { hasText: "Thư" })
    .first()
    .click();
  await expect(text(frame(page, "Thư"))).toContainText("Lá thư cũ.");
}

// Bôi từ (đoạn, vị trí) tới (đoạn, vị trí), đoạn đếm từ 1, vị trí theo UTF-16.
async function select(scope, [fromNo, from], [toNo, to]) {
  await text(scope).focus();
  await text(scope).evaluate(
    (root, [a, x, b, y]) => {
      const point = (no, offset) => {
        const block = root.querySelectorAll("p")[no - 1];
        const node = block.firstChild;
        return node?.nodeType === Node.TEXT_NODE
          ? [node, offset ?? node.length]
          : [block, 0];
      };
      document.getSelection().setBaseAndExtent(...point(a, x), ...point(b, y));
    },
    [fromNo, from, toNo, to],
  );
}

async function makeScene(page, from = [2, 0], to = [3, null], scope = page) {
  await select(scope, from, to);
  await openBar(page).click();
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
}

test("the goal: save, create from two paragraphs, mark them, undo", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await expect(panel(page)).toContainText("Chương này chưa có cảnh");
  await select(page, [2, 0], [3, null]);
  const before = (await sent(page, "edDocSave")).length;
  await openBar(page).click();
  await expect(nameField(page)).toHaveValue("Hạnh bước lên cầu");
  await expect(dialog(page).locator("[data-scene-anchor]")).toHaveText(
    "Bản văn · Chương 1, đoạn 2–3",
  );
  await confirm(page).click();
  await expect(scenes(page)).toHaveCount(1);
  await expect(scenes(page)).toContainText("Hạnh bước lên cầu");
  await expect(scenes(page)).toContainText("Đoạn 2–3 · Hành động");

  const steps = await sent(page, "edDocSave", "tlSceneCreateFromText");
  expect(steps.slice(before).at(-1).command).toBe("tlSceneCreateFromText");
  const { req } = steps.at(-1);
  const saved = steps.findLast(({ command }) => command === "edDocSave").req;
  expect(JSON.stringify(saved.content)).toContain("Trời mưa.");
  const ids = saved.content.content.map(({ attrs }) => attrs.id);
  expect(req.start).toEqual({ paragraph_id: ids[1], offset: 0 });
  expect(req.end).toEqual({ paragraph_id: ids[2], offset: 9 });
  expect(req.timeline_name).not.toBe("");

  await scenes(page).click();
  await expect(marks(page)).toHaveText([LINES[1], LINES[2]]);
  await button(panel(page), "Bỏ tô").click();
  await expect(marks(page)).toHaveCount(0);

  await button(page, "Hoàn tác").last().click();
  await expect(scenes(page)).toHaveCount(0);
  expect(await sent(page, "tlSceneArchive")).toHaveLength(1);
});

test("text typed just before is saved first, with the revision the scene is bound to", async ({
  page,
}) => {
  await openChapter(page);
  await page.keyboard.press("Escape");
  await text(page).focus();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Vừa gõ.");
  await makeScene(page, [4, 0], [4, null]);
  const steps = await sent(page, "edDocSave", "tlSceneCreateFromText");
  expect(steps.at(-2).command).toBe("edDocSave");
  expect(steps.at(-2).req.save_kind).toBe("manual");
  expect(JSON.stringify(steps.at(-2).req.content)).toContain("Vừa gõ.");
});

test("a failed save creates nothing and keeps the typed name", async ({
  page,
}) => {
  await openChapter(page);
  await text(page).focus();
  await page.keyboard.press("Control+End");
  await ipcOf(page).fail("edDocSave", undefined, "db.disk_full", {
    match: { save_kind: "manual" },
  });
  await page.keyboard.type("!");
  await select(page, [2, 0], [2, null]);
  await openBar(page).click();
  await nameField(page).fill("Tên tự đặt");
  // Thanh nổi dựng lại khi hộp đang mở thì đứng trên hộp và che câu báo lỗi.
  await bar(page).evaluate((root) => root.setAttribute("data-before", ""));
  await confirm(page).click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(page.locator("[data-selection-bar][data-before]")).toHaveCount(
    1,
  );
  await expect(nameField(page)).toHaveValue("Tên tự đặt");
  expect(await sent(page, "tlSceneCreateFromText")).toHaveLength(0);
});

test("creating again after no answer leaves one scene, with the later name", async ({
  page,
}) => {
  await page.clock.install();
  await openChapter(page);
  await tool(page).click();
  await ipcOf(page).hold("tlSceneCreateFromText", 1);
  await select(page, [2, 0], [2, null]);
  await openBar(page).click();
  await confirm(page).click();
  await expect.poll(() => ipcOf(page).held()).toHaveLength(1);
  await page.clock.fastForward(60_000);
  await expect(dialog(page).locator("[data-presentation]")).toBeVisible();
  await nameField(page).fill("Tên mới");
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await ipcOf(page).release("tlSceneCreateFromText", 1);
  await expect(scenes(page)).toHaveCount(1);
  await expect(scenes(page)).toContainText("Tên mới");
  await expect(scenes(page)).toContainText("Đoạn 2 · Hành động");
  const ops = (await sent(page, "tlSceneCreateFromText")).map(
    ({ req }) => req.op_id,
  );
  expect(ops).toHaveLength(2);
  expect(new Set(ops).size).toBe(1);
});

test("a stale revision is saved and sent once more with the same operation", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await ipcOf(page).fail("tlSceneCreateFromText", 1, "conflict.stale");
  await makeScene(page);
  await expect(scenes(page)).toHaveCount(1);
  const ops = (await sent(page, "tlSceneCreateFromText")).map(
    ({ req }) => req.op_id,
  );
  expect(ops).toHaveLength(2);
  expect(new Set(ops).size).toBe(1);
});

test("two stale answers in a row keep the dialog and the name", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await ipcOf(page).fail("tlSceneCreateFromText", 1, "conflict.stale");
  await ipcOf(page).fail("tlSceneCreateFromText", 2, "conflict.stale");
  await select(page, [2, 0], [2, null]);
  await openBar(page).click();
  await nameField(page).fill("Tên tự đặt");
  await confirm(page).click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(nameField(page)).toHaveValue("Tên tự đặt");
  expect(await sent(page, "tlSceneCreateFromText")).toHaveLength(2);
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(scenes(page)).toHaveCount(1);
});

test("a lost anchor asks to be bound again and an own type keeps its name", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page, [2, 0], [2, null]);
  await makeScene(page, [4, 0], [4, null]);
  await patchVault(page, (state) => {
    const book = state.timelineBook;
    book.types = [
      { type_code: "duel", name: "Đấu kiếm", color: null, builtin: false },
    ];
    const [placed, lost] = book.scenes.slice(-2);
    placed.type_code = "duel";
    lost.parts[0].start.paragraph_id = "gone";
  });
  await tool(page).click();
  await expect(scenes(page)).toHaveCount(2);
  await expect(scenes(page).nth(0)).toContainText("Đoạn 2 · Đấu kiếm");
  await expect(scenes(page).nth(1)).toContainText("Cần gắn lại");
  await expect(panel(page)).not.toContainText("Chưa có văn bản");
  await expect(panel(page).locator("button[data-scene]")).toHaveCount(1);
});

test("a scene of several parts shows a line for each and marks them all", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page, [1, 0], [1, null]);
  await makeScene(page, [4, 0], [4, null]);
  await patchVault(page, (state) => {
    const [first, second] = state.timelineBook.scenes.slice(-2);
    const lost = structuredClone(second.parts[0]);
    lost.end.paragraph_id = "gone";
    first.parts.push(second.parts[0], lost);
    second.archived = true;
  });
  await tool(page).click();
  await expect(scenes(page).locator("small")).toHaveText([
    "Đoạn 1 · Hành động",
    "Đoạn 4 · Hành động",
    "Cần gắn lại",
  ]);
  await scenes(page).click();
  await expect(marks(page)).toHaveText([LINES[0], LINES[3]]);
});

test("offsets count whole characters, so emoji and stacked marks keep their place", async ({
  page,
}) => {
  const line = "😀👩‍🚀 e\u0302\u0301m.";
  await openChapter(page, ["Mở đầu.", line, "Hết."]);
  await makeScene(page, [2, 2], [2, line.length]);
  const { req } = (await sent(page, "tlSceneCreateFromText")).at(-1);
  expect([req.start.offset, req.end.offset]).toEqual([1, [...line].length]);
  await page.reload();
  await tool(page).click();
  await scenes(page).click();
  await expect(marks(page)).toHaveText([line]);
});

test("numbers follow a paragraph added above and the column reads again after the save", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await makeScene(page);
  await expect(scenes(page)).toContainText("Đoạn 2–3");
  // Bấm chuột đặt con trỏ ngay; phím Home sau `focus()` bị trình soạn đặt lại vùng chọn cũ.
  await text(page)
    .locator("p")
    .first()
    .click({ position: { x: 1, y: 8 } });
  await page.keyboard.press("Home");
  const reads = (await sent(page, "tlChapterScenesGet")).length;
  await page.keyboard.type("Mới.");
  await page.keyboard.press("Enter");
  await expect(scenes(page)).toContainText("Đoạn 3–4");
  await expect
    .poll(async () => (await sent(page, "tlChapterScenesGet")).length)
    .toBeGreaterThan(reads);
  await expect(scenes(page)).toContainText("Đoạn 3–4");
});

test("P-G63 case 9: Enter before the sentence moves the scene with it, not to the blank line", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await makeScene(page, [2, 0], [2, null]);
  await expect(scenes(page)).toContainText("Đoạn 2 ·");
  const { req } = (await sent(page, "tlSceneCreateFromText")).at(-1);
  await select(page, [2, 0], [2, 0]);
  await page.keyboard.press("Enter");
  await expect(scenes(page)).toContainText("Đoạn 3 ·");
  await scenes(page).click();
  await expect(marks(page)).toHaveText([LINES[1]]);
  await expect
    .poll(async () => {
      const saved = (await sent(page, "edDocSave")).at(-1).req.content.content;
      return saved.map(({ attrs, content }) => [
        attrs.id === req.start.paragraph_id,
        content?.[0].text ?? "",
      ]);
    })
    .toEqual([
      [false, LINES[0]],
      [false, ""],
      [true, LINES[1]],
      [false, LINES[2]],
      [false, LINES[3]],
    ]);
});

for (const [what, lines, shown] of [
  ["paragraphs 2 and 3", LINES, "Đoạn 2–3"],
  ["paragraph 2 when 3 is blank", [LINES[0], LINES[1], "", LINES[3]], "Đoạn 2"],
]) {
  test(`a selection ending at the start of paragraph 4 is bound to ${what}`, async ({
    page,
  }) => {
    await openChapter(page, lines);
    await tool(page).click();
    await makeScene(page, [2, 0], [4, 0]);
    await expect(scenes(page)).toContainText(shown);
    const saves = (await sent(page, "edDocSave")).length;
    await text(page).focus();
    await page.keyboard.press("Control+End");
    await page.keyboard.press("Shift+Home");
    await page.keyboard.press("Backspace");
    await page.keyboard.press("Backspace");
    await expect
      .poll(async () => (await sent(page, "edDocSave")).length)
      .toBeGreaterThan(saves);
    await expect(scenes(page)).toContainText(`${shown} · Hành động`);
  });
}

test("the column follows the focused frame and never shows another chapter's scenes", async ({
  page,
}) => {
  await openPair(page);
  await makeScene(page, [1, 0], [1, null], frame(page, "Cầu"));
  await tool(page).click();
  await text(frame(page, "Cầu")).click();
  await expect(panel(page)).toContainText("Chương 2");
  const count = (await sent(page, "tlChapterScenesGet")).length;
  await ipcOf(page).hold("tlChapterScenesGet", count + 1);
  await text(frame(page, "Thư")).click();
  await expect(panel(page)).toContainText("Chương 1");
  await expect(scenes(page)).toHaveCount(0);
  await expect(panel(page).getByRole("status")).toBeVisible();
  await ipcOf(page).release("tlChapterScenesGet", count + 1);
  await expect(panel(page)).toContainText("Chương này chưa có cảnh");
});

test("stepping stays in the column; picking a scene of a closed chapter opens and marks it", async ({
  page,
}) => {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Thư", ["Lá thư cũ.", "Mực đã phai."]);
  await makeScene(page, [2, 0], [2, null]);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Cầu", LINES);
  await tool(page).click();
  const address = page.url();
  await button(panel(page), "Chương trước").click();
  await expect(scenes(page)).toContainText("Đoạn 2 · Hành động");
  expect(page.url()).toBe(address);
  await scenes(page).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư");
  await expect(marks(page)).toHaveText(["Mực đã phai."]);
});

test("a planned scene goes under the volume line and can be undone", async ({
  page,
}) => {
  await openChapter(page);
  await tool(page).click();
  await addPlan(page).click();
  // Tên mở sẵn để gõ (P-F14 hàng 4); Esc giữ tên tạm.
  await expect(scenes(page).getByRole("textbox")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(scenes(page)).toHaveText(/Cảnh dự kiến 1\s*Chưa có văn bản/);
  await expect(panel(page).locator("[data-planned-group]")).toHaveText(
    "Chưa phân bổ",
  );
  await button(page, "Hoàn tác").last().click();
  await expect(scenes(page)).toHaveCount(0);
});

test("a chapter whose volume went to the archive says so and offers no command", async ({
  page,
}) => {
  await openPair(page);
  await text(frame(page, "Cầu")).click();
  await tool(page).click();
  await expect(panel(page)).toContainText("Chương 2");
  await expect(addPlan(page)).toBeEnabled();
  const count = (await sent(page, "tlChapterScenesGet")).length;
  await ipcOf(page).fail("tlChapterScenesGet", count + 1, "notfound.archived");
  await text(frame(page, "Thư")).click();
  const column = page.locator("[data-tool-body]");
  await expect(column).toContainText(
    "Chương này đang ở Lưu trữ nên không xem được cảnh.",
  );
  await expect(addPlan(page)).toBeDisabled();
  await text(frame(page, "Cầu")).click();
  await expect(addPlan(page)).toBeEnabled();
});

test("with Timeline off the scenes stay, the column is dim and the bar has no scene command", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page);
  const { hash } = new URL(page.url());
  await page.goto(`/?timeline=off${hash}`);
  await tool(page).click();
  await expect(panel(page)).toContainText(OFF);
  await expect(scenes(page)).toHaveCount(1);
  await expect(addPlan(page)).toBeDisabled();
  await select(page, [1, 0], [1, null]);
  await expect(button(bar(page), "Đậm")).toBeVisible();
  await expect(openBar(page)).toHaveCount(0);
});

test("a read-only vault shows scenes and has no command that writes", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page);
  const { hash } = new URL(page.url());
  await page.goto(`/?vault=read-only${hash}`);
  await tool(page).click();
  await expect(scenes(page)).toHaveCount(1);
  await expect(addPlan(page)).toBeDisabled();
  await scenes(page).click();
  await expect(marks(page)).toHaveCount(2);
  // Đóng cột thì không còn nút «Bỏ tô», nên phần tô cũng hết.
  await tool(page).click();
  await expect(marks(page)).toHaveCount(0);
  await text(page).evaluate((root) => {
    document.getSelection().selectAllChildren(root);
  });
  await expect(bar(page).getByRole("button")).toHaveText(["Sao chép"]);
});

test("drafts explain why they have no scenes", async ({ page }) => {
  await page.goto("/");
  await page
    .getByRole("button", { name: /Tạo nháp$/ })
    .first()
    .click();
  await expect(text(page)).toBeFocused();
  await tool(page).click();
  await expect(panel(page)).toHaveText(
    "Bản thảo độc lập không thuộc Truyện nào nên chưa có Timeline.",
  );
  await page.keyboard.press("Escape");
});

// Bản thảo trong Truyện của trang đang mở (phiếu P-E70, hàng 5, 6).
async function openStoryDraft(page) {
  await button(page, "+ Bản thảo").click();
  await expect(text(page)).toBeFocused();
}
const column = (page) => page.locator("[data-tool-body]");
// Nạp lại trang với các lỗi đặt sẵn cho lượt đọc lúc mở.
async function reloadWith(page, faults) {
  await page.evaluate(
    ([key, items]) => {
      sessionStorage.setItem(key, JSON.stringify(items));
    },
    [FAULTS_KEY, faults],
  );
  await page.reload();
  await expect(text(page).first()).toBeVisible();
}

test("P-E70 a draft in a story whose chapters cannot be read says so and retries", async ({
  page,
}) => {
  await openChapter(page);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await openStoryDraft(page);
  await reloadWith(page, [{ command: "libChapterList", code: "db.busy" }]);
  await tool(page).click();
  await expect(button(column(page), "Thử lại")).toBeVisible();
  await expect(column(page)).not.toContainText("Truyện chưa có Chương");
  await button(column(page), "Thử lại").click();
  await expect(column(page)).toContainText(
    "Bản thảo này chưa thuộc Chương nào",
  );
});

test("P-E70 a chapter keeps its scenes when the chapter list cannot be read", async ({
  page,
}) => {
  await openChapter(page);
  await makeScene(page);
  await reloadWith(page, [{ command: "libChapterList", code: "db.busy" }]);
  await tool(page).click();
  await expect(scenes(page)).toHaveCount(1);
  await expect(addPlan(page)).toBeEnabled();
  await expect(button(column(page), "Thử lại")).toHaveCount(0);
});

test("P-E70 a draft in a story without chapters says the story has none", async ({
  page,
}) => {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await openStoryDraft(page);
  await tool(page).click();
  await expect(panel(page)).toContainText("Truyện chưa có Chương");
});

test("P-E70 a draft in a story with chapters belongs to none of them", async ({
  page,
}) => {
  await openChapter(page);
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await openStoryDraft(page);
  await tool(page).click();
  await expect(column(page)).toContainText(
    "Bản thảo này chưa thuộc Chương nào",
  );
});

test("P-E70 a planned scene of a chapter in a volume names the volume", async ({
  page,
}) => {
  await openChapter(page);
  await patchVault(page, (state) => {
    const chapter = state.chapters.find(({ title }) => title === "Cầu");
    const story = state.stories.find(
      ({ story }) => story.story_id === chapter.story_id,
    );
    const volume = {
      ...(state.stories.flatMap(({ volumes }) => volumes)[0] ?? {}),
      volume_id: "00000000-0000-4000-8000-000000000e70",
      title: "Mùa nước nổi",
      position_no: 1,
      sort_key: "00000001",
    };
    story.volumes = [volume];
    chapter.volume_id = volume.volume_id;
  });
  await tool(page).click();
  await addPlan(page).click();
  await expect(panel(page).locator("[data-planned-group]")).toHaveText(
    "Dự kiến của Mùa nước nổi",
  );
});

test("the rail holds only registered tools and keeps the line being written", async ({
  page,
}) => {
  await openChapter(page, [
    ...Array.from({ length: 14 }, () => "Nước dâng dưới chân cầu. ".repeat(12)),
    "Dòng cuối.",
  ]);
  await expect(page.locator("[data-tool-button]")).toHaveCount(4);
  const last = text(page).locator("p").last();
  await text(page).focus();
  await page.keyboard.press("Control+End");
  const top = async () => (await last.boundingBox()).y;
  const before = await top();
  await tool(page).click();
  await expect(panel(page)).toBeVisible();
  await expect
    .poll(async () => Math.abs((await top()) - before))
    .toBeLessThan(3);
  const box = await page.locator("aside:has([data-scene-panel])").boundingBox();
  expect(Math.round(box.width)).toBe(64 + 280);
  expect(box.x + box.width).toBeLessThanOrEqual(1440);
});

test("the column refuses to run outside the Studio", async ({ page }) => {
  const failed = page.waitForEvent("pageerror");
  await page.goto("/#/p/scene-panel");
  expect((await failed).message).toContain("studioContext()");
});

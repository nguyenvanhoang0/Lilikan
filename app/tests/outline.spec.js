// nhóm: timeline
// Dàn ý xếp lại được (phiếu P-F27, Phần 1). Số trong tên ca là hàng của Bảng ca.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const CONTEXT = "00000000-0000-0000-0000-000000000011";
const SAMPLE_KEY = "lilikan.sample";
const PATCH_KEY = "lilikan.sample.patch";
const TIMEOUT = "Việc đang chạy mất quá nhiều thời gian. Thử lại sau.";
const STALE =
  "Thứ tự cảnh vừa đổi ở nơi khác nên chưa dời được. Danh sách đã đọc lại.";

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

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const sent = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const main = (page) => page.locator("[data-timeline-main]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const item = (page, name) => page.getByRole("menuitem", { name, exact: true });
const more = (page, name) => button(page, `Lệnh cho cảnh ${name}`);
const scene = (page, name) =>
  page.locator("[data-scene]").filter({
    has: page.locator("b").getByText(name, { exact: true }),
  });
const group = (page, title) =>
  page.locator("[data-group]").filter({
    has: page.getByRole("heading", { name: title, exact: true }),
  });
const order = (page, title) => group(page, title).locator("[data-scene] b");
const names = (count, from = 1) =>
  Array.from({ length: count }, (_, index) => `Cảnh ${String(index + from)}`);

// Kho mẫu chỉ còn các cảnh dự kiến này, đều ở Chưa phân bổ.
async function open(page, titles, query = "") {
  await page.goto(`/?chapters=3${query}#/p/timeline?story=${STORY}`);
  await button(main(page), "Cảnh dự kiến").first().click();
  await dialog(page)
    .getByRole("textbox", { name: "Tên", exact: true })
    .fill("Tạm");
  await button(dialog(page), "Thêm cảnh").click();
  await expect(scene(page, "Tạm")).toHaveCount(1);
  await page.evaluate(
    ([from, to, context, list]) => {
      const state = JSON.parse(sessionStorage.getItem(from));
      const book = state.timelineBook;
      const { timeline_id } = book.scenes.find(({ title }) => title === "Tạm");
      book.scenes = [
        ...book.scenes.filter(({ context_id }) => context_id !== context),
        ...list.map((title, index) => ({
          scene_id: `outline-${String(index + 1)}`,
          context_id: context,
          timeline_id,
          volume_id: null,
          title,
          summary: null,
          type_code: null,
          archived: false,
        })),
      ];
      sessionStorage.setItem(to, JSON.stringify(state));
    },
    [SAMPLE_KEY, PATCH_KEY, CONTEXT, titles],
  );
  await page.reload();
  await expect(order(page, "Chưa phân bổ")).toHaveText(titles);
}

async function choose(page, name, command) {
  await more(page, name).click();
  await item(page, command).click();
}

async function moveTo(page, name, place) {
  await choose(page, name, "Chuyển tới…");
  await dialog(page).getByRole("combobox", { name: "Đặt ở" }).click();
  await page.getByRole("option", { name: place, exact: true }).click();
  await button(dialog(page), "Chuyển").click();
}

const volumes = (page) =>
  page.locator('[data-group="volume"] h2').allTextContents();

test("1 an outline of 30 scenes is rearranged with the mouse and survives a reload", async ({
  page,
}) => {
  test.setTimeout(90_000);
  await open(page, names(30));
  for (let step = 0; step < 27; step += 1) await choose(page, "Cảnh 30", "Lên");
  const moved = ["Cảnh 1", "Cảnh 2", "Cảnh 30", ...names(27, 3)];
  await expect(order(page, "Chưa phân bổ")).toHaveText(moved);
  const [volume] = await volumes(page);
  for (const name of moved.slice(0, 10)) await moveTo(page, name, volume);
  await expect(order(page, volume)).toHaveText(moved.slice(0, 10));

  await choose(page, "Cảnh 1", "Thuộc Arc…");
  await dialog(page)
    .getByRole("textbox", { name: "Arc mới" })
    .fill("Lá thư cũ");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toHaveCount(0);
  for (const name of moved.slice(1, 10)) {
    await choose(page, name, "Thuộc Arc…");
    await dialog(page).getByRole("checkbox", { name: "Lá thư cũ" }).check();
    await button(dialog(page), "Lưu").click();
    await expect(dialog(page)).toHaveCount(0);
  }
  await page.reload();
  await expect(order(page, volume)).toHaveText(moved.slice(0, 10));
  await expect(order(page, "Chưa phân bổ")).toHaveText(moved.slice(10));
  await button(page, "Thêm lệnh của Timeline").click();
  await item(page, "Arc…").click();
  await expect(
    page.locator("[data-arc]").filter({ hasText: "Lá thư cũ" }),
  ).toContainText("10 cảnh");
});

test("1 the keyboard alone moves, sends to a volume and marks arcs", async ({
  page,
}) => {
  await open(page, names(4));
  const press = async (...keys) => {
    for (const key of keys) await page.keyboard.press(key);
  };
  await more(page, "Cảnh 4").focus();
  // Sửa cảnh, Lên.
  await press("Enter", "ArrowDown", "Enter");
  await expect(more(page, "Cảnh 4")).toBeFocused();
  await expect(order(page, "Chưa phân bổ")).toHaveText([
    "Cảnh 1",
    "Cảnh 2",
    "Cảnh 4",
    "Cảnh 3",
  ]);
  await press("Enter");
  await item(page, "Chuyển tới…").focus();
  await press("Enter");
  await expect(dialog(page)).toBeVisible();
  await button(dialog(page), "Chuyển").focus();
  await press("Enter");
  const [volume] = await volumes(page);
  await expect(order(page, volume)).toHaveText(["Cảnh 4"]);
  await expect(more(page, "Cảnh 4")).toBeFocused();
  await press("Enter");
  await item(page, "Thuộc Arc…").focus();
  await press("Enter");
  await dialog(page).getByRole("checkbox").first().focus();
  await press("Space");
  await button(dialog(page), "Lưu").focus();
  await press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  await expect(more(page, "Cảnh 4")).toBeFocused();
  expect(await sent(page, "tlArcMemberAdd")).toMatchObject([
    { target: { scene: "outline-4" } },
  ]);
});

test("2 the menu of a planned scene, with the ends dimmed", async ({
  page,
}) => {
  await open(page, names(3));
  await more(page, "Cảnh 1").click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Sửa cảnh…",
    "Lên",
    "Xuống",
    "Chuyển tới…",
    "Thuộc Arc…",
    "Xóa cảnh…",
  ]);
  await expect(item(page, "Lên")).toHaveAttribute("aria-disabled", "true");
  await expect(item(page, "Xuống")).not.toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await page.keyboard.press("Escape");
  await more(page, "Cảnh 3").click();
  await expect(item(page, "Xuống")).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");
  await choose(page, "Cảnh 1", "Chuyển tới…");
  await dialog(page).getByRole("combobox", { name: "Đặt ở" }).click();
  // Có cả nơi đang đứng, để «Sau cảnh…» xếp lại ngay trong nhóm (phiếu P-F82).
  await expect(page.getByRole("option")).toHaveText([
    ...(await volumes(page)),
    "Chưa phân bổ",
  ]);
});

test("3 undo puts a scene back where it was, and focus goes with it", async ({
  page,
}) => {
  await open(page, names(5));
  const [volume] = await volumes(page);
  await moveTo(page, "Cảnh 2", volume);
  await expect(more(page, "Cảnh 2")).toBeFocused();
  await expect(toast(page)).toContainText(
    `Đã chuyển cảnh «Cảnh 2» tới ${volume}.`,
  );
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(order(page, "Chưa phân bổ")).toHaveText(names(5));
  await expect(more(page, "Cảnh 2")).toBeFocused();
  await choose(page, "Cảnh 5", "Lên");
  await expect(more(page, "Cảnh 5")).toBeFocused();
  await expect(toast(page)).toContainText("Đã dời cảnh «Cảnh 5».");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await page.reload();
  await expect(order(page, "Chưa phân bổ")).toHaveText(names(5));
});

test("4 the add dialog asks where, and remembers the last place", async ({
  page,
}) => {
  await open(page, names(1));
  const [volume] = await volumes(page);
  const place = dialog(page).getByRole("combobox", { name: "Đặt ở" });
  const add = async (name, to) => {
    await button(main(page), "Cảnh dự kiến").click();
    if (to) {
      await place.click();
      await page.getByRole("option", { name: to, exact: true }).click();
    }
    await dialog(page)
      .getByRole("textbox", { name: "Tên", exact: true })
      .fill(name);
    await button(dialog(page), "Thêm cảnh").click();
    await expect(dialog(page)).toHaveCount(0);
  };
  await button(main(page), "Cảnh dự kiến").click();
  await expect(place).toContainText("Chưa phân bổ");
  await button(dialog(page), "Hủy").click();
  await add("Bến đò", volume);
  await expect(toast(page)).toContainText(
    `Đã thêm cảnh dự kiến «Bến đò» vào ${volume}.`,
  );
  await add("Chợ nổi");
  await expect(order(page, volume)).toHaveText(["Bến đò", "Chợ nổi"]);
});

test("5 a scene joins two arcs at once, one of them new, and undo leaves both", async ({
  page,
}) => {
  await open(page, names(2));
  await choose(page, "Cảnh 1", "Thuộc Arc…");
  await dialog(page).getByRole("checkbox").first().check();
  await dialog(page).getByRole("textbox", { name: "Arc mới" }).fill("Bờ xa");
  await button(dialog(page), "Lưu").click();
  await expect(toast(page)).toContainText("Đã lưu Arc của cảnh «Cảnh 1».");
  await choose(page, "Cảnh 1", "Thuộc Arc…");
  const boxes = dialog(page).getByRole("checkbox");
  await expect(boxes).toHaveCount(2);
  await expect(boxes.nth(0)).toBeChecked();
  await expect(boxes.nth(1)).toBeChecked();
  await button(dialog(page), "Hủy").click();
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(more(page, "Cảnh 1")).toBeFocused();
  await choose(page, "Cảnh 1", "Thuộc Arc…");
  await expect(boxes).toHaveCount(1);
  await expect(boxes).not.toBeChecked();
});

test("5 a lost answer for the new arc, then another name, makes one arc", async ({
  page,
}) => {
  await open(page, names(1));
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await choose(page, "Cảnh 1", "Thuộc Arc…");
  const title = dialog(page).getByRole("textbox", { name: "Arc mới" });
  await title.fill("Bờ xa");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
  await title.fill("Bờ gần");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toHaveCount(0);
  await choose(page, "Cảnh 1", "Thuộc Arc…");
  await expect(dialog(page).getByRole("checkbox")).toHaveCount(2);
  await expect(
    dialog(page).getByRole("checkbox", { name: "Bờ gần" }),
  ).toBeChecked();
});

test("6 a written scene joins an arc but does not move", async ({ page }) => {
  await open(page, names(1));
  await page.evaluate(
    ([from, to, context]) => {
      const state = JSON.parse(sessionStorage.getItem(from));
      const chapter = state.chapters.find(({ doc_id }) => doc_id);
      const own = state.timelineBook.scenes.find(
        ({ context_id }) => context_id === context,
      );
      const at = { paragraph_id: "gone", offset: 0 };
      own.parts = [
        { part_id: "part", doc_id: chapter.doc_id, start: at, end: at },
      ];
      sessionStorage.setItem(to, JSON.stringify(state));
    },
    [SAMPLE_KEY, PATCH_KEY, CONTEXT],
  );
  await page.reload();
  await more(page, "Cảnh 1").click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Sửa cảnh…",
    "Thuộc Arc…",
    "Xóa cảnh…",
  ]);
});

test("7 picking an arc goes to its first member, and the switch keeps story order", async ({
  page,
}) => {
  await page.goto(`/?chapters=260#/p/timeline?story=${STORY}`);
  await expect(page.locator("[data-chapter]")).toHaveCount(261);
  await button(page, "Thêm lệnh của Timeline").click();
  await item(page, "Arc…").click();
  const members = [210, 8, 40].map((no) => `Chương ${String(no)} · `);
  await button(page.locator("[data-add-arc]"), "Arc").click();
  await dialog(page).getByRole("textbox", { name: "Tên Arc" }).fill("Bờ xa");
  const range = async (label, name) => {
    await dialog(page).getByRole("combobox", { name: label }).click();
    await page.getByRole("option", { name }).first().click();
  };
  await range("Từ Chương", members[0]);
  await button(dialog(page), "Lưu Arc").click();
  for (const name of members.slice(1)) {
    await button(page, "Lệnh cho Arc Bờ xa").click();
    await item(page, "Sửa Arc…").click();
    await range("Từ Chương", name);
    await button(dialog(page), "Lưu Arc").click();
    await expect(dialog(page)).toHaveCount(0);
  }
  const pick = page
    .locator("[data-arc]")
    .filter({ hasText: "Bờ xa" })
    .getByRole("button")
    .first();
  // Đang chọn sẵn sau lượt lưu: bỏ chọn rồi chọn lại từ cuối trang.
  await pick.click();
  await page.locator("[data-chapter]").last().scrollIntoViewIfNeeded();
  await pick.click();
  const first = page
    .locator("[data-chapter]")
    .filter({ hasText: "Chương 8 · " });
  await expect(first).toBeInViewport();
  await expect(pick).toBeFocused();
  await page.getByRole("switch", { name: "Chỉ hiện Arc này" }).click();
  await expect(page.locator("[data-chapter] b")).toHaveText([
    /^Chương 8 · /,
    /^Chương 40 · /,
    /^Chương 210 · /,
  ]);
  await page.getByRole("switch", { name: "Chỉ hiện Arc này" }).click();
  await expect(page.locator("[data-chapter]")).toHaveCount(261);
});

test("8 a standalone timeline does not speak of plans, volumes or text", async ({
  page,
}) => {
  await page.goto("/#/p/timelines");
  await button(page, "+ Timeline").click();
  await dialog(page).getByRole("radio", { name: "Độc lập" }).click();
  await dialog(page)
    .getByRole("textbox", { name: "Tên", exact: true })
    .fill("Lịch sử Bến Gió");
  await button(dialog(page), "Tạo").click();
  await expect(main(page)).toContainText("Timeline này chưa có cảnh.");
  await expect(main(page)).not.toContainText("bôi đoạn văn");
  for (const name of ["Lập bến", "Lũ lớn"]) {
    await button(main(page), "Cảnh").first().click();
    await dialog(page)
      .getByRole("textbox", { name: "Tên", exact: true })
      .fill(name);
    await button(dialog(page), "Thêm cảnh").click();
    await expect(scene(page, name)).toHaveCount(1);
  }
  await expect(toast(page)).toHaveText(/^\s*Đã thêm cảnh «Lũ lớn»\./);
  for (const words of ["Dự kiến", "dự kiến", "Chưa phân bổ"])
    await expect(main(page)).not.toContainText(words);
  await choose(page, "Lập bến", "Xuống");
  await expect(page.locator("[data-scene] b")).toHaveText([
    "Lũ lớn",
    "Lập bến",
  ]);
  await more(page, "Lũ lớn").click();
  await expect(item(page, "Chuyển tới…")).toHaveCount(0);
  await expect(item(page, "Xuống")).toBeVisible();
  await page.keyboard.press("Escape");
  await button(main(page), "Cảnh").click();
  await expect(dialog(page)).toContainText("Cảnh mới");
  await expect(dialog(page)).not.toContainText("dự kiến");
  await expect(
    dialog(page).getByRole("combobox", { name: "Đặt ở" }),
  ).toHaveCount(0);
  await button(dialog(page), "Hủy").click();
  await page.goto("/#/p/timelines");
  const row = page
    .locator("[data-item]")
    .filter({ hasText: "Lịch sử Bến Gió" });
  await expect(row).toContainText("2 mục");
});

test("9 a move refused by another window rereads and says so once", async ({
  page,
}) => {
  for (const code of ["input.invalid", "conflict.state"]) {
    await open(page, names(4));
    await ipc(page).fail("tlSceneMove", 1, code, { hold: true });
    await choose(page, "Cảnh 4", "Lên");
    await choose(page, "Cảnh 4", "Lên");
    await ipc(page).release("tlSceneMove", 1);
    await expect(toast(page)).toContainText(STALE);
    // Lượt sau dựa trên bảng đã cũ nên không gửi.
    expect(await sent(page, "tlSceneMove")).toHaveLength(1);
    await expect(order(page, "Chưa phân bổ")).toHaveText(names(4));
  }
});

test("9 undo after its anchor left rereads and says so", async ({ page }) => {
  await open(page, names(4));
  const [volume] = await volumes(page);
  await moveTo(page, "Cảnh 2", volume);
  await expect(toast(page)).toContainText("Đã chuyển");
  await ipc(page).fail("tlSceneMove", 2, "input.invalid");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(STALE);
  await expect(button(toast(page), "Hoàn tác")).toHaveCount(0);
  await expect(order(page, volume)).toHaveText(["Cảnh 2"]);
});

for (const after of [true, false])
  test(`9 a lost answer is read back before the next move is sent (${after ? "written" : "not written"})`, async ({
    page,
  }) => {
    await open(page, names(4));
    await ipc(page).fail("tlSceneMove", 1, "op.timeout", { after, hold: true });
    await choose(page, "Cảnh 1", "Xuống");
    await choose(page, "Cảnh 1", "Xuống");
    expect(await sent(page, "tlSceneMove")).toHaveLength(1);
    await ipc(page).release("tlSceneMove", 1);
    await expect.poll(() => sent(page, "tlSceneMove")).toHaveLength(2);
    const log = (await ipc(page).calls()).map(({ command }) => command);
    const [one, two] = log.flatMap((command, index) =>
      command === "tlSceneMove" ? [index] : [],
    );
    expect(log.slice(one, two)).toContain("tlNarrativeList");
    const done = ["Cảnh 2", "Cảnh 3", "Cảnh 1", "Cảnh 4"];
    await expect(order(page, "Chưa phân bổ")).toHaveText(done);
    await expect(toast(page)).toContainText("Đã dời cảnh «Cảnh 1».");
    await page.reload();
    await expect(order(page, "Chưa phân bổ")).toHaveText(done);
  });

test("9 a read-only vault dims the menu and says why", async ({ page }) => {
  await page.goto(`/?chapters=3&vault=read-only#/p/timeline?story=${STORY}`);
  await expect(more(page, "Đêm trước khi đi")).toBeDisabled();
  await expect(main(page).getByRole("status")).toContainText("chỉ đọc");
});

test("10 ten quick steps down go out one by one and keep the page still", async ({
  page,
}) => {
  await open(page, names(40));
  await more(page, "Cảnh 15").scrollIntoViewIfNeeded();
  await ipc(page).hold("tlSceneMove", 1);
  for (let step = 0; step < 10; step += 1)
    await choose(page, "Cảnh 15", "Xuống");
  const done = [...names(14), ...names(10, 16), "Cảnh 15", ...names(15, 26)];
  await expect(order(page, "Chưa phân bổ")).toHaveText(done);
  expect(await sent(page, "tlSceneMove")).toHaveLength(1);
  const top = async () => (await scene(page, "Cảnh 15").boundingBox()).y;
  const before = await top();
  await ipc(page).release("tlSceneMove", 1);
  await expect.poll(() => sent(page, "tlSceneMove")).toHaveLength(10);
  await expect(toast(page)).toContainText("Đã dời cảnh «Cảnh 15».");
  await expect(more(page, "Cảnh 15")).toBeFocused();
  expect(Math.abs((await top()) - before)).toBeLessThanOrEqual(1);
  await page.reload();
  await expect(order(page, "Chưa phân bổ")).toHaveText(done);
});

test("500 planned scenes still move and fit a narrow window", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 800 });
  await open(page, names(500));
  const start = Date.now();
  await choose(page, "Cảnh 500", "Lên");
  await expect(order(page, "Chưa phân bổ").nth(498)).toHaveText("Cảnh 500");
  test.info().annotations.push({
    type: "measure",
    description: `one step among 500 scenes ${String(Date.now() - start)} ms`,
  });
  await expect(more(page, "Cảnh 500")).toBeFocused();
  await choose(page, "Cảnh 500", "Thuộc Arc…");
  await expect(button(dialog(page), "Lưu")).toBeInViewport();
  expect(
    await page.evaluate(
      () =>
        document.documentElement.scrollWidth -
        document.documentElement.clientWidth,
    ),
  ).toBeLessThanOrEqual(0);
});

test.describe("9b the Timeline column of the studio", () => {
  const column = (page) => page.locator("[data-tool-body]");
  const loose = (page) => column(page).locator("[data-unallocated]");

  // Truyện mới có một Chương trong hoặc ngoài Quyển, và hai cảnh ở Chưa phân bổ.
  async function studio(page, inVolume) {
    await page.goto("/");
    await button(page, "+ Tạo Truyện").click();
    await button(page, "Chương mới").click();
    await expect(page.locator(".ProseMirror").first()).toBeFocused();
    await page.keyboard.insertText("Hạnh bước lên cầu.");
    await page.locator('[data-tool-button="scene-panel"]').click();
    for (const count of [1, 2]) {
      await button(column(page), "Cảnh dự kiến").click();
      await expect(column(page).locator("[data-scene]")).toHaveCount(count);
      await page.keyboard.press("Escape");
    }
    await page.evaluate(
      ([from, to, inVolume]) => {
        const state = JSON.parse(sessionStorage.getItem(from));
        const made = state.timelineBook.scenes.filter(({ title }) =>
          title.startsWith("Cảnh dự kiến "),
        );
        made.forEach((item, index) => {
          item.title = `Ý ${String(index + 1)}`;
          item.volume_id = null;
        });
        const [chapter] = state.chapters.slice(-1);
        chapter.volume_id = null;
        if (inVolume) {
          const like = state.stories.find(({ volumes }) => volumes.length > 0);
          const own = state.stories.find(
            ({ story }) => story.story_id === chapter.story_id,
          );
          own.volumes = [
            {
              ...like.volumes[0],
              volume_id: "volume-one",
              title: "Gió chướng",
            },
          ];
          chapter.volume_id = "volume-one";
        }
        sessionStorage.setItem(to, JSON.stringify(state));
      },
      [SAMPLE_KEY, PATCH_KEY, inVolume],
    );
    await page.reload();
    await expect(page.locator(".ProseMirror").first()).toBeVisible();
    await page.locator('[data-tool-button="scene-panel"]').click();
    await expect(column(page)).toBeVisible();
  }

  test("shows the unallocated scenes folded, and moves one into the volume", async ({
    page,
  }) => {
    await studio(page, true);
    await expect(loose(page)).toHaveText(/Chưa phân bổ · 2/);
    await expect(loose(page)).toHaveAttribute("aria-expanded", "false");
    await expect(more(column(page), "Ý 1")).toBeHidden();
    await loose(page).click();
    await more(column(page), "Ý 1").click();
    await item(page, "Chuyển vào Quyển này").click();
    await expect(loose(page)).toHaveText(/Chưa phân bổ · 1/);
    await expect(more(column(page), "Ý 1")).toBeFocused();
    await expect(column(page).locator("[data-planned-group]")).toHaveCount(1);
    await button(toast(page), "Hoàn tác").click();
    await expect(loose(page)).toHaveText(/Chưa phân bổ · 2/);
    expect(await sent(page, "tlSceneMove")).toMatchObject([
      { position: { volume_id: "volume-one", before_scene_id: null } },
      { position: { volume_id: null, before_scene_id: expect.any(String) } },
    ]);
  });

  test("a chapter outside volumes has no second group", async ({ page }) => {
    await studio(page, false);
    await expect(column(page).locator("[data-scene]")).toHaveCount(2);
    await expect(loose(page)).toHaveCount(0);
    await more(column(page), "Ý 1").click();
    await expect(item(page, "Chuyển vào Quyển này")).toHaveCount(0);
  });
});

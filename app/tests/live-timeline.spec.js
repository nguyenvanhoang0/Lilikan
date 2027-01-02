import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Timeline và Arc của Truyện trên cầu lệnh (phiếu P-E19).

const STORY = "00000000-0000-0000-0000-000000000010";
const CONTEXT = "00000000-0000-0000-0000-000000000011";
const OFF = "Timeline đang tắt ở Truyện này. Dữ liệu cũ vẫn giữ. Bật Timeline…";
const TIMEOUT = "Việc đang chạy mất quá nhiều thời gian. Thử lại sau.";

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const main = (page) => page.locator("[data-timeline-main]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const chapter = (page) => page.locator("[data-chapter]");
const scene = (page, name) =>
  page.locator("[data-scene]").filter({ hasText: name });
const arc = (page, name) =>
  page.locator("[data-arc]").filter({ hasText: name });
const dialog = (page) => page.getByRole("dialog");
const field = (page, name) =>
  dialog(page).getByRole("textbox", { name, exact: true });
const toast = (page) => page.locator("[data-toast]");
const marked = (page) => page.locator("[data-chapter]:has([data-arc-mark])");

async function open(
  page,
  { chapters = 14, faults = [], query = "", route = `story=${STORY}` } = {},
) {
  await page.addInitScript((items) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: items };
  }, faults);
  await page.goto(`/?chapters=${chapters}${query}#/p/timeline?${route}`);
}

async function menu(page, label, item) {
  await button(page, label).click();
  await page.getByRole("menuitem", { name: item }).click();
}

const openArcs = (page) => menu(page, "Thêm lệnh của Timeline", "Arc…");

async function pick(page, label, chapterName) {
  await dialog(page).getByRole("combobox", { name: label }).click();
  await page.getByRole("option", { name: chapterName }).first().click();
}

async function fillArc(page, name, from, to) {
  await button(page.locator("[data-add-arc]"), "Arc").click();
  await field(page, "Tên Arc").fill(name);
  await pick(page, "Từ Chương", `Chương ${from} · `);
  await pick(page, "Đến Chương", `Chương ${to} · `);
}

test("scenes and arcs of a story survive a reload", async ({ page }) => {
  await open(page);
  await page.goto("/?chapters=14#/story/" + STORY);
  await page.getByRole("link", { name: "Timeline", exact: true }).click();
  await expect(chapter(page)).toHaveCount(15);
  await expect(chapter(page).last()).toContainText("Chương 14 · ");
  // Chương không số không mang số.
  await expect(chapter(page).first().locator("b")).toHaveText(
    "Bên kia mùa nước lớn",
  );

  await button(main(page), "Cảnh dự kiến").click();
  await field(page, "Tên").fill("Trả lại lá thư");
  await button(dialog(page), "Thêm cảnh").click();
  await expect(button(page, "Lệnh cho cảnh Trả lại lá thư")).toBeFocused();
  const [created] = await calls(page, "tlSceneCreate");
  expect(created).toEqual({
    op_id: expect.any(String),
    context_id: CONTEXT,
    timeline_id: expect.any(String),
    fields: { title: "Trả lại lá thư" },
    position: { volume_id: null, before_scene_id: null },
  });
  await page.reload();

  await menu(page, "Lệnh cho cảnh Trả lại lá thư", "Sửa cảnh…");
  await field(page, "Tên").fill("Trao lại lá thư");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(scene(page, "Trao lại lá thư")).toHaveCount(1);
  await page.reload();

  await menu(page, "Lệnh cho cảnh Trao lại lá thư", "Xóa cảnh…");
  await button(dialog(page), "Xóa cảnh").click();
  await expect(scene(page, "Trao lại lá thư")).toHaveCount(0);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(scene(page, "Trao lại lá thư")).toHaveCount(1);

  await openArcs(page);
  await fillArc(page, "Chờ con nước lớn", 12, 14);
  await button(dialog(page), "Lưu Arc").click();
  await expect(marked(page)).toHaveCount(3);
  const [saved] = await calls(page, "tlArcSave");
  expect(saved).toEqual({
    op_id: expect.any(String),
    context_id: CONTEXT,
    arc_id: null,
    title: "Chờ con nước lớn",
    color: null,
    add: [12, 13, 14].map((no) => ({ chapter: `sample-chapter-${no}` })),
    remove: [],
  });
  await page.reload();

  await openArcs(page);
  await menu(page, "Lệnh cho Arc Chờ con nước lớn", "Sửa Arc…");
  await dialog(page)
    .getByRole("button", { name: /^Gỡ Chương 13/ })
    .click();
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page)).toHaveCount(0);
  await page.reload();
  await openArcs(page);
  await arc(page, "Chờ con nước lớn").getByRole("button").first().click();
  await expect(marked(page)).toHaveCount(2);
});

test("chapter numbers match the story page", async ({ page }) => {
  await open(page, { chapters: 5 });
  await expect(chapter(page)).toHaveCount(6);
  const here = await chapter(page).locator("b").allTextContents();
  expect(here.map((text) => /^Chương (\d+) · /.exec(text)?.[1] ?? "")).toEqual([
    "",
    "1",
    "2",
    "3",
    "4",
    "5",
  ]);
  await page.goto(`/?chapters=5#/story/${STORY}`);
  const list = page.getByRole("main");
  for (const text of here) {
    const [label, title] = text.includes(" · ")
      ? text.split(" · ")
      : ["", text];
    await expect(
      list.getByRole("listitem").filter({ hasText: title }).last(),
    ).toContainText(label);
  }
});

test("a story without a timeline shows chapters and makes one with its first scene", async ({
  page,
}) => {
  await open(page, {
    faults: [
      { command: "tlTimelineAllList", callNumber: 1, patch: { timelines: [] } },
      { command: "tlNarrativeList", callNumber: 1, patch: { planned: [] } },
    ],
  });
  await expect(chapter(page)).toHaveCount(15);
  await expect(main(page)).toContainText("Quyển 2");
  await expect(main(page)).toContainText("Timeline này chưa có cảnh.");
  await button(main(page), "Cảnh dự kiến").first().click();
  await field(page, "Tên").fill("Cảnh đầu");
  await button(dialog(page), "Thêm cảnh").click();
  await expect(scene(page, "Cảnh đầu")).toHaveCount(1);
  const [request] = await calls(page, "tlSceneCreate");
  expect(request).toMatchObject({ timeline_name: "Mùa gió chướng" });
  expect(request).not.toHaveProperty("timeline_id");
  expect(await calls(page, "tlTimelineCreate")).toHaveLength(0);
});

test("a first arc makes the timeline once even after a timeout", async ({
  page,
}) => {
  await open(page, {
    faults: [
      { command: "tlTimelineAllList", callNumber: 1, patch: { timelines: [] } },
      {
        command: "tlTimelineCreate",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
    ],
  });
  await openArcs(page);
  await fillArc(page, "Bờ xa", 1, 2);
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
  // Đổi tên Arc không được tạo thêm Timeline.
  await field(page, "Tên Arc").fill("Bờ gần");
  await button(dialog(page), "Lưu Arc").click();
  await expect(marked(page)).toHaveCount(2);
  const requests = await calls(page, "tlTimelineCreate");
  expect(requests).toHaveLength(2);
  expect(requests[0]).toEqual(requests[1]);
  expect(requests[0].name).toBe("Mùa gió chướng");
  await page.goto("/?chapters=14#/p/timelines");
  await expect(page.locator("[data-item]")).toHaveCount(1);
});

test("200 chapters are one call, and a lost answer is sent again as it was", async ({
  page,
}) => {
  await open(page, {
    chapters: 200,
    faults: [
      {
        command: "tlArcSave",
        callNumber: 1,
        code: "op.timeout",
        after: true,
        hold: true,
      },
    ],
  });
  await openArcs(page);
  await fillArc(page, "Đường dài", 1, 200);
  await button(dialog(page), "Lưu Arc").click();
  await expect(button(dialog(page), "Lưu Arc")).toBeDisabled();
  await expect(button(dialog(page), "Hủy")).toBeDisabled();
  await ipc(page).release("tlArcSave", 1);
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
  await expect(field(page, "Tên Arc")).toHaveValue("Đường dài");
  await button(dialog(page), "Lưu Arc").click();
  await expect(marked(page)).toHaveCount(200);
  await expect(arc(page, "Đường dài")).toHaveCount(1);
  const requests = await calls(page, "tlArcSave");
  expect(requests).toHaveLength(2);
  expect(requests[0]).toEqual(requests[1]);
  expect(requests[0].add).toHaveLength(200);
  await button(toast(page), "Hoàn tác").click();
  await expect(arc(page, "Đường dài")).toHaveCount(0);
});

test("a rejected target keeps the dialog and creates nothing", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "tlArcSave", callNumber: 1, code: "input.invalid" }],
  });
  await openArcs(page);
  await fillArc(page, "Bờ xa", 1, 2);
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(field(page, "Tên Arc")).toHaveValue("Bờ xa");
  // Bỏ hộp sau lượt lỗi thì đọc lại, vì lõi có thể đã ghi.
  await button(dialog(page), "Hủy").click();
  await expect
    .poll(async () => (await calls(page, "tlViewGet")).length)
    .toBe(2);
  await expect(arc(page, "Bờ xa")).toHaveCount(0);
});

test("undoing an arc edit reverses only what that save wrote", async ({
  page,
}) => {
  await open(page);
  await openArcs(page);
  await fillArc(page, "Bờ xa", 1, 2);
  await button(dialog(page), "Lưu Arc").click();
  await expect(marked(page)).toHaveCount(2);

  // Nơi khác vừa thêm Chương 3 trước lượt lưu này: lõi chỉ trả Chương 4 là phần thật sự thêm.
  await ipc(page).fail("tlArcSave", 2, undefined, {
    patch: { added: [{ chapter: "sample-chapter-4" }] },
  });
  await menu(page, "Lệnh cho Arc Bờ xa", "Sửa Arc…");
  await dialog(page)
    .getByRole("button", { name: /^Gỡ Chương 1 / })
    .click();
  await pick(page, "Từ Chương", "Chương 2 · ");
  await pick(page, "Đến Chương", "Chương 4 · ");
  await button(dialog(page), "Lưu Arc").click();
  await expect(marked(page)).toHaveCount(3);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  const undo = (await calls(page, "tlArcSave"))[2];
  const first = await chapter(page).nth(1).getAttribute("data-chapter");
  expect(undo).toMatchObject({
    title: "Bờ xa",
    add: [{ chapter: first }],
    remove: [{ chapter: "sample-chapter-4" }],
  });
  await expect(marked(page)).toHaveCount(3);
});

test("a resent arc edit still undoes the chapters it removed", async ({
  page,
}) => {
  await open(page);
  await openArcs(page);
  await fillArc(page, "Bờ xa", 2, 3);
  await button(dialog(page), "Lưu Arc").click();
  await expect(marked(page)).toHaveCount(2);
  await ipc(page).fail("tlArcSave", 2, "op.timeout", { after: true });
  await menu(page, "Lệnh cho Arc Bờ xa", "Sửa Arc…");
  await dialog(page)
    .getByRole("button", { name: /^Gỡ Chương 2/ })
    .click();
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
  await button(dialog(page), "Lưu Arc").click();
  await expect(marked(page)).toHaveCount(1);
  await button(toast(page), "Hoàn tác").click();
  await expect(marked(page)).toHaveCount(2);
});

test("renaming keeps the scene type, the arc color and unseen members", async ({
  page,
}) => {
  const color = "#3a6ea5";
  await open(page);
  await expect(chapter(page)).toHaveCount(15);
  const view = await page.evaluate(() => globalThis.lilikanSample.calls.length);
  expect(view).toBeGreaterThan(0);
  await menu(page, "Lệnh cho cảnh Đêm trước khi đi", "Sửa cảnh…");
  await field(page, "Tên").fill("Đêm cuối ở nhà");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(scene(page, "Đêm cuối ở nhà")).toHaveCount(1);
  await button(toast(page), "Hoàn tác").click();
  await expect(scene(page, "Đêm trước khi đi")).toHaveCount(1);
  const summary = "Hạnh tìm được phong thư trong chiếc rương.";
  expect(await calls(page, "tlSceneUpdate")).toMatchObject([
    { title: "Đêm cuối ở nhà", summary, type_code: "info" },
    { title: "Đêm trước khi đi", summary, type_code: "info" },
  ]);

  const reads = (await calls(page, "tlViewGet")).length;
  await ipc(page).fail("tlViewGet", reads + 1, undefined, {
    patch: {
      arcs: [
        {
          arc_id: "333b7a6f-16a5-574b-a286-0eefa5fc26ba",
          title: "Lá thư cha để lại",
          color,
        },
      ],
    },
  });
  await menu(page, "Lệnh cho cảnh Đêm trước khi đi", "Xóa cảnh…");
  await button(dialog(page), "Xóa cảnh").click();
  await openArcs(page);
  await menu(page, "Lệnh cho Arc Lá thư cha để lại", "Sửa Arc…");
  await field(page, "Tên Arc").fill("Lá thư");
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page)).toHaveCount(0);
  expect(await calls(page, "tlArcSave")).toMatchObject([
    { title: "Lá thư", color, add: [], remove: [] },
  ]);
});

test("a refused undo says so and rereads; a timed out one can be sent again", async ({
  page,
}) => {
  await open(page, {
    faults: [
      { command: "tlArcRestore", callNumber: 1, code: "op.timeout" },
      { command: "tlArcRestore", callNumber: 2, code: "conflict.state" },
    ],
  });
  await openArcs(page);
  await menu(page, "Lệnh cho Arc Lá thư cha để lại", "Xóa Arc…");
  await button(dialog(page), "Xóa Arc").click();
  await expect(page.locator("[data-arc]")).toHaveCount(0);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(TIMEOUT);
  const reads = (await calls(page, "tlViewGet")).length;
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(
    "Chưa làm được việc này ở trạng thái hiện tại.",
  );
  await expect(button(toast(page), "Hoàn tác")).toHaveCount(0);
  const [first, second] = await calls(page, "tlArcRestore");
  expect(first).toEqual(second);
  await expect
    .poll(async () => (await calls(page, "tlViewGet")).length)
    .toBeGreaterThan(reads);
});

test("a failed reread after a write closes the dialog and keeps the board", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "tlViewGet", callNumber: 2, code: "db.busy" }],
  });
  await button(main(page), "Cảnh dự kiến").click();
  await field(page, "Tên").fill("Cảnh mới");
  await button(dialog(page), "Thêm cảnh").click();
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(dialog(page)).toHaveCount(0);
  await expect(chapter(page)).toHaveCount(15);
  await button(page.getByRole("alert"), "Thử lại").click();
  await expect(scene(page, "Cảnh mới")).toHaveCount(1);
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(await calls(page, "tlSceneCreate")).toHaveLength(1);
});

test("a failed first read can be retried", async ({ page }) => {
  await open(page, {
    faults: [{ command: "tlViewGet", callNumber: 1, code: "db.busy" }],
  });
  await expect(main(page).getByRole("alert")).toBeVisible();
  await expect(chapter(page)).toHaveCount(0);
  await button(page, "Thử lại").click();
  await expect(chapter(page)).toHaveCount(15);
});

test("unknown ids say the timeline is missing", async ({ page }) => {
  await open(page, { route: "timeline=none" });
  await expect(main(page)).toContainText("Không tìm thấy Timeline này.");
  await page.goto("/#/p/timeline?story=none");
  await expect(main(page)).toContainText("Không tìm thấy Timeline này.");
});

for (const [name, setup, notice] of [
  [
    "off",
    {
      faults: [
        {
          command: "cfgScopeGet",
          patch: { features: { "tl.lin": { value: false } } },
        },
        // Quyển theo Truyện, mà cầu mẫu vẫn trả mức sẵn có của Quyển.
        {
          command: "cfgScopeGet",
          callNumber: 2,
          patch: { features: { "tl.lin": { value: false } } },
        },
      ],
    },
    OFF,
  ],
  [
    "read only",
    { query: "&vault=read-only" },
    "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
  ],
]) {
  test(`${name} still shows everything but blocks writes`, async ({ page }) => {
    await open(page, setup);
    await expect(main(page).getByRole("status")).toHaveText(notice);
    await expect(chapter(page)).toHaveCount(15);
    const add = button(main(page), "Cảnh dự kiến");
    // Công cụ tắt thì không hiện nút ghi; kho chỉ đọc thì nút mờ (P-F62 hàng 12).
    if (name === "off") await expect(add).toHaveCount(0);
    else await expect(add).toBeDisabled();
    await expect(button(page, "Lệnh cho cảnh Đêm trước khi đi")).toBeDisabled();
    await expect(button(page, "Công cụ và kiểm tra")).toHaveCount(0);
    await openArcs(page);
    await expect(arc(page, "Lá thư cha để lại")).toHaveCount(1);
    await expect(button(page.locator("[data-add-arc]"), "Arc")).toBeDisabled();
  });
}

test("the story page hides the link while the feature is off", async ({
  page,
}) => {
  await open(page, {
    faults: [
      {
        command: "cfgScopeGet",
        patch: { features: { "tl.lin": { value: false } } },
      },
      // Lõi tính Quyển theo Truyện; cầu mẫu thì luôn mở sẵn ở Quyển chưa chỉnh.
      {
        command: "cfgScopeGet",
        callNumber: 2,
        patch: { features: { "tl.lin": { value: false } } },
      },
    ],
  });
  await expect(main(page).getByRole("status")).toHaveText(OFF);
  await page.evaluate((story) => {
    globalThis.location.hash = `#/story/${story}`;
  }, STORY);
  await expect(
    page.getByRole("link", { name: "Hành trình viết" }),
  ).toBeVisible();
  await expect(
    page.getByRole("link", { name: "Timeline", exact: true }),
  ).toHaveCount(0);
});

test("composing Enter does not send, Escape returns focus", async ({
  page,
}) => {
  await open(page);
  const add = button(main(page), "Cảnh dự kiến");
  await add.click();
  await field(page, "Tên").fill("Tho");
  await field(page, "Tên").evaluate((input) =>
    input.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "Enter",
        isComposing: true,
        bubbles: true,
        cancelable: true,
      }),
    ),
  );
  await expect(dialog(page)).toBeVisible();
  expect(await calls(page, "tlSceneCreate")).toHaveLength(0);
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(add).toBeFocused();
});

test("3000 chapters open, and typing in the arc search loses nothing", async ({
  page,
}) => {
  const start = Date.now();
  await open(page, { chapters: 3000 });
  await expect(chapter(page)).toHaveCount(3001, { timeout: 20_000 });
  const shown = Date.now() - start;
  await openArcs(page);
  const search = page.getByRole("searchbox", { name: "Tìm Arc" });
  const typing = Date.now();
  await search.pressSequentially("la thu cha de lai");
  await expect(search).toHaveValue("la thu cha de lai");
  test.info().annotations.push({
    type: "measure",
    description: `open ${shown} ms, 17 keys ${Date.now() - typing} ms`,
  });
  await expect(arc(page, "Lá thư cha để lại")).toHaveCount(1);
});

test("the back button returns to where the timeline was opened", async ({
  page,
}) => {
  await page.goto(`/#/story/${STORY}`);
  await page.getByRole("link", { name: "Timeline", exact: true }).click();
  await expect(chapter(page)).toHaveCount(2);
  await button(page, "Quay lại").click();
  await expect(page).toHaveURL(new RegExp(`#/story/${STORY}$`));

  await page.goto("/#/library");
  await page.getByRole("tab", { name: /^Timeline/ }).click();
  await page.locator("[data-item]").first().dblclick();
  await expect(chapter(page)).toHaveCount(2);
  await button(page, "Quay lại").click();
  await expect(page).toHaveURL(/#\/library/);
});

test("P-F88 an undo with no answer says so and can be sent again (4e)", async ({
  page,
}) => {
  const { PARAMS } = await import("../src/lib/types/gen/params.ts");
  await page.clock.install();
  await open(page);
  await button(main(page), "Cảnh dự kiến").click();
  await field(page, "Tên").fill("Trả lại lá thư");
  await button(dialog(page), "Thêm cảnh").click();
  await menu(page, "Lệnh cho cảnh Trả lại lá thư", "Xóa cảnh…");
  await button(dialog(page), "Xóa cảnh").click();
  await expect(scene(page, "Trả lại lá thư")).toHaveCount(0);
  const undo = () => calls(page, "tlSceneRestore");
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.push({
      command: "tlSceneRestore",
      hold: true,
    });
  });
  await button(toast(page), "Hoàn tác").click();
  await expect.poll(async () => (await undo()).length).toBe(1);
  await page.clock.fastForward(PARAMS.luu.cho_ket_qua_toi_da);
  await expect(toast(page)).toContainText(TIMEOUT);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(scene(page, "Trả lại lá thư")).toHaveCount(1);
  const [first, again] = await undo();
  expect(again).toEqual(first);
});

// P-C43 hàng 9: lõi không trả lời thì hộp cảnh báo chưa rõ kết quả và đóng được; Hoàn tác không mất hút.
for (const close of ["Hủy", "Escape"])
  test(`a silent core frees the scene dialog for ${close}`, async ({
    page,
  }) => {
    await page.clock.install();
    await open(page);
    await ipc(page).hold("tlSceneUpdate", 1);
    await menu(page, "Lệnh cho cảnh Đêm trước khi đi", "Sửa cảnh…");
    await field(page, "Tên").fill("Đêm cuối ở nhà");
    await button(dialog(page), "Lưu cảnh").click();
    await expect.poll(() => ipc(page).held()).toHaveLength(1);
    await page.clock.fastForward(60_000);
    await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
    await expect(field(page, "Tên")).toHaveValue("Đêm cuối ở nhà");
    if (close === "Escape") await page.keyboard.press(close);
    else await button(dialog(page), close).click();
    await expect(dialog(page)).toHaveCount(0);
  });

test("a silent core frees the archive dialog, and the retry is the same write", async ({
  page,
}) => {
  await page.clock.install();
  await open(page);
  await ipc(page).hold("tlSceneArchive", 1);
  await menu(page, "Lệnh cho cảnh Đêm trước khi đi", "Xóa cảnh…");
  await button(dialog(page), "Xóa cảnh").click();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await page.clock.fastForward(60_000);
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
  await button(dialog(page), "Xóa cảnh").click();
  await expect(scene(page, "Đêm trước khi đi")).toHaveCount(0);
  const requests = await calls(page, "tlSceneArchive");
  expect(requests).toHaveLength(2);
  expect(requests[0]).toEqual(requests[1]);
});

test("an undo without an answer says so and can be sent again", async ({
  page,
}) => {
  await page.clock.install();
  await open(page);
  await menu(page, "Lệnh cho cảnh Đêm trước khi đi", "Sửa cảnh…");
  await field(page, "Tên").fill("Đêm cuối ở nhà");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(scene(page, "Đêm cuối ở nhà")).toHaveCount(1);
  await ipc(page).hold("tlSceneUpdate", 2);
  await button(toast(page), "Hoàn tác").click();
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await page.clock.fastForward(60_000);
  await expect(toast(page)).toContainText(TIMEOUT);
  await button(toast(page), "Hoàn tác").click();
  await expect(scene(page, "Đêm trước khi đi")).toHaveCount(1);
  const [, first, again] = await calls(page, "tlSceneUpdate");
  expect(again).toEqual(first);
});

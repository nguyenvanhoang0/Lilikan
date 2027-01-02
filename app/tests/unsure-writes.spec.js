// nhóm: timeline
// Lượt ghi chưa rõ kết quả rồi đổi nội dung (phiếu P-F27, Phần 2). Số trong tên ca là hàng của Bảng ca.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const TIMEOUT = "Việc đang chạy mất quá nhiều thời gian. Thử lại sau.";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(() => {
    globalThis.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const sent = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const main = (page) => page.locator("[data-timeline-main]");
const item = (page, name) => page.getByRole("menuitem", { name, exact: true });
const field = (page, name) =>
  dialog(page).getByRole("textbox", { name, exact: true });
const arc = (page, name) =>
  page.locator("[data-arc]").filter({
    has: page.locator("b").getByText(name, { exact: true }),
  });
const scene = (page, name) =>
  page.locator("[data-scene]").filter({
    has: page.locator("b").getByText(name, { exact: true }),
  });

async function open(page, query = "chapters=3") {
  await page.goto(`/?${query}#/p/timeline?story=${STORY}`);
  await button(page, "Thêm lệnh của Timeline").click();
  await item(page, "Arc…").click();
}

async function newArc(page, name) {
  await button(page.locator("[data-add-arc]"), "Arc").click();
  await field(page, "Tên Arc").fill(name);
}

async function pick(page, label, name) {
  await dialog(page).getByRole("combobox", { name: label }).click();
  const search = dialog(page).getByRole("searchbox");
  if (await search.count()) await search.fill(name);
  await page.getByRole("option", { name }).first().click();
}

async function lose(page, press) {
  await button(dialog(page), press).click();
  await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
}

for (const written of [true, false])
  test(`${written ? "1, 10" : "4"} a new arc renamed after a lost answer (${written ? "written" : "not written"}) is one arc, and undo leaves none`, async ({
    page,
  }) => {
    await open(page);
    const before = await page.locator("[data-arc]").count();
    await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: written });
    await newArc(page, "Bờ xa");
    await lose(page, "Lưu Arc");
    await field(page, "Tên Arc").fill("Bờ gần");
    await button(dialog(page), "Lưu Arc").click();
    await expect(dialog(page)).toHaveCount(0);
    await expect(arc(page, "Bờ gần")).toHaveCount(1);
    await expect(page.locator("[data-arc]")).toHaveCount(before + 1);
    const [first, again, edit] = await sent(page, "tlArcSave");
    expect(again).toEqual(first);
    expect(edit).toMatchObject({ arc_id: first.op_id, title: "Bờ gần" });
    expect(edit.op_id).not.toBe(first.op_id);
    await expect(toast(page)).toContainText("Đã tạo Arc «Bờ gần».");
    await button(toast(page), "Hoàn tác").click();
    await expect(page.locator("[data-arc]")).toHaveCount(before);
  });

test("1 a lost answer for the rename too still ends with one arc", async ({
  page,
}) => {
  await open(page);
  const before = await page.locator("[data-arc]").count();
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await ipc(page).fail("tlArcSave", 3, "op.timeout", { after: true });
  await newArc(page, "Bờ xa");
  await lose(page, "Lưu Arc");
  await field(page, "Tên Arc").fill("Bờ gần");
  await lose(page, "Lưu Arc");
  await field(page, "Tên Arc").fill("Bờ vắng");
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(arc(page, "Bờ vắng")).toHaveCount(1);
  await expect(page.locator("[data-arc]")).toHaveCount(before + 1);
});

test("1 giving up after a lost answer keeps the next arc apart", async ({
  page,
}) => {
  await open(page);
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await newArc(page, "Bờ xa");
  await lose(page, "Lưu Arc");
  await button(dialog(page), "Hủy").click();
  await expect(arc(page, "Bờ xa")).toHaveCount(1);
  await newArc(page, "Bờ gần");
  await button(dialog(page), "Lưu Arc").click();
  await expect(arc(page, "Bờ gần")).toHaveCount(1);
  await expect(arc(page, "Bờ xa")).toHaveCount(1);
});

test("1 a new scene renamed and placed elsewhere after a lost answer is one scene", async ({
  page,
}) => {
  await open(page);
  const before = await page.locator("[data-scene]").count();
  await ipc(page).fail("tlSceneCreate", 1, "op.timeout", { after: true });
  await button(main(page), "Cảnh dự kiến").first().click();
  await field(page, "Tên").fill("Bờ xa");
  await lose(page, "Thêm cảnh");
  await field(page, "Tên").fill("Bờ gần");
  await dialog(page).getByRole("combobox", { name: "Đặt ở" }).click();
  await page.getByRole("option").first().click();
  await button(dialog(page), "Thêm cảnh").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(
    page.locator('[data-group="volume"]').first().locator("[data-scene] b"),
  ).toContainText(["Bờ gần"]);
  await expect(page.locator("[data-scene]")).toHaveCount(before + 1);
  await button(toast(page), "Hoàn tác").click();
  await expect(page.locator("[data-scene]")).toHaveCount(before);
});

test("2 typing the old scene name back after a lost rename still writes it", async ({
  page,
}) => {
  await open(page);
  await button(main(page), "Cảnh dự kiến").first().click();
  await field(page, "Tên").fill("Bến cũ");
  await button(dialog(page), "Thêm cảnh").click();
  await expect(scene(page, "Bến cũ")).toHaveCount(1);
  await ipc(page).fail("tlSceneUpdate", 1, "op.timeout", { after: true });
  await button(page, "Lệnh cho cảnh Bến cũ").click();
  await item(page, "Sửa cảnh…").click();
  await field(page, "Tên").fill("Bến mới");
  await lose(page, "Lưu cảnh");
  await field(page, "Tên").fill("Bến cũ");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(dialog(page)).toHaveCount(0);
  await page.reload();
  await expect(scene(page, "Bến cũ")).toHaveCount(1);
  await expect(scene(page, "Bến mới")).toHaveCount(0);
});

for (const written of [true, false])
  test(`3 a new timeline renamed after a lost answer (${written ? "written" : "not written"}) is one timeline`, async ({
    page,
  }) => {
    await page.goto("/#/p/timelines");
    const rows = page.locator("[data-item]");
    await expect(button(page, "+ Timeline")).toBeEnabled();
    const before = await rows.count();
    await ipc(page).fail("tlTimelineCreate", 1, "op.timeout", {
      after: written,
    });
    await button(page, "+ Timeline").click();
    await dialog(page).getByRole("radio", { name: "Độc lập" }).click();
    await field(page, "Tên").fill("Bờ xa");
    await lose(page, "Tạo");
    await field(page, "Tên").fill("Bờ gần");
    await button(dialog(page), "Tạo").click();
    await expect(toast(page)).toContainText("«Bờ gần»");
    await expect(
      page.getByRole("heading", { level: 1, name: "Bờ gần" }),
    ).toBeVisible();
    const creates = await sent(page, "tlTimelineCreate");
    expect(creates).toHaveLength(2);
    expect(creates[1]).toEqual(creates[0]);
    await page.goto("/#/p/timelines");
    await expect(rows).toHaveCount(before + 1);
    await expect(page.getByText("Bờ xa")).toHaveCount(0);
  });

test("8 an arc of 200 chapters cut to 20 after a lost answer keeps 20", async ({
  page,
}) => {
  await open(page, "chapters=210");
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await newArc(page, "Bờ xa");
  await pick(page, "Từ Chương", "Chương 1 ·");
  await pick(page, "Đến Chương", "Chương 200 ·");
  await lose(page, "Lưu Arc");
  await pick(page, "Đến Chương", "Chương 20 ·");
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(arc(page, "Bờ xa")).toContainText("Chương 1–20");
  const [, , edit] = await sent(page, "tlArcSave");
  expect(edit.add).toEqual([]);
  expect(edit.remove).toHaveLength(180);
});

test("9 the old turn is refused for good: the new content is a new arc", async ({
  page,
}) => {
  await open(page);
  const before = await page.locator("[data-arc]").count();
  await ipc(page).fail("tlArcSave", 1, "op.timeout");
  await ipc(page).fail("tlArcSave", 2, "input.invalid");
  await newArc(page, "Bờ xa");
  await lose(page, "Lưu Arc");
  await field(page, "Tên Arc").fill("Bờ gần");
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(arc(page, "Bờ gần")).toHaveCount(1);
  await expect(page.locator("[data-arc]")).toHaveCount(before + 1);
  const [first, , third] = await sent(page, "tlArcSave");
  expect(third).toMatchObject({ arc_id: null, title: "Bờ gần" });
  expect(third.op_id).not.toBe(first.op_id);
});

test("an arc edited twice after a lost answer is undone to where it began", async ({
  page,
}) => {
  await open(page);
  await newArc(page, "Bờ xa");
  await pick(page, "Từ Chương", "Chương 1 ·");
  await button(dialog(page), "Lưu Arc").click();
  await expect(arc(page, "Bờ xa")).toContainText("Chương 1");
  await ipc(page).fail("tlArcSave", 2, "op.timeout", { after: true });
  await button(page, "Lệnh cho Arc Bờ xa").click();
  await item(page, "Sửa Arc…").click();
  await field(page, "Tên Arc").fill("Bờ gần");
  await pick(page, "Từ Chương", "Chương 2 ·");
  await pick(page, "Đến Chương", "Chương 3 ·");
  await lose(page, "Lưu Arc");
  await field(page, "Tên Arc").fill("Bờ vắng");
  await pick(page, "Đến Chương", "Chương 2 ·");
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(arc(page, "Bờ vắng")).toContainText("Chương 1–2");
  await button(toast(page), "Hoàn tác").click();
  await expect(arc(page, "Bờ xa").locator("small")).toHaveText(
    /^Chương 1( ·|$)/,
  );
});

// ---------- «Arc mới» ở hộp «Thuộc Arc…» (Phần 1 ca 5, duyệt vòng 1) ----------

const FAILED = "Lilikan gặp lỗi ngoài dự kiến.";
const box = (page, name) =>
  dialog(page).getByRole("checkbox", { name, exact: true });

async function openMemberArcs(page) {
  await open(page);
  await page.getByRole("button", { name: /^Lệnh cho Chương 1 ·/ }).click();
  await item(page, "Thuộc Arc…").click();
}

async function saveMemberArcs(page) {
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toHaveCount(0);
}

for (const code of ["internal.bug", "op.timeout"])
  for (const written of [true, false])
    test(`5 the same new arc saved again after ${code} (${written ? "written" : "not written"}) is one arc`, async ({
      page,
    }) => {
      await openMemberArcs(page);
      await ipc(page).fail("tlArcSave", 1, code, { after: written });
      await field(page, "Arc mới").fill("Bờ xa");
      await button(dialog(page), "Lưu").click();
      await expect(dialog(page).getByRole("alert")).toContainText(
        code === "internal.bug" ? FAILED : TIMEOUT,
      );
      await saveMemberArcs(page);
      await expect(arc(page, "Bờ xa")).toHaveCount(1);
      const [first, again, ...more] = await sent(page, "tlArcSave");
      expect(again).toEqual(first);
      expect(more).toEqual([]);
    });

test("5 ticking the arc that did get written keeps it, and undo leaves none", async ({
  page,
}) => {
  await openMemberArcs(page);
  const before = await page.locator("[data-arc]").count();
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await field(page, "Arc mới").fill("Bờ xa");
  await lose(page, "Lưu");
  await box(page, "Bờ xa").check();
  await field(page, "Arc mới").fill("");
  await saveMemberArcs(page);
  await expect(arc(page, "Bờ xa")).toContainText("Chương 1");
  await expect(page.locator("[data-arc]")).toHaveCount(before + 1);
  expect(await sent(page, "tlArcArchive")).toEqual([]);
  expect(await sent(page, "tlArcMemberRemove")).toEqual([]);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(page.locator("[data-arc]")).toHaveCount(before);
});

test("5 ticking it with the name still typed is one arc", async ({ page }) => {
  await openMemberArcs(page);
  const before = await page.locator("[data-arc]").count();
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await field(page, "Arc mới").fill("Bờ xa");
  await lose(page, "Lưu");
  await box(page, "Bờ xa").check();
  await saveMemberArcs(page);
  await expect(arc(page, "Bờ xa")).toContainText("Chương 1");
  await expect(page.locator("[data-arc]")).toHaveCount(before + 1);
});

test("5 ticking it and naming another makes both, and undo leaves none", async ({
  page,
}) => {
  await openMemberArcs(page);
  const before = await page.locator("[data-arc]").count();
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await ipc(page).fail("tlArcSave", 3, "op.timeout", { after: true });
  await field(page, "Arc mới").fill("Bờ xa");
  await lose(page, "Lưu");
  await box(page, "Bờ xa").check();
  await field(page, "Arc mới").fill("Bờ gần");
  await lose(page, "Lưu");
  await saveMemberArcs(page);
  await expect(arc(page, "Bờ xa")).toContainText("Chương 1");
  await expect(arc(page, "Bờ gần")).toContainText("Chương 1");
  await expect(page.locator("[data-arc]")).toHaveCount(before + 2);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(page.locator("[data-arc]")).toHaveCount(before);
});

test("5 a rename that loses its answer too is still one arc", async ({
  page,
}) => {
  await openMemberArcs(page);
  const before = await page.locator("[data-arc]").count();
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await ipc(page).fail("tlArcSave", 3, "op.timeout", { after: true });
  await field(page, "Arc mới").fill("Bờ xa");
  await lose(page, "Lưu");
  await field(page, "Arc mới").fill("Bờ gần");
  await lose(page, "Lưu");
  await saveMemberArcs(page);
  await expect(arc(page, "Bờ gần")).toContainText("Chương 1");
  await expect(page.locator("[data-arc]")).toHaveCount(before + 1);
});

test("5 dropping the new arc loses its answer, then a name again is one arc", async ({
  page,
}) => {
  await openMemberArcs(page);
  const before = await page.locator("[data-arc]").count();
  await ipc(page).fail("tlArcSave", 1, "op.timeout", { after: true });
  await ipc(page).fail("tlArcArchive", 1, "op.timeout", { after: true });
  await field(page, "Arc mới").fill("Bờ xa");
  await lose(page, "Lưu");
  await field(page, "Arc mới").fill("");
  await lose(page, "Lưu");
  await field(page, "Arc mới").fill("Bờ gần");
  await saveMemberArcs(page);
  await expect(arc(page, "Bờ gần")).toContainText("Chương 1");
  await expect(page.locator("[data-arc]")).toHaveCount(before + 1);
});

// ---------- lõi không trả lời: hộp báo sau hạn chờ và nhận lại nút (duyệt vòng 1) ----------

const HELD = [
  [
    "an arc",
    "tlArcSave",
    async (page) => {
      await open(page);
      await newArc(page, "Bờ xa");
    },
    "Lưu Arc",
  ],
  [
    "a new arc of a chapter",
    "tlArcSave",
    async (page) => {
      await openMemberArcs(page);
      await field(page, "Arc mới").fill("Bờ xa");
    },
    "Lưu",
  ],
  [
    "an arc ticked for a chapter",
    "tlArcMemberAdd",
    async (page) => {
      await openMemberArcs(page);
      await dialog(page)
        .getByRole("checkbox", { checked: false })
        .first()
        .check();
    },
    "Lưu",
  ],
  [
    "a new timeline",
    "tlTimelineCreate",
    async (page) => {
      await page.goto("/#/p/timelines");
      await button(page, "+ Timeline").click();
      await dialog(page).getByRole("radio", { name: "Độc lập" }).click();
      await field(page, "Tên").fill("Bờ xa");
    },
    "Tạo",
  ],
];

for (const [what, command, prepare, press] of HELD)
  test(`a held write of ${what} stops waiting after the deadline`, async ({
    page,
  }) => {
    await page.clock.install();
    await prepare(page);
    await ipc(page).hold(command, 1);
    await button(dialog(page), press).click();
    await expect.poll(() => ipc(page).held()).toHaveLength(1);
    await page.clock.runFor(16_000);
    await expect(dialog(page).getByRole("alert")).toHaveText(TIMEOUT);
    await expect(button(dialog(page), press)).toBeEnabled();
    await button(dialog(page), press).click();
    await expect(dialog(page)).toHaveCount(0);
    const [first, again] = await sent(page, command);
    if (command !== "tlArcMemberAdd") expect(again).toEqual(first);
  });

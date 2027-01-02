// nhóm: timeline
// Các mục thêm ở Timeline (phiếu P-F27, Phần 2): HD-170, HD-174 đến HD-178, ba việc TL thêm, và «Đầu», «Cuối».
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const TIMELINE = `/?chapters=14#/p/timeline?story=${STORY}`;
const STALE = "Chưa đọc lại được danh sách.";
const VOLUME = "Quyển 1 · Quyển 2";

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const sent = async (page, name) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const main = (page) => page.locator("[data-timeline-main]");
const dialog = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const column = (page) => page.locator("[data-arc-column]");
const field = (page, name) =>
  dialog(page).getByRole("textbox", { name, exact: true });
const title = (page) => main(page).getByRole("heading", { level: 1 });
const chapter = (page, no) =>
  page.locator("[data-chapter]").filter({ hasText: `Chương ${no} · ` });
const scene = (page, name) =>
  page.locator("[data-scene]").filter({
    has: page.locator("b").getByText(name, { exact: true }),
  });
const sceneMenu = (page, name) => button(page, `Lệnh cho cảnh ${name}`);
const arcMenu = (page, name) => button(page, `Lệnh cho Arc ${name}`);
const chapterMenu = (page, no) =>
  chapter(page, no).getByRole("button", { name: /^Lệnh cho Chương/ });
const group = (page, name) =>
  page
    .locator("[data-group]")
    .filter({ has: page.getByRole("heading", { name, exact: true }) });

async function choose(page, opener, command) {
  await opener.click();
  await page.getByRole("menuitem", { name: command, exact: true }).click();
}

const openArcs = (page) =>
  choose(page, button(page, "Thêm lệnh của Timeline"), "Arc…");

async function pick(page, scope, label, option) {
  await scope.getByRole("combobox", { name: label }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

// `scenes` là [tên, loại, "volume" hoặc null]; `arcs` là [tên, các tên cảnh, các số Chương].
async function open(page, { scenes = [], arcs = [], faults = [], width } = {}) {
  await page.setViewportSize({ width: width ?? 1440, height: 800 });
  await page.addInitScript((items) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: items };
  }, faults);
  await page.route("**/blank", (route) =>
    route.fulfill({ contentType: "text/html", body: "" }),
  );
  await page.goto("/blank");
  await page.evaluate(
    async ({ scenes, arcs, story }) => {
      const { sampleCommands } =
        await import("/src/lib/bridge/sample-commands.ts");
      const context_id = "00000000-0000-0000-0000-000000000011";
      await sampleCommands(sessionStorage, {
        empty: false,
        failLibraryWith: null,
        chapters: 14,
      }).tlSceneCreate({
        op_id: "seed",
        context_id,
        timeline_name: "",
        fields: { title: "seed" },
        position: { volume_id: null, before_scene_id: null },
      });
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const book = state.timelineBook;
      const { timeline_id } = book.scenes.at(-1);
      const own = state.chapters.filter((item) => item.story_id === story);
      book.scenes = scenes.map(([name, type_code, place]) => ({
        scene_id: `scene-${name}`,
        context_id,
        timeline_id,
        volume_id: place === "volume" ? own.at(-1).volume_id : null,
        title: name,
        summary: null,
        type_code,
        archived: false,
      }));
      book.arcs = arcs.map(([name]) => ({
        arc_id: `arc-${name}`,
        context_id,
        title: name,
        color: null,
        archived: false,
      }));
      book.members = arcs.flatMap(([name, titles = [], numbers = []]) =>
        [
          ...titles.map((item) => `scene-${item}`),
          ...numbers.map(
            (no) => own.find(({ chapter_no }) => chapter_no === no).chapter_id,
          ),
        ].map((target_id) => ({
          arc_id: `arc-${name}`,
          target_id,
          op_id: `${name}-${target_id}`,
        })),
      );
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { scenes, arcs, story: STORY },
  );
  await page.goto(TIMELINE);
  await expect(page.locator("[data-chapter]")).toHaveCount(15);
}

const PLANS = Array.from({ length: 12 }, (_, index) => [
  `Cảnh ${String(index + 1)}`,
  null,
  null,
]);
const busy = (...reads) =>
  reads.map((callNumber) => ({
    command: "tlViewGet",
    callNumber,
    code: "db.busy",
  }));

async function rename(page, from, to) {
  await choose(page, sceneMenu(page, from), "Sửa cảnh…");
  await field(page, "Tên").fill(to);
  await button(dialog(page), "Lưu cảnh").click();
  await expect(dialog(page)).toHaveCount(0);
}

test("HD-170 a saved scene that cannot be reread says so in the toast, with a retry", async ({
  page,
}) => {
  await open(page, { scenes: PLANS, faults: busy(2, 3) });
  await rename(page, "Cảnh 12", "Tên mới");
  const saved = "Đã lưu cảnh «Tên mới».";
  await expect(toast(page)).toContainText(`${saved} ${STALE}`);
  await expect(toast(page)).toBeInViewport();
  await expect(page.getByRole("alert")).not.toBeInViewport();
  // Lượt đọc lại thứ hai cũng lỗi: vẫn một câu, vẫn còn hai nút.
  await button(toast(page), "Thử lại").click();
  await expect.poll(async () => (await sent(page, "tlViewGet")).length).toBe(3);
  await expect(toast(page)).toContainText(`${saved} ${STALE}`);
  expect((await toast(page).textContent()).split(STALE)).toHaveLength(2);
  await button(toast(page), "Thử lại").click();
  await expect(scene(page, "Tên mới")).toHaveCount(1);
  await expect(sceneMenu(page, "Tên mới")).toBeFocused();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(toast(page)).not.toContainText(STALE);
  await button(toast(page), "Hoàn tác").click();
  await expect(scene(page, "Cảnh 12")).toHaveCount(1);
  expect(await sent(page, "tlSceneUpdate")).toHaveLength(2);
});

test("HD-170 undo stays in the toast while the list is stale", async ({
  page,
}) => {
  await open(page, { scenes: PLANS, faults: busy(2) });
  await openArcs(page);
  await button(column(page), "Arc").click();
  await field(page, "Tên Arc").fill("Bờ xa");
  await button(dialog(page), "Lưu Arc").click();
  await expect(toast(page)).toContainText(`Đã tạo Arc «Bờ xa». ${STALE}`);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(toast(page)).not.toContainText(STALE);
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(await sent(page, "tlArcArchive")).toHaveLength(1);
});

test("HD-170 the retry at the top of the page also clears the toast", async ({
  page,
}) => {
  await open(page, { scenes: PLANS, faults: busy(2) });
  await rename(page, "Cảnh 1", "Tên mới");
  await expect(toast(page)).toContainText(STALE);
  await button(page.getByRole("alert"), "Thử lại").click();
  await expect(scene(page, "Tên mới")).toHaveCount(1);
  await expect(toast(page)).toHaveText(
    /^\s*Đã lưu cảnh «Tên mới»\.\s*Hoàn tác\s*$/,
  );
  await expect(title(page)).toBeFocused();
});

test("HD-174 undo returns focus to the item, or to the button that makes one", async ({
  page,
}) => {
  await open(page, {
    scenes: PLANS.slice(0, 3),
    arcs: [["Lá thư"], ["Mùa lũ"]],
  });
  const undo = async () => {
    await button(toast(page), "Hoàn tác").click();
    await expect(toast(page)).toContainText("Đã hoàn tác.");
  };
  await choose(page, sceneMenu(page, "Cảnh 2"), "Xóa cảnh…");
  await button(dialog(page), "Xóa cảnh").click();
  await expect(scene(page, "Cảnh 2")).toHaveCount(0);
  await undo();
  await expect(sceneMenu(page, "Cảnh 2")).toBeFocused();

  await button(main(page), "Cảnh dự kiến").click();
  await field(page, "Tên").fill("Cảnh mới");
  await button(dialog(page), "Thêm cảnh").click();
  await expect(sceneMenu(page, "Cảnh mới")).toBeFocused();
  await undo();
  await expect(button(main(page), "Cảnh dự kiến")).toBeFocused();

  await openArcs(page);
  await choose(page, arcMenu(page, "Lá thư"), "Xóa Arc…");
  await button(dialog(page), "Xóa Arc").click();
  await expect(arcMenu(page, "Lá thư")).toHaveCount(0);
  await undo();
  await expect(arcMenu(page, "Lá thư")).toBeFocused();

  await button(column(page), "Arc").click();
  await field(page, "Tên Arc").fill("Bờ xa");
  await button(dialog(page), "Lưu Arc").click();
  await expect(arcMenu(page, "Bờ xa")).toHaveCount(1);
  await undo();
  await expect(button(column(page), "Arc")).toBeFocused();
});

test("HD-174 a retried first read lands on the title", async ({ page }) => {
  await page.addInitScript(() => {
    globalThis.lilikanSample = {
      calls: [],
      held: [],
      faults: [
        { command: "tlViewGet", callNumber: 1, code: "db.busy" },
        // Lượt 3 đếm cho số trên tab của Thư viện (phiếu P-F97).
        { command: "tlTimelineAllList", callNumber: 4, code: "db.busy" },
      ],
    };
  });
  await page.goto(TIMELINE);
  await button(page, "Thử lại").click();
  await expect(title(page)).toBeFocused();
  await page.evaluate(() => (globalThis.location.hash = "#/p/timelines"));
  await button(page, "Thử lại").click();
  await expect(
    page.getByRole("tabpanel").getByRole("heading", { level: 2 }).first(),
  ).toBeFocused();
});

test("HD-175 a named volume also shows its number", async ({ page }) => {
  await open(page, { scenes: [["Cảnh 1", null, "volume"]] });
  await expect(group(page, VOLUME)).not.toHaveCount(0);
  await openArcs(page);
  await column(page).getByRole("combobox", { name: "Phạm vi xem" }).click();
  await expect(
    page.getByRole("option", { name: VOLUME, exact: true }),
  ).toHaveCount(1);
});

test("HD-176 the arc column and its dialog only say what is there", async ({
  page,
}) => {
  await open(page, {
    scenes: PLANS.slice(0, 3),
    arcs: [
      ["Ba cảnh", ["Cảnh 1", "Cảnh 2", "Cảnh 3"]],
      ["Cả hai", ["Cảnh 1"], [3, 4]],
      ["Trống"],
    ],
  });
  await openArcs(page);
  await expect(column(page)).toContainText("Chọn một Arc để xem");
  for (const [name, members] of [
    ["Ba cảnh", "Thuộc Arc: 3 cảnh"],
    ["Cả hai", "Thuộc Arc: 2 Chương, 1 cảnh"],
    ["Trống", null],
  ]) {
    await choose(page, arcMenu(page, name), "Xóa Arc…");
    if (members)
      await expect(
        dialog(page).getByText(members, { exact: true }),
      ).toBeVisible();
    else await expect(dialog(page)).not.toContainText("Thuộc Arc:");
    await button(dialog(page), "Xóa Arc").click();
    await expect(dialog(page)).toHaveCount(0);
  }
  await expect(column(page)).toContainText("Chưa có Arc nào.");
  await expect(column(page)).not.toContainText("Chọn một Arc để xem");
});

test("HD-177 the chapter map draws its buttons with the control line", async ({
  page,
}) => {
  await open(page);
  await main(page)
    .getByRole("button", { name: /^Bản đồ Chương/ })
    .click();
  const colors = await main(page).evaluate((root) => {
    const probe = root.ownerDocument.createElement("i");
    probe.style.color = "var(--color-control-line)";
    root.append(probe);
    const line = getComputedStyle(probe).color;
    probe.remove();
    const border = (selector) =>
      getComputedStyle(root.querySelector(selector)).borderTopColor;
    return [
      line,
      border('button[aria-controls$="-map"]'),
      border("[data-chapter-map] button:not([aria-current])"),
    ];
  });
  expect(colors).toEqual([colors[0], colors[0], colors[0]]);
});

test("HD-178 a long arc name keeps the chapter row on one line", async ({
  page,
}) => {
  const name = "Lá thư cha để lại ".repeat(6).trim();
  await open(page, { arcs: [[name, [], [3]]], width: 1100 });
  await openArcs(page);
  const height = async (no) => (await chapter(page, no).boundingBox()).height;
  await button(column(page), new RegExp(`^${name}`)).click();
  const mark = chapter(page, 3).locator("[data-arc-mark]");
  await expect(mark).toHaveAttribute("title", `Thuộc Arc ${name}`);
  expect(await height(3)).toBe(await height(4));
  expect(
    await mark.evaluate((item) => item.scrollWidth > item.clientWidth),
  ).toBe(true);
  const row = await chapter(page, 3).boundingBox();
  const more = await chapterMenu(page, 3).boundingBox();
  expect(more.x + more.width).toBeLessThanOrEqual(row.x + row.width);
});

const TYPED = [
  ["Cha đi biển", "flashback", "volume"],
  ["Ra bến", "action", "volume"],
  ["Đêm mưa", "flashback", null],
  ["Chợ sớm", null, null],
];
const shownScenes = (page) => page.locator("[data-scene] b");
const filterType = (page, name) => pick(page, main(page), "Loại cảnh", name);

test("TL-1 a scene names its type, except the default one", async ({
  page,
}) => {
  await open(page, { scenes: TYPED });
  await expect(scene(page, "Cha đi biển").locator("small")).toHaveText(
    "Hồi tưởng",
  );
  await expect(scene(page, "Ra bến").locator("small")).toHaveCount(0);
  await expect(scene(page, "Chợ sớm").locator("small")).toHaveCount(0);
  await choose(page, sceneMenu(page, "Đêm mưa"), "Sửa cảnh…");
  await field(page, "Tóm tắt").fill("Nước lên");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(scene(page, "Đêm mưa").locator("small")).toHaveText(
    "Hồi tưởng · Nước lên",
  );
});

test("TL-1 the type filter keeps the story order and joins the arc filter", async ({
  page,
}) => {
  await open(page, { scenes: TYPED, arcs: [["Lá thư", ["Đêm mưa"], [3]]] });
  await openArcs(page);
  await filterType(page, "Hồi tưởng");
  await expect(shownScenes(page)).toHaveText(["Cha đi biển", "Đêm mưa"]);
  await expect(page.locator("[data-chapter]")).toHaveCount(0);
  await button(column(page), /^Lá thư/).click();
  await column(page).getByRole("switch", { name: "Chỉ hiện Arc này" }).click();
  await expect(shownScenes(page)).toHaveText(["Đêm mưa"]);
  await filterType(page, "Đối thoại");
  await expect(shownScenes(page)).toHaveCount(0);
  await expect(main(page)).toContainText("Không có cảnh nào thuộc loại này.");
  await filterType(page, "Mọi loại");
  await expect(chapter(page, 3)).toHaveCount(1);
  await expect(main(page)).not.toContainText("Không có cảnh nào");
  // «Loại cảnh» đứng ngoài cột, nên đóng cột không bỏ lọc (phiếu P-F82, ca 4b).
  await filterType(page, "Hồi tưởng");
  await button(column(page), "Đóng Arc").click();
  await expect(shownScenes(page)).toHaveText(["Cha đi biển", "Đêm mưa"]);
});

test("TL-1 a scene or chapter outside the filter can still be reached", async ({
  page,
}) => {
  await open(page, { scenes: TYPED });
  await openArcs(page);
  await filterType(page, "Hồi tưởng");
  // Đổi loại làm dòng bị lọc mất.
  await choose(page, sceneMenu(page, "Đêm mưa"), "Sửa cảnh…");
  await pick(page, dialog(page), "Loại cảnh", "Đối thoại");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(sceneMenu(page, "Đêm mưa")).toBeFocused();
  await expect(shownScenes(page)).toHaveCount(4);
  // Cảnh mới không cùng loại.
  await filterType(page, "Hồi tưởng");
  await button(main(page), "Cảnh dự kiến").click();
  await field(page, "Tên").fill("Cảnh mới");
  await button(dialog(page), "Thêm cảnh").click();
  await expect(sceneMenu(page, "Cảnh mới")).toBeFocused();
  // Bản đồ Chương.
  await filterType(page, "Hồi tưởng");
  await main(page)
    .getByRole("button", { name: /^Bản đồ Chương/ })
    .click();
  await page
    .locator("[data-chapter-map] button")
    .filter({ hasText: /^\s*9\s*$/ })
    .click();
  await expect(chapter(page, 9)).toBeInViewport();
});

test("TL-2 a chapter shows and changes its arcs from its own row", async ({
  page,
}) => {
  await open(page, {
    arcs: [
      ["Lá thư", [], [2]],
      ["Mùa lũ", [], [2, 3]],
    ],
  });
  await choose(page, chapterMenu(page, 2), "Thuộc Arc…");
  await expect(dialog(page)).toContainText("Arc của «Chương 2 · ");
  const box = (name) => dialog(page).getByRole("checkbox", { name });
  await expect(box("Lá thư")).toBeChecked();
  await expect(box("Mùa lũ")).toBeChecked();
  await button(dialog(page), "Hủy").click();

  await choose(page, chapterMenu(page, 4), "Thuộc Arc…");
  await expect(box("Mùa lũ")).not.toBeChecked();
  await box("Mùa lũ").check();
  await field(page, "Arc mới").fill("Bờ xa");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText("Đã lưu Arc của «Chương 4 · ");
  const target = { chapter: "sample-chapter-4" };
  expect(await sent(page, "tlArcMemberAdd")).toMatchObject([
    { arc_id: "arc-Mùa lũ", target },
  ]);
  expect(await sent(page, "tlArcSave")).toMatchObject([
    { title: "Bờ xa", add: [target] },
  ]);
  await openArcs(page);
  await expect(
    column(page).locator("[data-arc]").filter({ hasText: "Mùa lũ" }),
  ).toContainText("Chương 2–4");
  await button(toast(page), "Hoàn tác").click();
  await expect(chapterMenu(page, 4)).toBeFocused();
  await expect(
    column(page).locator("[data-arc]").filter({ hasText: "Mùa lũ" }),
  ).toContainText("Chương 2–3");
  await expect(arcMenu(page, "Bờ xa")).toHaveCount(0);
});

test("TL-2 a chapter of a story without a timeline can start an arc", async ({
  page,
}) => {
  await open(page, {
    faults: [
      { command: "tlTimelineAllList", callNumber: 1, patch: { timelines: [] } },
    ],
  });
  await choose(page, chapterMenu(page, 1), "Thuộc Arc…");
  await field(page, "Arc mới").fill("Bờ xa");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toHaveCount(0);
  const order = (await ipc(page).calls())
    .map(({ command }) => command)
    .filter((name) => ["tlTimelineCreate", "tlArcSave"].includes(name));
  expect(order).toEqual(["tlTimelineCreate", "tlArcSave"]);
});

test("TL-2 a read-only vault dims the chapter menu", async ({ page }) => {
  await page.goto(TIMELINE.replace("?", "?vault=read-only&"));
  await expect(chapterMenu(page, 2)).toBeDisabled();
});

test("a scene moves to the start or the end of a place", async ({ page }) => {
  await open(page, {
    scenes: [
      ["A", null, "volume"],
      ["B", null, "volume"],
      ["C", null, null],
      ["D", null, null],
      ["E", null, null],
    ],
  });
  const order = group(page, VOLUME).last().locator("[data-scene] b");
  const side = (name) => dialog(page).getByRole("radio", { name });
  await choose(page, sceneMenu(page, "D"), "Chuyển tới…");
  await expect(side("Cuối")).toBeChecked();
  await side("Đầu").check();
  await button(dialog(page), "Chuyển").click();
  await expect(order).toHaveText(["D", "A", "B"]);
  await expect(sceneMenu(page, "D")).toBeFocused();
  await choose(page, sceneMenu(page, "C"), "Chuyển tới…");
  await button(dialog(page), "Chuyển").click();
  await expect(order).toHaveText(["D", "A", "B", "C"]);
  // Nơi đến không có cảnh nào ngoài chính nó: «Đầu» vẫn dùng được.
  await choose(page, sceneMenu(page, "E"), "Chuyển tới…");
  await button(dialog(page), "Chuyển").click();
  await expect(group(page, "Chưa phân bổ")).toHaveCount(0);
  await choose(page, sceneMenu(page, "A"), "Chuyển tới…");
  await side("Đầu").check();
  await button(dialog(page), "Chuyển").click();
  await expect(
    group(page, "Chưa phân bổ").locator("[data-scene] b"),
  ).toHaveText(["A"]);
  await expect
    .poll(async () => (await sent(page, "tlSceneMove")).length)
    .toBe(4);
  await page.reload();
  await expect(order).toHaveText(["D", "B", "C", "E"]);
});

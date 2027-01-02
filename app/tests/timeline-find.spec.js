// nhóm: timeline
// Ô «Tìm cảnh» và chọn nhiều cảnh ở Timeline (phiếu P-F82). Số trong tên ca là hàng của Bảng ca.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const TIMELINE = `/?chapters=14#/p/timeline?story=${STORY}`;
const LOOSE = "Chưa phân bổ";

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
const finder = (page) => page.getByRole("searchbox", { name: "Tìm cảnh" });
const count = (page) => page.locator("[data-find-count]");
const bar = (page) => page.locator("[data-selection-bar]");
const unfilter = (page) => page.locator("[data-filter-empty] button");
const scene = (page, name) =>
  page.locator("[data-scene]").filter({
    has: page.locator("b").getByText(name, { exact: true }),
  });
const opener = (page, name) => scene(page, name).locator("[data-open]");
const shown = (page) => page.locator("[data-scene] b");
const group = (page, name) =>
  page.locator("[data-group]").filter({
    has: page.getByRole("heading", { name, exact: true }),
  });
const order = (page, name) => group(page, name).locator("[data-scene] b");
const paneTop = (page) =>
  page
    .locator("[data-scroll-pane]")
    .first()
    .evaluate((pane) => pane.scrollTop);
const names = (from, to) =>
  Array.from({ length: to - from + 1 }, (_, i) => `Cảnh ${String(from + i)}`);

async function choose(page, scope, command) {
  await scope.locator('button[aria-haspopup="menu"]').last().click();
  await page.getByRole("menuitem", { name: command, exact: true }).click();
}

async function pick(page, scope, label, option) {
  await scope.getByRole("combobox", { name: label }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

async function openArcs(page) {
  await button(page, "Thêm lệnh của Timeline").click();
  await page.getByRole("menuitem", { name: "Arc…", exact: true }).click();
}

async function onlyArc(page, name) {
  await button(column(page), new RegExp(`^${name}`)).click();
  await column(page).getByRole("switch", { name: "Chỉ hiện Arc này" }).click();
}

// Mỗi cảnh là { name, summary, type, volume, written }: `volume` là thứ tự Quyển (1, 2, 3), trống là Chưa phân bổ;
// `written` là cảnh đã có bản văn. `arcs` là [tên, các tên cảnh]. `volumes` 0 là Truyện chưa có Quyển.
async function open(
  page,
  {
    scenes = [],
    arcs = [],
    volumes = 1,
    route = TIMELINE,
    width = 1440,
    faults = [],
  } = {},
) {
  await page.setViewportSize({ width, height: 800 });
  await page.addInitScript((items) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: items };
  }, faults);
  await page.route("**/blank", (found) =>
    found.fulfill({ contentType: "text/html", body: "" }),
  );
  await page.goto("/blank");
  await page.evaluate(
    async ({ scenes, arcs, volumes, story }) => {
      const { sampleCommands } =
        await import("/src/lib/bridge/sample-commands.ts");
      const context_id = "00000000-0000-0000-0000-000000000011";
      const commands = sampleCommands(sessionStorage, {
        empty: false,
        failLibraryWith: null,
        chapters: 14,
      });
      await commands.tlSceneCreate({
        op_id: "seed",
        context_id,
        timeline_name: "",
        fields: { title: "seed" },
        position: { volume_id: null, before_scene_id: null },
      });
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const book = state.timelineBook;
      const { timeline_id } = book.scenes.at(-1);
      const own = state.stories.find((item) => item.context_id === context_id);
      for (let no = 2; no <= volumes; no += 1)
        own.volumes.push({
          ...own.volumes[0],
          volume_id: `volume-${no}`,
          title: `Tập ${no}`,
        });
      if (volumes === 0) {
        own.volumes = [];
        for (const item of state.chapters) item.volume_id = null;
      }
      const { doc_id } = state.chapters.find(
        (item) => item.story_id === story && item.doc_id && !item.archived,
      );
      book.scenes = scenes.map((item, index) => ({
        scene_id: `scene-${index}`,
        context_id,
        timeline_id,
        volume_id: item.volume ? own.volumes[item.volume - 1].volume_id : null,
        title: item.name,
        summary: item.summary ?? null,
        type_code: item.type ?? null,
        archived: false,
        ...(item.written
          ? {
              parts: [
                {
                  part_id: `part-${index}`,
                  doc_id,
                  start: { paragraph_id: "none", offset: 0 },
                  end: { paragraph_id: "none", offset: 1 },
                },
              ],
            }
          : {}),
      }));
      book.arcs = arcs.map(([name]) => ({
        arc_id: `arc-${name}`,
        context_id,
        title: name,
        color: null,
        archived: false,
      }));
      book.members = arcs.flatMap(([name, titles = []]) =>
        titles.map((title) => ({
          arc_id: `arc-${name}`,
          target_id: `scene-${scenes.findIndex((s) => s.name === title)}`,
          op_id: `${name}-${title}`,
        })),
      );
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { scenes, arcs, volumes, story: STORY },
  );
  await page.goto(route);
}

// 200 cảnh dự kiến, hai cảnh về bức thư nằm sâu trong Quyển 3.
const MANY = Array.from({ length: 200 }, (_, index) => ({
  name:
    index === 150
      ? "Hạnh mở bức thư"
      : index === 190
        ? "Đốt bức thư"
        : `Cảnh ${String(index + 1)}`,
  volume: index < 70 ? 1 : index < 130 ? 2 : 3,
}));

for (const typed of ["buc thu", "Bức Thư"])
  test(`1 «${typed}» finds scenes deep in the list, by mouse and by keyboard`, async ({
    page,
  }) => {
    await open(page, { scenes: MANY, volumes: 3 });
    await finder(page).fill(typed);
    await expect(scene(page, "Hạnh mở bức thư")).toBeInViewport();
    await expect(scene(page, "Hạnh mở bức thư").locator("mark")).toHaveText(
      "bức thư",
    );
    await expect(count(page)).toHaveText("2 cảnh khớp");
    await expect(finder(page)).toBeInViewport();
    await expect(finder(page)).toBeFocused();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await expect(scene(page, "Đốt bức thư")).toBeInViewport();
    await expect(page.locator('[data-found="current"] b')).toHaveText(
      "Đốt bức thư",
    );
    // Hết thì quay vòng; chuột có nút riêng.
    await button(main(page), "Cảnh khớp kế").click();
    await expect(scene(page, "Hạnh mở bức thư")).toBeInViewport();
    await expect(page.locator('[data-found="current"] b')).toHaveText(
      "Hạnh mở bức thư",
    );
  });

test("2 a match in the summary is marked where it stands", async ({ page }) => {
  await open(page, {
    scenes: [
      { name: "Ra bến", type: "flashback", summary: "Trời tối. Đò đã đi rồi." },
      { name: "Chợ sớm" },
    ],
  });
  await finder(page).fill("do da di");
  const detail = scene(page, "Ra bến").locator("small");
  await expect(detail).toHaveText("Hồi tưởng · Trời tối. Đò đã đi rồi.");
  await expect(detail.locator("mark")).toHaveText("Đò đã đi");
  await expect(page.locator("mark")).toHaveCount(1);
});

test("3 a standalone timeline has the same field", async ({ page }) => {
  await open(page, { route: "/#/p/timelines" });
  await page.goto(
    "/#/p/timeline-sample?timeline=sample-tl-song-nuoc&state=normal",
  );
  await finder(page).fill("dinh");
  await expect(count(page)).toHaveText("1 cảnh khớp");
  await expect(page.locator("[data-scene] mark")).toHaveText("đình");
});

const TYPED = [
  { name: "Thư một", type: "flashback", volume: 1 },
  { name: "Thư hai", type: "action", volume: 1 },
  { name: "Thư ba", type: "flashback" },
  { name: "Chợ sớm" },
];

test("4 only what is shown is searched, and one button drops every filter", async ({
  page,
}) => {
  await open(page, { scenes: TYPED, arcs: [["Bờ xa", ["Thư ba", "Chợ sớm"]]] });
  await openArcs(page);
  await pick(page, main(page), "Loại cảnh", "Hồi tưởng");
  await finder(page).fill("thu");
  await expect(count(page)).toHaveText("2 cảnh khớp, 1 cảnh khác đang bị lọc");
  await onlyArc(page, "Bờ xa");
  await expect(count(page)).toHaveText("1 cảnh khớp, 2 cảnh khác đang bị lọc");
  await expect(shown(page)).toHaveText(["Thư ba"]);
  await button(main(page), "Bỏ lọc").click();
  await expect(shown(page)).toHaveCount(4);
  await expect(count(page)).toHaveText("3 cảnh khớp");
  await expect(finder(page)).toBeFocused();
  await expect(
    column(page).getByRole("switch", { name: "Chỉ hiện Arc này" }),
  ).not.toBeChecked();
});

test("4b the type filter works without the arc column and outlives it", async ({
  page,
}) => {
  await open(page, { scenes: TYPED });
  await expect(column(page)).toHaveCount(0);
  await pick(page, main(page), "Loại cảnh", "Hồi tưởng");
  await expect(shown(page)).toHaveText(["Thư một", "Thư ba"]);
  await openArcs(page);
  await expect(shown(page)).toHaveCount(2);
  await button(column(page), "Đóng Arc").click();
  await expect(shown(page)).toHaveCount(2);
});

test("5 no match leaves the list alone", async ({ page }) => {
  await open(page, { scenes: TYPED });
  await finder(page).fill("khong co");
  await expect(count(page)).toHaveText("Không có cảnh nào khớp.");
  await expect(shown(page)).toHaveCount(4);
});

test("6 Esc stays on a match; without one, or with no text, the list goes back", async ({
  page,
}) => {
  await open(page, { scenes: MANY, volumes: 3 });
  await scene(page, "Cảnh 40").scrollIntoViewIfNeeded();
  const start = await paneTop(page);
  expect(start).toBeGreaterThan(0);
  await finder(page).fill("buc thu");
  await expect(scene(page, "Hạnh mở bức thư")).toBeInViewport();
  await finder(page).fill("");
  await expect.poll(() => paneTop(page)).toBe(start);

  await finder(page).fill("buc thu");
  await expect(scene(page, "Hạnh mở bức thư")).toBeInViewport();
  await finder(page).fill("buc thu khong co");
  await expect(count(page)).toHaveText("Không có cảnh nào khớp.");
  await page.keyboard.press("Escape");
  await expect(finder(page)).toHaveValue("");
  await expect.poll(() => paneTop(page)).toBe(start);

  await finder(page).fill("buc thu");
  await page.keyboard.press("Enter");
  const row = scene(page, "Hạnh mở bức thư");
  await expect(row).toBeInViewport();
  const { y } = await row.boundingBox();
  await page.keyboard.press("Escape");
  await expect(opener(page, "Hạnh mở bức thư")).toBeFocused();
  await expect(finder(page)).toHaveValue("");
  expect(Math.abs((await row.boundingBox()).y - y)).toBeLessThan(1);
});

test("6b keyboard alone opens the second match; Enter belongs to the input method while composing", async ({
  page,
}) => {
  await open(page, { scenes: MANY, volumes: 3 });
  await expect(finder(page)).toBeVisible();
  await page.keyboard.press("Control+f");
  await expect(finder(page)).toBeFocused();
  await page.keyboard.type("buc thu");
  await finder(page).evaluate((input) =>
    input.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "Enter",
        bubbles: true,
        cancelable: true,
        isComposing: true,
      }),
    ),
  );
  await expect(page.locator('[data-found="current"]')).toHaveCount(0);
  for (const key of ["Enter", "Enter", "Escape", "Enter"])
    await page.keyboard.press(key);
  await expect(
    dialog(page).getByRole("textbox", { name: "Tên", exact: true }),
  ).toHaveValue("Đốt bức thư");
});

test("7 Ctrl+F goes to this field; in the studio a tab that is a view keeps the hidden chapter closed", async ({
  page,
}) => {
  await open(page, { scenes: TYPED });
  await finder(page).fill("thu");
  await opener(page, "Chợ sớm").focus();
  await page.keyboard.press("Control+f");
  await expect(finder(page)).toBeFocused();
  // Có hộp đang mở thì phím không lọt xuống dưới hộp.
  await opener(page, "Chợ sớm").click();
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Control+f");
  await expect(finder(page)).not.toBeFocused();
});

test("10 a filter that leaves nothing says so and hands over the way out", async ({
  page,
}) => {
  await open(page, {
    scenes: TYPED,
    arcs: [["Bờ xa", ["Thư ba"]], ["Trống"]],
  });
  await openArcs(page);
  await onlyArc(page, "Trống");
  await expect(main(page)).toContainText("Không có Chương hay cảnh nào thuộc");
  await expect(unfilter(page)).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(shown(page)).toHaveCount(4);

  // Gỡ cảnh cuối khỏi Arc đang lọc.
  await onlyArc(page, "Bờ xa");
  await expect(shown(page)).toHaveText(["Thư ba"]);
  await choose(page, scene(page, "Thư ba"), "Thuộc Arc…");
  await dialog(page).getByRole("checkbox", { name: "Bờ xa" }).uncheck();
  await button(dialog(page), "Lưu").click();
  await expect(shown(page)).toHaveCount(0);
  await expect(unfilter(page)).toBeFocused();

  // Tạo Arc mới thì tắt công tắc.
  await button(column(page), "Arc").click();
  await dialog(page).getByRole("textbox", { name: "Tên Arc" }).fill("Mới");
  await button(dialog(page), "Lưu Arc").click();
  await expect(shown(page)).toHaveCount(4);
  await expect(
    column(page).getByRole("switch", { name: "Chỉ hiện Arc này" }),
  ).not.toBeChecked();
});

test("9 a long arc name takes at most half of a scene row, on one line", async ({
  page,
}) => {
  const name = "Lá thư cha để lại ".repeat(6).trim().slice(0, 103);
  await open(page, {
    scenes: TYPED,
    arcs: [[name, ["Thư hai"]]],
    width: 1100,
  });
  await openArcs(page);
  await button(column(page), new RegExp(`^${name}`)).click();
  const mark = scene(page, "Thư hai").locator("[data-arc-mark]");
  await expect(mark).toHaveAttribute("title", `Thuộc Arc ${name}`);
  const row = await scene(page, "Thư hai").boundingBox();
  const other = await scene(page, "Chợ sớm").boundingBox();
  expect(row.height).toBe(other.height);
  expect((await mark.boundingBox()).width).toBeLessThanOrEqual(row.width / 2);
  expect(
    await mark.evaluate((item) => item.scrollWidth > item.clientWidth),
  ).toBe(true);
});

for (const width of [1100, 1440])
  test(`11 with forty arcs only the list scrolls at ${width} px`, async ({
    page,
  }) => {
    await open(page, {
      scenes: TYPED,
      arcs: Array.from({ length: 40 }, (_, no) => [`Arc ${no + 1}`]),
      width,
    });
    await openArcs(page);
    await button(column(page), /^Arc 1(?!\d)/).click();
    const scope = column(page).getByRole("combobox", { name: "Phạm vi xem" });
    const parts = [
      scope,
      column(page).getByText("Chỉ hiện Arc này", { exact: true }),
      button(column(page).locator("[data-add-arc]"), "Arc"),
    ];
    await button(column(page), /^Arc 40/).scrollIntoViewIfNeeded();
    // Ô của công tắc ẩn sau hình vẽ, nên đo nhãn của nó.
    for (const part of parts) await expect(part).toBeInViewport({ ratio: 1 });
    expect((await scope.boundingBox()).height).toBe(32);
    expect(
      await column(page).evaluate(
        (item) => item.scrollHeight <= item.clientHeight,
      ),
    ).toBe(true);
  });

test("11b high contrast draws only what is chosen", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await open(page, { scenes: TYPED, arcs: [["Bờ xa", ["Thư ba"]]] });
  await openArcs(page);
  await button(column(page), /^Bờ xa/).click();
  const colors = await main(page).evaluate((root) => {
    const page = root.ownerDocument;
    const system = (name) => {
      const probe = page.createElement("i");
      probe.style.cssText = `color:${name};forced-color-adjust:none`;
      root.append(probe);
      const { color } = getComputedStyle(probe);
      probe.remove();
      return color;
    };
    const style = (selector) => getComputedStyle(page.querySelector(selector));
    return {
      chapter: [
        style("[data-chapter]").borderInlineStartColor,
        system("Canvas"),
      ],
      dot: [style("[data-scene] .dot").backgroundColor, system("CanvasText")],
      card: [style("[data-arc].selected").borderTopColor, system("Highlight")],
      row: [style("[data-scene].marked").borderTopColor, system("Highlight")],
    };
  });
  for (const [seen, wanted] of Object.values(colors)) expect(seen).toBe(wanted);
});

test("8 typing stays smooth with 3,000 scenes", async ({ page }) => {
  test.setTimeout(120_000);
  await open(page, {
    scenes: Array.from({ length: 3000 }, (_, index) => ({
      name: `Cảnh ${String(index + 1)}`,
      summary: "Hạnh ra bến đò lúc trời chưa sáng, gặp người đưa thư.",
      volume: 1 + (index % 3),
    })),
    volumes: 3,
  });
  await expect(shown(page)).toHaveCount(3000, { timeout: 60_000 });
  const times = await finder(page).evaluate(async (input) => {
    const spent = [];
    for (const text of ["d", "du", "dua", "dua t", "dua thu", "canh 29", ""]) {
      input.value = text;
      const from = performance.now();
      input.dispatchEvent(new Event("input", { bubbles: true }));
      await new Promise((done) => setTimeout(done));
      input.getBoundingClientRect();
      spent.push(Math.round(performance.now() - from));
    }
    return spent;
  });
  console.log(`3000 scenes, ms per key: ${times.join(", ")}`);
  // Rộng hơn số đo nhiều lần, để máy CI chậm không làm ca đỏ nhầm.
  expect(Math.max(...times)).toBeLessThan(2_000);
});

// ---------- Phần 2 · xếp dàn ý nhanh ----------

const PLAN = names(1, 30).map((name) => ({ name }));

test("12 the last of thirty scenes goes third in five clicks without volumes", async ({
  page,
}) => {
  await open(page, { scenes: PLAN, volumes: 0 });
  await expect(shown(page)).toHaveCount(30);
  await page.evaluate(() => {
    globalThis.clicks = 0;
    globalThis.addEventListener(
      "click",
      (event) => {
        if (event.detail > 0) globalThis.clicks += 1;
      },
      true,
    );
  });
  await choose(page, scene(page, "Cảnh 30"), "Chuyển tới…");
  await dialog(page).getByRole("radio", { name: "Sau cảnh…" }).click();
  await page.getByRole("option", { name: "Cảnh 2", exact: true }).click();
  await button(dialog(page), "Chuyển").click();
  await expect(shown(page)).toHaveText([
    "Cảnh 1",
    "Cảnh 2",
    "Cảnh 30",
    ...names(3, 29),
  ]);
  expect(await page.evaluate(() => globalThis.clicks)).toBe(5);
  await expect
    .poll(async () => (await sent(page, "tlSceneMove")).length)
    .toBe(1);
});

test("12 «Sau cảnh…» by keyboard, and Esc closes only its list", async ({
  page,
}) => {
  await open(page, { scenes: PLAN.slice(0, 4), volumes: 0 });
  await choose(page, scene(page, "Cảnh 1"), "Chuyển tới…");
  const list = dialog(page).getByRole("combobox", { name: "Sau cảnh" });
  await dialog(page).getByRole("radio", { name: "Sau cảnh…" }).click();
  await expect(page.getByRole("option")).toHaveText(names(2, 4));
  await page.keyboard.press("Escape");
  await expect(page.getByRole("option")).toHaveCount(0);
  await expect(list).toBeFocused();
  // Chưa chọn cảnh thì chưa chuyển được.
  await expect(button(dialog(page), "Chuyển")).toBeDisabled();
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(list).toContainText("Cảnh 3");
  await button(dialog(page), "Chuyển").focus();
  await page.keyboard.press("Enter");
  await expect(shown(page)).toHaveText([
    "Cảnh 2",
    "Cảnh 3",
    "Cảnh 1",
    "Cảnh 4",
  ]);
});

test("13 ten scenes are added in a row from the end of a group", async ({
  page,
}) => {
  await open(page, { scenes: [{ name: "Mở đầu", volume: 2 }], volumes: 2 });
  const second = page.locator("[data-group]").filter({ hasText: "Mở đầu" });
  await button(second, "Thêm cảnh").click();
  const name = dialog(page).getByRole("textbox", { name: "Tên", exact: true });
  for (let no = 1; no <= 9; no += 1) {
    await expect(name).toBeFocused();
    await expect(name).toHaveValue("");
    await page.keyboard.type(`Việc ${no}`);
    await button(dialog(page), "Thêm và tiếp").click();
  }
  await expect(name).toHaveValue("");
  await page.keyboard.type("Việc 10");
  await button(dialog(page), "Thêm cảnh").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(second.locator("[data-scene] b")).toHaveText([
    "Mở đầu",
    ...Array.from({ length: 10 }, (_, index) => `Việc ${index + 1}`),
  ]);
});

async function select(page, first, last) {
  await scene(page, first).click({
    modifiers: ["Control"],
    position: { x: 200, y: 8 },
  });
  await scene(page, last).click({
    modifiers: ["Shift"],
    position: { x: 200, y: 8 },
  });
}

test("14 ten scenes move to a volume in one write and come back in one undo", async ({
  page,
}) => {
  await open(page, { scenes: PLAN });
  await select(page, "Cảnh 11", "Cảnh 20");
  await expect(bar(page)).toContainText("10 cảnh đang chọn");
  await button(bar(page), "Chuyển tới…").click();
  await expect(dialog(page)).toContainText("Chuyển 10 cảnh");
  await button(dialog(page), "Chuyển").click();
  const volume = page
    .locator('[data-group="volume"]')
    .last()
    .locator("[data-scene] b");
  await expect(volume).toHaveText(names(11, 20));
  await expect(toast(page)).toContainText("Đã chuyển 10 cảnh tới ");
  const [request, ...others] = await sent(page, "tlScenesMove");
  expect(others).toEqual([]);
  expect(request.moves.map(({ scene_id }) => scene_id)).toEqual(
    Array.from({ length: 10 }, (_, index) => `scene-${10 + index}`),
  );
  expect(await sent(page, "tlSceneMove")).toEqual([]);
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(order(page, LOOSE)).toHaveText(names(1, 30));
  expect(await sent(page, "tlScenesMove")).toHaveLength(2);
  await page.reload();
  await expect(order(page, LOOSE)).toHaveText(names(1, 30));
});

test("15 eight scenes join an arc in one write; other arcs stay", async ({
  page,
}) => {
  await open(page, {
    scenes: PLAN,
    arcs: [
      ["Bờ xa", ["Cảnh 2"]],
      ["Mùa lũ", ["Cảnh 3"]],
    ],
  });
  await select(page, "Cảnh 1", "Cảnh 8");
  await button(bar(page), "Thuộc Arc…").click();
  await pick(page, dialog(page), "Arc", "Mùa lũ");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toHaveCount(0);
  const [request] = await sent(page, "tlArcSave");
  expect(request).toMatchObject({ arc_id: "arc-Mùa lũ", remove: [] });
  expect(request.add).toHaveLength(8);
  const members = (name) =>
    column(page).locator("[data-arc]").filter({ hasText: name });
  await openArcs(page);
  await expect(members("Mùa lũ")).toContainText("8 cảnh");
  await expect(members("Bờ xa")).toContainText("1 cảnh");
  await button(toast(page), "Hoàn tác").click();
  await expect(members("Mùa lũ")).toContainText("1 cảnh");
  await expect(members("Bờ xa")).toContainText("1 cảnh");
  expect(await sent(page, "tlArcSave")).toHaveLength(2);
});

test("15 the chosen scenes can start a new arc", async ({ page }) => {
  await open(page, { scenes: PLAN });
  await select(page, "Cảnh 1", "Cảnh 3");
  await button(bar(page), "Thuộc Arc…").click();
  await dialog(page).getByRole("textbox", { name: "Tên Arc" }).fill("Mở đầu");
  await button(dialog(page), "Lưu").click();
  await expect(toast(page)).toContainText("Đã tạo Arc «Mở đầu».");
  await openArcs(page);
  await expect(column(page).locator("[data-arc]")).toContainText("3 cảnh");
});

test("16 scenes tied to the text cannot move but can join an arc", async ({
  page,
}) => {
  await open(page, {
    scenes: [
      { name: "Đã viết 1", written: true },
      { name: "Đã viết 2", written: true },
      { name: "Dự kiến" },
    ],
  });
  await page
    .locator("[data-scene]")
    .first()
    .click({
      modifiers: ["Control"],
      position: { x: 200, y: 8 },
    });
  await scene(page, "Dự kiến").click({
    modifiers: ["Shift"],
    position: { x: 200, y: 8 },
  });
  await expect(button(bar(page), "Chuyển tới…")).toBeDisabled();
  await expect(bar(page)).toContainText("2 cảnh đang gắn với bản văn");
  await expect(button(bar(page), "Thuộc Arc…")).toBeEnabled();
});

test("17 Shift, Ctrl and Space choose rows; Esc lets go, then closes the search", async ({
  page,
}) => {
  const chosen = page.locator("[data-selected] b");
  await open(page, {
    scenes: names(1, 8).map((name, index) => ({
      name,
      type: index % 2 ? "flashback" : "action",
    })),
  });
  await select(page, "Cảnh 2", "Cảnh 5");
  await expect(chosen).toHaveText(names(2, 5));
  expect(await page.evaluate(() => String(getSelection()))).toBe("");
  await scene(page, "Cảnh 3").click({
    modifiers: ["Control"],
    position: { x: 200, y: 8 },
  });
  await expect(chosen).toHaveText(["Cảnh 2", "Cảnh 4", "Cảnh 5"]);
  // Phím cách thêm bớt, không mở hộp Sửa cảnh.
  await opener(page, "Cảnh 7").focus();
  await page.keyboard.press("Space");
  await expect(chosen).toHaveText(["Cảnh 2", "Cảnh 4", "Cảnh 5", "Cảnh 7"]);
  await expect(dialog(page)).toHaveCount(0);

  await finder(page).fill("canh");
  await page.keyboard.press("Escape");
  await expect(chosen).toHaveCount(0);
  await expect(finder(page)).toHaveValue("canh");
  await page.keyboard.press("Escape");
  await expect(finder(page)).toHaveValue("");

  // Dải chỉ gồm cảnh đang hiện.
  await pick(page, main(page), "Loại cảnh", "Hồi tưởng");
  await select(page, "Cảnh 2", "Cảnh 6");
  await pick(page, main(page), "Loại cảnh", "Mọi loại");
  await expect(chosen).toHaveText(["Cảnh 2", "Cảnh 4", "Cảnh 6"]);
});

test("18 scenes of three places come back to all three", async ({ page }) => {
  const scenes = [1, 2, undefined].flatMap((volume) =>
    names(1, 5).map((name) => ({ name: `${name} ở ${volume ?? 0}`, volume })),
  );
  await open(page, { scenes, volumes: 2 });
  await expect(shown(page)).toHaveCount(15);
  const before = await shown(page).allTextContents();
  await select(page, "Cảnh 4 ở 1", "Cảnh 3 ở 0");
  await expect(bar(page)).toContainText("10 cảnh đang chọn");
  await button(bar(page), "Chuyển tới…").click();
  await pick(page, dialog(page), "Đặt ở", LOOSE);
  await dialog(page).getByRole("radio", { name: "Đầu" }).check();
  await button(dialog(page), "Chuyển").click();
  await expect(order(page, LOOSE)).toHaveCount(12);
  await expect(order(page, LOOSE).first()).toHaveText("Cảnh 4 ở 1");
  await button(toast(page), "Hoàn tác").click();
  await expect(shown(page)).toHaveText(before);
  expect(await sent(page, "tlScenesMove")).toHaveLength(2);
  await page.reload();
  await expect(shown(page)).toHaveText(before);
});

test("19 more than a hundred scenes cannot move at once", async ({ page }) => {
  await open(page, { scenes: names(1, 101).map((name) => ({ name })) });
  await select(page, "Cảnh 1", "Cảnh 101");
  await expect(button(bar(page), "Chuyển tới…")).toBeDisabled();
  await expect(bar(page)).toContainText("tối đa 100 cảnh");
  await scene(page, "Cảnh 101").click({
    modifiers: ["Control"],
    position: { x: 200, y: 8 },
  });
  await expect(button(bar(page), "Chuyển tới…")).toBeEnabled();
});

test("14 a batch whose answer is lost is read again, not sent twice", async ({
  page,
}) => {
  await open(page, {
    scenes: PLAN.slice(0, 5),
    faults: [
      {
        command: "tlScenesMove",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
    ],
  });
  await select(page, "Cảnh 2", "Cảnh 3");
  await button(bar(page), "Chuyển tới…").click();
  await pick(page, dialog(page), "Đặt ở", LOOSE);
  await button(dialog(page), "Chuyển").click();
  const after = ["Cảnh 1", "Cảnh 4", "Cảnh 5", "Cảnh 2", "Cảnh 3"];
  await expect(toast(page)).toContainText("Đã dời 2 cảnh.");
  await expect(order(page, LOOSE)).toHaveText(after);
  expect(await sent(page, "tlScenesMove")).toHaveLength(1);
  await button(toast(page), "Hoàn tác").click();
  await expect(order(page, LOOSE)).toHaveText(names(1, 5));
});

test("search opens this timeline with the same words", async ({ page }) => {
  await open(page, {
    scenes: MANY,
    volumes: 3,
    route: `${TIMELINE}&q=buc+thu`,
  });
  await expect(finder(page)).toHaveValue("buc thu");
  await expect(finder(page)).toBeFocused();
  await expect(scene(page, "Hạnh mở bức thư")).toBeInViewport();
});

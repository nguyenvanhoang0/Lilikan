// Ý để dành cho một cảnh hiện ngay ở cột Timeline và màn Timeline (phiếu P-K39). Số trong tên ca là hàng của Bảng ca.
import { expect, test } from "@playwright/test";
import { THEMES } from "./support/border-contrast.js";
import { composite, contrast } from "./support/contrast.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const CONTEXT = "00000000-0000-0000-0000-000000000011";
const STUDIO = `#/studio/${CONTEXT}/doc-12`;
const TIMELINE = `#/p/timeline?story=${STORY}`;
const MEET = "Lời hẹn ở bến";
const FERRY = "Gặp ông lái đò";
const SCENE_FILTER = `Để dành cho cảnh «${MEET}»`;

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const column = (page) => page.locator("[data-tool-body]");
const tool = (page, id) => page.locator(`[data-tool-button="${id}"]`);
const inColumn = (page, name) =>
  column(page)
    .locator("li")
    .filter({ has: page.locator("[data-scene] b", { hasText: name }) });
const row = (page, name) =>
  page.locator("li[data-scene]").filter({ hasText: name });
const line = (scope) => scope.locator("[data-scene-ideas]");
const cards = (page) => column(page).locator("[data-idea]");
const filter = (page) => column(page).locator("[data-scope] button");
const rows = (page) => page.locator("[data-idea-id]");
const calls = (page, name) =>
  page.evaluate(
    (command) =>
      globalThis.lilikanSample.calls
        .filter((call) => call.command === command)
        .map(({ req }) => req),
    name,
  );

// Kho mẫu dựng trước khi app nạp: Chương 12 có bản văn và cảnh «Gặp ông lái đò», còn lại là cảnh dự kiến. `ideas` là
// [tên ý, tên cảnh, trạng thái]; «detached» là đã gỡ, «archived» là ý đã cất.
async function open(
  page,
  hash,
  { ideas = [], plans = [MEET, "Đêm trước"], query = "", summary } = {},
) {
  await page.addInitScript(() => {
    globalThis.lilikanSample = { calls: [], held: [], faults: [] };
  });
  await page.route("**/blank", (route) =>
    route.fulfill({ contentType: "text/html", body: "" }),
  );
  await page.goto("/blank");
  await page.evaluate(
    async ({ ideas, plans, summary, story, context_id, ferry }) => {
      const { sampleCommands } =
        await import("/src/lib/bridge/sample-commands.ts");
      const open = () =>
        sampleCommands(sessionStorage, {
          empty: false,
          failLibraryWith: null,
          chapters: 14,
        });
      await open().tlSceneCreate({
        op_id: "seed",
        context_id,
        timeline_name: "",
        fields: { title: "seed" },
        position: { volume_id: null, before_scene_id: null },
      });
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const book = state.timelineBook;
      const [{ timeline_id }] = book.scenes.slice(-1);
      const chapter = state.chapters.find(
        (item) => item.story_id === story && item.chapter_no === 12,
      );
      const base = {
        context_id,
        timeline_id,
        volume_id: chapter.volume_id,
        type_code: null,
        archived: false,
      };
      chapter.doc_id = "doc-12";
      state.docs["doc-12"] = {
        ...Object.values(state.docs)[0],
        context_id,
        title: chapter.title,
        draft: undefined,
        revision_id: "rev-12",
        version_id: "version-12",
        content: {
          type: "doc",
          content: [1, 2, 3].map((no) => ({
            type: "paragraph",
            attrs: { id: `p${no}` },
            content: [{ type: "text", text: `Đoạn ${no} của Chương.` }],
          })),
        },
      };
      const at = { paragraph_id: "p1", offset: 0 };
      book.scenes = [
        {
          ...base,
          scene_id: "written",
          title: ferry,
          summary: null,
          parts: [
            {
              part_id: "part",
              doc_id: "doc-12",
              start: at,
              end: { ...at, offset: 3 },
            },
          ],
        },
        ...plans.map((title, index) => ({
          ...base,
          scene_id: `plan-${index}`,
          title,
          summary: index === 0 ? summary : null,
        })),
      ];
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
      const commands = open();
      for (const [index, [title, scene, code]] of ideas.entries()) {
        const idea_id = `idea-${index}`;
        await commands.ideaCreate({
          op_id: idea_id,
          scope_id: story,
          title,
          body: title,
        });
        const { scene_id } = book.scenes.find((item) => item.title === scene);
        const use_id = `use-${index}`;
        await commands.ideaUseAttach({
          op_id: use_id,
          idea_id,
          target_id: scene_id,
        });
        if (code === "detached")
          await commands.ideaUseDetach({ op_id: "detach", use_id });
        else if (code === "archived")
          await commands.ideaArchive({ op_id: "archive", idea_id });
        else
          await commands.ideaUseSet({ op_id: "set", use_id, use_code: code });
      }
    },
    {
      ideas,
      plans,
      summary: summary ?? "Hạnh đứng đợi ở bến từ chiều.",
      story: STORY,
      context_id: CONTEXT,
      ferry: FERRY,
    },
  );
  await page.goto(`/?chapters=14${query}${hash}`);
}

async function openColumn(page, options) {
  await open(page, STUDIO, options);
  await expect(page.locator(".ProseMirror").first()).toContainText("Đoạn 1");
  await tool(page, "scene-panel").click();
  await expect(inColumn(page, MEET)).toBeVisible();
}

const TWO = [
  ["Lá thư", MEET, "reference"],
  ["Mái chèo", MEET, "planned"],
];

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
});

for (const by of ["mouse", "keyboard"])
  test(`1 a planned scene says how many ideas wait for it and opens exactly those, by ${by}`, async ({
    page,
  }) => {
    await openColumn(page, {
      ideas: [...TWO, ["Ý khác", "Đêm trước", "reference"]],
    });
    const own = line(inColumn(page, MEET));
    await expect(own).toHaveText("2 ý để dành");
    await expect(own).toHaveAccessibleName(`2 ý để dành cho cảnh «${MEET}»`);
    // Dưới tóm tắt, trong thẻ của cảnh.
    const summary = await inColumn(page, MEET)
      .locator("[data-scene-summary]")
      .boundingBox();
    const box = await own.boundingBox();
    expect(box.y).toBeGreaterThanOrEqual(summary.y + summary.height - 0.5);
    if (by === "mouse") await own.click();
    else {
      await inColumn(page, MEET).locator("[data-scene-summary]").focus();
      await page.keyboard.press("Tab");
      await expect(own).toBeFocused();
      await page.keyboard.press("Enter");
    }
    await expect(cards(page)).toHaveCount(2);
    await expect(cards(page).filter({ hasText: "Lá thư" })).toBeVisible();
    await expect(cards(page).filter({ hasText: "Mái chèo" })).toBeVisible();
    await expect(filter(page)).toContainText(SCENE_FILTER);
    await expect(filter(page)).toBeFocused();
    await expect(tool(page, "idea-panel")).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });

test("1 from the large window, the window closes before the ideas open", async ({
  page,
}) => {
  await openColumn(page, { ideas: TWO });
  await button(page, "Lệnh của bảng Timeline").click();
  await page.getByRole("menuitem").first().click();
  const window = page.getByRole("dialog");
  await line(window).first().click();
  await expect(window).toBeHidden();
  await expect(cards(page)).toHaveCount(2);
  await expect(filter(page)).toBeFocused();
});

test("1 with the Ideas column hidden from the rail, the Ideas page opens instead", async ({
  page,
}) => {
  await openColumn(page, { ideas: TWO });
  await button(page, "Sắp xếp và ẩn").click();
  await page
    .getByRole("checkbox", { name: "Hiện Ý tưởng ở cột công cụ", exact: true })
    .click();
  await page.keyboard.press("Escape");
  await expect(tool(page, "idea-panel")).toHaveCount(0);
  await line(inColumn(page, MEET)).click();
  await expect(page).toHaveURL(/#\/p\/ideas/);
  await expect(rows(page)).toHaveCount(2);
});

test("2 a written scene has the line too; its card still marks, and the chapter filter is unchanged", async ({
  page,
}) => {
  await openColumn(page, { ideas: [["Lá thư", FERRY, "reference"]] });
  const ferry = inColumn(page, FERRY);
  const card = ferry.locator("[data-scene]");
  await expect(line(ferry)).toHaveText("1 ý để dành");
  const outer = await card.boundingBox();
  const inner = await line(ferry).boundingBox();
  const place = await card.locator("small").last().boundingBox();
  expect(inner.x).toBeGreaterThanOrEqual(outer.x);
  expect(inner.y).toBeGreaterThanOrEqual(place.y + place.height - 0.5);
  expect(inner.y + inner.height).toBeLessThanOrEqual(outer.y + outer.height);
  await card.click({ position: { x: 20, y: 12 } });
  await expect(card).toHaveAttribute("aria-pressed", "true");
  // Mở cột bằng nút trên ray thì vẫn lọc theo bản thảo đang viết.
  await tool(page, "idea-panel").click();
  await expect(filter(page)).toContainText("Gắn với bản thảo này");
  await expect(cards(page)).toContainText(`ở cảnh «${FERRY}»`);
});

test("2 moving to another chapter drops the scene filter", async ({ page }) => {
  await openColumn(page, { ideas: TWO });
  await line(inColumn(page, MEET)).click();
  await expect(filter(page)).toContainText(SCENE_FILTER);
  await filter(page).click();
  await page.getByRole("option", { name: /^Trong Truyện này/ }).click();
  await expect(filter(page)).toContainText("Trong Truyện này");
  await filter(page).click();
  await page.getByRole("option", { name: SCENE_FILTER }).click();
  await expect(cards(page)).toHaveCount(2);
  await page.keyboard.press("Control+n");
  await expect(filter(page)).toContainText("Gắn với bản thảo này");
  await filter(page).click();
  await expect(page.getByRole("option", { name: SCENE_FILTER })).toHaveCount(0);
});

test("2b 3 4 used, detached and archived ideas do not count; no idea, no line", async ({
  page,
}) => {
  await openColumn(page, {
    plans: [MEET, "Đêm trước", "Chờ nước", "Sang sông", "Trống"],
    ideas: [
      ["Lá thư", MEET, "used"],
      ["Mái chèo", MEET, "planned"],
      ["Đèn", "Đêm trước", "used"],
      ["Áo", "Đêm trước", "used"],
      ["Mưa", "Chờ nước", "detached"],
      ["Gió", "Sang sông", "archived"],
    ],
  });
  await expect(line(inColumn(page, MEET))).toHaveText("1 ý để dành");
  await expect(line(column(page))).toHaveCount(1);
  await line(inColumn(page, MEET)).click();
  await expect(cards(page)).toHaveCount(1);
  await expect(cards(page)).toContainText("Mái chèo");
});

test("5 on the Timeline the line opens the Ideas page for that scene, and Back returns to it", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 500 });
  const plans = Array.from({ length: 30 }, (_, no) => `Cảnh ${no + 1}`);
  await open(page, TIMELINE, {
    plans: [...plans, MEET],
    ideas: [...TWO, ["Ý khác", "Cảnh 1", "reference"]],
  });
  const meet = row(page, MEET);
  await expect(line(meet)).toHaveText("2 ý để dành");
  await meet.scrollIntoViewIfNeeded();
  const top = (await meet.boundingBox()).y;
  await line(meet).click();
  await expect(page).toHaveURL(/#\/p\/ideas/);
  await expect(page.locator("[data-scene-filter]")).toContainText(
    `Ý để dành cho cảnh «${MEET}»`,
  );
  await expect(rows(page)).toHaveCount(2);
  await page.goBack();
  await expect(meet).toBeVisible();
  await expect(meet.locator("[data-open]")).toBeFocused();
  expect(Math.abs((await meet.boundingBox()).y - top)).toBeLessThanOrEqual(1);

  // Bỏ lọc theo cảnh thì còn bộ lọc Truyện; focus không rơi mất cùng nút.
  await line(meet).click();
  await button(page, "Bỏ lọc theo cảnh").click();
  await expect(rows(page)).toHaveCount(3);
  await expect(page.locator("[data-scene-filter]")).toHaveCount(0);
  await expect(page.locator("[data-search] input")).toBeFocused();
});

test("5 a read-only vault still opens the ideas and returns to the scene", async ({
  page,
}) => {
  await open(page, TIMELINE, { ideas: TWO, query: "&vault=read-only" });
  await line(row(page, MEET)).click();
  await expect(rows(page)).toHaveCount(2);
  await page.goBack();
  await expect(row(page, MEET)).toBeFocused();
});

test("6 the number follows an idea detached elsewhere while the scenes are shown", async ({
  page,
}) => {
  await open(page, `#/p/ideas?id=idea-0`, { ideas: TWO });
  await button(page, `Lệnh cho nơi dùng ${MEET}`).click();
  await page.getByRole("menuitem", { name: "Gỡ nơi dùng này" }).click();
  await expect(page.locator("[data-toast]")).toBeVisible();
  await page.evaluate((hash) => {
    globalThis.location.hash = hash;
  }, TIMELINE);
  await expect(line(row(page, MEET))).toHaveText("1 ý để dành");
  await button(page.locator("[data-toast]"), "Hoàn tác").click();
  await expect(line(row(page, MEET))).toHaveText("2 ý để dành");
});

test("7 with Ideas off there is no line and no error", async ({ page }) => {
  await openColumn(page, { ideas: TWO, query: "&ideas=off" });
  await expect.poll(() => calls(page, "ideaSceneCounts")).not.toHaveLength(0);
  await expect(line(page)).toHaveCount(0);
  await expect(column(page).getByRole("alert")).toHaveCount(0);
  await expect(page.locator("[data-toast]")).toHaveCount(0);
});

test("8 one question for the whole page of scenes", async ({ page }) => {
  const plans = Array.from({ length: 300 }, (_, no) => `Cảnh ${no + 1}`);
  await open(page, TIMELINE, {
    plans,
    ideas: plans.slice(0, 20).map((name) => [`Ý ${name}`, name, "reference"]),
  });
  await expect(line(page)).toHaveCount(20);
  expect(await calls(page, "ideaSceneCounts")).toEqual([
    { context_id: CONTEXT },
  ]);
});

for (const width of [1100, 1440])
  test(`the line stays inside its row at ${width} px and is readable in every theme`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await open(page, TIMELINE, {
      ideas: [...TWO, ["Đèn", FERRY, "planned"]],
      summary: "Tóm tắt rất dài của cảnh. ".repeat(12),
    });
    for (const name of [MEET, FERRY]) {
      const outer = await row(page, name).boundingBox();
      const inner = await line(row(page, name)).boundingBox();
      expect(inner.x).toBeGreaterThanOrEqual(outer.x);
      expect(inner.x + inner.width).toBeLessThanOrEqual(outer.x + outer.width);
      expect(inner.y + inner.height).toBeLessThanOrEqual(
        outer.y + outer.height,
      );
    }
    for (const { theme, colorScheme } of THEMES) {
      await page.emulateMedia({ colorScheme, forcedColors: "none" });
      await page.locator("html").evaluate((root, value) => {
        root.dataset.chuDe = value;
      }, theme);
      const { text, paper } = await line(row(page, MEET)).evaluate((found) => ({
        text: getComputedStyle(found).color,
        paper: getComputedStyle(found.closest("li")).backgroundColor,
      }));
      expect(
        contrast(text, composite(paper, [255, 255, 255])),
        `${theme}/${colorScheme}`,
      ).toBeGreaterThanOrEqual(4.5);
    }
  });

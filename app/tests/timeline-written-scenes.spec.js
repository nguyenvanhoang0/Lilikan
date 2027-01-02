import { expect, test } from "@playwright/test";

// Cảnh đã có bản văn nằm dưới Chương của nó, bấm thì mở đúng chỗ (phiếu P-F26).

const STORY = "00000000-0000-0000-0000-000000000010";
const TIMELINE = `#/p/timeline?story=${STORY}`;
const VOLUME = "Quyển 2";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const main = (page) => page.locator("[data-timeline-main]");
const chapter = (page, no) =>
  page.locator("[data-chapter]").filter({ hasText: `Chương ${no} · ` });
const scene = (page, name) =>
  page.locator("[data-scene]").filter({ hasText: name });
const opener = (row) => row.locator("[data-open]");
const group = (page, title) =>
  page.locator("[data-group]").filter({ has: page.getByText(title) });
const rows = (scope) => scope.locator("li b");
const dialog = (page) => page.getByRole("dialog");
const marks = (page) => page.locator("[data-scene-passage]");
const text = (page) => page.locator(".ProseMirror");
const back = (page) => page.getByRole("link", { name: "Về Timeline" });
const paneTop = (page) =>
  page.locator("[data-scroll-pane]").evaluate((pane) => pane.scrollTop);
const calls = (page, name) =>
  page.evaluate(
    (command) =>
      globalThis.lilikanSample.calls
        .filter((call) => call.command === command)
        .map(({ req }) => req),
    name,
  );

// Dựng kho mẫu trước khi app nạp: `written` là [số Chương, tên, đoạn], theo thứ tự tạo. Mỗi Chương có `lines` đoạn.
async function open(
  page,
  { chapters = 14, written, plans = [], lines = 3, query = "", faults = [] },
) {
  await page.addInitScript((items) => {
    globalThis.lilikanSample = { calls: [], held: [], faults: items };
  }, faults);
  // Trang trống cùng nguồn: app chưa chạy nên không ghi đè kho vừa dựng.
  await page.route("**/blank", (route) =>
    route.fulfill({ contentType: "text/html", body: "" }),
  );
  await page.goto("/blank");
  await page.evaluate(
    async ({ chapters, written, plans, lines, story }) => {
      const { sampleCommands } =
        await import("/src/lib/bridge/sample-commands.ts");
      const commands = sampleCommands(sessionStorage, {
        empty: false,
        failLibraryWith: null,
        chapters,
      });
      // Một lượt ghi để kho mẫu xuống bộ nhớ phiên, rồi sửa thẳng ở đó.
      const context_id = "00000000-0000-0000-0000-000000000011";
      await commands.tlSceneCreate({
        op_id: "seed",
        context_id,
        timeline_name: "",
        fields: { title: "seed" },
        position: { volume_id: null, before_scene_id: null },
      });
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const book = state.timelineBook;
      const [{ timeline_id }] = book.scenes.slice(-1);
      const own = state.chapters.filter((item) => item.story_id === story);
      const { volume_id } = own.at(-1);
      const base = { context_id, timeline_id, summary: null, archived: false };
      book.scenes = plans.map((title, index) => ({
        ...base,
        scene_id: `plan-${index}`,
        volume_id,
        title,
        type_code: null,
      }));
      book.arcs = [
        { arc_id: "arc", context_id, title: "Bờ xa", color: null },
      ].map((arc) => ({ ...arc, archived: false }));
      book.members = [{ arc_id: "arc", target_id: "written-0", op_id: "m" }];
      const sample = Object.values(state.docs)[0];
      for (const item of own) {
        if (item.chapter_no === null) continue;
        const doc_id = `doc-${item.chapter_no}`;
        item.doc_id = doc_id;
        state.docs[doc_id] = {
          ...sample,
          context_id,
          title: item.title,
          draft: undefined,
          revision_id: `rev-${item.chapter_no}`,
          version_id: `version-${item.chapter_no}`,
          content: {
            type: "doc",
            content: Array.from({ length: lines }, (_, index) => ({
              type: "paragraph",
              attrs: { id: `p${index + 1}` },
              content: [
                {
                  type: "text",
                  text: `Chương ${item.chapter_no}, đoạn ${index + 1}. `,
                },
              ],
            })),
          },
        };
      }
      written.forEach(([no, title, paragraph], index) => {
        const at = { paragraph_id: `p${paragraph}`, offset: 0 };
        book.scenes.push({
          ...base,
          scene_id: `written-${index}`,
          volume_id,
          title,
          summary: `Tóm tắt ${title}`,
          type_code: "dialogue",
          parts: [
            {
              part_id: `part-${index}`,
              doc_id: `doc-${no}`,
              start: at,
              end: { ...at, offset: 3 },
            },
          ],
        });
      });
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { chapters, written, plans, lines, story: STORY },
  );
  await page.goto(`/?chapters=${chapters}${query}${TIMELINE}`);
  await expect(chapter(page, 1).first()).toBeVisible();
}

const TWO_CHAPTERS = {
  written: [
    [12, "Nước dâng", 3],
    [12, "Gặp ông lái đò", 1],
    [13, "Lời hẹn", 2],
  ],
  plans: ["Đêm trước khi đi", "Chờ nước xuống"],
};

// Ca 1: 40 cảnh ở 25 Chương, tạo ngược thứ tự đoạn.
test("forty written scenes sit under their chapters in paragraph order", async ({
  page,
}) => {
  const written = Array.from({ length: 25 }, (_, index) => index + 1).flatMap(
    (no) => [
      ...(no <= 15 ? [[no, `Sau ${no}`, 3]] : []),
      [no, `Trước ${no}`, 1],
    ],
  );
  expect(written).toHaveLength(40);
  await open(page, { chapters: 25, written });
  await expect(page.locator("[data-scene]")).toHaveCount(40);
  await expect(main(page)).not.toContainText("Dự kiến");
  const shown = await rows(main(page)).allTextContents();
  const scenes = shown.filter((label) => !/^Chương|^Bên kia/.test(label));
  expect(scenes).toEqual(
    Array.from({ length: 25 }, (_, index) => index + 1).flatMap((no) => [
      `${no}.1 · Trước ${no}`,
      ...(no <= 15 ? [`${no}.2 · Sau ${no}`] : []),
    ]),
  );
});

// Ca 2.
test("plans stay at the end of the volume, written scenes under chapters", async ({
  page,
}) => {
  await open(page, TWO_CHAPTERS);
  await expect(rows(group(page, VOLUME))).toHaveText([
    ...Array.from({ length: 12 }, (_, index) =>
      RegExp(`^Chương ${index + 1} · `),
    ),
    "12.1 · Gặp ông lái đò",
    "12.2 · Nước dâng",
    /^Chương 13 · /,
    "13.1 · Lời hẹn",
    /^Chương 14 · /,
    ...TWO_CHAPTERS.plans,
  ]);
  await expect(page.getByText("Dự kiến", { exact: true })).toHaveCount(2);
});

// Ca 3.
test("a scene whose paragraph is gone closes its chapter and asks to reattach", async ({
  page,
}) => {
  await open(page, {
    written: [
      [12, "Mất chỗ", 9],
      [12, "Còn chỗ", 2],
    ],
  });
  await expect(rows(main(page)).filter({ hasText: /^12\./ })).toHaveText([
    "12.1 · Còn chỗ",
    "12.2 · Mất chỗ",
  ]);
  await expect(scene(page, "Mất chỗ")).toContainText("Cần gắn lại");
  await expect(scene(page, "Còn chỗ")).not.toContainText("Cần gắn lại");
  await opener(scene(page, "Mất chỗ")).click();
  await expect(text(page)).toContainText("Chương 12, đoạn 1.");
  await expect(page.locator("[data-toast]")).toContainText(
    "Cảnh này chưa gắn với đoạn nào.",
  );
  await expect(marks(page)).toHaveCount(0);
});

// Quyết định TL 30/12 ở #1424: số cảnh của ngoại truyện không trùng với Chương chính.
test("side stories and unnumbered chapters name themselves in scene numbers", async ({
  page,
}) => {
  await open(page, {
    chapters: 3,
    written: [
      [1, "Ở Chương chính", 1],
      [2, "Ở ngoại truyện", 1],
      [3, "Ở lời bạt", 1],
    ],
    faults: [
      {
        command: "tlNarrativeList",
        callNumber: 1,
        patch: {
          chapters: [
            ["main", 1, "Cầu Bến Gió", "1.1", "Ở Chương chính"],
            ["side", 1, "Đêm hội đèn", "1.1", "Ở ngoại truyện"],
            ["none", null, "Lời bạt", "1", "Ở lời bạt"],
          ].map(([kind_id, number, title, no, name], index) => ({
            chapter_id: `c${index}`,
            kind_id,
            number,
            title,
            volume_id: null,
            scenes: [
              {
                scene_id: `s${index}`,
                number: no,
                title: name,
                summary: null,
                type_code: null,
                arc_ids: [],
                needs_reattach: false,
              },
            ],
          })),
        },
      },
    ],
  });
  await expect(page.locator("[data-scene] b")).toHaveText([
    "1.1 · Ở Chương chính",
    "Ngoại truyện 1.1 · Ở ngoại truyện",
    "Lời bạt · 1 · Ở lời bạt",
  ]);
});

// Ca 5, 6.
test("a chapter opens, a scene opens at its paragraph, and going back restores the view", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await open(page, {
    chapters: 60,
    lines: 80,
    written: [
      [40, "Gặp ông lái đò", 70],
      [41, "Lời hẹn", 2],
    ],
  });
  await button(page, "Thêm lệnh của Timeline").click();
  await page.getByRole("menuitem", { name: "Arc…" }).click();
  await page.locator("[data-arc]").getByRole("button").first().click();
  await expect(scene(page, "Gặp ông lái đò")).toContainText("Thuộc Arc Bờ xa");
  await scene(page, "Gặp ông lái đò").scrollIntoViewIfNeeded();
  const top = await paneTop(page);
  expect(top).toBeGreaterThan(300);

  await opener(scene(page, "Gặp ông lái đò")).click();
  await expect(page).toHaveURL(/#\/studio\/[^/]+\/doc-40$/);
  await expect(marks(page)).toHaveText("Chương 40, đoạn 70.");
  await expect(marks(page)).toBeInViewport();
  expect(await calls(page, "tlChapterScenesGet")).not.toHaveLength(0);

  const returned = async () => {
    await expect(scene(page, "Gặp ông lái đò")).toContainText(
      "Thuộc Arc Bờ xa",
    );
    await expect.poll(() => paneTop(page)).toBeCloseTo(top, -1);
  };
  await back(page).click();
  await returned();
  await expect(opener(scene(page, "Gặp ông lái đò"))).toBeFocused();

  // Phím Lùi của trình duyệt cũng về đúng chỗ.
  await opener(chapter(page, 41)).click();
  await expect(text(page)).toContainText("Chương 41, đoạn 1.");
  await expect(marks(page)).toHaveCount(0);
  await page.goBack();
  await returned();
});

test("the timeline still leads back to the story after a visit to a chapter", async ({
  page,
}) => {
  await open(page, TWO_CHAPTERS);
  await page.evaluate((story) => {
    globalThis.location.hash = `#/story/${story}`;
  }, STORY);
  await page.getByRole("link", { name: "Timeline", exact: true }).click();
  await opener(chapter(page, 12)).click();
  await back(page).click();
  await button(page, "Quay lại").click();
  await expect(page).toHaveURL(new RegExp(`#/story/${STORY}$`));
});

test("a press in the text clears the mark while the scene column is closed", async ({
  page,
}) => {
  await open(page, TWO_CHAPTERS);
  await opener(scene(page, "Gặp ông lái đò")).click();
  await expect(marks(page)).toHaveCount(1);
  await text(page).locator("p").nth(1).click();
  await expect(marks(page)).toHaveCount(0);
});

const go = (page, hash) =>
  page.evaluate((to) => {
    globalThis.location.hash = to;
  }, hash);
const doc = (no) => `#/studio/00000000-0000-0000-0000-000000000011/doc-${no}`;

// Nghiệm thu P-F71 hàng 5: Chương của cảnh đã có trên đường quay lại, lối về vẫn là Timeline vừa đứng.
test("a scene of the chapter being written leads back to the timeline at its place", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await open(page, {
    chapters: 60,
    lines: 80,
    written: [[40, "Gặp ông lái đò", 70]],
  });
  await go(page, `#/story/${STORY}`);
  await expect(main(page)).toHaveCount(0);
  await go(page, doc(40));
  await expect(text(page)).toContainText("Chương 40, đoạn 1.");
  await expect(page.getByRole("link", { name: "Về Truyện" })).toBeVisible();
  await go(page, TIMELINE);
  await opener(chapter(page, 40)).scrollIntoViewIfNeeded();
  await scene(page, "Gặp ông lái đò").scrollIntoViewIfNeeded();
  const top = await paneTop(page);
  expect(top).toBeGreaterThan(300);

  await opener(scene(page, "Gặp ông lái đò")).click();
  await expect(marks(page)).toHaveText("Chương 40, đoạn 70.");
  await back(page).click();
  await expect(main(page)).toBeVisible();
  await expect.poll(() => paneTop(page)).toBeCloseTo(top, -1);
  await button(page, "Quay lại").click();
  await expect(page).toHaveURL(new RegExp(`#/story/${STORY}$`));
});

// Nghiệm thu P-F71 hàng 6.
test("leaving the chapter clears the mark of the opened scene", async ({
  page,
}) => {
  await open(page, TWO_CHAPTERS);
  await opener(scene(page, "Gặp ông lái đò")).click();
  await expect(marks(page)).toHaveCount(1);
  await go(page, doc(13));
  await expect(text(page)).toContainText("Chương 13, đoạn 1.");
  await go(page, doc(12));
  await expect(text(page)).toContainText("Chương 12, đoạn 1.");
  await expect(marks(page)).toHaveCount(0);
});

// Ca 5: cảnh dự kiến; ca 8c: sửa tên cảnh đã viết.
test("a plan opens its dialog, and renaming a written scene keeps the rest", async ({
  page,
}) => {
  await open(page, TWO_CHAPTERS);
  await opener(scene(page, "Chờ nước xuống")).click();
  await expect(dialog(page)).toContainText("Sửa cảnh");
  await button(dialog(page), "Hủy").click();

  await button(page, "Lệnh cho cảnh Nước dâng").click();
  await page.getByRole("menuitem", { name: "Sửa cảnh…" }).click();
  await dialog(page)
    .getByRole("textbox", { name: "Tên", exact: true })
    .fill("Nước rút");
  await button(dialog(page), "Lưu cảnh").click();
  await expect(scene(page, "Nước rút").locator("b")).toHaveText(
    "12.2 · Nước rút",
  );
  expect(await calls(page, "tlSceneUpdate")).toMatchObject([
    {
      title: "Nước rút",
      summary: "Tóm tắt Nước dâng",
      type_code: "dialogue",
    },
  ]);
  await button(page, "Thêm lệnh của Timeline").click();
  await page.getByRole("menuitem", { name: "Arc…" }).click();
  await page.locator("[data-arc]").getByRole("button").first().click();
  await expect(scene(page, "Nước rút")).toContainText("Thuộc Arc Bờ xa");
});

// Ca 4: cảnh dự kiến có bản văn thì lên Chương, giữ tên, tóm tắt, Arc.
test("a plan that gets text moves up to its chapter", async ({ page }) => {
  await open(page, { ...TWO_CHAPTERS, written: [] });
  await expect(scene(page, "Chờ nước xuống")).toContainText("Dự kiến");
  await page.evaluate(() => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const plan = state.timelineBook.scenes[1];
    const at = { paragraph_id: "p2", offset: 0 };
    plan.summary = "Bến vắng";
    plan.parts = [
      { part_id: "new", doc_id: "doc-5", start: at, end: { ...at, offset: 3 } },
    ];
    state.timelineBook.members[0].target_id = plan.scene_id;
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  });
  await page.reload();
  const moved = scene(page, "Chờ nước xuống");
  await expect(moved.locator("b")).toHaveText("5.1 · Chờ nước xuống");
  await expect(moved).toContainText("Bến vắng");
  await expect(moved).not.toContainText("Dự kiến");
  await button(page, "Thêm lệnh của Timeline").click();
  await page.getByRole("menuitem", { name: "Arc…" }).click();
  await expect(page.locator("[data-arc]")).toContainText("1 cảnh");
});

// Ca 7.
test("written scenes alone are not an empty timeline", async ({ page }) => {
  await open(page, { written: [[12, "Một mình", 1]] });
  await expect(scene(page, "Một mình")).toHaveCount(1);
  await expect(main(page)).not.toContainText("Timeline này chưa có cảnh.");
  await expect(chapter(page, 11)).toHaveCount(1);
});

// Ca 8b, 9.
for (const [name, setup] of [
  [
    "off",
    {
      query: "&timeline=off",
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
  ],
  ["read only", { query: "&vault=read-only" }],
]) {
  test(`${name}: every scene stays, writing is dimmed, the keyboard still opens`, async ({
    page,
  }) => {
    await open(page, { ...TWO_CHAPTERS, ...setup });
    await expect(page.locator("[data-scene]")).toHaveCount(5);
    await expect(button(page, "Lệnh cho cảnh Nước dâng")).toBeDisabled();
    // Hộp Sửa là lệnh ghi nên cảnh dự kiến chỉ còn để đọc.
    await expect(opener(scene(page, "Chờ nước xuống"))).toHaveCount(0);
    await opener(chapter(page, 12)).focus();
    await page.keyboard.press("Tab");
    await expect(opener(scene(page, "Gặp ông lái đò"))).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(text(page)).toContainText("Chương 12, đoạn 1.");
    await expect(marks(page)).toHaveText("Chương 12, đoạn 1.");
  });
}

// HD-173.
test("a chapter reached from the map is tinted until the next press or scroll", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await open(page, { ...TWO_CHAPTERS, chapters: 60 });
  await page.getByRole("button", { name: /^Bản đồ Chương/ }).click();
  const cell = (no) =>
    page
      .locator("[data-chapter-map]")
      .getByRole("button", { name: RegExp(`^Chương ${no} `) });
  const background = (no) =>
    chapter(page, no).evaluate((row) => getComputedStyle(row).backgroundColor);
  const plain = await background(12);
  await cell(40).click();
  await expect(chapter(page, 40)).toBeInViewport();
  await expect.poll(() => background(40)).not.toBe(plain);
  await page.mouse.wheel(0, -80);
  await expect.poll(() => background(40)).toBe(plain);

  await page.locator("[data-scroll-pane]").evaluate((pane) => {
    pane.scrollTop = 0;
  });
  await cell(39).click();
  await expect.poll(() => background(39)).not.toBe(plain);
  await main(page)
    .getByRole("heading", { level: 1 })
    .dispatchEvent("pointerdown");
  await expect.poll(() => background(39)).toBe(plain);
});

test("a failed look-up says so, rereads and stays", async ({ page }) => {
  await open(page, TWO_CHAPTERS);
  await page.evaluate(() => {
    globalThis.lilikanSample.faults.push({
      command: "tlChapterScenesGet",
      callNumber: 1,
      code: "notfound.archived",
    });
  });
  const reads = (await calls(page, "tlNarrativeList")).length;
  await opener(scene(page, "Lời hẹn")).click();
  await expect(page.locator("[data-toast]")).toBeVisible();
  await expect
    .poll(async () => (await calls(page, "tlNarrativeList")).length)
    .toBeGreaterThan(reads);
  await expect(page).toHaveURL(/#\/p\/timeline/);
});

// Ca 8d.
test("an idea can be attached to a written scene, listed before the plans", async ({
  page,
}) => {
  await open(page, TWO_CHAPTERS);
  await page.evaluate(() => {
    globalThis.location.hash = "#/p/ideas";
  });
  await button(page, "Ghi ý").first().click();
  await dialog(page).getByRole("combobox", { name: "Nơi chứa" }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).first().click();
  await dialog(page).getByLabel("Nội dung").fill("Lá thư trong mái chèo");
  await button(dialog(page), "Ghi ý").click();
  await button(page.locator("[data-idea-detail]"), "Gắn nơi dùng…").click();
  const box = page.getByRole("dialog", { name: "Gắn nơi dùng" });
  const names = await box.getByRole("option").allTextContents();
  const at = (name) => names.findIndex((label) => label.includes(name));
  expect(at("12.1 · Gặp ông lái đò")).toBeGreaterThan(at("Chương 14"));
  expect(at("13.1 · Lời hẹn")).toBeGreaterThan(at("12.1 · Gặp ông lái đò"));
  expect(at("Đêm trước khi đi")).toBeGreaterThan(at("13.1 · Lời hẹn"));
  await box.getByRole("option", { name: "12.1 · Gặp ông lái đò" }).click();
  await button(box, "Gắn").click();
  await expect(box).toBeHidden();
  await expect(page.locator("[data-use]")).toContainText("Gặp ông lái đò");
});

// Bảng A25 `.tsc`: viền liền ở cảnh đã viết, viền đứt ở cảnh dự kiến; tên dài xuống dòng, không đẩy nút ⋯ ra ngoài.
for (const width of [1100, 1440]) {
  test(`rows keep their frame and stay inside at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await open(page, {
      written: [[12, "Một tên cảnh rất dài ".repeat(20).trim(), 1]],
      plans: ["Chờ nước xuống"],
    });
    const style = (row) =>
      row.evaluate((element) => {
        const { borderTopStyle, borderTopWidth } = getComputedStyle(element);
        return [borderTopStyle, borderTopWidth];
      });
    const written = scene(page, "Một tên cảnh rất dài");
    const plan = scene(page, "Chờ nước xuống");
    expect(await style(written)).toEqual(["solid", "1px"]);
    expect(await style(plan)).toEqual(["dashed", "1px"]);
    const [row, name, more, other] = await Promise.all(
      [
        written,
        opener(written),
        written.locator('button[aria-haspopup="menu"]'),
        plan,
      ].map((item) => item.boundingBox()),
    );
    expect(name.x + name.width).toBeLessThanOrEqual(more.x);
    expect(more.x + more.width).toBeLessThanOrEqual(row.x + row.width);
    expect([row.x, row.width]).toEqual([other.x, other.width]);
    expect(
      await page
        .locator("[data-scroll-pane]")
        .evaluate((pane) => pane.scrollWidth - pane.clientWidth),
    ).toBeLessThanOrEqual(0);
  });
}

test("P-F27 deleting a written scene says its text stays, a planned one does not", async ({
  page,
}) => {
  await open(page, { written: [[3, "Ra bến", 0]], plans: ["Cảnh sau"] });
  const kept = "Chữ trong Chương giữ nguyên.";
  const ask = async (name) => {
    await button(page, `Lệnh cho cảnh ${name}`).click();
    await page.getByRole("menuitem", { name: "Xóa cảnh…" }).click();
  };
  await ask("Ra bến");
  await expect(dialog(page)).toContainText(
    `${kept} Cảnh vào Lưu trữ, khôi phục được.`,
  );
  await button(dialog(page), "Hủy").click();
  await ask("Cảnh sau");
  await expect(dialog(page)).toContainText("Cảnh vào Lưu trữ, khôi phục được.");
  await expect(dialog(page)).not.toContainText(kept);
});

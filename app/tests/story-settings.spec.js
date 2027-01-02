import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Cài đặt của Truyện (phiếu P-G69): kiểu ngoặc kép và số của Chương đầu tiên, trên bộ lệnh mẫu. Tên ca theo số ở
// Bảng ca; phần lõi ở `story_settings.rs` và `first_number.rs`.
const SAMPLE_KEY = "lilikan.sample";
const QUOTE = "ed.quote_style";
const FIRST = "lib.first_chapter_no";
const OPEN = "Cài đặt của Truyện…";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const writes = async (page) =>
  (await ipc(page).calls())
    .filter(({ command }) => command === "cfgScopeSet")
    .map(({ req }) => req);
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) =>
  page.getByRole("dialog", { name: "Cài đặt của Truyện", exact: true });
const numberField = (page) =>
  dialog(page).getByRole("textbox", { name: "Số của Chương đầu tiên" });
const style = (page, name) => dialog(page).getByRole("radio", { name });
const toast = (page) => page.locator("[data-toast]");
const writing = (page) =>
  page.locator(
    '[data-frame]:not([inert]) .ProseMirror[contenteditable="true"]',
  );
// Nút ⋯ của từng dòng mang «Chương 41» hay «Ngoại truyện 1» trong tên.
const chapterNumbers = (page) =>
  page
    .locator("[data-chapter] [data-more] button")
    .evaluateAll((buttons) =>
      buttons.map(
        (item) =>
          item
            .getAttribute("aria-label")
            .match(/(?:Chương|Ngoại truyện) \d+/)[0],
      ),
    );

async function openSettings(page) {
  await button(page, "Lệnh của Truyện").click();
  await page.getByRole("menuitem", { name: OPEN }).click();
  await expect(numberField(page)).toBeVisible();
}

// Hai Truyện dựng sẵn. Truyện `a`: `kinds` là loại của từng Chương theo thứ tự kể. Truyện `b` có một Chương.
const ids = (story, index) => ({
  chapter_id: `a6900000-0000-4000-8${story}02-${String(index).padStart(12, "0")}`,
  doc_id: `a6900000-0000-4000-8${story}03-${String(index).padStart(12, "0")}`,
});
const storyId = (story) => `a6900000-0000-4000-8${story}00-000000000001`;
const contextId = (story) => `a6900000-0000-4000-8${story}01-000000000001`;
const storyUrl = (story) => `/#/story/${storyId(story)}`;
const docUrl = (story, index) =>
  `/#/studio/${contextId(story)}/${ids(story, index).doc_id}`;

async function seed(page, kinds, change = {}) {
  await page.goto("/");
  await expect(button(page, "+ Tạo Truyện")).toBeVisible();
  const stories = [
    { story: 1, title: "Mùa gió chướng", kinds },
    { story: 2, title: "Bến Gió", kinds: ["main"] },
  ];
  const state = {
    stories: stories.map(({ story, title }) => ({
      story: {
        story_id: storyId(story),
        title,
        description: null,
        cover_asset_id: null,
        created_utc_ms: 1,
        updated_utc_ms: 1,
      },
      context_id: contextId(story),
      volumes: [],
      genre: null,
      word_count: null,
    })),
    chapters: stories.flatMap(({ story, kinds: list }) =>
      list.map((kind_id, index) => {
        const same = list
          .slice(0, index + 1)
          .filter((kind) => kind === kind_id);
        return {
          ...ids(story, index + 1),
          story_id: storyId(story),
          volume_id: null,
          title: `Tên ${index + 1}`,
          kind_id,
          position_no: kind_id === "main" ? same.length : null,
          chapter_no: same.length,
          sort_key: String(index + 1).padStart(8, "0"),
        };
      }),
    ),
    docs: Object.fromEntries(
      stories.flatMap(({ story, kinds: list }) =>
        list.map((_, index) => [
          ids(story, index + 1).doc_id,
          {
            context_id: contextId(story),
            version_id: "v",
            revision_id: "r",
            content: { type: "doc", content: [{ type: "paragraph" }] },
          },
        ]),
      ),
    ),
    ops: {},
    doc_points: {},
    space_point: null,
    diagnostics: [],
    ...change,
  };
  await page.evaluate(
    ([key, value]) => sessionStorage.setItem(key, value),
    [SAMPLE_KEY, JSON.stringify(state)],
  );
}

const visit = async (page, url) => {
  await page.goto(url);
  await page.reload();
};
const go = (page, url) =>
  page.evaluate((hash) => (location.hash = hash), url.slice(2));

test("case 1: each story types its own quotes and counts from its own number", async ({
  page,
}) => {
  await seed(page, ["main", "main", "main"]);
  await visit(page, storyUrl(1));
  await openSettings(page);
  await expect(style(page, "Cong")).toBeChecked();
  await expect(style(page, "Cong")).toBeFocused();
  await style(page, "Thẳng").click();
  await expect(style(page, "Thẳng")).toBeChecked();
  await numberField(page).fill("41");
  await expect(dialog(page)).toContainText("Chương 1–3 thành 41–43");
  await button(dialog(page), "Đổi số").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText("Truyện nay bắt đầu từ Chương 41.");
  await expect
    .poll(() => chapterNumbers(page))
    .toEqual(["Chương 41", "Chương 42", "Chương 43"]);
  expect((await writes(page)).map(({ key, value }) => [key, value])).toEqual([
    [QUOTE, "straight"],
    [FIRST, 41],
  ]);

  await go(page, docUrl(1, 2));
  await expect(writing(page)).toBeVisible();
  await expect(page.locator("[data-frame]")).toContainText("Chương 42");
  await writing(page).click();
  await page.keyboard.type('"');
  await expect(writing(page)).toHaveText('""');
  await go(page, docUrl(2, 1));
  await expect(page.locator("[data-frame]:not([inert])")).toContainText(
    "Bến Gió",
  );
  await writing(page).click();
  await page.keyboard.type('"');
  await expect(writing(page)).toHaveText("“”");
});

test("case 1: the keyboard alone reaches, changes and undoes the number", async ({
  page,
}) => {
  await seed(page, ["main", "main"]);
  await visit(page, storyUrl(1));
  await button(page, "Lệnh của Truyện").focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("menuitem", { name: OPEN })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(style(page, "Cong")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(style(page, "Thẳng")).toBeChecked();
  await page.keyboard.press("Tab");
  await expect(numberField(page)).toBeFocused();
  await page.keyboard.press("Control+a");
  await page.keyboard.type("41");
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  await expect(button(page, "Lệnh của Truyện")).toBeFocused();
  await expect
    .poll(() => chapterNumbers(page))
    .toEqual(["Chương 41", "Chương 42"]);
  await button(toast(page), "Hoàn tác").focus();
  await page.keyboard.press("Enter");
  await expect
    .poll(() => chapterNumbers(page))
    .toEqual(["Chương 1", "Chương 2"]);
  await expect(toast(page)).toContainText("Đã hoàn tác.");

  await button(page, "Lệnh của Truyện").focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await expect(style(page, "Thẳng")).toBeChecked();
  await expect(numberField(page)).toHaveValue("1");
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(button(page, "Lệnh của Truyện")).toBeFocused();
});

test("case 2b, 2c: a story without its own style and a library draft follow the machine", async ({
  page,
}) => {
  await seed(page, ["main"]);
  await visit(page, storyUrl(1));
  const machine = (value) =>
    page.evaluate(
      async ([key, style]) => {
        const { sampleCommands } =
          await import("/src/lib/bridge/sample-commands.ts");
        await sampleCommands(sessionStorage, {}).cfgLocalSet({
          op_id: crypto.randomUUID(),
          key,
          target: null,
          value: style,
        });
      },
      [QUOTE, value],
    );
  await machine("straight");
  await visit(page, docUrl(1, 1));
  await writing(page).click();
  await page.keyboard.type('"');
  await expect(writing(page)).toHaveText('""');
  await page.keyboard.press("Control+n");
  await expect(writing(page)).toHaveText("");
  await expect(writing(page)).toBeFocused();
  await page.keyboard.type('"');
  await expect(writing(page)).toHaveText('""');
});

test("case 3: two frames of two stories keep their own style and follow a change at once", async ({
  page,
}) => {
  await seed(page, ["main"], {
    storySettings: {
      own: { [storyId(1)]: { [QUOTE]: "straight" } },
      received: {},
    },
  });
  await visit(page, docUrl(2, 1));
  await expect(writing(page)).toBeVisible();
  await go(page, docUrl(1, 1));
  await expect(page.locator("[data-frame]:not([inert])").first()).toContainText(
    "Mùa gió chướng",
  );
  await page.keyboard.press("Control+p");
  const row = page
    .locator("dialog[open] [role=option]")
    .filter({ hasText: "Bến Gió" });
  await row.first().hover();
  await expect(row.first()).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("Control+Enter");
  const frameOf = (story) =>
    page.locator("[data-frame]:not([inert])").filter({ hasText: story });
  await expect(frameOf("Bến Gió")).toHaveCount(1);
  const type = async (story, text, expected) => {
    const area = frameOf(story).locator(".ProseMirror");
    await button(frameOf(story), "Sửa ở đây").click();
    await expect(area).toHaveAttribute("contenteditable", "true");
    // Con trỏ vào bài sau khi có quyền sửa; gõ sớm hơn thì phím rơi ra ngoài.
    await expect(area).toBeFocused();
    await page.keyboard.press("Control+End");
    await page.keyboard.type(text);
    await expect(area).toHaveText(expected);
  };
  await type("Bến Gió", '"', "“”");
  await type("Mùa gió chướng", '"', '""');

  // Đổi khi hai khung đang mở, như Hoàn tác bấm từ màn khác: theo ngay mà không dựng lại vùng viết.
  const area = frameOf("Bến Gió").locator(".ProseMirror");
  await area.evaluate((node) => (node.dataset.kept = "yes"));
  await page.evaluate(
    async ([id, key]) => {
      const source = { kind: "scope", target: { kind: "story", id } };
      globalThis.lilikanSample.faults.push({
        command: "cfgScopeGet",
        match: { target: { kind: "story", id } },
        patch: { settings: { [key]: { value: "straight", source } } },
      });
      const { writeStorySetting } =
        await import("/src/lib/bridge/story-settings.ts");
      const done = { cfgScopeSet: () => Promise.resolve() };
      await writeStorySetting(done, crypto.randomUUID(), id, key, "straight");
    },
    [storyId(2), QUOTE],
  );
  await expect
    .poll(() => page.evaluate(() => globalThis.lilikanSample.faults.length))
    .toBe(0);
  await type("Bến Gió", '"', '“”"');
  await expect(area).toHaveAttribute("data-kept", "yes");
});

test("case 4: the preview names the range, extras keep their numbers, undo sends the old value", async ({
  page,
}) => {
  const kinds = Array.from({ length: 22 }, (_, index) =>
    index === 3 || index === 9 ? "side" : "main",
  );
  await seed(page, kinds);
  await visit(page, storyUrl(1));
  await expect(page.locator("[data-chapter]")).toHaveCount(22);
  const before = await chapterNumbers(page);
  expect(before.filter((name) => name.startsWith("Chương"))).toHaveLength(20);
  expect(before[9]).toBe("Ngoại truyện 2");
  await openSettings(page);
  await numberField(page).fill("41");
  await expect(dialog(page)).toContainText("Chương 1–20 thành 41–60");
  await numberField(page).press("Enter");
  await expect(toast(page)).toContainText("Chương 41");
  const shifted = before.map((name) =>
    name.startsWith("Chương") ? `Chương ${Number(name.slice(7)) + 40}` : name,
  );
  await expect.poll(() => chapterNumbers(page)).toEqual(shifted);
  await button(toast(page), "Hoàn tác").click();
  await expect.poll(() => chapterNumbers(page)).toEqual(before);
  const sent = await writes(page);
  expect(sent.map(({ key, value }) => [key, value])).toEqual([
    [FIRST, 41],
    [FIRST, null],
  ]);
  expect(sent[1].op_id).not.toBe(sent[0].op_id);
});

test("case 4: undo after leaving the page still reaches the same story", async ({
  page,
}) => {
  await seed(page, ["main", "main"]);
  await visit(page, storyUrl(1));
  await openSettings(page);
  await numberField(page).fill("41");
  await numberField(page).press("Enter");
  await expect(toast(page)).toContainText("Chương 41");
  await go(page, docUrl(1, 2));
  await expect(page.locator("[data-frame]")).toContainText("Chương 42");
  await ipc(page).fail("cfgScopeSet", undefined, "db.busy");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Chưa hoàn tác được.");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(page.locator("[data-frame]")).toContainText("Chương 2");
  const [, failed, again] = await writes(page);
  expect(again).toEqual(failed);
});

test("case 5, 5b: quick open finds the new number and the footer counts by place", async ({
  page,
}) => {
  await seed(page, ["main", "main", "main", "main", "main"], {
    storySettings: {
      own: { [storyId(1)]: { [FIRST]: 41 } },
      received: {},
    },
  });
  // Bộ dựng sẵn còn số cũ; đặt lại qua lệnh để cầu mẫu đánh số như lõi.
  await visit(page, storyUrl(1));
  await openSettings(page);
  await numberField(page).fill("42");
  await numberField(page).press("Enter");
  await expect(toast(page)).toContainText("Chương 42");
  await go(page, docUrl(1, 1));
  await expect(page.locator("[data-frame] .foot")).toContainText("Chương 42");
  await expect(page.locator("[data-frame] .foot")).toContainText("1 / 5");
  await page.keyboard.press("Control+p");
  const rows = page.locator("dialog[open] [role=option]");
  await expect(rows.first()).toBeVisible();
  await page.keyboard.type("45");
  await expect(rows.first()).toContainText("Chương 45 · Tên 4");
});

test("case 5b: moving and gathering preview the numbers the core will give", async ({
  page,
}) => {
  await seed(page, ["main", "main", "main"]);
  await visit(page, storyUrl(1));
  await openSettings(page);
  await numberField(page).fill("41");
  await numberField(page).press("Enter");
  await expect
    .poll(() => chapterNumbers(page))
    .toEqual(["Chương 41", "Chương 42", "Chương 43"]);
  // Đọc nhãn lỗi: số không bắt đầu từ 1 vẫn dời được.
  await ipc(page).fail("libChapterStagesGet", undefined, "db.busy");
  await openSettings(page);
  await numberField(page).fill("51");
  await numberField(page).press("Enter");
  await expect(page.getByText("Chương 51").first()).toBeVisible();
  await page.getByRole("button", { name: /Tên 1/ }).last().click();
  await page.getByRole("menuitem", { name: "Dời…", exact: true }).click();
  const move = page.getByRole("dialog", { name: /Dời/ });
  await move.getByRole("combobox").last().click();
  await page.getByRole("option", { name: /Cuối Truyện/ }).click();
  await button(move, "Tiếp").click();
  await expect(move).toContainText("53");
  await move.getByRole("button", { name: /^Dời/ }).last().click();
  await expect
    .poll(async () =>
      page.evaluate((key) => {
        const { chapters } = JSON.parse(sessionStorage.getItem(key));
        return chapters
          .filter(({ title }) => title === "Tên 1")
          .map(({ chapter_no }) => chapter_no)
          .includes(53);
      }, SAMPLE_KEY),
    )
    .toBe(true);
});

test("case 5b: a draft that becomes the first chapter takes the first number", async ({
  page,
}) => {
  await seed(page, [], {
    docs: {
      draft: {
        context_id: contextId(1),
        version_id: "v",
        revision_id: "r",
        title: "Nháp",
        draft: { volume_id: null },
        content: { type: "doc", content: [{ type: "paragraph" }] },
      },
    },
    storySettings: {
      own: { [storyId(1)]: { [FIRST]: 41 } },
      received: {},
    },
  });
  await visit(page, storyUrl(1));
  await page
    .getByRole("button", { name: /^Tạo Chương từ/ })
    .first()
    .click();
  const promote = page.getByRole("dialog", { name: "Tạo Chương từ «Nháp»" });
  await button(promote, "Tiếp").click();
  await expect(promote).toContainText("Chương 41");
  await button(promote, "Tạo Chương").click();
  await expect(toast(page)).toContainText("Đã tạo Chương 41 từ «Nháp».");
  await expect.poll(() => chapterNumbers(page)).toEqual(["Chương 41"]);
});

test("case 7: a wrong number is refused in the field and never sent", async ({
  page,
}) => {
  await seed(page, ["main"]);
  await visit(page, storyUrl(1));
  await openSettings(page);
  for (const wrong of ["-1", "abc", "1,5", "100000", "4.1"]) {
    await numberField(page).fill(wrong);
    await expect(numberField(page)).toHaveAttribute("aria-invalid", "true");
    await expect(dialog(page)).toContainText("Nhập số nguyên từ 0 đến 99.999.");
    await expect(button(dialog(page), "Đổi số")).toBeDisabled();
    await numberField(page).press("Enter");
  }
  expect(await writes(page)).toEqual([]);
  await numberField(page).fill("99.999");
  await expect(dialog(page)).toContainText("Chương 1 thành 99999");
  await numberField(page).fill("0");
  await expect(dialog(page)).toContainText("Chương 1 thành 0");
  await numberField(page).press("Enter");
  await expect.poll(() => chapterNumbers(page)).toEqual(["Chương 0"]);
});

test("case 8: a refused write stays in the dialog and a retry keeps its operation", async ({
  page,
}) => {
  await seed(page, ["main"]);
  await visit(page, storyUrl(1));
  await openSettings(page);
  await ipc(page).fail("cfgScopeSet", undefined, "db.busy");
  await style(page, "Thẳng").click();
  await button(dialog(page), "Thử lại").click();
  await expect(button(dialog(page), "Thử lại")).toHaveCount(0);
  await ipc(page).fail("cfgScopeSet", undefined, "db.busy");
  await numberField(page).fill("41");
  await numberField(page).press("Enter");
  await expect(button(dialog(page), "Thử lại")).toBeVisible();
  await expect(numberField(page)).toHaveValue("41");
  await button(dialog(page), "Thử lại").click();
  await expect(dialog(page)).toHaveCount(0);
  const sent = await writes(page);
  expect(sent).toHaveLength(4);
  expect(sent[1]).toEqual(sent[0]);
  expect(sent[3]).toEqual(sent[2]);
});

test("case 8: a read-only vault does not offer the settings", async ({
  page,
}) => {
  await page.goto("/?vault=read-only");
  await page.locator('a[href^="#/story/"]').first().click();
  await button(page, "Lệnh của Truyện").click();
  await expect(page.getByRole("menuitem", { name: OPEN })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
});

test("the dialog fits a narrow window", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await seed(page, ["main", "main"]);
  await visit(page, storyUrl(1));
  await openSettings(page);
  await numberField(page).fill("99998");
  const box = await dialog(page).boundingBox();
  expect(box.width).toBeLessThanOrEqual(480);
  expect(
    await dialog(page).evaluate((node) =>
      [...node.querySelectorAll("*")].every(
        (item) => item.scrollWidth <= item.clientWidth + 1 || !item.clientWidth,
      ),
    ),
  ).toBe(true);
});

test("P-C50 row 12: a quote style that fails after the dialog closed is told, with a retry", async ({
  page,
}) => {
  await seed(page, ["main"]);
  await visit(page, storyUrl(1));
  await openSettings(page);
  await ipc(page).fail("cfgScopeSet", undefined, "db.busy", { hold: true });
  await style(page, "Thẳng").click();
  await expect.poll(ipc(page).held).toHaveLength(1);
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  const [{ callNumber }] = await ipc(page).held();
  await ipc(page).release("cfgScopeSet", callNumber);
  await expect(toast(page)).toContainText(
    "Chưa lưu được kiểu ngoặc kép của “Mùa gió chướng”.",
  );
  await button(toast(page), "Thử lại").click();
  await expect.poll(() => writes(page)).toHaveLength(2);
  const sent = await writes(page);
  expect(sent[1]).toEqual(sent[0]);
  await openSettings(page);
  await expect(style(page, "Thẳng")).toBeChecked();
});

test("P-C50 row 12: a quote style that cannot be read is told, and read again on retry", async ({
  page,
}) => {
  await seed(page, ["main"]);
  await visit(page, storyUrl(1));
  // Mở Chương đọc thiết lập vài lượt; lượt nào cũng lỗi cho tới khi tác giả bấm «Thử lại».
  for (let turn = 0; turn < 20; turn += 1)
    await ipc(page).fail("cfgScopeGet", undefined, "io.unreadable");
  await go(page, docUrl(1, 1));
  await expect(writing(page)).toBeVisible();
  await expect(toast(page)).toContainText("nên khung viết dùng kiểu của máy.");
  await page.evaluate(() => (window.lilikanSample.faults.length = 0));
  const reads = async () =>
    (await ipc(page).calls()).filter(({ command }) => command === "cfgScopeGet")
      .length;
  const before = await reads();
  await button(toast(page), "Thử lại").click();
  await expect.poll(reads).toBeGreaterThan(before);
  await expect(toast(page)).toHaveCount(0);
});

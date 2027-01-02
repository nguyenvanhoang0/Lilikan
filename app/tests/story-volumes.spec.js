// nhóm: library, structure
import { expect, test } from "@playwright/test";

// Mục Quyển của trang Truyện theo canvas A0 09/12 (phiếu P-B20), trên bộ lệnh mẫu.
// Bất biến, mỗi bất biến một ca:
//   B20-1 bộ chọn Cột / Lưới chỉ hiện khi Truyện có Quyển, mặc định Cột; đổi Lưới rồi về Cột giữ trạng thái
//         mở / thu của từng Quyển; kiểu xem giữ trong lần chạy, tải lại về Cột (Đã chốt "Nơi nhớ kiểu xem");
//   B20-2 "+ Chương mới ở cuối Quyển N" tạo Chương có `volume_id` của đúng Quyển thứ N rồi mở trình viết;
//   B20-3 bàn phím tới bộ chọn bằng Tab, đổi bằng mũi tên; bìa nhỏ và bìa thẻ có tên đọc được;
//   B20-4 bìa Quyển (thẻ Lưới và bìa nhỏ Cột) giữ đúng 2:3 với mọi độ dài tên Quyển và tên Truyện; chữ dài
//         bị cắt trên bìa, tên đầy đủ vẫn đọc được qua tên truy cập của bìa (C2 duyệt vòng 1 #116).
const SAMPLE_KEY = "lilikan.sample";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const viewChoice = (page) =>
  page.getByRole("radiogroup", { name: "Kiểu xem Quyển" });
const volumeCards = (page) =>
  page.getByRole("article").locator(".volume-grid").getByRole("listitem");

// Tạo Truyện mới qua Kệ, chèn các Quyển vào dữ liệu mẫu của tab rồi tải lại trang Truyện.
// Bộ lệnh mẫu chưa có lệnh tạo Quyển nên Quyển đặt thẳng vào trạng thái lưu trong sessionStorage.
async function storyWithVolumes(page, titles, storyTitle = "Sông dài") {
  await page.goto("/");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Truyện chưa đặt tên",
  );
  const ids = await page.evaluate(
    ({ key, titles, storyTitle }) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      state.stories[0].story.title = storyTitle;
      state.stories[0].volumes = titles.map((title) => ({
        volume_id: crypto.randomUUID(),
        title,
        cover_asset_id: null,
      }));
      sessionStorage.setItem(key, JSON.stringify(state));
      return state.stories[0].volumes.map((volume) => volume.volume_id);
    },
    { key: SAMPLE_KEY, titles, storyTitle },
  );
  await page.reload();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(storyTitle);
  return ids;
}

test("P-A29 B2 reopens the sample Story and Chapter without writing", async ({
  page,
}) => {
  await page.goto("/");
  const result = await page.evaluate(async (key) => {
    const { sampleCommands } =
      await import("/src/lib/bridge/sample-commands.ts");
    const values = new Map();
    const storage = {
      getItem: (name) => values.get(name) ?? null,
      setItem: (name, value) => values.set(name, value),
    };
    const commands = sampleCommands(storage, {
      empty: true,
      failLibraryWith: null,
    });
    const storyOp = crypto.randomUUID();
    const reopenStoryOp = crypto.randomUUID();
    const firstStory = await commands.libStoryCreate({ op_id: storyOp });
    const storySnapshot = storage.getItem(key);
    const reopenedStory = await commands.libStoryCreate({
      op_id: reopenStoryOp,
    });
    const storyUnchanged = storage.getItem(key) === storySnapshot;
    const { story_id } = firstStory;
    const { context_id } = await commands.libStoryGet({ story_id });
    const chapterOp = crypto.randomUUID();
    const reopenChapterOp = crypto.randomUUID();
    const addChapter = (op_id, volume_id = null) =>
      commands.libChapterCreate({ op_id, story_id, volume_id, context_id });
    const firstChapter = await addChapter(chapterOp);
    const chapterSnapshot = storage.getItem(key);
    const reopenedChapter = await addChapter(reopenChapterOp);
    const chapterUnchanged = storage.getItem(key) === chapterSnapshot;

    const target = {
      context_id,
      doc_id: firstChapter.doc_id,
      pane_id: "main-pane",
    };
    const opened = await commands.edDocOpen({
      ...target,
      is_main_pane: true,
      workspace_key: null,
    });
    const save = (expected_rev, content) =>
      commands.edDocSave({
        ...target,
        expected_rev,
        content,
        op_id: crypto.randomUUID(),
        save_kind: "auto",
      });
    const softBreakContent = {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "hardBreak" }] }],
    };
    const softBreak = await save(opened.revision_id, softBreakContent);
    const reopenedAfterBreak = await addChapter(reopenChapterOp);
    const written = await save(softBreak.revision_id, {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text: "a" }] }],
    });
    await save(written.revision_id, softBreakContent);
    const nextChapter = await addChapter(reopenChapterOp);
    const replayedChapter = await addChapter(chapterOp);
    const nextStory = await commands.libStoryCreate({ op_id: reopenStoryOp });
    const replayedStory = await commands.libStoryCreate({ op_id: storyOp });
    const state = JSON.parse(storage.getItem(key));
    return {
      storyOp,
      firstStory,
      reopenedStory,
      storyUnchanged,
      nextStory,
      replayedStory,
      reopenStoryOp,
      chapterOp,
      firstChapter,
      reopenedChapter,
      reopenedAfterBreak,
      chapterUnchanged,
      nextChapter,
      replayedChapter,
      reopenChapterOp,
      counts: [
        state.stories.length,
        state.chapters.length,
        Object.keys(state.docs).length,
      ],
    };
  }, SAMPLE_KEY);

  expect(result.firstStory).toEqual({
    story_id: result.storyOp,
    reused: false,
  });
  expect
    .soft(result.reopenedStory)
    .toEqual({ story_id: result.storyOp, reused: true });
  expect.soft(result.storyUnchanged).toBe(true);
  expect(result.firstChapter.chapter_id).toBe(result.chapterOp);
  expect
    .soft(result.reopenedChapter)
    .toEqual({ ...result.firstChapter, reused: true });
  expect(result.reopenedAfterBreak).toEqual({
    ...result.firstChapter,
    reused: true,
  });
  expect.soft(result.chapterUnchanged).toBe(true);
  expect(result.nextStory).toEqual({
    story_id: result.reopenStoryOp,
    reused: false,
  });
  expect(result.nextChapter.chapter_id).toBe(result.reopenChapterOp);
  expect(result.nextChapter.reused).toBe(false);
  expect(result.nextChapter.doc_id).not.toBe(result.firstChapter.doc_id);
  expect(result.replayedStory).toEqual(result.firstStory);
  expect(result.replayedChapter).toEqual(result.firstChapter);
  expect(result.counts).toEqual([2, 2, 2]);
});

test("P-A29 B2 checks the container of the sample route's last Chapter", async ({
  page,
}) => {
  const volumes = await storyWithVolumes(page, ["Quyển đầu", "Quyển sau"]);
  const result = await page.evaluate(
    async ({ key, volumes }) => {
      const { sampleCommands } =
        await import("/src/lib/bridge/sample-commands.ts");
      const [{ story, context_id }] = JSON.parse(
        sessionStorage.getItem(key),
      ).stories;
      const commands = sampleCommands(sessionStorage, {
        empty: false,
        failLibraryWith: null,
      });
      const add = (volume_id) =>
        commands.libChapterCreate({
          op_id: crypto.randomUUID(),
          story_id: story.story_id,
          context_id,
          volume_id,
        });
      const first = await add(volumes[0]);
      const second = await add(volumes[1]);
      const reused = await add(volumes[1]);
      const third = await add(volumes[0]);
      return { first, second, reused, third };
    },
    { key: SAMPLE_KEY, volumes },
  );

  expect(result.second.reused).toBe(false);
  expect(result.second.doc_id).not.toBe(result.first.doc_id);
  expect(result.reused).toEqual({ ...result.second, reused: true });
  // P-A96 phần 1 ca 5: Chương trống là Chương cuối của Quyển đầu, dù Quyển sau đã có Chương.
  expect(result.third).toEqual({ ...result.first, reused: true });
});

test("B20-1 view choice shows only with volumes and keeps each volume open or closed", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  const article = page.getByRole("article");
  await expect(article).toContainText("Truyện chưa có Quyển nào.");
  await expect(viewChoice(page)).toHaveCount(0);

  await storyWithVolumes(page, ["Mùa nước", "Bến cũ", ""]);
  await expect(viewChoice(page)).toBeVisible();
  await expect(page.getByRole("radio", { name: "Danh sách" })).toBeChecked();
  await expect(article.locator("details")).toHaveCount(3);
  await expect(article.locator("details[open]")).toHaveCount(3);

  // Thu Quyển 2 ở kiểu Cột.
  await article.getByText("Quyển 2 · Bến cũ").click();
  await expect(article.locator("details").nth(1)).not.toHaveAttribute(
    "open",
    "",
  );

  await page.getByRole("radio", { name: "Lưới" }).check();
  await expect(article.locator("details")).toHaveCount(0);
  await expect(volumeCards(page)).toHaveCount(3);
  await expect(volumeCards(page).nth(1)).toContainText("Quyển 2");
  await expect(volumeCards(page).nth(1)).toContainText("Bến cũ");
  await expect(volumeCards(page).nth(1)).toContainText("0 Chương");
  await expect(volumeCards(page).nth(2)).toContainText("Chưa đặt tên");
  await expect(volumeCards(page).nth(2)).toContainText(
    "Quyển 3 · chưa đặt tên",
  );

  await page.getByRole("radio", { name: "Danh sách" }).check();
  const details = article.locator("details");
  await expect(details).toHaveCount(3);
  await expect(details.nth(0)).toHaveAttribute("open", "");
  await expect(details.nth(1)).not.toHaveAttribute("open", "");
  await expect(details.nth(2)).toHaveAttribute("open", "");

  // Kiểu xem chung cho lần chạy: rời trang Truyện rồi quay lại vẫn Lưới; tải lại app về Cột.
  await page.getByRole("radio", { name: "Lưới" }).check();
  await page.getByRole("link", { name: "← Thư viện" }).click();
  await page.getByRole("link", { name: /^Sông dài/ }).click();
  await expect(page.getByRole("radio", { name: "Lưới" })).toBeChecked();
  await expect(volumeCards(page)).toHaveCount(3);
  await page.reload();
  await expect(page.getByRole("radio", { name: "Danh sách" })).toBeChecked();
});

for (const [view, number] of [
  ["Lưới", 2],
  ["Danh sách", 3],
]) {
  test(`B20-2 new chapter at the end of volume ${number} in ${view} belongs to that volume and opens the writer`, async ({
    page,
  }) => {
    const ids = await storyWithVolumes(page, [
      "Mùa nước",
      "Bến cũ",
      "Đò ngang",
    ]);
    await page.getByRole("radio", { name: view }).check();
    await page
      .getByRole("button", { name: `+ Chương mới ở cuối Quyển ${number}` })
      .click();
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(
      "Chương chưa đặt tên",
    );
    await expect(
      page.getByRole("textbox", { name: "Vùng viết" }),
    ).toBeFocused();

    const created = await page.evaluate(() =>
      window.lilikanSample.calls
        .filter((call) => call.command === "libChapterCreate")
        .map((call) => call.req.volume_id),
    );
    expect(created).toEqual([ids[number - 1]]);
    const chapters = await page.evaluate(
      (key) => JSON.parse(sessionStorage.getItem(key)).chapters,
      SAMPLE_KEY,
    );
    expect(chapters.at(-1).volume_id).toBe(ids[number - 1]);
  });
}

test("B20-3 keyboard reaches the view choice and covers have readable names", async ({
  page,
}) => {
  const ids = await storyWithVolumes(page, ["Mùa nước", ""]);
  const article = page.getByRole("article");

  // Bìa nhỏ ở Cột mở trang Quyển, tên đọc theo tên đầy đủ; Quyển chưa đặt tên chỉ đọc nhãn vị trí.
  await expect(
    article.getByRole("link", { name: "Mở trang Quyển 1 · Mùa nước" }),
  ).toHaveAttribute("href", new RegExp(`${ids[0]}$`));
  await expect(
    article.getByRole("link", { name: "Mở trang Quyển 2", exact: true }),
  ).toHaveAttribute("href", new RegExp(`${ids[1]}$`));

  await page.getByRole("button", { name: "Chương mới", exact: true }).focus();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "+ Bản thảo" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(
    page.getByRole("button", { name: "Lệnh của Truyện" }),
  ).toBeFocused();
  // Hàng tab của trang Truyện, rồi nội dung tab (phiếu P-F18).
  await page.keyboard.press("Tab");
  await expect(
    page.getByRole("tab", { name: "Quyển và Chương", exact: true }),
  ).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("tabpanel")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Quyển mới" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("radio", { name: "Danh sách" })).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("radio", { name: "Lưới" })).toBeChecked();
  await expect(page.getByRole("radio", { name: "Lưới" })).toBeFocused();
  await expect(volumeCards(page)).toHaveCount(2);

  const cover = volumeCards(page)
    .first()
    .getByRole("link", { name: "Mở trang Quyển 1 · Mùa nước" });
  await cover.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Mùa nước");
  await expect(page).toHaveURL(new RegExp(`${ids[0]}$`));
});

// B20-4 (C2 duyệt vòng 1 #116): ca kề bên trên trục độ dài tên (rỗng, ngắn, rất dài có dấu cách, một từ rất
// dài không ngắt được) và tên Truyện dài, ở hai khổ cửa sổ 760 px và 1280 px.
const LONG_VOLUME =
  "Những lá thư người đi để lại bên bờ sông khi mùa nước tràn qua con đường cũ và những người ở lại thắp đèn chờ thuyền về bến, qua hết mỗi mùa gió trên cánh đồng từ ngày cả làng còn nghe tiếng máy đò vọng về trong mưa";
const LONG_STORY =
  "Mùa gió chướng thổi qua những cánh đồng phía nam con sông lớn nơi làng chài cũ còn giữ nghề đan lưới";
for (const width of [760, 1280]) {
  test(
    `B20-4 volume covers keep 2:3 with long names at ${width} px`,
    { tag: width === 760 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      const titles = ["", "Bến cũ", LONG_VOLUME, "Đ".repeat(120)];
      await storyWithVolumes(page, titles, LONG_STORY);
      const article = page.getByRole("article");

      const ratios = (selector) =>
        article.locator(selector).evaluateAll((nodes) =>
          nodes.map((node) => {
            const rect = node.getBoundingClientRect();
            return { width: rect.width, height: rect.height };
          }),
        );
      const expectTwoByThree = (boxes) => {
        expect(boxes).toHaveLength(titles.length);
        for (const box of boxes) {
          expect(box.width).toBeGreaterThan(0);
          expect(Math.abs(box.height - (box.width * 3) / 2)).toBeLessThan(1);
        }
      };

      expectTwoByThree(await ratios(".volume-thumb"));
      await page.getByRole("radio", { name: "Lưới" }).check();
      await expect(volumeCards(page)).toHaveCount(titles.length);
      expectTwoByThree(await ratios(".volume-cover"));

      // Chữ không tràn ra ngoài bìa, và tên đầy đủ đọc được qua tên truy cập của bìa.
      const spills = await article.locator(".volume-cover").evaluateAll(
        (nodes) =>
          nodes.filter((node) => {
            const cover = node.getBoundingClientRect();
            return [...node.children].some((child) => {
              const rect = child.getBoundingClientRect();
              return (
                rect.top < cover.top - 0.5 || rect.bottom > cover.bottom + 0.5
              );
            });
          }).length,
      );
      expect(spills).toBe(0);
      await expect(
        volumeCards(page)
          .nth(2)
          .getByRole("link", { name: `Mở trang Quyển 3 · ${LONG_VOLUME}` }),
      ).toBeVisible();

      // Thẻ cùng hàng không chồng nhau theo chiều dọc với hàng sau.
      const cards = await volumeCards(page).evaluateAll((nodes) =>
        nodes.map((node) => {
          const rect = node.getBoundingClientRect();
          return { top: rect.top, bottom: rect.bottom };
        }),
      );
      const rows = [...new Set(cards.map((card) => Math.round(card.top)))];
      for (let row = 1; row < rows.length; row += 1) {
        const above = cards.filter(
          (card) => Math.round(card.top) === rows[row - 1],
        );
        expect(
          Math.max(...above.map((card) => card.bottom)),
        ).toBeLessThanOrEqual(rows[row]);
      }
    },
  );
}

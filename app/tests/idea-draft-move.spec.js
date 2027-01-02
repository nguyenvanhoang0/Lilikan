// nhóm: idea-capture, ideas, library
// Ý đi theo bản thảo vào Truyện, thành Chương, và ý của cảnh ở cột Ý tưởng (phiếu P-G75) trên bộ lệnh mẫu.
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { installSampleHook } from "./support/sample-ipc.js";

const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const STORY = workspace.stories[0];
const DRAFT = workspace.docs.find((doc) => doc.title === "Ghi chép về Bến Gió");

const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const box = (page) => page.locator("[data-quick-idea]");
const panel = (page) => page.locator("[data-tool-body]");
const cards = (page) => panel(page).locator("[data-idea]");
const dialog = (page) => page.getByRole("dialog", { name: /«|Tạo Chương/ });
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
  // Trang cũ có thể ghi đè lúc rời đi, nên dữ liệu sửa tay đặt ở khóa riêng và chép vào khi trang mới mở.
  await page.addInitScript(() => {
    const patched = sessionStorage.getItem("g75.patch");
    if (patched) sessionStorage.setItem("lilikan.sample", patched);
    sessionStorage.removeItem("g75.patch");
  });
  await page.goto(`/#/studio/${workspace.library_context_id}/${DRAFT.doc_id}`);
  await editor(page).click();
});

async function note(page, text) {
  await expect(async () => {
    await page.keyboard.press("Control+Shift+I");
    await expect(box(page).getByRole("textbox")).toBeFocused({ timeout: 500 });
  }).toPass();
  await page.keyboard.type(text);
  await page.keyboard.press("Enter");
  await expect(box(page)).toBeHidden();
}

async function docMenu(page, item) {
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  await page.getByRole("menuitem", { name: item }).click();
}

async function moveIntoStory(page) {
  await docMenu(page, "Dời vào Truyện…");
  await dialog(page)
    .getByRole("button", { name: /^Truyện:/ })
    .click();
  await page.getByRole("option", { name: STORY.title }).click();
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Dời vào Truyện").click();
}

const openPanel = (page) =>
  page.locator('[data-tool-button="idea-panel"]').click();

test("G75-1, 10 ideas written in a loose draft follow it into the story and its chapter", async ({
  page,
}) => {
  await note(page, "Lá thư trong mái chèo");
  await note(page, "Hạnh giấu chìa khóa");
  await moveIntoStory(page);
  await expect.poll(() => page.url()).toContain(STORY.context_id);
  await expect(dialog(page)).toHaveCount(0);
  await openPanel(page);
  await expect(cards(page)).toHaveCount(2);
  await docMenu(page, "Tạo Chương từ bản thảo…");
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Tạo Chương").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(cards(page)).toHaveCount(2);
  // Mở lại thì cột biết đây là Chương, và vẫn thấy đủ hai ý.
  await page.reload();
  await openPanel(page);
  await expect(panel(page)).toContainText("Gắn vào Chương");
  await expect(cards(page)).toHaveCount(2);
  await expect(cards(page).first()).toContainText("Hạnh giấu chìa khóa");
  await expect(panel(page).locator("[data-via-scene]")).toHaveCount(0);
});

test("G75-12 an idea on a scene of the chapter shows which scene", async ({
  page,
}) => {
  await note(page, "Lá thư trong mái chèo");
  // Gắn ý vào một cảnh có phần văn đầu tiên ở Chương 1, như khi tạo cảnh từ đoạn đã viết.
  const chapterUrl = await page.evaluate(
    ([story, title]) => {
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const chapter = state.chapters.find(
        (item) => item.story_id === story.story_id && item.doc_id,
      );
      const [paragraph] = state.docs[chapter.doc_id].content.content;
      const edge = { paragraph_id: paragraph.attrs.id, offset: 0 };
      const scene_id = crypto.randomUUID();
      state.timelineBook ??= { scenes: [], arcs: [], members: [] };
      state.timelineBook.scenes.push({
        scene_id,
        context_id: story.context_id,
        timeline_id: scene_id,
        volume_id: null,
        title,
        summary: null,
        type_code: null,
        archived: false,
        parts: [
          { part_id: scene_id, doc_id: chapter.doc_id, start: edge, end: edge },
        ],
      });
      sessionStorage.setItem("g75.patch", JSON.stringify(state));
      const ideas = JSON.parse(sessionStorage.getItem("lilikan.ideas"));
      ideas.uses[0].target_id = scene_id;
      sessionStorage.setItem("lilikan.ideas", JSON.stringify(ideas));
      return `/#/studio/${story.context_id}/${chapter.doc_id}`;
    },
    [STORY, "Hạnh tìm thấy lá thư"],
  );
  await page.goto("about:blank");
  await page.goto(chapterUrl);
  await expect(editor(page)).toBeVisible();
  await openPanel(page);
  await expect(cards(page)).toHaveCount(1);
  const line = cards(page).locator("[data-via-scene]");
  await expect(line).toHaveText("ở cảnh «Hạnh tìm thấy lá thư»");
  // Dòng phụ nằm dưới tên ý, trong khung thẻ.
  const [card, name, scene] = await Promise.all(
    [cards(page), cards(page).locator("b"), line].map((item) =>
      item.boundingBox(),
    ),
  );
  expect(scene.y).toBeGreaterThanOrEqual(name.y + name.height);
  expect(scene.x + scene.width).toBeLessThanOrEqual(card.x + card.width);
});

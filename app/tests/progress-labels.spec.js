// Nhãn và dấu ở Tiến độ, và câu báo Chương đã đăng (phiếu P-F57 phần 2 ca 4, 5, 6; phần 1 ca MD-351).
import { expect, test } from "@playwright/test";
import { installSampleHook } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const ROUTE = `/#/story/${STORY}?tab=progress`;

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const row = (page, name) =>
  page.getByRole("listitem").filter({ hasText: name });
const pills = (page, name) => row(page, name).locator(".state .pill");

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 5, 15, 0));
  await page.addInitScript(installSampleHook);
});

// Mỗi mục của `setup` là một Chương theo thứ tự kể: các nhãn đã đặt (cũ trước), các ngày đã đăng trong tháng 12.
async function open(page, setup) {
  await page.goto(ROUTE);
  await button(page, "Thêm nơi đăng").click();
  await dialog(page).getByRole("textbox").fill("Blog");
  await button(dialog(page), "Thêm").click();
  await expect(dialog(page)).toHaveCount(0);
  await page.evaluate(
    ({ story, setup }) => {
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const pub = Object.values(state.publications)[0];
      const chapters = state.chapters
        .filter((c) => c.story_id === story && !c.archived)
        .sort((a, b) => a.sort_key.localeCompare(b.sort_key));
      // Truyện mẫu có ít Chương: thêm cho đủ.
      while (chapters.length < setup.length) {
        const last = chapters.at(-1);
        const extra = {
          ...last,
          chapter_id: crypto.randomUUID(),
          chapter_no: last.chapter_no + 1,
          sort_key: `${last.sort_key}z`,
        };
        state.chapters.push(extra);
        chapters.push(extra);
      }
      state.marks = [];
      for (const [index, item] of setup.entries()) {
        const chapter = chapters[index];
        chapter.title = item.title;
        // Mỗi Chương một tài liệu riêng; `blank` là Chương chưa viết chữ nào.
        chapter.doc_id = crypto.randomUUID();
        state.docs[chapter.doc_id] = {
          title: item.title,
          revision_id: crypto.randomUUID(),
          blank_history: item.blank === true,
        };
        for (const [at, stage_code] of (item.stages ?? []).entries())
          state.marks.push({
            progress_id: crypto.randomUUID(),
            chapter_id: chapter.chapter_id,
            stage_code,
            doc_id: null,
            revision_id: null,
            revision_saved_utc_ms: null,
            confirmed_utc_ms: 1000 + at,
            revoked_utc_ms: null,
          });
        for (const [at, day] of (item.published ?? []).entries()) {
          const revision_id = crypto.randomUUID();
          ((pub.saves ??= {})[chapter.chapter_id] ??= []).unshift({
            revision_id,
            version_no: at + 1,
            saved_utc_ms: new Date(2026, 11, day, 9).getTime(),
          });
          pub.records.push({
            publication_id: crypto.randomUUID(),
            chapter_id: chapter.chapter_id,
            target_id: pub.targets[0].target_id,
            language_tag: "vi",
            record_kind: "publish",
            replaces_publication_id: null,
            published_utc_ms: new Date(2026, 11, day, 12).getTime(),
            local_day: Math.floor(Date.UTC(2026, 11, day) / 86400000),
            published_link: null,
            revision_id: item.unbound ? null : revision_id,
          });
        }
      }
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { story: STORY, setup },
  );
  await page.reload();
  await expect(page.getByRole("listitem").first()).toBeVisible();
}

test("P-F57 part 2 case 4: a chapter put back to writing says so and is not counted as edited", async ({
  page,
}) => {
  await open(page, [
    { title: "Viết lại", stages: ["edited", "writing"] },
    { title: "Giữ nguyên", stages: ["edited"] },
  ]);
  await expect(pills(page, "Viết lại")).toHaveText(["Đang viết"]);
  await expect(pills(page, "Giữ nguyên")).toHaveText(["Đã biên tập"]);
  await expect(page.locator(".counts")).toContainText("1 đã biên tập");
});

test("P-F57 part 2 case 5: a new draft of a published chapter shows its label and the published mark", async ({
  page,
}) => {
  await open(page, [
    { title: "Bản mới", stages: ["edited", "draft_done"], published: [1] },
    { title: "Chỉ nháp", stages: ["draft_done"] },
  ]);
  await expect(pills(page, "Bản mới")).toHaveText(["Xong nháp", "Đã đăng"]);
  // Lọc theo nhãn hay theo dấu đều ra Chương này.
  const filter = page.getByRole("combobox", { name: /^Nhãn/ });
  const names = page.getByRole("listitem").locator("b");
  await filter.click();
  await page.getByRole("option", { name: "Xong nháp", exact: true }).click();
  await expect(names).toHaveCount(2);
  await filter.click();
  await page.getByRole("option", { name: "Đã đăng", exact: true }).click();
  await expect(names).toHaveCount(1);
  await expect(names).toContainText("Bản mới");
});

test("P-F57 part 2 case 6: without a label, text means writing and an empty chapter is planned", async ({
  page,
}) => {
  await open(page, [
    { title: "Có chữ" },
    { title: "Trống trơn", blank: true },
    { title: "Chỉ có lần đăng", published: [1] },
  ]);
  await expect(pills(page, "Có chữ")).toHaveText(["Đang viết"]);
  await expect(pills(page, "Trống trơn")).toHaveText(["Dự kiến"]);
  await expect(pills(page, "Chỉ có lần đăng")).toHaveText(["Đã đăng"]);
});

test("P-F57 MD-351: recording again says the chapter is already out", async ({
  page,
}) => {
  await open(page, [
    { title: "Hai lần", published: [1, 3] },
    { title: "Chưa gắn", published: [2], unbound: true },
    { title: "Chưa đăng" },
  ]);
  await button(page, "Ghi lần đăng…").click();
  const box = dialog(page);
  const note = box.getByText("Ghi tiếp là bản cập nhật.");
  const pick = async (name) => {
    await box.getByRole("combobox", { name: /^Chương/ }).click();
    await page.getByRole("option", { name }).click();
  };
  await pick("Hai lần");
  await expect(note).toHaveText(
    "Đã đăng v2 ngày 03/12. Ghi tiếp là bản cập nhật.",
  );
  // Ghi bù một ngày trước lần gần nhất thì không phải bản cập nhật của lần đó.
  await box.getByRole("textbox", { name: /^Ngày đăng/ }).fill("02/12/2026");
  await expect(note).toHaveCount(0);
  await box.getByRole("textbox", { name: /^Ngày đăng/ }).fill("05/12/2026");
  await pick("Chưa gắn");
  await expect(note).toHaveText(
    "Đã đăng ngày 02/12. Ghi tiếp là bản cập nhật.",
  );
  await pick("Chưa đăng");
  await expect(note).toHaveCount(0);
  await button(box, "Hủy").click();
  await page.getByRole("tab", { name: "Lần đăng", exact: true }).click();
  await expect(pills(page, "Hai lần")).toHaveText([
    "03/12/2026 · Bản cập nhật",
    "01/12/2026 · Đã đăng",
  ]);
});

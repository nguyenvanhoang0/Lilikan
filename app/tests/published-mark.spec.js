// nhóm: progress, library, structure
// Dấu «Đã đăng» cạnh nhãn Chương ở trang Truyện và trang Quyển (phiếu P-F57 phần 2 ca 4, 5, 6): cùng chữ với Tiến độ.
import { expect, test } from "@playwright/test";
import { installSampleHook } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

// Ba Chương có chữ, cùng ở một chỗ: đã đăng rồi viết lại; đã biên tập rồi viết lại; chỉ có lần đăng.
async function seed(page, volume) {
  await page.goto("/#/library");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  return page.evaluate(
    ({ story, volume }) => {
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const home = state.stories.find((s) => s.story.story_id === story);
      const volumeId = volume ? home.volumes[0].volume_id : null;
      const base = state.chapters.find((c) => c.story_id === story);
      state.chapters = state.chapters.filter((c) => c.story_id !== story);
      state.marks = [];
      const target_id = crypto.randomUUID();
      const page = {
        targets: [{ target_id, name: "Blog", is_default: true }],
        readiness: [],
        untargeted: [],
        records: [],
      };
      (state.publications ??= {})[home.context_id] = page;
      const setup = [
        { title: "Bản mới", stages: ["edited", "draft_done"], published: true },
        { title: "Viết lại", stages: ["edited", "writing"] },
        { title: "Chỉ có lần đăng", stages: [], published: true },
      ];
      for (const [index, item] of setup.entries()) {
        const chapter_id = crypto.randomUUID();
        const doc_id = crypto.randomUUID();
        state.chapters.push({
          ...base,
          chapter_id,
          doc_id,
          chapter_no: index + 1,
          volume_id: volumeId,
          title: item.title,
          sort_key: `a${index}`,
          archived: false,
        });
        state.docs[doc_id] = {
          ...state.docs[base.doc_id],
          title: item.title,
          revision_id: crypto.randomUUID(),
          blank_history: false,
        };
        for (const [at, stage_code] of item.stages.entries())
          state.marks.push({
            progress_id: crypto.randomUUID(),
            chapter_id,
            stage_code,
            doc_id: null,
            revision_id: null,
            revision_saved_utc_ms: null,
            confirmed_utc_ms: 1000 + at,
            revoked_utc_ms: null,
          });
        if (item.published)
          page.records.push({
            publication_id: crypto.randomUUID(),
            chapter_id,
            target_id,
            language_tag: "vi",
            record_kind: "publish",
            replaces_publication_id: null,
            published_utc_ms: 1000,
            local_day: 0,
            published_link: null,
            revision_id: null,
          });
      }
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
      return volumeId;
    },
    { story: STORY, volume },
  );
}

for (const place of ["story", "volume"])
  test(`P-F57 part 2 case 4, 5, 6: the ${place} page shows the same label and published mark as progress`, async ({
    page,
  }) => {
    const volumeId = await seed(page, place === "volume");
    await page.goto(
      volumeId === null
        ? `/#/story/${STORY}`
        : `/#/story/${STORY}/volume/${volumeId}`,
    );
    await page.reload();
    const shown = (title) =>
      page
        .getByRole("listitem")
        .filter({ hasText: title })
        .locator("[data-stage]");
    await expect(shown("Bản mới")).toHaveText(/^\s*Xong nháp\s*Đã đăng\s*$/);
    await expect(shown("Viết lại")).toHaveText(/^\s*Đang viết\s*$/);
    // Chưa đặt nhãn mà đã đăng: chỉ một chữ «Đã đăng», như ở Tiến độ.
    await expect(shown("Chỉ có lần đăng")).toHaveText(/^\s*Đã đăng\s*$/);
  });

test("P-F57 part 2 case 5: an unread published mark is said and read again", async ({
  page,
}) => {
  await seed(page, false);
  await page.addInitScript(() =>
    globalThis.lilikanSample.faults.push({
      command: "pubStoryProgressGet",
      callNumber: 1,
      code: "db.busy",
    }),
  );
  await page.goto(`/#/story/${STORY}`);
  await page.reload();
  const row = page.getByRole("listitem").filter({ hasText: "Bản mới" });
  const alert = page.getByText("Chưa đọc được Chương nào đã đăng.");
  await expect(alert).toBeVisible();
  await expect(row.locator("[data-stage]")).toHaveText(/^\s*Xong nháp\s*$/);
  await page.getByRole("button", { name: "Thử lại", exact: true }).click();
  await expect(alert).toHaveCount(0);
  await expect(row.locator("[data-stage]")).toHaveText(/Đã đăng/);
  await expect(page.locator("body")).not.toBeFocused();
});

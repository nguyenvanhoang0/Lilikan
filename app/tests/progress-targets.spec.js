// nhóm: progress
// Hộp «Nơi đăng…» ở trang Tiến độ: đổi tên, thêm, đặt mặc định (phiếu P-F57, ca 5).
import { expect, test } from "@playwright/test";
import { groupHeads, pick, rows } from "./support/progress-list.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const ROUTE = `/#/story/${STORY}?tab=progress`;
const BLOG = "00000000-0000-4000-8000-0000000000b1";
const FORUM = "00000000-0000-4000-8000-0000000000b2";

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const place = (page, name) =>
  dialog(page).getByRole("listitem").filter({ hasText: name });
// Lệnh nằm ở ⋯ của từng nơi.
const more = (page, name) => button(dialog(page), `Thêm lệnh của ${name}`);
async function command(page, name, item) {
  await more(page, name).click();
  await page.getByRole("menuitem", { name: item, exact: true }).click();
}
const ipc = (page) => sampleIpc((fn, arg) => page.evaluate(fn, arg));
const requests = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 5, 15, 0));
  await page.addInitScript(installSampleHook);
});

// Hai nơi «Blog» (mặc định) và «Diễn đàn»; `ready` Chương sẵn sàng ở Blog, Chương đầu đã có một lần đăng ở đó.
async function open(page, ready = 0) {
  await page.goto(ROUTE);
  await button(page, "Thêm nơi đăng").click();
  await dialog(page).getByRole("textbox").fill("Blog");
  await button(dialog(page), "Thêm").click();
  await expect(dialog(page)).toHaveCount(0);
  await page.evaluate(
    ({ ready, STORY, BLOG, FORUM }) => {
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const page = Object.values(state.publications)[0];
      page.targets = [
        { target_id: BLOG, name: "Blog", is_default: true },
        { target_id: FORUM, name: "Diễn đàn", is_default: false },
      ];
      const chapters = state.chapters.filter(
        (c) => c.story_id === STORY && !c.archived,
      );
      // Mốc sẵn sàng cần Doc; dữ liệu mẫu chỉ có Doc ở vài Chương.
      for (const chapter of chapters) chapter.doc_id ??= crypto.randomUUID();
      page.saves = {};
      chapters.slice(0, ready).forEach(({ chapter_id }, index) => {
        const revision_id = `00000000-0000-4000-8000-0000000000c${index}`;
        page.saves[chapter_id] = [
          // Chương đã viết tiếp sau khi xác nhận.
          {
            revision_id: `00000000-0000-4000-8000-0000000000d${index}`,
            version_no: 2,
            saved_utc_ms: Date.now(),
          },
          { revision_id, version_no: 1, saved_utc_ms: Date.now() - 60_000 },
        ];
        page.readiness.push({
          progress_id: crypto.randomUUID(),
          chapter_id,
          target_id: BLOG,
          revision_id,
        });
      });
      page.records.push({
        publication_id: "00000000-0000-4000-8000-0000000000aa",
        chapter_id: chapters[0].chapter_id,
        target_id: BLOG,
        language_tag: "vi",
        record_kind: "publish",
        replaces_publication_id: null,
        published_utc_ms: new Date(2026, 11, 1, 12).getTime(),
        local_day: 20788,
        published_link: null,
        revision_id: null,
      });
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { ready, STORY, BLOG, FORUM },
  );
  await page.reload();
  await button(page, "Nơi đăng…").click();
}

test("P-F57 case 5: a renamed place keeps its records", async ({ page }) => {
  await open(page);
  await command(page, "Blog", "Đổi tên");
  const name = dialog(page).getByRole("textbox");
  await expect(name).toBeFocused();
  await expect(name).toHaveValue("Blog");
  await name.fill("Trang tác giả");
  await name.press("Enter");
  await expect(place(page, "Trang tác giả")).toContainText("Mặc định");
  await expect(more(page, "Trang tác giả")).toBeFocused();
  expect(await requests(page, "pubTargetRename")).toMatchObject([
    { target_id: BLOG, name: "Trang tác giả" },
  ]);
  await button(dialog(page), "Xong").click();
  await expect(button(page, "Nơi đăng…")).toBeFocused();
  await page.getByRole("tab", { name: "Lần đăng", exact: true }).click();
  await expect.poll(() => groupHeads(page)).toEqual([["Trang tác giả", 1]]);
});

test("P-F57 case 5: a place added from the list shows up in it", async ({
  page,
}) => {
  await open(page);
  await button(dialog(page), "Thêm nơi đăng…").click();
  await dialog(page).getByRole("textbox").fill("Bản tin");
  await dialog(page).getByRole("textbox").press("Enter");
  await expect(place(page, "Bản tin")).toHaveCount(1);
  await expect(dialog(page).getByRole("listitem")).toHaveCount(3);
});

test("P-F57 case 5: with nothing waiting, the default changes at once and old records stay", async ({
  page,
}) => {
  await open(page);
  await command(page, "Diễn đàn", "Đặt làm mặc định");
  await expect(place(page, "Diễn đàn")).toContainText("Mặc định");
  await expect(place(page, "Blog")).not.toContainText("Mặc định");
  expect(await requests(page, "pubTargetDefaultSet")).toMatchObject([
    { target_id: FORUM },
  ]);
  await button(dialog(page), "Xong").click();
  await page.getByRole("tab", { name: "Lần đăng", exact: true }).click();
  await expect.poll(() => groupHeads(page)).toEqual([["Blog", 1]]);
});

test("P-F57 case 5: waiting Chapters move to the new default once the author says so", async ({
  page,
}) => {
  await open(page, 2);
  await command(page, "Diễn đàn", "Đặt làm mặc định");
  await expect(dialog(page)).toContainText(
    "2 Chương đang sẵn sàng ở «Blog». Chuyển sang «Diễn đàn»?",
  );
  expect(await requests(page, "pubTargetDefaultSet")).toHaveLength(0);
  // Mất phản hồi giữa chừng: gửi lại đúng yêu cầu cũ, không tạo mốc thứ hai.
  await ipc(page).fail("pubReadinessConfirm", 2, "op.timeout", { after: true });
  await button(dialog(page), "Chuyển 2 Chương").click();
  await expect(place(page, "Diễn đàn")).toContainText("Mặc định");
  const sent = await requests(page, "pubReadinessConfirm");
  expect(new Set(sent.map((req) => req.op_id)).size).toBe(2);
  expect(sent.every((req) => req.target_id === FORUM)).toBe(true);
  // Đúng bản đã xác nhận ở nơi cũ, không phải bản viết sau đó.
  expect([...new Set(sent.map((req) => req.revision_id))]).toEqual([
    "00000000-0000-4000-8000-0000000000c0",
    "00000000-0000-4000-8000-0000000000c1",
  ]);
  await button(dialog(page), "Xong").click();
  await page.getByRole("tab", { name: "Kho sẵn sàng", exact: true }).click();
  await expect(rows(page)).toHaveCount(2);
  for (const item of await rows(page).all())
    await expect(await pick(page, item)).toContainText("Diễn đàn");
});

test("P-F57 case 5: waiting Chapters can stay where they are", async ({
  page,
}) => {
  await open(page, 1);
  await command(page, "Diễn đàn", "Đặt làm mặc định");
  await button(dialog(page), "Giữ ở «Blog»").click();
  await expect(place(page, "Diễn đàn")).toContainText("Mặc định");
  expect(await requests(page, "pubReadinessConfirm")).toHaveLength(0);
});

test("P-F57 case 5: a failed move keeps what is left and sends only that again", async ({
  page,
}) => {
  await open(page, 2);
  await command(page, "Diễn đàn", "Đặt làm mặc định");
  await ipc(page).fail("pubReadinessConfirm", 2, "db.disk_full");
  await button(dialog(page), "Chuyển 2 Chương").click();
  await expect(dialog(page).getByRole("alert")).toContainText(
    "Đã chuyển 1 trên 2 Chương.",
  );
  await button(dialog(page), "Thử lại").click();
  await expect(place(page, "Diễn đàn")).toContainText("Mặc định");
  await expect(dialog(page).getByRole("alert")).toHaveCount(0);
  const sent = await requests(page, "pubReadinessConfirm");
  expect(sent).toHaveLength(3);
  expect(sent[2].op_id).toBe(sent[1].op_id);
  expect(await requests(page, "pubTargetDefaultSet")).toHaveLength(1);
});

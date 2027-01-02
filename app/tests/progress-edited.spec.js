// nhóm: progress
// Chương đã sửa sau khi đăng, sau khi xác nhận; Truyện chỉ còn Chương ở Lưu trữ (phiếu P-F57).
import { expect, test } from "@playwright/test";
import {
  groupHeads,
  pick,
  reader,
  row,
  rows,
} from "./support/progress-list.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const ROUTE = `/#/story/${STORY}?tab=progress`;

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const tab = (page, name) => page.getByRole("tab", { name, exact: true });
const fact = (page, name) => row(page, name).locator(".fact");
const menu = (page) =>
  reader(page).getByRole("button", { name: /^Thêm lệnh của/ });
// `a` là bản cũ, `b` là bản đang viết của Chương thứ `index`.
const revision = (kind, index) =>
  `00000000-0000-4000-8000-00000000${kind}00${index}`;
const requests = async (page, command) =>
  (await sampleIpc((fn, arg) => page.evaluate(fn, arg)).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 5, 15, 0));
  await page.addInitScript(installSampleHook);
});

// Mỗi mục của `setup` là một Chương. `old` là bản v1 đã lưu, chữ đang viết là bản mới cùng phiên bản trừ khi có `same`;
// `tips` là số phiên bản. `published`, `ready`: đăng hay xác nhận bản cũ; `published: null` là chưa gắn bản.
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
      const target_id = pub.targets[0].target_id;
      const [first] = state.chapters.filter((c) => c.story_id === story);
      state.chapters = state.chapters.filter((c) => c.story_id !== story);
      state.marks = [];
      const id = (kind, index) =>
        `00000000-0000-4000-8000-00000000${kind}00${index}`;
      const text = (words) => ({
        type: "doc",
        content: [
          {
            type: "paragraph",
            attrs: { id: "00000000-0000-4000-8000-00000000a001" },
            content: [{ type: "text", text: words }],
          },
        ],
      });
      for (const [index, item] of setup.entries()) {
        const chapter_id = crypto.randomUUID();
        const doc_id = crypto.randomUUID();
        const old = id("a", index);
        const now = id("b", index);
        const at = (day) => new Date(2026, 11, day, 9).getTime();
        state.chapters.push({
          ...first,
          chapter_id,
          doc_id,
          title: item.title,
          chapter_no: index + 1,
          sort_key: String(index).padStart(3, "0"),
        });
        const version = (no, tip_revision_id) => ({
          version_id: id(no, index),
          version_no: no,
          label: null,
          source_revision_id: null,
          tip_revision_id,
          created_utc_ms: at(1),
        });
        const revision = (revision_id, no, day) => ({
          revision_id,
          version_id: id(no, index),
          parent_revision_id: null,
          save_kind: "auto",
          is_content_write: true,
          saved_utc_ms: at(day),
        });
        const two = item.tips === 2;
        const content = text(item.same ? "Chữ cũ." : "Chữ mới.");
        state.docs[doc_id] = {
          ...state.docs[first.doc_id],
          title: item.title,
          version_id: id(two ? 2 : 1, index),
          revision_id: now,
          content,
          versions: {
            list: {
              main_version_id: id(1, index),
              main_auto: true,
              working_revision_id: now,
              versions: two
                ? [version(1, old), version(2, now)]
                : [version(1, now)],
              revisions: [revision(old, 1, 1), revision(now, two ? 2 : 1, 4)],
              checkpoints: [],
              last_day: { day_points: [], latest_saves: [] },
              before_splits: [],
            },
            contents: { [old]: text("Chữ cũ."), [now]: content },
          },
        };
        for (const [n, stage_code] of (item.stages ?? []).entries())
          state.marks.push({
            progress_id: crypto.randomUUID(),
            chapter_id,
            stage_code,
            doc_id: null,
            revision_id: null,
            revision_saved_utc_ms: null,
            confirmed_utc_ms: 1000 + n,
            revoked_utc_ms: null,
          });
        if (item.published !== undefined)
          pub.records.push({
            publication_id: crypto.randomUUID(),
            chapter_id,
            target_id,
            language_tag: "vi",
            record_kind: "publish",
            replaces_publication_id: null,
            published_utc_ms: at(1),
            local_day: Math.floor(Date.UTC(2026, 11, 1) / 86400000),
            published_link: null,
            revision_id: item.published && old,
          });
        if (item.ready)
          pub.readiness.push({
            progress_id: crypto.randomUUID(),
            chapter_id,
            target_id,
            revision_id: old,
          });
      }
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { story: STORY, setup },
  );
  await page.reload();
  await expect(rows(page).first()).toBeVisible();
}

test("P-F57 part 2 case 3c: exactly the chapters edited after publishing are marked and filtered", async ({
  page,
}) => {
  await open(page, [
    { title: "Sửa một", published: true },
    { title: "Giữ nguyên", published: true, same: true },
    { title: "Chưa đăng", stages: ["edited"] },
    { title: "Sửa hai", published: true, stages: ["draft_done"] },
    { title: "Chưa gắn", published: null },
  ]);
  const words = "Đã đăng v1 · đã sửa sau khi đăng";
  await expect(fact(page, "Sửa một")).toHaveText(words);
  await expect(fact(page, "Sửa hai")).toHaveText(words);
  await expect(fact(page, "Giữ nguyên")).toHaveText("Đã đăng");
  await expect(await pick(page, "Sửa hai")).toContainText(
    "Bản đang viết đã sửa sau khi đăng.",
  );
  await expect(reader(page)).toContainText("Xong nháp · Đã đăng");
  // Không tính vào kho.
  await expect(page.locator(".counts")).not.toContainText("trong kho");

  await page.getByRole("radio", { name: "Đã sửa sau khi đăng" }).click();
  await expect(rows(page).locator(".name")).toHaveText(["Sửa một", "Sửa hai"]);

  // Ghi lần đăng mới cho bản đang viết thì hết dấu và rời lọc.
  await pick(page, "Sửa một");
  await button(reader(page), "Ghi lần đăng…").click();
  await button(dialog(page), "Ghi lần đăng").click();
  await expect(rows(page).locator(".name")).toHaveText(["Sửa hai"]);
  await page.evaluate(async () =>
    (
      await import("/src/lib/workspace/writing-session.ts")
    ).requestWindowClose(),
  );
  expect(
    (await requests(page, "pubRecordAdd"))[0].revisions[0].revision_id,
  ).toBe(revision("b", 0));
  await expect(rows(page).locator(".name")).toHaveText(["Sửa hai"]);
  await page.getByRole("radio", { name: "Mọi Chương" }).click();
  await expect(fact(page, "Sửa một")).toHaveText("Đã đăng");
});

test("P-F57 part 2 case 3d: an unbound record says it is not known, and can be bound there", async ({
  page,
}) => {
  await open(page, [{ title: "Chưa gắn", published: null }]);
  const detail = await pick(page, "Chưa gắn");
  await expect(detail).toContainText(
    "Chưa gắn bản nên chưa biết đã sửa hay chưa.",
  );
  await menu(page).click();
  const reopen = page.getByRole("menuitem", { name: "Mở bản đã đăng" });
  await expect(reopen).toBeDisabled();
  await expect(reopen).toContainText("Chưa gắn bản nên chưa mở được.");
  await page.keyboard.press("Escape");
  await button(detail, "Gắn bản…").click();
  await button(dialog(page), "Bổ sung bản").click();
  await expect(detail).not.toContainText("chưa biết");
  await expect(button(detail, "Gắn bản…")).toHaveCount(0);
});

test("P-F57 part 2 case 3b: the stock says what changed since and takes the new text", async ({
  page,
}) => {
  await open(page, [
    { title: "Viết thêm", ready: true },
    { title: "Nguyên vẹn", ready: true, same: true },
    {
      title: "Viết lại",
      ready: true,
      same: true,
      stages: ["edited", "writing"],
    },
    { title: "Hai bản", ready: true, tips: 2 },
  ]);
  await tab(page, "Kho sẵn sàng").click();
  await expect(fact(page, "Viết thêm")).toHaveText("Đã sửa sau khi xác nhận");
  await expect(fact(page, "Nguyên vẹn")).toHaveText("Bản v1");
  await expect(fact(page, "Viết lại")).toHaveText("Đang viết lại");
  // Số trong kho giữ cách đếm cũ.
  expect(await groupHeads(page)).toEqual([["Chưa đăng", 4]]);
  await expect(page.locator(".counts")).toContainText("4 trong kho");

  await pick(page, "Nguyên vẹn");
  await expect(
    reader(page).getByRole("button", { name: /^Xác nhận lại/ }),
  ).toHaveCount(0);
  // Nhiều phiên bản thì tác giả chọn bản, không đoán.
  await pick(page, "Hai bản");
  await button(reader(page), "Xác nhận lại bản mới…").click();
  await expect(dialog(page)).toContainText("Hai bản");
  await button(dialog(page), "Hủy").click();

  await pick(page, "Viết thêm");
  // Khung hẹp mà còn hai cột: ba nút vẫn nằm trong trang đọc, chữ tình trạng không bị ép thành cột. Thanh cuộn của trang
  // chiếm chỗ tùy máy, nên để dư so với ngưỡng 860 px của khung.
  await page.setViewportSize({ width: 1130, height: 800 });
  const state = reader(page).getByText("Bản đã xác nhận sẵn sàng");
  await expect(state).toBeVisible();
  const status = await state.boundingBox();
  const paper = await reader(page).boundingBox();
  expect(status.width).toBeGreaterThan(status.height);
  for (const name of [
    "Ghi lần đăng…",
    "Mở bản đã lưu",
    "Xác nhận lại bản mới",
  ]) {
    const box = await button(reader(page), name).boundingBox();
    expect(box.x, name).toBeGreaterThanOrEqual(paper.x);
    expect(box.x + box.width, name).toBeLessThanOrEqual(paper.x + paper.width);
  }
  await button(reader(page), "Xác nhận lại bản mới").click();
  await expect(fact(page, "Viết thêm")).toHaveText("Bản v1 · Đang ghi");
  await button(page, "Hoàn tác").click();
  await expect(fact(page, "Viết thêm")).toHaveText("Đã sửa sau khi xác nhận");
  await button(reader(page), "Xác nhận lại bản mới").click();
  await page.evaluate(async () =>
    (
      await import("/src/lib/workspace/writing-session.ts")
    ).requestWindowClose(),
  );
  await expect(fact(page, "Viết thêm")).toHaveText("Bản v1");
  expect(
    (await requests(page, "pubReadinessConfirm")).map((req) => req.revision_id),
  ).toEqual([revision("b", 0)]);
});

test("P-F57 part 2 case 3: an unbound publication still names the version waiting", async ({
  page,
}) => {
  await open(page, [{ title: "Chờ bản mới", published: null, ready: true }]);
  await expect(fact(page, "Chờ bản mới")).toHaveText(
    "Chưa gắn bản · v1 chờ đăng",
  );
});

// Ca người duyệt nêu ở vòng 1: cất Quyển duy nhất thì `chapters` rỗng mà lần đăng vẫn còn.
test("P-F57 part 2 case 7: a story with every chapter archived keeps its records", async ({
  page,
}) => {
  await open(page, [{ title: "Sẽ cất", published: true }]);
  await page.evaluate((story) => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const pub = Object.values(state.publications)[0];
    state.chapters = state.chapters.filter((c) => c.story_id !== story);
    Object.assign(pub.records[0], {
      published_link: "https://example.com/1",
      archived_chapter: { title: "Sẽ cất", chapter_no: 1, version_no: 1 },
    });
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  }, STORY);
  await page.reload();
  await expect(page.getByText("1 đã đăng, 1 ở Lưu trữ")).toBeVisible();
  await expect(
    page.getByText("Chưa có Chương trong phạm vi này."),
  ).toBeVisible();
  await tab(page, "Lần đăng").click();
  await expect(row(page, "Sẽ cất")).toContainText("Đang ở Lưu trữ");
  await expect(
    (await pick(page, "Sẽ cất")).getByRole("link", {
      name: "https://example.com/1",
    }),
  ).toBeVisible();
});

test("a story without chapters or records still starts from the first-use page", async ({
  page,
}) => {
  await open(page, [{ title: "Tạm" }]);
  await page.evaluate((story) => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    state.chapters = state.chapters.filter((c) => c.story_id !== story);
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  }, STORY);
  await page.reload();
  await expect(button(page, "Mở Truyện")).toBeVisible();
});

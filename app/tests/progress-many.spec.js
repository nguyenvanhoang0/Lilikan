// nhóm: progress
// Ghi nhiều Chương đã đăng một lượt và Hoàn tác cả lượt trên đường lệnh của app (phiếu P-F57, ca 4, 6b).
import { expect, test } from "@playwright/test";
import { choices, pick, rows } from "./support/progress-list.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const ROUTE = `/#/story/${STORY}?tab=progress`;
const NOW = new Date(2026, 11, 5, 15, 0);
const noon = (day) => new Date(2026, 11, day, 12).getTime();

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const preview = (page) =>
  dialog(page)
    .getByRole("list", { name: "Xem trước các lần đăng" })
    .getByRole("listitem");
const ipc = (page) => sampleIpc((fn, arg) => page.evaluate(fn, arg));
const requests = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(NOW);
  await page.addInitScript(installSampleHook);
});

// Bốn Chương đầu: hai Chương có bản trước 01/12, một Chương chỉ có bản sau, một Chương đã đăng.
async function open(page) {
  await page.goto(ROUTE);
  await button(page, "Thêm nơi đăng").click();
  await dialog(page).getByRole("textbox").fill("Blog");
  await button(dialog(page), "Thêm").click();
  await expect(dialog(page)).toHaveCount(0);
  const titles = await page.evaluate((story) => {
    const at = (day, hour) => new Date(2026, 11, day, hour).getTime();
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const page = Object.values(state.publications)[0];
    const list = state.chapters
      .filter((c) => !c.archived && c.story_id === story)
      .sort((a, b) => a.sort_key.localeCompare(b.sort_key));
    // Truyện mẫu có thể ít hơn bốn Chương: chép thêm từ Chương cuối.
    while (list.length < 4) {
      const last = list.at(-1);
      const copy = {
        ...last,
        chapter_id: crypto.randomUUID(),
        title: `Chép ${list.length}`,
        sort_key: `${last.sort_key}z`,
      };
      state.chapters.push(copy);
      list.push(copy);
    }
    const four = list.slice(0, 4);
    const save = (chapter, day, hour) => ({
      revision_id: `${chapter.title}-${day}`,
      version_no: 1,
      saved_utc_ms: at(day, hour),
    });
    for (const chapter of four) chapter.doc_id ??= Object.keys(state.docs)[0];
    page.saves = {
      [four[0].chapter_id]: [save(four[0], 5, 9), save(four[0], 1, 9)],
      [four[1].chapter_id]: [save(four[1], 4, 9)],
      [four[2].chapter_id]: [save(four[2], 1, 9)],
    };
    page.records.push({
      publication_id: crypto.randomUUID(),
      chapter_id: four[2].chapter_id,
      target_id: page.targets[0].target_id,
      language_tag: "vi",
      record_kind: "publish",
      replaces_publication_id: null,
      published_utc_ms: at(1, 12),
      local_day: 0,
      published_link: null,
      revision_id: null,
    });
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    return four.map((chapter) => chapter.title);
  }, STORY);
  await page.reload();
  return titles;
}

async function choose(page, field, title) {
  await dialog(page)
    .getByRole("combobox", { name: new RegExp(`^${field}`) })
    .click();
  await choices(page, new RegExp(title)).click();
}

async function openMany(page, titles) {
  await button(page, "Ghi nhiều Chương đã đăng…").click();
  await choose(page, "Từ Chương", titles[0]);
  await choose(page, "Đến Chương", titles[3]);
  await dialog(page).getByLabel("Ngày đăng").fill("01/12/2026");
}

test("P-F57 case 4: a range is previewed and recorded at once", async ({
  page,
}) => {
  const titles = await open(page);
  await openMany(page, titles);
  await expect(preview(page)).toHaveCount(3);
  await expect(preview(page).nth(0)).toContainText("v1, 01/12 09:00");
  await expect(preview(page).nth(1)).toContainText("Chưa rõ bản");
  await expect(dialog(page).getByRole("status")).toContainText(titles[2]);

  // Cả danh sách, rồi đổi riêng một Chương.
  await button(dialog(page), "Để cả danh sách «Chưa rõ bản»").click();
  await expect(preview(page).nth(0)).toContainText("Chưa rõ bản");
  await button(dialog(page), "Chọn bản theo ngày đăng").click();
  await preview(page).nth(1).getByRole("combobox").click();
  await choices(page, "v1, 04/12 09:00").click();

  await button(dialog(page), "Ghi 3 lần đăng").click();
  await expect(page.getByRole("status")).toContainText(
    "Đã ghi 3 lần đăng ở Blog.",
  );
  await expect
    .poll(async () => (await requests(page, "pubRecordAddMany")).length)
    .toBe(1);
  const [sent] = await requests(page, "pubRecordAddMany");
  expect(sent.items.map((item) => item.date.published_utc_ms)).toEqual([
    noon(1),
    noon(1),
    noon(1),
  ]);
  expect(
    sent.items.slice(0, 2).map((item) => item.revisions[0]?.revision_id),
  ).toEqual([`${titles[0]}-1`, `${titles[1]}-4`]);

  await button(page, "Hoàn tác cả lượt").click();
  await expect
    .poll(async () => (await requests(page, "pubRecordVoid"))[0]?.pick)
    .toEqual({ kind: "batch", id: sent.op_id });
  await page.getByRole("tab", { name: "Lần đăng", exact: true }).click();
  await expect(rows(page)).toHaveCount(1);
});

test("P-F57 case 4: a pace spreads the days and stops at today", async ({
  page,
}) => {
  const titles = await open(page);
  await openMany(page, titles);
  await dialog(page).getByRole("radio", { name: "Đăng theo nhịp" }).click();
  const pace = dialog(page).getByLabel("Số ngày giữa hai Chương");
  await pace.fill("3");
  await expect(dialog(page)).toContainText("có Chương rơi vào sau hôm nay");
  await button(dialog(page), "Ghi 3 lần đăng").click();
  await expect(pace).toBeFocused();
  await pace.fill("2");
  await expect(preview(page).nth(2)).toContainText("05/12/2026");
  await pace.press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  await expect
    .poll(async () =>
      (await requests(page, "pubRecordAddMany"))[0]?.items.map(
        (item) => item.date.published_utc_ms,
      ),
    )
    .toEqual([noon(1), noon(3), NOW.getTime()]);
});

test("P-F57 case 6: a lost reply sends the same batch again", async ({
  page,
}) => {
  const titles = await open(page);
  await ipc(page).fail("pubRecordAddMany", 1, "op.timeout", { after: true });
  await openMany(page, titles);
  await button(dialog(page), "Ghi 3 lần đăng").click();
  await expect
    .poll(async () => (await requests(page, "pubRecordAddMany")).length)
    .toBe(2);
  const [first, again] = await requests(page, "pubRecordAddMany");
  expect(again).toEqual(first);
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(button(page, "Hoàn tác cả lượt")).toBeVisible();
});

for (const code of ["db.disk_full", "op.timeout"])
  test(`P-F57 case 6: a batch written by «Thử lại» after ${code} can still be undone`, async ({
    page,
  }) => {
    const titles = await open(page);
    for (const call of [1, 2])
      await ipc(page).fail("pubRecordAddMany", call, code);
    await openMany(page, titles);
    await button(dialog(page), "Ghi 3 lần đăng").click();
    const alert = page.getByRole("alert");
    await expect(alert).toBeVisible();
    // Chưa ghi được gì thì không nói «Đã ghi».
    await expect(page.getByText("Đã ghi 3 lần đăng")).toHaveCount(0);
    await button(alert, "Thử lại").click();
    await expect(page.getByText("Đã ghi 3 lần đăng ở Blog.")).toBeVisible();
    await button(page, "Hoàn tác cả lượt").click();
    const [sent] = await requests(page, "pubRecordAddMany");
    await expect
      .poll(async () => (await requests(page, "pubRecordVoid"))[0]?.pick)
      .toEqual({ kind: "batch", id: sent.op_id });
  });

// Kề bên: Thử lại mà lõi từ chối hẳn thì lượt không còn, không có gì để hoàn tác.
test("P-F57 case 6: a batch refused on «Thử lại» leaves nothing to undo", async ({
  page,
}) => {
  const titles = await open(page);
  for (const [call, code] of [
    [1, "db.disk_full"],
    [2, "db.disk_full"],
    [3, "input.invalid"],
  ])
    await ipc(page).fail("pubRecordAddMany", call, code);
  await openMany(page, titles);
  await button(dialog(page), "Ghi 3 lần đăng").click();
  const alert = page.getByRole("alert");
  await button(alert, "Thử lại").click();
  await button(alert, "Tiếp tục").click();
  await expect(alert).toHaveCount(0);
  await expect(button(page, "Ghi nhiều Chương đã đăng…")).toBeEnabled();
  await expect(button(page, "Hoàn tác cả lượt")).toHaveCount(0);
});

test("P-F57 case 6b: a batch changed since is not half undone", async ({
  page,
}) => {
  const titles = await open(page);
  await openMany(page, titles);
  await button(dialog(page), "Ghi 3 lần đăng").click();
  await page.getByRole("tab", { name: "Lần đăng", exact: true }).click();
  await pick(page, titles[1]);
  await page
    .getByRole("button", { name: new RegExp(`^Thêm lệnh của .*${titles[1]}`) })
    .click();
  await page
    .getByRole("menuitem", { name: "Sửa ngày, liên kết, bản…" })
    .click();
  await dialog(page).getByLabel("Ngày đăng").fill("02/12/2026");
  await button(dialog(page), "Lưu").click();
  await button(page, "Hoàn tác cả lượt").click();
  const notice = page
    .getByRole("status")
    .filter({ hasText: "Chưa bỏ lần ghi nào" });
  await expect(notice).toContainText(titles[1]);
  await expect(notice).not.toContainText(titles[0]);
  expect(await requests(page, "pubRecordVoid")).toEqual([]);
});

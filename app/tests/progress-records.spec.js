// nhóm: progress
// Ghi lần đăng đúng bản, sửa và bỏ lần ghi nhầm trên đường lệnh của app (phiếu P-F57).
import { expect, test } from "@playwright/test";
import { choices, pick, reader, row, rows } from "./support/progress-list.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const ROUTE = `/#/story/${STORY}?tab=progress`;
const CHAPTER = /Cầu Bến Gió/;
const NOW = new Date(2026, 11, 5, 15, 0);

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const versions = (page) =>
  dialog(page).getByRole("combobox", { name: /^Bản đã lưu/ });
const ipc = (page) => sampleIpc((fn, arg) => page.evaluate(fn, arg));
const flushed = (page) =>
  page.evaluate(async () =>
    (
      await import("/src/lib/workspace/writing-session.ts")
    ).requestWindowClose(),
  );
const requests = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(NOW);
  await page.addInitScript(installSampleHook);
});

// Ba mốc: trưa và tối 01/12, sáng 05/12. `confirmed` là mốc đã xác nhận sẵn sàng.
async function open(page, { confirmed, record } = {}) {
  await page.goto(ROUTE);
  await button(page, "Thêm nơi đăng").click();
  await dialog(page).getByRole("textbox").fill("Blog");
  await button(dialog(page), "Thêm").click();
  await expect(dialog(page)).toHaveCount(0);
  await page.evaluate(
    ({ confirmed, record }) => {
      const at = (day, hour, minute) =>
        new Date(2026, 11, day, hour, minute).getTime();
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const publications = Object.values(state.publications)[0];
      const chapter = state.chapters.find((c) => c.title === "Cầu Bến Gió");
      const target_id = publications.targets[0].target_id;
      const { chapter_id } = chapter;
      const saves = [
        ["new", at(5, 9, 0)],
        ["night", at(1, 21, 40)],
        ["noon", at(1, 12, 0)],
      ].map(([id, saved_utc_ms]) => ({
        revision_id: id,
        version_no: 1,
        saved_utc_ms,
      }));
      publications.saves = { [chapter_id]: saves };
      if (confirmed)
        publications.readiness.push({
          progress_id: crypto.randomUUID(),
          chapter_id,
          target_id,
          revision_id: confirmed,
        });
      if (record !== undefined)
        publications.records.push({
          publication_id: "00000000-0000-4000-8000-0000000000aa",
          chapter_id,
          target_id,
          language_tag: "vi",
          record_kind: "publish",
          replaces_publication_id: null,
          published_utc_ms: at(1, 12, 0),
          local_day: 0,
          published_link: "https://example.com/1",
          revision_id: record,
        });
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { confirmed, record },
  );
  await page.reload();
}

async function startRecord(page) {
  await button(page, "Ghi lần đăng…").click();
  await dialog(page)
    .getByRole("combobox", { name: /Chương/ })
    .click();
  await choices(page, CHAPTER).click();
}

async function openRecords(page) {
  await page.getByRole("tab", { name: "Lần đăng", exact: true }).click();
  return row(page, CHAPTER);
}

async function command(page, name) {
  await pick(page, row(page, CHAPTER).first());
  await page.getByRole("button", { name: /^Thêm lệnh của .*Bến Gió/ }).click();
  await page.getByRole("menuitem", { name }).click();
}

test("P-F57 case 1, 2: the day picks the version until the author does", async ({
  page,
}) => {
  await open(page);
  await startRecord(page);
  await expect(versions(page)).toContainText("v1, 05/12 09:00");
  const day = dialog(page).getByLabel("Ngày đăng");
  await day.fill("01/12/2026");
  await expect(versions(page)).toContainText("v1, 01/12 21:40");
  await versions(page).click();
  await expect(choices(page)).toHaveText([
    /v1, 05\/12 09:00/,
    /v1, 01\/12 21:40/,
    /v1, 01\/12 12:00/,
    /Chưa rõ bản/,
  ]);
  await choices(page, "v1, 05/12 09:00").click();
  const late = dialog(page).getByText("Bản này sửa sau ngày 01/12");
  await expect(late).toBeVisible();
  await day.fill("02/12/2026");
  await expect(versions(page)).toContainText("v1, 05/12 09:00");
  await day.fill("05/12/2026");
  await expect(late).toHaveCount(0);
  await day.fill("01/12/2026");
  await button(dialog(page), "Ghi lần đăng").click();
  expect(await flushed(page)).toBe(true);
  const [sent] = await requests(page, "pubRecordAdd");
  expect(sent.revisions).toMatchObject([{ revision_id: "new" }]);
});

test("P-F57 case 2b: the confirmed version is preselected", async ({
  page,
}) => {
  await open(page, { confirmed: "night" });
  await page.getByRole("tab", { name: "Kho sẵn sàng" }).click();
  await button(await pick(page, rows(page).first()), "Ghi lần đăng…").click();
  await expect(versions(page)).toContainText(
    "v1, 01/12 21:40 · đã xác nhận sẵn sàng",
  );
  await button(dialog(page), "Ghi lần đăng").click();
  expect(await flushed(page)).toBe(true);
  const [sent] = await requests(page, "pubRecordAdd");
  expect(sent.revisions).toMatchObject([{ revision_id: "night" }]);
});

test("P-F57 case 4b: an unknown version is recorded, then bound", async ({
  page,
}) => {
  await open(page);
  await startRecord(page);
  await dialog(page).getByLabel("Ngày đăng").fill("30/11/2026");
  await expect(versions(page)).toContainText("Chưa rõ bản");
  await button(dialog(page), "Ghi lần đăng").click();
  expect(await flushed(page)).toBe(true);
  expect((await requests(page, "pubRecordAdd"))[0].revisions).toEqual([]);

  const listed = await openRecords(page);
  await expect(listed).toContainText("Đã đăng 30/11 · chưa gắn bản");
  await pick(page, listed);
  await button(reader(page), "Gắn bản…").click();
  await versions(page).click();
  await choices(page, "v1, 01/12 12:00").click();
  await button(dialog(page), "Bổ sung bản").click();
  await expect(listed).toContainText("30/11/2026 · Đã đăng");
  expect(await flushed(page)).toBe(true);
  const [bound] = await requests(page, "pubRecordBind");
  expect(bound.revisions).toMatchObject([{ revision_id: "noon" }]);
});

test("P-F57 case 3: only what changed is sent when a record is edited", async ({
  page,
}) => {
  await open(page, { record: "night" });
  const listed = await openRecords(page);
  await command(page, "Sửa ngày, liên kết, bản…");
  await expect(versions(page)).toContainText("v1, 01/12 21:40");
  await dialog(page).getByLabel("Liên kết").fill("https://example.com/2");
  await button(dialog(page), "Lưu").click();
  expect(await flushed(page)).toBe(true);
  await command(page, "Sửa ngày, liên kết, bản…");
  await dialog(page).getByLabel("Ngày đăng").fill("02/12/2026");
  await versions(page).click();
  await choices(page, "Chưa rõ bản").click();
  await button(dialog(page), "Lưu").click();
  await expect(listed).toContainText("Đã đăng 02/12 · chưa gắn bản");
  expect(await flushed(page)).toBe(true);
  const [link, day] = await requests(page, "pubRecordUpdate");
  expect(link).toEqual({
    op_id: link.op_id,
    publication_id: "00000000-0000-4000-8000-0000000000aa",
    published_link: "https://example.com/2",
  });
  expect(day.revisions).toEqual([]);
  expect(day.date.published_utc_ms).toBe(new Date(2026, 11, 2, 12).getTime());
  // Không đổi gì thì không gửi.
  await command(page, "Sửa ngày, liên kết, bản…");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page)).toHaveCount(0);
  expect(await flushed(page)).toBe(true);
  expect(await requests(page, "pubRecordUpdate")).toHaveLength(2);
});

test("P-F57 case 3, 6: a mistaken record is dropped after asking", async ({
  page,
}) => {
  await open(page, { record: "night" });
  const listed = await openRecords(page);
  await command(page, "Bỏ lần ghi nhầm…");
  await expect(dialog(page)).toContainText("Bài ở nơi đăng không bị gỡ.");
  await button(dialog(page), "Hủy").click();
  await expect(listed).toHaveCount(1);
  await command(page, "Bỏ lần ghi nhầm…");
  await button(dialog(page), "Bỏ lần ghi").click();
  await expect(listed).toHaveCount(0);
  await button(page, "Hoàn tác").click();
  await expect(listed).toHaveCount(1);

  // Lõi đã bỏ mà mất phản hồi: gửi lại đúng yêu cầu, không thành lỗi.
  await ipc(page).fail("pubRecordVoid", 1, "op.timeout", { after: true });
  await command(page, "Bỏ lần ghi nhầm…");
  await button(dialog(page), "Bỏ lần ghi").click();
  expect(await flushed(page)).toBe(true);
  const [first, again, ...more] = await requests(page, "pubRecordVoid");
  expect(again).toEqual(first);
  expect(more).toEqual([]);
  await expect(listed).toHaveCount(0);
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("P-F57 part 2 case 1: levels with nothing are left out", async ({
  page,
}) => {
  await open(page, { confirmed: "night" });
  await expect(page.locator(".counts span")).toHaveText([
    "1 xong nháp",
    "1 đã biên tập",
    "1 trong kho",
  ]);
});

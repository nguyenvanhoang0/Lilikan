// nhóm: journey
import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Nghiệm thu P-F49 trên trang Hành trình viết: quay lại sau khi nghỉ, phiên đủ bài, ghi chú, lỗi theo từng mục.
const w = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const [first, second] = w.act_sessions;
const story = w.stories[0].story_id;
const url = "/#/p/journey?story=" + story;
const FIRST = "00000000-0000-0000-0000-000000000014";

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const panel = (page) => page.getByRole("tabpanel");
const tab = (page, name) => page.getByRole("tab", { name, exact: true });
const rows = (page) => panel(page).locator("[data-session]");
const period = (page) => page.getByRole("group", { name: "Kỳ" });
const scope = async (page, name) => {
  await page.getByRole("combobox", { name: "Phạm vi" }).click();
  await page.getByRole("option", { name, exact: true }).click();
};
const faults = (page, items) =>
  page.addInitScript((list) => {
    globalThis.lilikanSample.faults.push(...list);
  }, items);

const at = (month, day, hour, minute, year = 2026) =>
  new Date(year, month - 1, day, hour, minute).getTime();
const doc = (doc_id, story_id = story, words = 10) => ({
  doc_id,
  story_id,
  words,
  active_ms: 60_000,
});
const session = (extra = {}) => ({
  session_id: first.session_id,
  local_day: "2026-12-01",
  started_utc_ms: at(12, 1, 19, 10),
  ended_utc_ms: at(12, 1, 21, 8),
  open: false,
  end_estimated: false,
  active_ms: 118 * 60_000,
  total_active_ms: 118 * 60_000,
  scope_id: story,
  doc_id: FIRST,
  targets: [],
  docs: [doc(FIRST)],
  note_count: 0,
  ...extra,
});
const listed = (sessions, extra = {}) => ({
  sessions,
  nearest_before_day: null,
  nearest_after_day: null,
  ...extra,
});
const sessionsAre = (page, ...pages) =>
  faults(
    page,
    pages.map((replace, index) => ({
      command: "jourSessionList",
      callNumber: index + 1,
      replace,
    })),
  );

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
  await page.clock.setFixedTime(new Date(2026, 11, 1, 12));
});

test("case 1, 2: after three weeks away the journal leads to the last session", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date(2026, 11, 26, 9));
  await page.goto(url);
  await expect(panel(page)).toContainText(
    "Kỳ này không có phiên. Lần viết gần nhất: 05/12.",
  );
  await expect(panel(page)).not.toContainText("Chưa có phiên được ghi.");
  const later = button(period(page), "Bảy ngày sau");
  await expect(period(page)).toContainText("20–26/12");
  await expect(later).toHaveAttribute("aria-disabled", "true");

  await button(page, "Xem 29/11–05/12").click();
  await expect(rows(page)).toHaveCount(10);
  await expect(period(page)).toContainText("29/11–05/12");
  // Nút vừa bấm đã biến mất cùng câu.
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();

  // Giữ kỳ khi đổi phạm vi và mục.
  await scope(page, "Tất cả");
  await tab(page, "Sản lượng").click();
  await expect(period(page)).toContainText("29/11–05/12");
  await tab(page, "Phiên").click();
  await expect(rows(page)).toHaveCount(10);

  for (const label of ["06–12/12", "13–19/12", "20–26/12"]) {
    await later.click();
    await expect(period(page)).toContainText(label);
  }
  // Tới hôm nay: nút mờ nhưng vẫn giữ tiêu điểm.
  await expect(later).toHaveAttribute("aria-disabled", "true");
  await expect(later).toBeFocused();
  await later.click({ force: true });
  await expect(period(page)).toContainText("20–26/12");
  await button(period(page), "Bảy ngày trước").click();
  await expect(period(page)).toContainText("13–19/12");
});

test("case 3: only a journal without any session says so", async ({ page }) => {
  // Truyện chưa có phiên, nhưng nhật ký có phiên ở nơi khác.
  await sessionsAre(page, listed([]), listed([session()]));
  await page.goto(url);
  await expect(panel(page)).toContainText(
    "Chưa có dữ liệu cho phạm vi và kỳ này.",
  );
  await expect(panel(page)).not.toContainText("Chưa có phiên được ghi.");
  // Đang ở phạm vi mặc định: chỉ có lối về, không mời đặt lại bộ lọc.
  await expect(button(panel(page), "Quay lại Truyện")).toBeVisible();
  await expect(button(page, "Đặt lại bộ lọc")).toHaveCount(0);
});

test("case 4, 6: a session names its docs, and a name opens that doc", async ({
  page,
}) => {
  const draft = w.docs.find((item) => item.title === "Ghi chép về Bến Gió");
  const gone = "00000000-0000-0000-0000-0000000000ff";
  const archived = "00000000-0000-0000-0000-0000000000fd";
  await faults(page, [
    {
      command: "libDocPlaceGet",
      match: { doc_id: archived },
      code: "notfound.archived",
    },
    {
      command: "libDocPlaceGet",
      match: { doc_id: "b" },
      code: "db.busy",
    },
  ]);
  await sessionsAre(
    page,
    listed([
      // Bài đổi nơi giữa phiên có hai mục cùng ID.
      session({
        docs: [
          doc(draft.doc_id, null),
          doc(FIRST),
          doc(draft.doc_id),
          doc(gone),
        ],
      }),
      session({
        session_id: second.session_id,
        started_utc_ms: at(12, 1, 10, 0),
        ended_utc_ms: at(12, 1, 10, 30),
        docs: [doc(FIRST), doc(archived), doc("b"), doc("c"), doc("d")],
      }),
    ]),
  );
  await page.goto(url);
  await expect(rows(page)).toHaveCount(2);
  const names = rows(page).first().locator("button.link");
  await expect(names).toHaveCount(2);
  await expect(names.first()).toHaveText("Bản thảo · Ghi chép về Bến Gió");
  await expect(names.last()).toHaveText("Chương 1");
  await expect(names.last()).toHaveAttribute("title", /^Chương 1 · /);
  await expect(rows(page).first()).toContainText("Bài đã dời đi hoặc đã xóa");
  // Mục thứ hai của cùng một bài không được đếm thành bài khác.
  await expect(rows(page).first()).not.toContainText("bài khác");
  await expect(rows(page).first()).toContainText("118 phút");
  await expect(rows(page).last()).toContainText(
    /Bài đang ở Lưu trữ, Chưa đọc được tên bài\s+và 2 bài khác/,
  );

  // Bài vừa vào Lưu trữ từ nơi khác: nói rõ, không mở.
  const toast = page.locator("[data-toast]");
  await ipc(page).fail("libDocPlaceGet", undefined, "notfound.archived");
  await ipc(page).fail("libDocPlaceGet", undefined, "notfound.object");
  await names.last().click();
  await expect(toast).toContainText("bài đang ở Lưu trữ.");
  await expect(button(toast, "Xem trong Lưu trữ")).toBeVisible();
  for (let n = 0; n < 2; n += 1)
    await ipc(page).fail("libDocPlaceGet", undefined, "notfound.object");
  await names.last().click();
  await expect(toast).toContainText("đã dời sang Truyện khác hoặc đã xóa.");
  await expect(page).toHaveURL(/#\/p\/journey/);
  await names.last().click();
  await expect(page).toHaveURL(new RegExp("#/studio/.*" + FIRST));
});

test("case 4: a name that failed to read is read again with the next period", async ({
  page,
}) => {
  const away = "00000000-0000-0000-0000-0000000000fc";
  await faults(page, [
    {
      command: "libDocPlaceGet",
      match: { doc_id: away },
      code: "db.busy",
    },
  ]);
  const same = listed([session({ docs: [doc(away)] })]);
  await sessionsAre(page, same, same);
  await page.goto(url);
  await expect(rows(page)).toContainText("Chưa đọc được tên bài");
  // Lượt đọc sau biết bài đã mất: câu «chưa đọc được» phải nhường chỗ.
  await button(period(page), "Bảy ngày trước").click();
  await expect(rows(page)).toContainText("Bài đã dời đi hoặc đã xóa");
  await expect(rows(page)).not.toContainText("Chưa đọc được tên bài");
});

test("case 5: a volume is filtered by the core", async ({ page }) => {
  await page.goto(url);
  await expect(rows(page)).toHaveCount(2);
  // Phiên bắt đầu ở bài khác mà có sửa bài của Quyển: lõi trả thì màn hiện, với phút trong Quyển.
  await page.evaluate(
    (replace) =>
      globalThis.lilikanSample.faults.push({
        command: "jourSessionList",
        replace,
      }),
    listed([
      session({
        doc_id: "00000000-0000-0000-0000-0000000000fe",
        active_ms: 7 * 60_000,
      }),
    ]),
  );
  await page.getByRole("combobox", { name: "Phạm vi" }).click();
  await page.getByRole("option", { name: /^Quyển 1/ }).click();
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("7 phút");
  expect((await calls(page, "jourSessionList")).at(-1).filter).toEqual({
    volume: w.volumes[0].volume_id,
  });
});

test("case 7, 17, 19: times of open, overnight and last year's sessions", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date(2027, 0, 3, 9));
  const row = (no, extra) => session({ session_id: String(no), ...extra });
  await sessionsAre(
    page,
    listed([
      row(1, {
        started_utc_ms: at(1, 2, 8, 0, 2027),
        ended_utc_ms: at(1, 2, 8, 5, 2027),
      }),
      row(2, {
        started_utc_ms: at(1, 1, 19, 10, 2027),
        ended_utc_ms: null,
        open: true,
        active_ms: 12 * 60_000,
      }),
      row(3, {
        started_utc_ms: at(12, 30, 23, 48),
        ended_utc_ms: at(12, 31, 0, 13),
        end_estimated: true,
      }),
      row(4, { started_utc_ms: at(12, 30, 9, 0), ended_utc_ms: null }),
    ]),
  );
  for (const width of [1440, 1100]) {
    await page.setViewportSize({ width, height: 900 });
    await page.goto(url);
    const times = rows(page).locator(".day");
    if (width === 1440) {
      await expect(times).toHaveText([
        "Đang viết · từ 19:10",
        "02/01 · 08:00–08:05",
        "30/12 · 23:48–~00:13 hôm sau",
        "Đang viết · từ 09:00",
      ]);
      await expect(rows(page).first()).toContainText("12 phút");
      // Hai đầu khác năm thì cả hai đầu ghi năm.
      await expect(period(page)).toContainText("28/12/2026–03/01/2027");
      const size = await times.evaluateAll((nodes) =>
        nodes.map((node) => ({
          lines: Math.round(
            node.getBoundingClientRect().height /
              parseFloat(getComputedStyle(node).lineHeight),
          ),
          spill: node.scrollWidth - node.clientWidth,
        })),
      );
      for (const { lines, spill } of size) {
        expect(lines).toBe(1);
        expect(spill).toBeLessThanOrEqual(0);
      }
      await button(period(page), "Bảy ngày trước").click();
      await expect(period(page)).toContainText("21–27/12");
      await expect(period(page)).not.toContainText("2026");
    }
  }
});

// Phông dự phòng của máy rộng hẹp khác nhau: giãn chữ để thử đúng một bề rộng ở mọi máy.
for (const [font, spacing] of [
  ["narrow", "-0.5px"],
  ["wide", "1px"],
  ["very wide", "3px"],
])
  for (const width of [1440, 1100])
    test(`case 17: session times fit at ${width} px in a ${font} font`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: 900 });
      await page.clock.setFixedTime(new Date(2027, 0, 3, 9));
      const row = (no, extra) => session({ session_id: String(no), ...extra });
      await sessionsAre(
        page,
        listed([
          row(1, {
            started_utc_ms: at(1, 2, 8, 0, 2027),
            ended_utc_ms: at(1, 2, 8, 5, 2027),
          }),
          row(2, {
            started_utc_ms: at(12, 30, 23, 48),
            ended_utc_ms: at(12, 31, 0, 13),
            end_estimated: true,
          }),
          row(3, {
            started_utc_ms: at(12, 28, 23, 48),
            ended_utc_ms: at(12, 30, 0, 13),
            end_estimated: true,
          }),
        ]),
      );
      await page.goto(url);
      await expect(rows(page)).toHaveCount(3);
      await page.addStyleTag({
        content: `[data-session] > .day { letter-spacing: ${spacing} }`,
      });
      const size = await rows(page).evaluateAll((nodes) =>
        nodes.map((node) => {
          const [time, text, number] = node.children;
          const edge = (item) => item.getBoundingClientRect();
          return {
            spill: time.scrollWidth - time.clientWidth,
            oneLine:
              edge(time).height <
              1.5 * parseFloat(getComputedStyle(time).lineHeight),
            time: edge(time).width,
            left: edge(text).left,
            inOrder:
              edge(time).right <= edge(text).left &&
              edge(text).right <= edge(number).left,
            row: node.scrollWidth - node.clientWidth,
          };
        }),
      );
      for (const item of size) {
        expect(item).toMatchObject({ oneLine: true, inOrder: true });
        expect(item.spill).toBeLessThanOrEqual(0);
        expect(item.row).toBeLessThanOrEqual(0);
        expect(item.time).toBeGreaterThanOrEqual(192);
        // Cột tên bài thẳng hàng giữa các hàng.
        expect(item.left).toBe(size[0].left);
      }
    });

test("case 8, 8b: a note is added, edited, deleted and brought back as it was", async ({
  page,
}) => {
  await page.goto(url);
  const row = rows(page).first();
  const add = row.getByRole("button", { name: /^Thêm ghi chú…/ });
  const id = await row.getAttribute("data-session");
  await add.click();
  const field = page.getByLabel("Ghi chú của phiên", { exact: true }).last();
  await expect(field).toBeFocused();
  await button(page, "Lưu ghi chú").click();
  await expect(row).toContainText("Nhập ghi chú.");
  await field.fill("mai cho Hạnh phát hiện lá thư");

  // Mất phản hồi sau khi lõi đã ghi: gửi lại đúng lượt đó.
  await ipc(page).fail("jourNoteAdd", 1, "internal.bug", { after: true });
  await page.keyboard.press("Enter");
  await expect(row.getByRole("alert")).toBeVisible();
  await expect(field).toBeDisabled();
  await expect(button(row, "Thử lại")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(row.locator("[data-note]")).toHaveCount(1);
  await expect(add).toBeFocused();
  const added = await calls(page, "jourNoteAdd");
  expect(added).toHaveLength(2);
  expect(added[1]).toEqual(added[0]);

  await row.getByRole("button", { name: /^Sửa ghi chú/ }).click();
  await field.fill("mai cho Hạnh tìm thấy lá thư");
  await page.keyboard.press("Enter");
  await expect(row.locator("[data-note]")).toContainText("tìm thấy");
  await expect(row.getByRole("button", { name: /^Sửa ghi chú/ })).toBeFocused();

  const before = (
    await page.evaluate(
      () => JSON.parse(sessionStorage.getItem("lilikan.sample")).sessionNotes,
    )
  )[id].notes[0];
  await page.clock.setFixedTime(new Date(2026, 11, 1, 18));
  // Lượt xóa đã xong mà mất phản hồi: gửi lại gặp `notfound.object` thì coi là đã xóa.
  await ipc(page).fail("jourNoteDelete", 1, "internal.bug", { after: true });
  await row.getByRole("button", { name: /^Xóa ghi chú/ }).click();
  await button(row, "Thử lại").click();
  await expect(row.locator("[data-note]")).toHaveCount(0);
  await expect(page.locator("[data-toast]")).toContainText("Đã xóa ghi chú.");
  await ipc(page).fail("jourNoteAdd", 3, "db.busy");
  await button(page, "Hoàn tác").click();
  await expect(page.locator("[data-toast]")).toContainText(
    "Chưa lấy lại được ghi chú.",
  );
  await button(page, "Hoàn tác").click();
  await expect(row.locator("[data-note]")).toContainText("tìm thấy");
  const restored = (
    await page.evaluate(
      () => JSON.parse(sessionStorage.getItem("lilikan.sample")).sessionNotes,
    )
  )[id].notes;
  expect(restored).toEqual([{ ...before, note_no: 2 }]);

  // Tải lại vẫn còn.
  await page.reload();
  await expect(rows(page).first().locator("[data-note]")).toContainText(
    "tìm thấy",
  );
});

test("case 8: Escape and the input method keep a half written note", async ({
  page,
}) => {
  await page.goto(url);
  const row = rows(page).first();
  await row.getByRole("button", { name: /^Thêm ghi chú…/ }).click();
  const field = page.getByLabel("Ghi chú của phiên", { exact: true }).last();
  await field.fill("mai viet");
  for (const key of ["Enter", "Escape"])
    await field.evaluate((node, pressed) => {
      node.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: pressed,
          bubbles: true,
          cancelable: true,
          isComposing: true,
        }),
      );
    }, key);
  await expect(field).toHaveValue("mai viet");
  expect(await calls(page, "jourNoteAdd")).toHaveLength(0);
  await page.keyboard.press("Escape");
  await expect(field).toHaveCount(0);
  await expect(row.getByRole("button", { name: /^Thêm/ })).toBeFocused();
  await expect(page).toHaveURL(/#\/p\/journey/);
});

test("case 11: a read-only vault dims note writes and says why", async ({
  page,
}) => {
  await page.goto("/?vault=read-only" + url.slice(1));
  const add = rows(page)
    .first()
    .getByRole("button", { name: /^Thêm ghi chú/ });
  await expect(add).toHaveAttribute("aria-disabled", "true");
  await expect(add).toHaveAttribute("title", /.+/);
  await add.click({ force: true });
  await expect(
    page.getByLabel("Ghi chú của phiên", { exact: true }),
  ).toHaveCount(0);
});

test("case 12: a day without recording is said to be unmeasured", async ({
  page,
}) => {
  const off = { words: null, minutes: null, sessions: null };
  const zero = { words: 0, minutes: 0, sessions: 0 };
  const replace = {
    days: ["25", "26", "27", "28", "29", "30"]
      .map((day) => "2026-11-" + day)
      .concat("2026-12-01")
      .map((day) =>
        day === "2026-11-27" || day === "2026-11-28"
          ? { day, status: "unmeasured", amounts: off }
          : { day, status: "measured", amounts: zero },
      ),
    total: zero,
  };
  await faults(
    page,
    [1, 2].map((callNumber) => ({
      command: "jourOutputGet",
      callNumber,
      replace,
    })),
  );
  await page.goto(url);
  const gap = panel(page).getByRole("listitem").last();
  await expect(gap).toContainText("27–28/11");
  await expect(gap).toContainText("Chưa đo");
  await tab(page, "Sản lượng").click();
  await button(
    page.getByRole("list", { name: "Sản lượng theo ngày" }),
    "27/11 Chưa đo",
  ).click();
  await expect(panel(page)).toContainText("Ngày này chưa đo vì đã tắt ghi.");
  await expect(panel(page)).not.toContainText("không có phiên viết");
});

test("case 13, 16: a failed read stays inside the sessions", async ({
  page,
}) => {
  await faults(
    page,
    [1, 3].map((callNumber) => ({
      command: "jourSessionList",
      callNumber,
      code: "db.busy",
    })),
  );
  await page.goto(url);
  await expect(page.getByRole("alert")).toHaveText(
    "Không đọc được nhật ký viết.",
  );
  // Đầu trang, tab, bộ lọc còn nguyên và mục khác vẫn dùng được.
  await expect(page.getByRole("combobox", { name: "Phạm vi" })).toBeEnabled();
  await tab(page, "Cột mốc").click();
  await expect(button(page, "Tạo cột mốc…")).toBeEnabled();
  await tab(page, "Sản lượng").click();
  await expect(
    page.getByRole("list", { name: "Sản lượng theo ngày" }),
  ).toBeVisible();
  await tab(page, "Phiên").click();
  await expect(rows(page)).toHaveCount(2);

  const earlier = button(period(page), "Bảy ngày trước");
  await earlier.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(period(page)).toContainText("18–24/11");
  await expect(earlier).toBeFocused();
});

test("case 14: a milestone write keeps its place until it is done", async ({
  page,
}) => {
  await page.goto(url);
  await tab(page, "Cột mốc").click();
  const create = button(page, "Tạo cột mốc…");
  const name = page.getByLabel("Tên cột mốc");
  const row = panel(page).getByRole("listitem");
  const command = async (item) => {
    await row.getByRole("button", { name: /^Lệnh cho cột mốc/ }).click();
    await page.getByRole("menuitem", { name: item, exact: true }).click();
  };

  await create.click();
  await name.fill("Xong cảnh chậu mai");
  await ipc(page).fail("jourMilestoneCreate", 1, "input.invalid");
  await ipc(page).fail("jourMilestoneCreate", 2, "op.timeout");
  await button(page, "Lưu cột mốc").click();
  await expect(panel(page).getByRole("alert")).toBeVisible();
  await expect(name).toHaveValue("Xong cảnh chậu mai");
  await expect(name).toBeEnabled();
  await button(page, "Lưu cột mốc").click();
  await expect(name).toBeDisabled();
  await button(page, "Thử lại").click();
  await expect(name).toHaveCount(0);
  await expect(row).toHaveCount(1);

  // Ẩn lỗi: câu lỗi ở đúng hàng, «Bỏ» thì hàng còn nguyên.
  await ipc(page).fail("jourMilestoneHiddenSet", 1, "db.busy");
  await command("Ẩn cột mốc");
  await expect(row.getByRole("alert")).toBeVisible();
  await expect(button(row, "Thử lại")).toBeVisible();
  await button(row, "Bỏ").click();
  await expect(row.getByRole("alert")).toHaveCount(0);
  await expect(row.getByRole("button", { name: /^Lệnh/ })).toBeFocused();

  // Hộp đổi tên chỉ đóng khi ghi xong.
  await ipc(page).fail("jourMilestoneRename", 1, "db.busy");
  await command("Đổi tên…");
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Tên").fill("Xong cảnh mai");
  await button(dialog, "Lưu tên").click();
  await expect(dialog.getByRole("alert")).toBeVisible();
  await expect(dialog.getByLabel("Tên")).toHaveValue("Xong cảnh mai");
  await button(dialog, "Thử lại").click();
  await expect(dialog).toHaveCount(0);
  await expect(row).toContainText("Xong cảnh mai");

  // Hoàn tác lỗi cũng báo ở hàng và thử lại được.
  await ipc(page).fail("jourMilestoneRename", 3, "db.busy");
  await button(page, "Hoàn tác").click();
  await expect(row.getByRole("alert")).toBeVisible();
  await button(row, "Thử lại").click();
  await expect(row).toContainText("Xong cảnh chậu mai");
  await expect(row.getByRole("button", { name: /^Lệnh/ })).toBeFocused();
});

test("case 15: zero minutes and the story of a row are explained", async ({
  page,
}) => {
  const other = w.stories[1].story_id;
  await sessionsAre(
    page,
    listed([session({ active_ms: 0 })]),
    listed([
      session({ active_ms: 0 }),
      session({
        session_id: second.session_id,
        scope_id: other,
        docs: [doc("00000000-0000-0000-0000-0000000000aa", other)],
      }),
    ]),
  );
  await page.addInitScript(
    ({ context_id, title }) => {
      globalThis.lilikanSample.faults.push({
        command: "libDocPlaceGet",
        replace: {
          kind: "draft",
          story_id: "other",
          story_title: title,
          volume_id: null,
          volume_title: null,
          title: "Cảnh mở đầu",
          context_id,
        },
      });
    },
    { context_id: w.stories[1].context_id, title: w.stories[1].title },
  );
  await page.goto(url);
  await expect(rows(page)).toContainText(
    "Đã ghi nhận thao tác, không đủ khoảng tính phút",
  );
  await expect(rows(page)).not.toContainText(w.stories[0].title);
  await scope(page, "Tất cả");
  await expect(rows(page).first()).toContainText(w.stories[0].title);
  await expect(rows(page).last()).toContainText(w.stories[1].title);
});

test("case 16: undoing a goal gives the focus back to its button", async ({
  page,
}) => {
  await page.goto(url);
  const opener = button(page, "Mục tiêu viết…");
  await opener.click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox").fill("900");
  await button(dialog, "Lưu").click();
  await expect(dialog).toHaveCount(0);
  await button(page, "Hoàn tác").focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("[data-toast]")).toHaveCount(0);
  await expect(opener).toBeFocused();
});

test("case 16: retrying a lost goal undo gives the focus back to its button", async ({
  page,
}) => {
  await faults(page, [{ command: "jourGoalArchive", code: "internal.bug" }]);
  await page.goto(url);
  const opener = button(page, "Mục tiêu viết…");
  await opener.click();
  await button(page.getByRole("dialog"), "Lưu").click();
  for (const name of ["Hoàn tác", "Thử lại"]) {
    await button(page, name).focus();
    await page.keyboard.press("Enter");
    await expect(button(page, name)).toHaveCount(0);
    await expect(opener).toBeFocused();
  }
  expect(await calls(page, "jourGoalArchive")).toHaveLength(2);
});

test("case 17, 18: long and missing names in the scope box", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  const untitled = crypto.randomUUID();
  const long = "Mùa gió chướng ".repeat(7).trim();
  const volumes = w.volumes.slice(0, 1).map((volume) => ({
    ...volume,
    title: "Bến sớm",
  }));
  await faults(page, [
    {
      command: "libStoryGet",
      patch: {
        story: { ...w.stories[0], title: long },
        volumes: [
          ...volumes,
          { ...volumes[0], volume_id: untitled, title: "" },
        ],
      },
    },
    {
      command: "libDraftList",
      match: { volume_id: untitled },
      replace: { drafts: [], total: 0 },
    },
  ]);
  await page.goto(url);
  const box = page.getByRole("combobox", { name: "Phạm vi" });
  await expect(box).toContainText(long);
  const fit = await box.evaluate((node) => {
    const value = node.querySelector(".value");
    return {
      width: node.getBoundingClientRect().width,
      cut: value.scrollWidth > value.clientWidth,
      hint: node.parentElement.title,
      page: document.documentElement.scrollWidth - innerWidth,
    };
  });
  expect(fit.width).toBeLessThanOrEqual(360);
  expect(fit).toMatchObject({ cut: true, hint: long, page: 0 });
  await box.click();
  await expect(page.getByRole("option")).toHaveText([
    "Tất cả",
    long,
    "Quyển 1 · Bến sớm",
    "Quyển 2 · chưa đặt tên",
    "Bản thảo độc lập",
  ]);
});

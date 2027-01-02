import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";

// Ý Thư viện đưa vào Truyện, sao chép và gắn vào nháp rời qua lệnh kho (phiếu P-F12).

const body = "Hạnh giấu lá thư trong mái chèo";
const STORY = "Mùa gió chướng";
const CHAPTER = "Chương 1 · Cầu Bến Gió";

const button = (root, name) => root.getByRole("button", { name, exact: true });
const detail = (page) => page.locator("[data-idea-detail]");
const using = (page) =>
  detail(page).getByRole("list", { name: "Dùng chung trong Truyện" });
const uses = (page) => detail(page).locator("[data-use]");
const toast = (page) => page.locator("[data-toast]");
const box = (page, name) => page.getByRole("dialog", { name });
const picker = (page) => box(page, "Dùng trong Truyện");
const option = (root, name) => root.getByRole("option", { name });
const calls = (page, name) =>
  page.evaluate(
    (command) =>
      window.lilikanSample.calls
        .filter((c) => c.command === command)
        .map((c) => c.req),
    name,
  );
const fault = (page, value) =>
  page.evaluate((v) => window.lilikanSample.faults.push(v), value);

async function start(page, query = "") {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
  await page.goto("/" + query + "#/p/ideas");
}
async function capture(page, scope = "Thư viện") {
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: "Nơi chứa" }).click();
  await page.getByRole("option", { name: scope }).first().click();
  await dialog.getByLabel("Nội dung").fill(body);
  await button(dialog, "Ghi ý").click();
  await expect(detail(page).getByLabel("Nội dung")).toHaveValue(body);
}
async function share(page) {
  await button(detail(page), "Dùng trong Truyện…").click();
  await option(picker(page), STORY).click();
  await button(picker(page), "Dùng").click();
  await expect(using(page)).toContainText(STORY);
}
async function filter(page, scope) {
  await page.getByRole("combobox", { name: "Phạm vi" }).click();
  await page.getByRole("option", { name: scope }).first().click();
}
async function attachChapter(page) {
  await button(detail(page), "Gắn nơi dùng…").click();
  const dialog = box(page, "Gắn nơi dùng");
  await dialog.getByRole("combobox", { name: "Truyện" }).click();
  await page.getByRole("option", { name: STORY }).first().click();
  await option(dialog, CHAPTER).click();
  await button(dialog, "Gắn").click();
  await expect(dialog).toBeHidden();
}

// Ca 1, 4: hiện ở Truyện với nhãn «Dùng chung»; đã dùng thì mục mờ kèm lý do.
test("shares a library idea with a story and labels it there", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await expect(using(page)).toHaveCount(0);
  await share(page);
  await expect(toast(page)).toContainText("vẫn một bản");
  await button(detail(page), "Dùng trong Truyện…").click();
  const row = option(picker(page), STORY);
  await expect(row).toHaveAttribute("aria-disabled", "true");
  await expect(row).toContainText("Đã dùng ở Truyện này");
  await row.click({ force: true });
  await expect(button(picker(page), "Dùng")).toBeDisabled();
  await page.keyboard.press("Escape");
  await filter(page, STORY);
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
  await expect(page.locator("[data-idea-id]")).toContainText("Dùng chung");
});

// Ca 1: hoàn tác; ca 7: mất phản hồi thì gửi lại đúng `op_id`.
test("undoes a share and resends the same copy after a lost reply", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await share(page);
  await button(toast(page), "Hoàn tác").click();
  await expect(using(page)).toHaveCount(0);

  await fault(page, {
    command: "ideaCopy",
    code: "op.timeout",
    after: true,
  });
  await button(detail(page), "Sao chép để dùng riêng…").click();
  const dialog = box(page, "Sao chép để dùng riêng");
  await option(dialog, STORY).click();
  await button(dialog, "Sao chép").click();
  await button(dialog, "Thử lại").click();
  await expect(toast(page)).toContainText("Đã sao chép ý vào " + STORY);
  const sent = await calls(page, "ideaCopy");
  expect(sent).toHaveLength(2);
  expect(sent[1]).toEqual(sent[0]);
  await filter(page, STORY);
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
  await button(page, "Mở ý").click();
  await expect(detail(page).locator("[data-idea-origin]")).toHaveText(
    `Sao chép từ «${body}»`,
  );
  // Ý của Truyện không dùng chung được.
  await expect(button(detail(page), "Dùng trong Truyện…")).toHaveCount(0);
});

// Ca 2: còn gắn thì hộp nói số chỗ; hoàn tác; lấy lại nơi dùng thì ý hiện lại kèm câu báo.
test("stops sharing, keeps the use and says when the idea comes back", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await attachChapter(page);
  await expect(toast(page)).toContainText(`Ý hiện ở Ý tưởng của ${STORY}.`);
  await expect(using(page)).toContainText(STORY);

  const stop = async () => {
    await button(using(page), "Thôi dùng trong Truyện").click();
    const dialog = box(page, `Thôi dùng trong ${STORY}?`);
    await expect(dialog).toContainText("Ý còn gắn ở 1 chỗ trong Truyện này.");
    await button(dialog, "Thôi dùng trong Truyện").click();
    await expect(using(page)).toHaveCount(0);
    await expect(uses(page)).toHaveCount(1);
  };
  await stop();
  await button(toast(page), "Hoàn tác").click();
  await expect(using(page)).toContainText(STORY);

  await uses(page)
    .getByRole("button", { name: /^Lệnh cho/ })
    .click();
  await page.getByRole("menuitem", { name: "Gỡ nơi dùng này" }).click();
  await expect(uses(page)).toHaveCount(0);
  const undo = button(toast(page), "Hoàn tác");
  await expect(undo).toBeVisible();
  // Thôi dùng ở nơi khác trong lúc thông báo còn mở.
  await page.evaluate(() => {
    window.lilikanSample.faults.push({
      command: "ideaGet",
      patch: { used_in: [] },
    });
  });
  await undo.click();
  await expect(toast(page)).toContainText(`Ý hiện lại ở Ý tưởng của ${STORY}.`);
  await expect(uses(page)).toHaveCount(1);
});

// Ca 2, 8: thôi dùng ngay khi không còn nơi dùng; Hoàn tác báo lý do khi công cụ vừa tắt.
test("says why undoing a stop is refused", async ({ page }) => {
  await start(page);
  await capture(page);
  await share(page);
  await button(using(page), "Thôi dùng trong Truyện").click();
  await expect(using(page)).toHaveCount(0);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await fault(page, { command: "ideaShare", code: "module.off" });
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Tính năng này đang tắt");
  await expect(using(page)).toHaveCount(0);
});

// Ca 5, 6: nháp rời đứng đầu danh sách, tìm theo tên và dòng đầu; hai nháp là hai nơi dùng.
test("attaches two loose drafts found by title and by first line", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await page.evaluate(() => {
    const data = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const [doc] = Object.values(data.docs);
    const add = (id, title, text) => {
      data.docs[`22222222-0000-4000-8000-00000000000${id}`] = {
        ...doc,
        context_id: "00000000-0000-0000-0000-000000000002",
        title,
        draft: { volume_id: null },
        content: {
          type: "doc",
          content: [{ type: "paragraph", content: [{ type: "text", text }] }],
        },
      };
    };
    add(1, "Bến đò đêm", "Trăng lên muộn");
    add(2, "", "Mẹ ngồi vá lưới");
    sessionStorage.setItem("lilikan.sample", JSON.stringify(data));
  });
  await page.reload();
  await button(page, "Mở ý").click();
  await button(detail(page), "Gắn nơi dùng…").click();
  const dialog = box(page, "Gắn nơi dùng");
  await dialog.getByRole("combobox", { name: "Truyện" }).click();
  await expect(page.getByRole("option").nth(1)).toHaveText(
    "Bản thảo ở Thư viện",
  );
  await page.getByRole("option", { name: "Bản thảo ở Thư viện" }).click();
  const search = dialog.getByLabel("Tìm Chương, bản thảo, cảnh");
  // Tên và dòng đầu của cùng một nháp không chung chữ nào: mỗi lượt gõ chỉ khớp một chỗ.
  await search.fill("ben do");
  await expect(dialog.getByRole("option")).toHaveText([/Bến đò đêm/]);
  await search.fill("trang len");
  await expect(dialog.getByRole("option")).toHaveText([/Bến đò đêm/]);
  await option(dialog, "Bến đò đêm").click();
  await button(dialog, "Gắn").click();
  await expect(uses(page)).toHaveCount(1);
  await expect(using(page)).toHaveCount(0);

  await button(detail(page), "Gắn nơi dùng…").click();
  await dialog.getByRole("combobox", { name: "Truyện" }).click();
  await page.getByRole("option", { name: "Bản thảo ở Thư viện" }).click();
  await search.fill("va luoi");
  await option(dialog, "Mẹ ngồi vá lưới").click();
  await button(dialog, "Gắn").click();
  await expect(uses(page)).toHaveCount(2);
  await uses(page).first().getByRole("radio", { name: "Đã dùng" }).click();
  await uses(page).last().getByRole("radio", { name: "Dự định dùng" }).click();
  await expect(
    uses(page).last().getByRole("radio", { name: "Dự định dùng" }),
  ).toBeChecked();
  await expect(
    uses(page).first().getByRole("radio", { name: "Đã dùng" }),
  ).toBeChecked();
});

const ARCHIVED = "Ý đang ở Lưu trữ nên chỉ xem được.";
const READ_ONLY = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";

// Mọi nút của phần dùng chung mờ, và cột chi tiết nói đúng một lý do.
async function expectDimmed(page, reason, other) {
  for (const name of [
    "Dùng trong Truyện…",
    "Sao chép để dùng riêng…",
    "Gắn nơi dùng…",
    "Thôi dùng trong Truyện",
  ])
    await expect(button(detail(page), name)).toBeDisabled();
  await expect(detail(page)).toContainText(reason);
  await expect(detail(page)).not.toContainText(other);
}

// Ca 8: công cụ tắt ở Truyện đích.
test("dims a story whose ideas are off and gives the reason", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await page.reload();
  await button(page, "Mở ý").click();
  await fault(page, {
    command: "cfgScopeGet",
    patch: {
      features: {
        "idea.quick": { value: false, source: { kind: "catalog" } },
      },
    },
  });
  await button(detail(page), "Dùng trong Truyện…").click();
  const off = picker(page).getByRole("option").first();
  await expect(off).toHaveAttribute("aria-disabled", "true");
  await expect(off).toContainText("Ý tưởng đang tắt ở Truyện này");
});

// Ca 4: ý ở Lưu trữ.
test("dims sharing of an archived idea and gives the reason", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await share(page);
  await expect(detail(page)).not.toContainText(ARCHIVED);
  await button(detail(page), "Lưu trữ").click();
  await expect(detail(page)).toHaveCount(0);
  await page.getByRole("combobox", { name: "Vòng đời" }).click();
  await page.getByRole("option", { name: "Lưu trữ" }).click();
  await button(page, "Mở ý").click();
  await expectDimmed(page, ARCHIVED, READ_ONLY);
});

// Ca 8: kho chỉ đọc.
test("dims sharing in a read-only vault and gives the reason", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await share(page);
  await expect(detail(page)).not.toContainText(READ_ONLY);
  await page.goto("/?vault=read-only#/p/ideas");
  await button(page, "Mở ý").click();
  await expectDimmed(page, READ_ONLY, ARCHIVED);
});

// Khung tạm: ba nút cuối cột không tràn, nút gắn đứng cuối; hộp dùng được bằng bàn phím.
for (const width of [1100, 1440])
  test(`fits the detail column at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    await start(page);
    await capture(page);
    await button(detail(page), "Dùng trong Truyện…").focus();
    await page.keyboard.press("Enter");
    const row = option(picker(page), STORY);
    await row.focus();
    await page.keyboard.press("Enter");
    await expect(row).toHaveAttribute("aria-selected", "true");
    await button(picker(page), "Dùng").press("Enter");
    await expect(using(page)).toContainText(STORY);
    const column = await detail(page).boundingBox();
    const boxes = [];
    for (const name of [
      "Sao chép để dùng riêng…",
      "Dùng trong Truyện…",
      "Gắn nơi dùng…",
    ]) {
      const each = await button(detail(page), name).boundingBox();
      expect(each.x).toBeGreaterThanOrEqual(column.x);
      expect(each.x + each.width).toBeLessThanOrEqual(column.x + column.width);
      boxes.push(each);
    }
    const [copy, , attach] = boxes;
    expect(attach.y > copy.y || attach.x > copy.x).toBe(true);
  });

test("P-F77 row 8c: a silent core lets the sharing dialog go, and trying again is the same write", async ({
  page,
}) => {
  await page.clock.install();
  await start(page);
  await capture(page);
  await fault(page, { command: "ideaShare", hold: true });
  await button(detail(page), "Dùng trong Truyện…").click();
  await option(picker(page), STORY).click();
  await button(picker(page), "Dùng").click();
  await expect.poll(() => calls(page, "ideaShare")).toHaveLength(1);
  await page.clock.fastForward(PARAMS.luu.cho_ket_qua_toi_da);
  await expect(picker(page)).toContainText("mất quá nhiều thời gian");
  await button(picker(page), "Thử lại").click();
  await expect(using(page)).toContainText(STORY);
  const [first, again] = await calls(page, "ideaShare");
  expect(again).toEqual(first);
});

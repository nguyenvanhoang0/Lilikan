// nhóm: ideas
import { expect, test } from "@playwright/test";

// Nơi dùng và quản lý tag của Ý tưởng qua lệnh kho (phiếu P-E06).

const body = "Hạnh giấu lá thư trong mái chèo";
const STORY = "00000000-0000-0000-0000-000000000010";
const LIBRARY_LABEL = "Thư viện";
const CHAPTER = "Chương 1 · Cầu Bến Gió";
const SCENE = "Đêm trước khi đi";

const button = (root, name) => root.getByRole("button", { name, exact: true });
const detail = (page) => page.locator("[data-idea-detail]");
const editor = (page) => detail(page).getByLabel("Nội dung");
const uses = (page) => detail(page).locator("[data-use]");
const toast = (page) => page.locator("[data-toast]");
const box = (page) => page.getByRole("dialog", { name: "Gắn nơi dùng" });
const manager = (page) => page.getByRole("dialog", { name: "Quản lý tag" });
const state = (page, name) =>
  uses(page).first().getByRole("radio", { name, exact: true });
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
async function capture(page, scope, text = body) {
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  if (scope) {
    await dialog.getByRole("combobox", { name: "Nơi chứa" }).click();
    await page.getByRole("option", { name: scope }).first().click();
  }
  await dialog.getByLabel("Nội dung").fill(text);
  await button(dialog, "Ghi ý").click();
  await expect(editor(page)).toHaveValue(text);
}
async function choose(page, target, story) {
  await button(detail(page), "Gắn nơi dùng…").click();
  if (story) {
    await box(page).getByRole("combobox", { name: "Truyện" }).click();
    await page.getByRole("option", { name: story }).first().click();
  }
  await box(page).getByRole("option", { name: target }).click();
}
async function attach(page, target, story) {
  await choose(page, target, story);
  await button(box(page), "Gắn").click();
  await expect(box(page)).toBeHidden();
}
async function detach(page) {
  await uses(page)
    .first()
    .getByRole("button", { name: /^Lệnh cho/ })
    .click();
  await page.getByRole("menuitem", { name: "Gỡ nơi dùng này" }).click();
}
async function reopen(page) {
  await page.reload();
  await button(page, "Mở ý").first().click();
}
async function openTags(page) {
  await button(page, "Thêm lệnh của Ý tưởng").click();
  await page.getByRole("menuitem", { name: "Quản lý tag…" }).click();
}
async function addTag(page, name) {
  await button(detail(page), "Thêm tag…").click();
  await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox").fill(name);
  await button(dialog, "Tạo tag").click();
  await expect(detail(page)).toContainText(name);
}
const patchUse = (page, patch) =>
  page.evaluate(async (change) => {
    const { uses } = JSON.parse(sessionStorage.getItem("lilikan.ideas"));
    const [use] = uses;
    window.lilikanSample.faults.push({
      command: "ideaUseList",
      patch: {
        uses: [
          {
            use_id: use.use_id,
            target_id: use.target_id,
            use_code: use.use_code,
            target_kind: "chapter",
            target_state: "available",
            target_title: "Cầu Bến Gió",
            chapter_no: 1,
            story_id: "00000000-0000-0000-0000-000000000010",
            story_title: "Mùa gió chướng",
            context_id: "00000000-0000-0000-0000-000000000011",
            open_doc_id: null,
            created_utc_ms: 1,
            ...change,
          },
        ],
      },
    });
  }, patch);

test("attaches a chapter, marks it used, opens it and undoes a detach", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await attach(page, CHAPTER);
  await expect(toast(page)).toContainText(`${CHAPTER} · Tham khảo.`);
  await expect(state(page, "Tham khảo")).toBeChecked();
  await expect(page.locator("[data-idea-id]")).toContainText("Tham khảo · 1");
  await reopen(page);
  await state(page, "Đã dùng").click();
  await expect(page.locator("[data-idea-id]")).toContainText("Đã dùng · 1");
  await reopen(page);
  await expect(state(page, "Đã dùng")).toBeChecked();

  await detach(page);
  await expect(uses(page)).toHaveCount(0);
  await expect(
    detail(page).getByRole("heading", { name: /^Nơi dùng/ }),
  ).toBeFocused();
  await button(toast(page), "Hoàn tác").click();
  await expect(state(page, "Đã dùng")).toBeChecked();

  // Đọc danh sách Chương trước đó không tính: mở nơi dùng chỉ cần hai mã đã có.
  await reopen(page);
  await expect(uses(page)).toHaveCount(1);
  expect(await calls(page, "libChapterList")).toHaveLength(0);
  await button(uses(page), CHAPTER).click();
  await expect(page).toHaveURL(
    /#\/studio\/00000000-0000-0000-0000-000000000011\/[0-9a-f-]+$/,
  );
  await expect(page.getByText("Cầu Bến Gió").first()).toBeVisible();
});

test("a library idea reaches chapters of two stories and names them", async ({
  page,
}) => {
  await start(page);
  await capture(page, LIBRARY_LABEL);
  await button(detail(page), "Gắn nơi dùng…").click();
  await expect(button(box(page), "Gắn")).toBeDisabled();
  await expect(box(page).getByRole("option")).toHaveCount(0);
  await button(box(page), "Hủy").click();
  await attach(page, CHAPTER, "Mùa gió chướng");
  await expect(uses(page)).toContainText("Mùa gió chướng");
  await page.evaluate(() => {
    const data = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const other = data.stories.find((s) => s.story.title.startsWith("Bến Gió"));
    data.docs["11111111-0000-4000-8000-000000000001"] = {
      ...Object.values(data.docs)[0],
      context_id: other.context_id,
      title: "Nháp triều lên",
      draft: { volume_id: null },
    };
    sessionStorage.setItem("lilikan.sample", JSON.stringify(data));
  });
  await reopen(page);
  await attach(page, "Nháp triều lên", "Bến Gió lúc triều lên");
  await expect(uses(page)).toHaveCount(2);
  await expect(uses(page).last()).toContainText("Bến Gió lúc triều lên");
});

test("offers planned scenes, dims attached targets and finds text without accents", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await attach(page, SCENE);
  // Cảnh chưa có chỗ mở nên không có nút.
  await expect(button(uses(page), SCENE)).toHaveCount(0);
  await uses(page)
    .getByRole("button", { name: /^Lệnh cho/ })
    .click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Mở Timeline",
    "Gỡ nơi dùng này",
  ]);
  await page.keyboard.press("Escape");
  await button(detail(page), "Gắn nơi dùng…").click();
  const taken = box(page).getByRole("option", { name: SCENE });
  await expect(taken).toBeDisabled();
  await expect(taken).toContainText("Đã gắn");
  await box(page).getByLabel("Tìm Chương, bản thảo, cảnh").fill("cau ben");
  await expect(box(page).getByRole("option")).toHaveCount(1);
  await box(page).getByRole("option").focus();
  await page.keyboard.press("Enter");
  await expect(button(box(page), "Gắn")).toBeEnabled();
});

test("skips scenes when Timeline is off", async ({ page }) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await page.reload();
  await fault(page, {
    command: "cfgScopeGet",
    patch: {
      features: Object.fromEntries(
        ["idea.quick", "idea.review", "tl.lin"].map((key) => [
          key,
          { value: key !== "tl.lin", source: { kind: "catalog" } },
        ]),
      ),
    },
  });
  await button(page, "Mở ý").click();
  await button(detail(page), "Gắn nơi dùng…").click();
  await expect(box(page).getByRole("option", { name: CHAPTER })).toBeVisible();
  await expect(box(page).getByRole("option", { name: SCENE })).toHaveCount(0);
  expect(await calls(page, "tlTimelineList")).toHaveLength(0);
});

test("lists all 60 drafts across pages and keeps the button in the dialog", async ({
  page,
}) => {
  await page.setViewportSize({ width: 840, height: 600 });
  await start(page);
  await capture(page, "Mùa gió chướng");
  await page.evaluate((story_id) => {
    const data = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const story = data.stories.find((s) => s.story.story_id === story_id);
    const [doc] = Object.values(data.docs);
    const [chapter] = data.chapters;
    for (let i = 0; i < 60; i++)
      data.docs[`22222222-0000-4000-8000-${String(i).padStart(12, "0")}`] = {
        ...doc,
        context_id: story.context_id,
        title: `Nháp số ${i + 1}`,
        draft: { volume_id: i < 30 ? null : story.volumes[0].volume_id },
      };
    data.chapters = Array.from({ length: 3000 }, (_, i) => ({
      ...chapter,
      story_id,
      chapter_id: `33333333-0000-4000-8000-${String(i).padStart(12, "0")}`,
      title: `Bến ${i + 1}`,
      chapter_no: i + 1,
      sort_key: String(i).padStart(6, "0"),
    }));
    sessionStorage.setItem("lilikan.sample", JSON.stringify(data));
  }, STORY);
  await page.reload();
  await button(page, "Mở ý").click();
  await button(detail(page), "Gắn nơi dùng…").click();
  const search = box(page).getByLabel("Tìm Chương, bản thảo, cảnh");
  await search.fill("nhap so");
  await expect(box(page).getByRole("option")).toHaveCount(60);
  // Lượt đầu là của tab Bản thảo ở Thư viện, trang chứa tab Ý tưởng.
  expect((await calls(page, "libDraftList")).map((r) => r.offset)).toEqual([
    0, 0, 0, 24, 24,
  ]);
  await search.fill("");
  await expect(box(page).getByRole("option")).toHaveCount(200);
  const dialog = await box(page).boundingBox();
  const submit = await button(box(page), "Gắn").boundingBox();
  expect(submit.y + submit.height).toBeLessThanOrEqual(
    dialog.y + dialog.height,
  );
  expect(submit.y + submit.height).toBeLessThanOrEqual(600);
  await search.fill("Chương 2999");
  await expect(box(page).getByRole("option")).toHaveCount(1);
});

// P-F27 Phần 2, ca 7 (hồi quy, xanh trên mã cũ).
test("a use far into 3000 chapters opens that very chapter", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  const target = await page.evaluate((story_id) => {
    const data = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const [chapter, other] = data.chapters;
    data.chapters = Array.from({ length: 3000 }, (_, i) => ({
      ...chapter,
      story_id,
      doc_id: i === 2899 ? other.doc_id : chapter.doc_id,
      chapter_id: `33333333-0000-4000-8000-${String(i).padStart(12, "0")}`,
      title: `Bến ${i + 1}`,
      chapter_no: i + 1,
      sort_key: String(i).padStart(6, "0"),
    }));
    sessionStorage.setItem("lilikan.sample", JSON.stringify(data));
    return other.doc_id;
  }, STORY);
  await page.reload();
  await button(page, "Mở ý").click();
  await button(detail(page), "Gắn nơi dùng…").click();
  await box(page).getByLabel("Tìm Chương, bản thảo, cảnh").fill("Chương 2900");
  await box(page)
    .getByRole("option", { name: "Chương 2900 · Bến 2900" })
    .click();
  await button(box(page), "Gắn").click();
  await expect(uses(page)).toHaveCount(1);
  await button(uses(page), "Chương 2900 · Bến 2900").click();
  await expect(page).toHaveURL(new RegExp(target));
});

for (const on of [true, false])
  test(`a scene use ${on ? "opens the Timeline of its story" : "has no Timeline command while Timeline is off"}`, async ({
    page,
  }) => {
    await start(page);
    await capture(page, "Mùa gió chướng");
    await attach(page, SCENE);
    await page.reload();
    if (!on)
      for (let time = 0; time < 4; time += 1)
        await fault(page, {
          command: "cfgScopeGet",
          patch: {
            features: Object.fromEntries(
              ["idea.quick", "idea.review", "tl.lin"].map((key) => [
                key,
                { value: key !== "tl.lin", source: { kind: "catalog" } },
              ]),
            ),
          },
        });
    await button(page, "Mở ý").click();
    await expect(uses(page)).toHaveCount(1);
    await expect
      .poll(async () => (await calls(page, "cfgScopeGet")).length)
      .toBeGreaterThan(0);
    await uses(page)
      .getByRole("button", { name: /^Lệnh cho/ })
      .click();
    const command = page.getByRole("menuitem", { name: "Mở Timeline" });
    if (!on) {
      await expect(command).toHaveCount(0);
      return;
    }
    await command.click();
    await expect(page).toHaveURL(new RegExp(`#/p/timeline\\?story=${STORY}`));
  });

// P-F27 Phần 2, ca 5.
test("the same tag name lost in the Library and made in a story is two tags", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await openTags(page);
  const dialog = manager(page);
  const scope = async (name) => {
    await dialog.getByRole("combobox", { name: "Phạm vi" }).click();
    await page.getByRole("option", { name }).first().click();
  };
  const name = page.getByRole("dialog", { name: /^Tạo tag trong/ });
  await scope(LIBRARY_LABEL);
  await fault(page, {
    command: "ideaTagCreate",
    after: true,
    code: "op.timeout",
  });
  await button(dialog, "Thêm tag…").click();
  await name.getByRole("textbox").fill("Lá thư");
  await button(name, "Tạo tag").click();
  await expect(name).toContainText("Việc đang chạy mất quá nhiều thời gian");
  await button(name, "Hủy").click();
  await scope("Mùa gió chướng");
  await button(dialog, "Thêm tag…").click();
  await name.getByRole("textbox").fill("Lá thư");
  await button(name, "Tạo tag").click();
  await expect(name).toBeHidden();
  await expect(dialog.locator("[data-tag]")).toHaveCount(1);
  await scope(LIBRARY_LABEL);
  await expect(dialog.locator("[data-tag]")).toHaveCount(1);
  const [first, second] = await calls(page, "ideaTagCreate");
  expect(second.op_id).not.toBe(first.op_id);
});

test("resends the same attach after a lost reply", async ({ page }) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await fault(page, {
    command: "ideaUseAttach",
    after: true,
    code: "op.timeout",
  });
  await choose(page, CHAPTER);
  await button(box(page), "Gắn").click();
  await expect(box(page).getByRole("alert")).toBeVisible();
  await button(box(page), "Thử lại").click();
  await expect(toast(page)).toContainText("Đã gắn nơi dùng");
  await expect(uses(page)).toHaveCount(1);
  const [first, second] = await calls(page, "ideaUseAttach");
  expect(second).toEqual(first);
});

test("a target attached elsewhere takes focus instead of a success notice", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await choose(page, CHAPTER);
  await fault(page, {
    command: "ideaUseAttach",
    patch: { created: false },
  });
  await button(box(page), "Gắn").click();
  await expect(toast(page)).toContainText("giữ nguyên trạng thái");
  await expect(button(toast(page), "Hoàn tác")).toHaveCount(0);
  await expect(button(uses(page), CHAPTER)).toBeFocused();
});

test("refuses a late undo once the target is attached again", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await attach(page, CHAPTER);
  await detach(page);
  await expect(toast(page)).toContainText("Đã gỡ nơi dùng");
  await page.evaluate(async () => {
    const { currentToast } = await import("/src/lib/shell/toast.ts");
    globalThis.lateUndo = currentToast().onundo;
  });
  await attach(page, CHAPTER);
  await page.evaluate(() => globalThis.lateUndo());
  await expect(toast(page)).toContainText("Nơi này đã được gắn lại.");
  await expect(uses(page)).toHaveCount(1);
  // Ý đã vào Lưu trữ thì nói trạng thái đó, không nói là đã gắn lại.
  await button(detail(page), "Lưu trữ").click();
  await expect(detail(page)).toHaveCount(0);
  await page.evaluate(() => globalThis.lateUndo());
  await expect(toast(page)).toContainText("Ý đang ở Lưu trữ");
});

test("archived and missing targets cannot open but can be detached", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await attach(page, CHAPTER);
  for (const [target_state, note] of [
    ["archived", "Đang ở Lưu trữ"],
    ["missing", "Nơi dùng không còn"],
  ]) {
    await page.reload();
    await patchUse(page, { target_state });
    await button(page, "Mở ý").click();
    await expect(uses(page)).toContainText(note);
    await expect(button(uses(page), CHAPTER)).toHaveCount(0);
    await uses(page)
      .getByRole("button", { name: /^Lệnh cho/ })
      .click();
    await expect(page.getByRole("menuitem")).toHaveText(["Gỡ nơi dùng này"]);
    await expect(page.getByRole("menuitem")).toBeEnabled();
  }
});

test("a failed state change goes back and retries the same request", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await attach(page, CHAPTER);
  await fault(page, { command: "ideaUseSet", code: "op.timeout" });
  await state(page, "Đã dùng").click();
  await expect(detail(page).getByRole("alert")).toBeVisible();
  await expect(state(page, "Tham khảo")).toBeChecked();
  await button(detail(page).getByRole("alert"), "Thử lại").click();
  await expect(state(page, "Đã dùng")).toBeChecked();
  const [first, second] = await calls(page, "ideaUseSet");
  expect(second).toEqual(first);
});

test("attaching while typing keeps the text and the next autosave", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await fault(page, { command: "ideaUpdate", hold: true });
  await editor(page).fill(body + ". Thư cho mẹ.");
  await attach(page, CHAPTER);
  await expect(editor(page)).toHaveValue(body + ". Thư cho mẹ.");
  await page.evaluate(() => window.lilikanSample.held.shift()());
  await editor(page).fill(body + ". Thư cho mẹ, chưa gửi.");
  await editor(page).blur();
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(2);
  await expect(button(page, "Xem bản mới")).toHaveCount(0);
  await reopen(page);
  await expect(editor(page)).toHaveValue(body + ". Thư cho mẹ, chưa gửi.");
  await expect(uses(page)).toHaveCount(1);
});

test("renames a tag everywhere and refuses a normalized duplicate", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await addTag(page, "Lá thư");
  await addTag(page, "la");
  await openTags(page);
  const dialog = manager(page);
  await dialog.getByRole("combobox", { name: "Phạm vi" }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).first().click();
  await expect(dialog.locator("[data-tag]")).toHaveCount(2);
  const row = dialog.locator("[data-tag]").filter({ hasText: "Lá thư" });
  await button(row, "Đổi tên").click();
  const rename = page.getByRole("dialog", { name: "Đổi tên tag «Lá thư»" });
  await rename.getByRole("textbox").fill("  LA ");
  await button(rename, "Đổi tên").click();
  await expect(rename).toContainText("Mùa gió chướng đã có tag tên này.");
  await fault(page, { command: "ideaTagRename", code: "module.off" });
  await rename.getByRole("textbox").fill("Thư Hạnh");
  await button(rename, "Đổi tên").click();
  await expect(rename).toContainText("Tính năng này đang tắt");
  await button(rename, "Đổi tên").click();
  await expect(rename).toBeHidden();
  await expect(dialog).toContainText("Thư Hạnh");
  await expect(detail(page)).toContainText("Thư Hạnh");
  await expect(page.locator("[data-idea-id]")).toContainText("Thư Hạnh");
});

test("counts archived ideas before removing and stays when a story is off", async ({
  page,
}) => {
  await start(page);
  await capture(page, LIBRARY_LABEL);
  await addTag(page, "Lá thư");
  await button(detail(page), "Lưu trữ").click();
  await expect(detail(page)).toHaveCount(0);
  await capture(page, LIBRARY_LABEL, "Ý thứ hai");
  await button(detail(page), "Thêm tag…").click();
  await page.getByRole("menuitem", { name: "Lá thư" }).click();
  await expect(detail(page)).toContainText("Lá thư");
  await openTags(page);
  await button(manager(page).locator("[data-tag]"), "Bỏ tag").click();
  const confirm = page.getByRole("dialog", { name: "Bỏ tag «Lá thư»?" });
  // P-F27 Phần 2, ca 6: tag của Thư viện nằm ở ý của mọi nơi.
  await expect(confirm).toContainText(
    "2 ý đang dùng tag này, chưa kể ý ở Truyện đang Lưu trữ.",
  );
  await expect(confirm).not.toContainText("của Thư viện");
  await expect(confirm).toContainText("không hoàn tác được");
  await fault(page, { command: "ideaTagRemove", code: "module.off" });
  await button(confirm, "Bỏ tag").click();
  await expect(confirm).toContainText("Tính năng này đang tắt");
  await expect(manager(page).locator("[data-tag]")).toHaveCount(1);
  await button(confirm, "Thử lại").click();
  await expect(confirm).toBeHidden();
  await expect(manager(page).locator("[data-tag]")).toHaveCount(0);
  await expect(detail(page)).toContainText("Chưa có tag nào.");
  await expect(toast(page)).not.toContainText("tag");
});

test("feature off and read-only keep uses readable with writes disabled", async ({
  page,
}) => {
  await start(page);
  await capture(page, "Mùa gió chướng");
  await attach(page, CHAPTER);
  const off = async () => {
    await expect(uses(page)).toContainText(CHAPTER);
    await expect(button(detail(page), "Gắn nơi dùng…")).toBeDisabled();
    await expect(state(page, "Đã dùng")).toBeDisabled();
    await uses(page)
      .getByRole("button", { name: /^Lệnh cho/ })
      .click();
    await expect(
      page.getByRole("menuitem", { name: "Gỡ nơi dùng này" }),
    ).toBeDisabled();
    await page.keyboard.press("Escape");
    await openTags(page);
    await expect(button(manager(page), "Thêm tag…")).toBeDisabled();
    await button(manager(page), "Đóng").click();
  };
  await page.reload();
  const disabled = { value: false, source: { kind: "catalog" } };
  for (let i = 0; i < 2; i++)
    await fault(page, {
      command: "cfgScopeGet",
      patch: { features: { "idea.quick": disabled, "idea.review": disabled } },
    });
  await button(page, "Mở ý").click();
  await expect(detail(page)).toContainText("Bật lại ở Bộ công cụ.");
  await off();
  await page.goto("/?vault=read-only#/p/ideas");
  await button(page, "Mở ý").click();
  await off();
});

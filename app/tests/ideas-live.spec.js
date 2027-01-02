import { expect, test } from "@playwright/test";

const body = "Hạnh giấu lá thư trong mái chèo";
const button = (root, name) => root.getByRole("button", { name, exact: true });
const detail = (page) => page.locator("[data-idea-detail]");
const editor = (page) => detail(page).getByLabel("Nội dung");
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
async function write(page, text = body) {
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Nội dung").fill(text);
  await button(dialog, "Ghi ý").click();
}
async function capture(page, text = body) {
  await write(page, text);
  await expect(editor(page)).toHaveValue(text);
}
test("captures in a story, edits, tags and restores across reloads", async ({
  page,
}) => {
  await start(page);
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await expect(button(dialog, "Ghi ý")).toBeDisabled();
  await dialog.getByRole("combobox", { name: "Nơi chứa" }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).first().click();
  await dialog.getByLabel("Nội dung").fill(body);
  await button(dialog, "Ghi ý").click();
  await expect(editor(page)).toHaveValue(body);
  const [req] = await calls(page, "ideaCreate");
  expect(req.body).toBe(body);
  expect(await calls(page, "ideaTagList")).toEqual([
    { scope_id: req.scope_id },
  ]);
  // P-F62 hàng 17: Truyện mới có sẵn vòng đời của ý.
  await expect(
    detail(page).getByRole("combobox", { name: "Vòng đời" }),
  ).toBeEnabled();
  await expect(page.locator("[data-idea-id]").first()).toHaveAttribute(
    "data-idea-id",
    req.op_id,
  );
  await button(detail(page), "Thêm tag…").click();
  await page.getByRole("menuitem", { name: "Tạo tag mới…" }).click();
  await page.getByRole("dialog").getByRole("textbox").fill("Lá thư");
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Tạo tag", exact: true })
    .click();
  await expect(detail(page)).toContainText("Lá thư");
  const [createdTag] = await calls(page, "ideaTagCreate");
  expect(createdTag).toMatchObject({ scope_id: req.scope_id, name: "Lá thư" });
  expect(await calls(page, "ideaTagLink")).toEqual([
    expect.objectContaining({
      idea_id: req.op_id,
      tag_id: createdTag.op_id,
      linked: true,
    }),
  ]);
  await page.reload();
  await button(page, "Mở ý").first().click();
  await expect(detail(page)).toContainText("Lá thư");
  const revised = body + ". Thư gửi cho mẹ.";
  await editor(page).fill(revised);
  await editor(page).blur();
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(1);
  expect((await calls(page, "ideaUpdate"))[0]).toMatchObject({
    idea_id: req.op_id,
    expected_rev: req.op_id,
    expected_title: "",
    body: revised,
  });
  await page.reload();
  await button(page, "Mở ý").first().click();
  await expect(editor(page)).toHaveValue(revised);
  await button(detail(page), "Lưu trữ").click();
  await button(page, "Hoàn tác").click();
  await expect.poll(() => calls(page, "ideaRestore")).toHaveLength(1);
  for (const cmd of ["ideaArchive", "ideaRestore"])
    expect((await calls(page, cmd))[0].idea_id).toBe(req.op_id);
  await page.reload();
  await button(page, "Mở ý").first().click();
  await expect(editor(page)).toHaveValue(revised);
  await expect(detail(page)).toContainText("Lá thư");
});
test("retries the same capture after a lost reply", async ({ page }) => {
  await start(page);
  await fault(page, { command: "ideaCreate", after: true, code: "op.timeout" });
  await write(page);
  await button(page.getByRole("dialog"), "Thử lại").click();
  await expect(editor(page)).toHaveValue(body);
  const reqs = await calls(page, "ideaCreate");
  expect(reqs).toHaveLength(2);
  expect(reqs[0]).toEqual(reqs[1]);
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
});
test("serializes revisions and keeps stale text", async ({ page }) => {
  await start(page);
  await capture(page);
  await fault(page, { command: "ideaUpdate", hold: true });
  await editor(page).fill("Một");
  await editor(page).blur();
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(1);
  await editor(page).fill("Hai");
  await editor(page).blur();
  await fault(page, { command: "ideaUpdate", code: "conflict.stale" });
  await page.evaluate(() => window.lilikanSample.held.shift()());
  await expect(button(page, "Xem bản mới")).toBeVisible();
  const [first, second] = await calls(page, "ideaUpdate");
  expect(second.expected_rev).toBe(first.op_id);
  await expect(editor(page)).toHaveValue("Hai");
  await button(page, "Xem bản mới").click();
  await expect(editor(page)).toHaveValue("Một");
});
test("waits for composition in dialog and editor", async ({ page }) => {
  await start(page);
  await button(page, "Ghi ý").first().click();
  const field = page.getByRole("dialog").getByLabel("Nội dung");
  await field.dispatchEvent("compositionstart");
  await field.fill("Ma");
  await field.press("Enter");
  expect(await calls(page, "ideaCreate")).toHaveLength(0);
  await field.fill(body);
  await field.dispatchEvent("compositionend");
  await button(page.getByRole("dialog"), "Ghi ý").click();
  await expect(editor(page)).toHaveValue(body);
  await page.clock.install();
  await editor(page).dispatchEvent("compositionstart");
  await editor(page).fill("Ma");
  await page.clock.fastForward(1000);
  expect(await calls(page, "ideaUpdate")).toHaveLength(0);
  await editor(page).fill("Mái");
  await editor(page).dispatchEvent("compositionend");
  await page.clock.fastForward(800);
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(1);
});
test("flushes the correct idea on selection and departure", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await capture(page, "Hai");
  await editor(page).fill("Đổi hai");
  await button(
    page.locator("[data-idea-id]").filter({ hasText: body }),
    "Mở ý",
  ).click();
  await expect(editor(page)).toHaveValue(body);
  await editor(page).fill("Đổi một");
  await page.evaluate(() => (location.hash = "#/library"));
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(2);
  const [a, b] = await calls(page, "ideaCreate");
  expect(
    (await calls(page, "ideaUpdate")).map((r) => [r.idea_id, r.body]),
  ).toEqual([
    [b.op_id, "Đổi hai"],
    [a.op_id, "Đổi một"],
  ]);
});
test("read-only vault disables capture", async ({ page }) => {
  await start(page, "?vault=read-only");
  await expect(button(page, "Ghi ý").first()).toBeDisabled();
});
// Nghiệm thu P-C34 ca 5: `readOnly()` (P-C26) theo kho đang mở. Đổi kho ngay trong app, không tải lại trang.
for (const [from, to, readOnly] of [
  ["writable", "read-only", "vault_folder !== null"],
  ["read-only", "writable", "vault_folder === null"],
])
  test(`capture follows a switch from a ${from} vault to a ${to} one`, async ({
    page,
  }) => {
    // Bộ lệnh mẫu trả cùng một quyền cho mọi kho; ở đây kho mở lúc đầu và kho vừa phục hồi khác quyền.
    await page.route("**/sample-commands.ts*", async (route) => {
      const response = await route.fetch();
      const source = await response.text();
      const pattern =
        /read_only: options\.readOnly === true(?=,\s*last_backup)/;
      expect(source).toMatch(pattern);
      await route.fulfill({
        response,
        body: source.replace(pattern, `read_only: ${readOnly}`),
      });
    });
    const expectCapture = (kind) =>
      kind === "read-only"
        ? expect(button(page, "Ghi ý").first()).toBeDisabled()
        : expect(button(page, "Ghi ý").first()).toBeEnabled();
    await start(page);
    await expect(page.getByText("Chưa có ý tưởng nào.")).toBeVisible();
    await expectCapture(from);

    await page.evaluate(() => (location.hash = "#/settings/data"));
    await button(page, "Phục hồi toàn Thư viện…").click();
    const dialog = page.getByRole("dialog");
    await button(dialog, "Tiếp").click();
    await button(dialog, "Phục hồi").click();
    await button(dialog, "Mở kho mới").click();
    await expect
      .poll(async () => (await calls(page, "vaultOpen")).length)
      .toBe(2);
    await expect(page).toHaveURL(/#\/library$/);

    await page.evaluate(() => (location.hash = "#/p/ideas"));
    await expect(page.getByText("Chưa có ý tưởng nào.")).toBeVisible();
    await expectCapture(to);
  });
for (const width of [840, 1280])
  test("detail stays beside the list at " + width, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    await start(page);
    await capture(page);
    const main = await page.locator("[data-ideas-main]").boundingBox();
    const aside = await detail(page).boundingBox();
    expect(aside.width).toBe(360);
    expect(main.x + main.width).toBeLessThanOrEqual(aside.x + 1);
    expect(aside.x + aside.width).toBeLessThanOrEqual(width);
    expect(Math.abs(main.y - aside.y)).toBeLessThan(2);
  });

test("captures in the selected story and sets review state", async ({
  page,
}) => {
  await start(page);
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: "Nơi chứa" }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).first().click();
  await dialog.getByLabel("Nội dung").fill(body);
  const features = {
    "idea.quick": { value: true, source: { kind: "catalog" } },
    "idea.review": { value: true, source: { kind: "catalog" } },
  };
  await fault(page, { command: "cfgScopeGet", patch: { features } });
  await button(dialog, "Ghi ý").click();
  await expect(editor(page)).toHaveValue(body);
  const [req] = await calls(page, "ideaCreate");
  expect(await calls(page, "cfgScopeGet")).toContainEqual({
    target: { kind: "story", id: req.scope_id },
  });
  await detail(page).getByRole("combobox", { name: "Vòng đời" }).click();
  await page.getByRole("option", { name: "Giữ", exact: true }).click();
  await expect
    .poll(() => calls(page, "ideaLifecycleSet"))
    .toContainEqual(
      expect.objectContaining({ idea_id: req.op_id, lifecycle_code: "keep" }),
    );
  await page.reload();
  await expect(page.locator("[data-idea-id]")).toContainText("Giữ");
});
test("without the idea lifecycle the state stays readable and says why", async ({
  page,
}) => {
  await start(page);
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: "Nơi chứa" }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).first().click();
  await dialog.getByLabel("Nội dung").fill(body);
  await button(dialog, "Ghi ý").click();
  const [{ scope_id }] = await calls(page, "ideaCreate");
  // Tác giả tự tắt vòng đời ở Truyện đó.
  await page.evaluate((story) => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    state.tools ??= { rows: {}, received: {}, turns: [] };
    state.tools.rows[story] = {
      modules: {},
      features: { "idea.review": false },
      kit: null,
    };
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  }, scope_id);
  await page.reload();
  await page.locator("[data-idea-id]").first().click();
  await expect(
    detail(page).getByRole("combobox", { name: "Vòng đời" }),
  ).toBeDisabled();
  await expect(detail(page)).toContainText("tính năng duyệt ý đang tắt");
});
test("keeps the draft on module.off and stays when leaving fails", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await fault(page, { command: "ideaUpdate", code: "module.off" });
  await editor(page).fill("Bản chưa lưu");
  const stay = page.waitForEvent("dialog").then((d) => d.accept());
  await page.evaluate(() => (location.hash = "#/library"));
  await stay;
  await expect(editor(page)).toHaveValue("Bản chưa lưu");
  await expect(detail(page)).toContainText("Tính năng này đang tắt");
  await button(detail(page), "Thử lại").click();
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(2);
});
test("ignores an older filter response and disables archive search", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  const search = page.locator("[data-search] input");
  await fault(page, {
    command: "ideaList",
    match: { text: "khác" },
    hold: true,
  });
  await search.fill("khác");
  await expect
    .poll(() => page.evaluate(() => window.lilikanSample.held.length))
    .toBe(1);
  await search.fill("mai cheo");
  await expect
    .poll(async () => (await calls(page, "ideaList")).at(-1)?.text)
    .toBe("mai cheo");
  await page.evaluate(() => window.lilikanSample.held.shift()());
  await expect(page.locator("[data-idea-id]")).toHaveCount(1);
  await page
    .locator("[data-ideas-main]")
    .getByRole("combobox", { name: "Vòng đời" })
    .click();
  await page.getByRole("option", { name: "Lưu trữ" }).click();
  await expect(search).toBeDisabled();
  await expect
    .poll(async () => (await calls(page, "ideaList")).at(-1)?.archived)
    .toBe(true);
});

test("discards only after declining to stay on save failure", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await fault(page, { command: "ideaUpdate", code: "db.busy" });
  await editor(page).fill("Bỏ thay đổi");
  const discard = page.waitForEvent("dialog").then((d) => d.dismiss());
  await page.evaluate(() => (location.hash = "#/library"));
  await discard;
  await expect(detail(page)).toHaveCount(0);
  await page.goto("/#/p/ideas");
  await button(page, "Mở ý").first().click();
  await expect(editor(page)).toHaveValue(body);
});

test("does not lose input while a different detail is loading", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await capture(page, "Hai");
  await fault(page, { command: "ideaGet", hold: true });
  await button(
    page.locator("[data-idea-id]").filter({ hasText: body }),
    "Mở ý",
  ).click();
  await expect
    .poll(() => page.evaluate(() => window.lilikanSample.held.length))
    .toBe(1);
  await editor(page).fill("Hai vừa sửa");
  await page.evaluate(() => window.lilikanSample.held.shift()());
  await expect(editor(page)).toHaveValue(body);
  await page.reload();
  await expect(
    page.locator("[data-idea-id]").filter({ hasText: "Hai vừa sửa" }),
  ).toHaveCount(1);
});
test("a legacy idea without a body document is view only", async ({ page }) => {
  await start(page);
  await capture(page);
  const [created] = await calls(page, "ideaCreate");
  await button(page, "Đóng chi tiết").click();
  await fault(page, {
    command: "ideaGet",
    patch: {
      idea: {
        id: created.op_id,
        scope_id: created.scope_id,
        title: "Ý cũ",
        body: "",
        revision_id: null,
        lifecycle_code: "new",
        archived: false,
      },
    },
  });
  await button(page, "Mở ý").click();
  await expect(editor(page)).toHaveAttribute("readonly", "");
  await expect(button(detail(page), "Thêm tag…")).toHaveCount(0);
  await expect(button(detail(page), "Lưu trữ")).toBeDisabled();
});

test("leaving the embedded library tab waits for a failed update", async ({
  page,
}) => {
  await start(page);
  await page.goto("/#/library");
  await page.getByRole("tab", { name: /^Ý tưởng/ }).click();
  await capture(page);
  await fault(page, { command: "ideaUpdate", hold: true, code: "db.busy" });
  await editor(page).fill("Chữ trong tab");
  await page.getByRole("tab", { name: /Bản thảo/ }).click();
  await expect
    .poll(() => page.evaluate(() => window.lilikanSample.held.length))
    .toBe(1);
  await expect(editor(page)).toBeVisible({ timeout: 1500 });
  const stay = page.waitForEvent("dialog").then((d) => d.accept());
  await page.evaluate(() => window.lilikanSample.held.shift()());
  await stay;
  await expect(editor(page)).toHaveValue("Chữ trong tab");
  await button(detail(page), "Thử lại").click();
  await expect.poll(() => calls(page, "ideaUpdate")).toHaveLength(2);
  await page.getByRole("tab", { name: /Bản thảo/ }).click();
  await expect(detail(page)).toHaveCount(0);
});

test("B1 saves replacement after blank pause across reload", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await page.clock.install();
  await editor(page).fill("");
  await page.clock.fastForward(1200);
  await editor(page).fill("Viết lại hoàn toàn");
  await page.clock.fastForward(2500);
  expect
    .soft((await calls(page, "ideaUpdate")).at(-1)?.body)
    .toBe("Viết lại hoàn toàn");
  await editor(page).blur();
  await page.reload();
  await button(page, "Mở ý").first().click();
  await expect(editor(page)).toHaveValue("Viết lại hoàn toàn", {
    timeout: 2000,
  });
});
for (const code of ["db.busy", "op.timeout", "conflict.state"]) {
  test("B1 edit then blur after " + code, async ({ page }) => {
    await start(page);
    await capture(page);
    await fault(page, {
      command: "ideaUpdate",
      code,
      after: code === "op.timeout",
    });
    await editor(page).fill("Một");
    await editor(page).blur();
    await expect(detail(page).getByRole("alert")).toBeVisible();
    await editor(page).fill("Hai");
    await editor(page).blur();
    const updates = await calls(page, "ideaUpdate");
    if (code === "conflict.state") {
      expect(updates).toHaveLength(1);
      await expect(editor(page)).toHaveValue("Hai");
      return;
    }
    expect(updates.map((r) => r.body)).toEqual(
      code === "op.timeout" ? ["Một", "Một", "Hai"] : ["Một", "Hai"],
    );
    if (code === "op.timeout") {
      expect(updates[1]).toEqual(updates[0]);
      expect(updates[2].expected_rev).toBe(updates[0].op_id);
    }
  });
}

test("undo waits for archive refresh and ignores unrelated draft errors", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await capture(page, "Ý khác");
  await fault(page, { command: "ideaList", hold: true });
  await button(detail(page), "Lưu trữ").click();
  await expect
    .poll(() => page.evaluate(() => window.lilikanSample.held.length))
    .toBe(1);
  await expect.soft(button(page, "Hoàn tác")).toHaveCount(0, { timeout: 300 });
  await page.evaluate(() => window.lilikanSample.held.shift()());
  await button(page, "Mở ý").click();
  await fault(page, { command: "ideaUpdate", code: "db.busy" });
  await editor(page).fill("Bản nháp");
  await editor(page).blur();
  await expect(detail(page).getByRole("alert")).toBeVisible();
  await button(page, "Hoàn tác").click();
  await expect
    .poll(() => calls(page, "ideaRestore"), { timeout: 2000 })
    .toHaveLength(1);
  await expect(editor(page)).toHaveValue("Bản nháp");
});
test("failed archive does not lock a different idea", async ({ page }) => {
  await start(page);
  await capture(page);
  await capture(page, "Ý khác");
  await fault(page, { command: "ideaArchive", code: "module.off" });
  await button(detail(page), "Lưu trữ").click();
  await expect(
    page.locator("[data-ideas-main]").getByRole("alert"),
  ).toBeVisible();
  await button(
    page.locator("[data-idea-id]").filter({ hasText: body }),
    "Mở ý",
  ).click();
  await expect(editor(page)).toHaveValue(body);
  await expect(button(detail(page), "Lưu trữ")).toBeEnabled({ timeout: 2000 });
});
test("filter supersedes failed cursor and autosave preserves expanded list", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await page.evaluate(() => {
    const data = JSON.parse(sessionStorage.getItem("lilikan.ideas"));
    const [row] = data.rows;
    data.rows = Array.from({ length: 26 }, (_, i) => ({
      ...row,
      idea: {
        ...row.idea,
        id: crypto.randomUUID(),
        body: `${row.idea.body} ${i}`,
      },
    }));
    sessionStorage.setItem("lilikan.ideas", JSON.stringify(data));
  });
  await page.reload();
  await expect(button(page, "Hiện thêm")).toBeVisible();
  await fault(page, { command: "ideaList", code: "db.busy" });
  await button(page, "Hiện thêm").click();
  await expect(button(page, "Thử lại")).toBeVisible();
  await page.locator("[data-search] input").fill("mai cheo");
  await expect
    .poll(async () => (await calls(page, "ideaList")).at(-1)?.text)
    .toBe("mai cheo");
  await expect.soft(button(page, "Thử lại")).toHaveCount(0, { timeout: 1000 });
  await button(page, "Hiện thêm").click();
  const rows = page.locator("[data-idea-id]");
  await expect(rows).toHaveCount(26);
  await button(rows.last(), "Mở ý").click();
  await editor(page).fill(body + " mới");
  await editor(page).blur();
  await expect(rows.first()).toContainText("mới");
  await expect(rows).toHaveCount(26, { timeout: 1500 });
});
test("A26 empty actions, reset and short use label", async ({ page }) => {
  await start(page);
  await expect(button(page, "Ghi ý")).toHaveCount(2);
  await capture(page);
  await page.locator("[data-search] input").fill("Không khớp");
  await button(page, "Bỏ lọc").click();
  await expect(page.locator("[data-search] input")).toBeFocused();
  await expect(page.locator("[data-idea-id] > span").nth(2)).toContainText(
    /Mới · Chưa gắn$/,
  );
});

// Nghiệm thu P-G02 ca 8: chỉ mục chưa kịp thì nói đang cập nhật, không nói là không có, rồi tự đọc lại.
test("says the search is updating instead of claiming no match", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await button(detail(page), "Đóng chi tiết").click();
  const main = page.locator("[data-ideas-main]");
  const search = page.locator("[data-search] input");
  await fault(page, {
    command: "ideaList",
    match: { text: "thư chèo" },
    patch: { items: [], total: 0, next: null, index_updating: true },
  });
  await search.fill("thư chèo");
  await expect(main.getByText("Đang cập nhật tìm kiếm…")).toBeVisible();
  await expect(main.getByText("Không có mục khớp bộ lọc.")).toHaveCount(0);
  await expect(main.locator("[data-idea-id]")).toHaveCount(1);
  await expect(main.getByText("Đang cập nhật tìm kiếm…")).toHaveCount(0);
  const asked = async () =>
    (await calls(page, "ideaList")).filter((r) => r.text === "thư chèo").length;
  expect(await asked()).toBe(2);
  // Chỉ mục đã kịp thì không hỏi thêm.
  await page.waitForTimeout(1500);
  expect(await asked()).toBe(2);

  await search.fill("thư sóng");
  await expect(main.getByText("Không có mục khớp bộ lọc.")).toBeVisible();
});

// Nghiệm thu P-G02 ca 7b: lựa chọn «Chưa sử dụng» đứng ngay sau «Mọi nơi dùng».
test("offers the ideas that are not used yet", async ({ page }) => {
  await start(page);
  await capture(page);
  const main = page.locator("[data-ideas-main]");
  await main.getByRole("combobox", { name: "Nơi dùng" }).click();
  await expect(page.getByRole("option")).toHaveText([
    "Mọi nơi dùng",
    "Chưa sử dụng",
    "Chưa gắn",
    "Tham khảo",
    "Dự định dùng",
    "Đã dùng",
  ]);
  await page.getByRole("option", { name: "Chưa sử dụng" }).click();
  await expect
    .poll(async () => (await calls(page, "ideaList")).at(-1)?.use_code)
    .toBe("unused");
  await expect(main.locator("[data-idea-id]")).toHaveCount(1);
});

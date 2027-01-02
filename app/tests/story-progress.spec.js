// Nghiệm thu P-E09 trên đường lệnh của app.
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";
const story = "00000000-0000-0000-0000-000000000010";
const route = "/#/story/" + story + "?tab=progress";
const button = (page, name) => page.getByRole("button", { name, exact: true });
// Nội dung tab Tiến độ, bên trong có hàng tab riêng của màn.
const screen = (page) =>
  page.getByRole("tabpanel", { name: "Tiến độ", exact: true });
const ipc = (page) => sampleIpc((fn, arg) => page.evaluate(fn, arg));
const close = (page) =>
  page.evaluate(async () =>
    (
      await import("/src/lib/workspace/writing-session.ts")
    ).requestWindowClose(),
  );
test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});
async function target(page) {
  await button(page, "Thêm nơi đăng").click();
  await page.getByRole("dialog").getByRole("textbox").fill("Blog");
  await button(page.getByRole("dialog"), "Thêm").click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
}
async function record(page, link, day) {
  await button(page, "Ghi lần đăng…").click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: /Chương/ }).click();
  await page.getByRole("option", { name: /Cầu Bến Gió/ }).click();
  if (day) await dialog.getByLabel("Ngày đăng").fill(day);
  await dialog.getByLabel("Liên kết").fill(link);
  await button(dialog, "Ghi lần đăng").click();
  await expect(button(page, "Hoàn tác")).toBeVisible();
}
// Nút của hàng mở bản đã đăng (P-F46); ngày và liên kết của lần đăng nằm ở ⋯.
async function showRecord(page, row) {
  await row.getByRole("button", { name: /^Thêm lệnh của/ }).click();
  await page.getByRole("menuitem", { name: "Xem lần đăng" }).click();
}
const writes = async (page) =>
  (await ipc(page).calls())
    .filter((c) => c.command === "pubRecordAdd")
    .map((c) => c.req);
test("P-E09 · lối vào, tải lại và Hoàn tác", async ({ page }) => {
  await page.setViewportSize({ width: 840, height: 800 });
  await page.goto("/#/story/" + story);
  await page.getByRole("tab", { name: "Tiến độ", exact: true }).click();
  await target(page);
  await page.reload();
  await record(page, "https://example.com/1");
  await button(page, "Hoàn tác").click();
  expect(await close(page)).toBe(true);
  expect(await writes(page)).toEqual([]);
  expect(await pageWidth(page)).toBeLessThanOrEqual(840);
});
const storyLinks = (page) =>
  page.locator('.actions a[href*="?story="]').allTextContents();
test("TL · Cần xử lý đứng trước Tiến độ, mỗi liên kết một lần", async ({
  page,
}) => {
  await page.goto("/#/story/" + story);
  await expect(
    page.getByRole("tab", { name: "Tiến độ", exact: true }),
  ).toBeVisible();
  // Liên kết Timeline hiện sau khi đọc xong công cụ của Truyện (P-E19), nên chờ đủ danh sách.
  await expect
    .poll(async () => (await storyLinks(page)).map((text) => text.trim()))
    .toEqual(["Bộ công cụ", "Hành trình viết", "Timeline"]);
});
// Lõi từ chối đọc công cụ khi chưa mở kho; cầu mẫu vẫn trả lời nên ca này kiểm thứ tự gọi.
test("TL · tải lại ở trang Truyện chỉ đọc công cụ sau khi kho mở", async ({
  page,
}) => {
  await page.addInitScript(() => {
    globalThis.lilikanSample.faults.push({
      command: "vaultOpen",
      callNumber: 1,
      hold: true,
    });
  });
  await page.goto("/#/story/" + story);
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  const reads = async () =>
    (await ipc(page).calls()).filter((c) => c.command === "cfgScopeGet");
  expect(await reads()).toEqual([]);
  await ipc(page).release("vaultOpen", 1);
  await expect(
    page.getByRole("tab", { name: "Tiến độ", exact: true }),
  ).toBeVisible();
  expect(await reads()).toHaveLength(1);
});
for (const [state, fault] of [
  ["tắt", { patch: { features: { "lib.pub": { value: false } } } }],
  ["đọc lỗi", { code: "db.busy" }],
])
  test(
    "TL · Đăng kỳ " + state + " thì không có lối vào Tiến độ",
    async ({ page }) => {
      await page.addInitScript((extra) => {
        globalThis.lilikanSample.faults.push({
          command: "cfgScopeGet",
          ...extra,
        });
      }, fault);
      await page.goto("/#/story/" + story);
      await expect(
        page.getByRole("tab", { name: "Cần xử lý", exact: true }),
      ).toBeVisible();
      await expect
        .poll(async () =>
          (await ipc(page).calls()).some((c) => c.command === "cfgScopeGet"),
        )
        .toBe(true);
      // Hai khung hình đủ cho kết quả đọc đi tới màn, nếu nó làm liên kết hiện ra.
      await page.evaluate(
        () =>
          new Promise((done) =>
            requestAnimationFrame(() => requestAnimationFrame(done)),
          ),
      );
      await expect(
        page.getByRole("tab", { name: "Tiến độ", exact: true }),
      ).toHaveCount(0);
    },
  );
test("P-E09 · kho chỉ đọc", async ({ page }) => {
  await page.goto("/?vault=read-only" + route.slice(1));
  await expect(button(page, "Thêm nơi đăng")).toBeDisabled();
});
for (const second of [false, true])
  test("P-E09 · mất hai phản hồi, đóng lần hai " + second, async ({ page }) => {
    await page.goto(route);
    await target(page);
    const hook = ipc(page);
    await hook.fail("pubRecordAdd", 1, "op.timeout", {
      hold: true,
      after: true,
    });
    await hook.fail("pubRecordAdd", 2, "op.timeout", { after: true });
    await record(page, "https://example.com/A");
    await record(page, "https://example.com/B");
    await expect.poll(() => hook.held()).toHaveLength(1);
    await page.evaluate(() => {
      globalThis.closingTest =
        import("/src/lib/workspace/writing-session.ts").then((m) =>
          m.requestWindowClose(),
        );
    });
    expect(await writes(page)).toHaveLength(1);
    await hook.release("pubRecordAdd", 1);
    expect(await page.evaluate(() => globalThis.closingTest)).toBe(false);
    await expect(page.getByRole("alert")).toContainText("chưa gửi");
    await expect(page.getByRole("alert")).toContainText(
      "https://example.com/A",
    );
    await expect(page.getByRole("alert")).toContainText(
      "https://example.com/B",
    );
    const [a, retry] = await writes(page);
    expect(retry).toEqual(a);
    expect(await writes(page)).toHaveLength(2);
    // Không rời màn khi việc đầu chưa rõ kết quả. Đổi kho phải dùng cùng cổng.
    expect(
      await page.evaluate(async () => {
        const gate = await import("/src/lib/workspace/pending-saves.ts");
        return (await gate.sendPendingSaves()) === "done";
      }),
    ).toBe(false);
    await page.evaluate(() => {
      location.hash = "#/story/" + crypto.randomUUID() + "?tab=progress";
    });
    await expect
      .poll(() => page.evaluate(() => location.hash))
      .toBe(route.slice(1));
    await expect(page.getByRole("alert")).toContainText(
      "https://example.com/B",
    );
    if (second) {
      expect(await close(page)).toBe(true);
      expect(await writes(page)).toHaveLength(2);
      return;
    }
    await button(page, "Thử lại").click();
    await expect.poll(() => writes(page)).toHaveLength(4);
    const [, , manual, b] = await writes(page);
    expect(manual).toEqual(a);
    expect(b.op_id).not.toBe(a.op_id);
    expect(b.context_id).toBe(a.context_id);
    expect(b.published_link).toMatch(/B$/);
    await expect
      .poll(async () =>
        (await hook.calls()).filter(
          (c) => c.command === "pubRecordAdd" && c.done,
        ),
      )
      .toHaveLength(4);
    await page.getByRole("tab", { name: /Lần đăng/ }).click();
    const first = screen(page).getByRole("listitem").first();
    await showRecord(page, first);
    await expect(
      page.getByText(/https:\/\/example.com\/B/).first(),
    ).toBeVisible();
    await page.reload();
    await page.getByRole("tab", { name: /Lần đăng/ }).click();
    await showRecord(page, first);
    await expect(
      page.getByText(/https:\/\/example.com\/B/).first(),
    ).toBeVisible();
    await expect(screen(page).getByRole("listitem")).toHaveCount(2);
  });

// Nghiệm thu P-E09: khe giữa hai lệnh, không chuyển tuyến hoặc kho khi A chưa xong.
test("P-E09 · đổi Truyện và đổi kho đợi cả hai việc", async ({ page }) => {
  await page.goto(route);
  await target(page);
  const hook = ipc(page);
  await hook.hold("pubRecordAdd", 1);
  await hook.hold("pubRecordAdd", 2);
  await record(page, "https://example.com/A");
  await record(page, "https://example.com/B");
  await expect.poll(() => hook.held()).toHaveLength(1);
  await page.evaluate(() => {
    globalThis.vaultGate = import("/src/lib/workspace/pending-saves.ts").then(
      async (m) => {
        const ok = (await m.sendPendingSaves()) === "done";
        globalThis.vaultChanged = ok;
        return ok;
      },
    );
    location.hash = "#/story/00000000-0000-0000-0000-000000000010";
  });
  await hook.release("pubRecordAdd", 1);
  await expect
    .poll(() => hook.held())
    .toEqual([{ command: "pubRecordAdd", callNumber: 2 }]);
  expect(await page.evaluate(() => globalThis.vaultChanged)).toBeUndefined();
  await expect(
    page.getByRole("heading", { name: "Tiến độ", exact: true }),
  ).toBeVisible();
  await hook.release("pubRecordAdd", 2);
  expect(await page.evaluate(() => globalThis.vaultGate)).toBe(true);
  await expect(
    page.getByRole("tab", { name: "Tiến độ", exact: true }),
  ).toBeVisible();
  const [a, b] = await writes(page);
  expect(a.context_id).toBe(b.context_id);
  expect(a.published_link).toMatch(/A$/);
  expect(b.published_link).toMatch(/B$/);
});
test("P-E09 · hai đích, một lựa chọn khi ghi", async ({ page }) => {
  await page.goto(route);
  await target(page);
  // Gói cũ có mốc Sẵn sàng ở nơi đăng không còn là mặc định.
  const previous = await page.evaluate(() => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const progress = Object.values(state.publications)[0];
    const chapter = state.chapters.find((c) => c.title === "Cầu Bến Gió");
    const mark = {
      progress_id: crypto.randomUUID(),
      chapter_id: chapter.chapter_id,
      target_id: crypto.randomUUID(),
      revision_id: state.docs[chapter.doc_id].revision_id,
    };
    progress.targets.push({
      target_id: mark.target_id,
      name: "Bản tin",
      is_default: false,
    });
    progress.readiness.push(mark);
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    return { mark, primary: progress.targets[0].target_id };
  });
  await page.reload();
  await button(page, "Ghi lần đăng…").click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByText("Blog", { exact: true })).toBeVisible();
  await expect(dialog.getByText("Bản tin", { exact: true })).toHaveCount(0);
  await button(dialog, "Hủy").click();
  const more = page.getByRole("button", {
    name: /Thêm lệnh của .*Cầu Bến Gió/,
  });
  await more.click();
  await page.getByRole("menuitem", { name: "Thu hồi sẵn sàng đăng" }).click();
  await expect(button(page, "Hoàn tác")).toBeVisible();
  const flush = () =>
    page.evaluate(
      async () =>
        (await (
          await import("/src/lib/workspace/pending-saves.ts")
        ).sendPendingSaves()) === "done",
    );
  expect(await flush()).toBe(true);
  const revoke = (await ipc(page).calls()).find(
    (c) => c.command === "pubReadinessRevoke",
  );
  expect(revoke.req.progress_id).toBe(previous.mark.progress_id);
  await more.click();
  await page.getByRole("menuitem", { name: "Xác nhận sẵn sàng đăng…" }).click();
  await expect(dialog.getByText("Blog", { exact: true })).toBeVisible();
  await expect(dialog.getByText("Bản tin", { exact: true })).toHaveCount(0);
  await button(dialog, "Xác nhận").click();
  await expect(button(page, "Hoàn tác")).toBeVisible();
  expect(await flush()).toBe(true);
  const sent = (await ipc(page).calls()).filter(
    (c) => c.command === "pubReadinessConfirm",
  );
  expect(sent.map((c) => c.req.target_id)).toEqual([previous.primary]);
});

test("P-E09 · thêm nơi đăng mất cả hai phản hồi giữ tên và ID", async ({
  page,
}) => {
  await page.goto(route);
  const hook = ipc(page);
  for (const n of [1, 2])
    await hook.fail("pubTargetCreate", n, "op.timeout", { after: true });
  await button(page, "Thêm nơi đăng").click();
  const dialog = page.getByRole("dialog");
  const field = dialog.getByRole("textbox");
  await field.fill("Blog");
  await button(dialog, "Thêm").click();
  await expect(dialog.getByRole("alert")).toBeVisible();
  await expect(field).toHaveValue("Blog");
  await expect(field).toBeDisabled();
  await button(dialog, "Thử lại").click();
  await expect(dialog).toHaveCount(0);
  const reqs = (await hook.calls())
    .filter((c) => c.command === "pubTargetCreate")
    .map((c) => c.req);
  expect(reqs).toHaveLength(3);
  expect(reqs[0].op_id).toBeTruthy();
  expect(reqs).toEqual([reqs[0], reqs[0], reqs[0]]);
  expect(
    await page.evaluate(() =>
      Object.values(
        JSON.parse(sessionStorage.getItem("lilikan.sample")).publications,
      )[0].targets.map((t) => t.name),
    ),
  ).toEqual(["Blog"]);
});
test("P-E09 · thêm lỗi giữ tên, thử lại, ghi xong đọc lại khi rời trang", async ({
  page,
}) => {
  await page.goto(route);
  await ipc(page).fail("pubTargetCreate", 1, "input.invalid");
  await button(page, "Thêm nơi đăng").click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox").fill("Blog");
  await button(dialog, "Thêm").click();
  await expect(dialog.getByRole("alert")).toBeVisible();
  await expect(dialog.getByRole("textbox")).toHaveValue("Blog");
  await button(dialog, "Thêm").click();
  await record(page, "https://example.com/post");
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(
    page.getByRole("tablist", { name: "Mục của Truyện" }),
  ).toHaveCount(0);
  const [req] = await writes(page);
  expect(req.revisions).toHaveLength(1);
  expect(req.revisions[0].doc_id).toBe("00000000-0000-0000-0000-000000000014");
  expect(req.tz_offset_min).toBe(
    await page.evaluate(
      (ms) => -new Date(ms).getTimezoneOffset() || 0,
      req.published_utc_ms,
    ),
  );
  await page.goto(route);
  await page.reload();
  await expect(
    page
      .getByRole("listitem")
      .filter({ hasText: "Cầu Bến Gió" })
      .getByText("Đã đăng", { exact: true }),
  ).toBeVisible();
});

// Nghiệm thu P-E09: có hai Chương đã viết, Đăng kỳ bật và chưa có nơi đăng.
test("P-E09 · ghi hôm qua, xác nhận Chương 2 rồi đóng ngay", async ({
  page,
}) => {
  await page.goto(route);
  await target(page);
  await page.evaluate(() => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const first = state.chapters.find((c) => c.title === "Cầu Bến Gió");
    const doc_id = crypto.randomUUID();
    state.docs[doc_id] = {
      ...state.docs[first.doc_id],
      revision_id: crypto.randomUUID(),
    };
    state.chapters.push({
      ...first,
      doc_id,
      chapter_id: crypto.randomUUID(),
      chapter_no: 2,
      title: "Chương tiếp",
      sort_key: first.sort_key + "a",
    });
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  });
  await page.reload();
  const yesterday = await page.evaluate(() => {
    const date = new Date();
    date.setDate(date.getDate() - 1);
    date.setHours(12, 0, 0, 0);
    return {
      text: date.toLocaleDateString("vi-VN"),
      ms: date.getTime(),
      offset: -date.getTimezoneOffset() || 0,
    };
  });
  await record(page, "https://example.com/yesterday", yesterday.text);
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(
    page.getByRole("tablist", { name: "Mục của Truyện" }),
  ).toHaveCount(0);
  const [req] = await writes(page);
  expect(req).toMatchObject({
    published_link: "https://example.com/yesterday",
    published_utc_ms: yesterday.ms,
    tz_offset_min: yesterday.offset,
    language_tag: "vi",
  });
  await page.goto(route);
  await page.reload();
  await page
    .getByRole("button", { name: /Thêm lệnh của .*Chương tiếp/ })
    .click();
  await page.getByRole("menuitem", { name: "Xác nhận sẵn sàng đăng…" }).click();
  await button(page.getByRole("dialog"), "Xác nhận").click();
  await expect(button(page, "Hoàn tác")).toBeVisible();
  expect(await close(page)).toBe(true);
  const confirm = (await ipc(page).calls()).find(
    (c) => c.command === "pubReadinessConfirm",
  ).req;
  expect(confirm.context_id).toBe(req.context_id);
  expect(confirm.target_id).toBe(req.target_id);
  expect(confirm.chapter_id).not.toBe(req.chapter_id);
  await page.reload();
  await page.getByRole("tab", { name: "Kho sẵn sàng" }).click();
  await expect(
    page.getByRole("listitem").filter({ hasText: "Chương tiếp" }),
  ).toHaveCount(1);
});
test("P-E09 · đóng chờ đủ hai việc, một lần gửi lại sau khi đã ghi", async ({
  page,
}) => {
  await page.goto(route);
  await target(page);
  const hook = ipc(page);
  await hook.fail("pubRecordAdd", 1, "op.timeout", { hold: true, after: true });
  await hook.hold("pubRecordAdd", 3);
  await record(page, "https://example.com/A");
  await record(page, "https://example.com/B");
  await page.evaluate(async () => {
    const m = await import("/src/lib/workspace/writing-session.ts");
    globalThis.completion = m
      .requestWindowClose()
      .then((ok) => (globalThis.closedResult = ok));
  });
  await hook.release("pubRecordAdd", 1);
  await expect
    .poll(() => hook.held())
    .toEqual([{ command: "pubRecordAdd", callNumber: 3 }]);
  expect(await page.evaluate(() => globalThis.closedResult)).toBeUndefined();
  const [a, replay, b] = await writes(page);
  expect(replay).toEqual(a);
  expect(b.op_id).not.toBe(a.op_id);
  await hook.release("pubRecordAdd", 3);
  expect(await page.evaluate(() => globalThis.completion)).toBe(true);
  await page.reload();
  await page.getByRole("tab", { name: "Lần đăng" }).click();
  await expect(screen(page).getByRole("listitem")).toHaveCount(2);
});

for (const key of ["Escape", "×"])
  test("R1 · giữ hộp khi lưu " + key, async ({ page }) => {
    await page.goto(route);
    const hook = ipc(page);
    await hook.fail("pubTargetCreate", 1, "db.disk_full", { hold: true });
    await button(page, "Thêm nơi đăng").click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("textbox").fill("Blog");
    await button(dialog, "Thêm").click();
    await expect.poll(() => hook.held()).toHaveLength(1);
    if (key === "Escape") await page.keyboard.press(key);
    else await dialog.locator(".close").click({ force: true });
    await hook.release("pubTargetCreate", 1);
    await expect(dialog.getByRole("alert")).toBeVisible();
    await expect(dialog.getByRole("textbox")).toHaveValue("Blog");
    expect(await close(page)).toBe(false);
    // Hộp nhập tay hỏi ngay lần đóng đầu (P-F25).
    await button(page, "Ở lại").click();
    await expect(dialog).toHaveCount(1);
    await dialog.getByRole("button", { name: /^(Thêm|Thử lại)$/ }).click();
    await expect(dialog).toHaveCount(0);
    const calls = (await hook.calls()).filter(
      (c) => c.command === "pubTargetCreate",
    );
    expect(calls[1].req).toEqual(calls[0].req);
  });

for (const fail of [false, true])
  test("R2 · đọc treo sau khi ghi, lỗi " + fail, async ({ page }) => {
    await page.clock.install();
    await page.goto(route);
    await target(page);
    const hook = ipc(page);
    await hook.hold("pubStoryProgressGet", 3);
    if (fail) await hook.fail("pubRecordAdd", 1, "input.invalid");
    await record(page, "https://example.com/held");
    const result = close(page);
    await expect.poll(() => hook.held()).toHaveLength(1);
    expect(await writes(page)).toHaveLength(1);
    await page.clock.fastForward(PARAMS.luu.cho_ket_qua_toi_da);
    expect(await result).toBe(!fail);
    await expect(page.getByRole("alert")).toBeVisible();
    if (fail) expect(await close(page)).toBe(true);
    else await button(page, "Thử lại").click();
    await hook.release("pubStoryProgressGet", 3);
    expect(await writes(page)).toHaveLength(1);
  });

const moreChapter = (page) =>
  page.getByRole("button", { name: /Thêm lệnh của .*Cầu Bến Gió/ });
const confirmItem = (page) =>
  page.getByRole("menuitem", { name: "Xác nhận sẵn sàng đăng…" });
async function fixture(page, language = "vi", readonly = false) {
  await page.goto(route);
  await target(page);
  await page.evaluate((language_tag) => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const p = Object.values(state.publications)[0];
    const c = state.chapters.find((c) => c.title === "Cầu Bến Gió");
    const ids = { chapter_id: c.chapter_id, target_id: p.targets[0].target_id };
    p.readiness.push({
      ...ids,
      progress_id: crypto.randomUUID(),
      revision_id: state.docs[c.doc_id].revision_id,
    });
    p.records.push({
      ...ids,
      publication_id: crypto.randomUUID(),
      language_tag,
      record_kind: "publish",
      revision_id: null,
      published_link: null,
      replaces_publication_id: null,
      published_utc_ms: Date.now(),
    });
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  }, language);
  if (readonly) await page.goto("/?vault=read-only" + route.slice(1));
  else await page.reload();
}

test("TL · bản đã đăng và bản mới", async ({ page }) => {
  await page.goto(route);
  await target(page);
  await record(page, "https://example.com/v1");
  expect(await close(page)).toBe(true);
  await moreChapter(page).click();
  await expect(confirmItem(page)).toBeDisabled();
  await page.evaluate(() => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const c = state.chapters.find((c) => c.title === "Cầu Bến Gió");
    state.docs[c.doc_id].revision_id = crypto.randomUUID();
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  });
  await page.reload();
  await moreChapter(page).click();
  await expect(confirmItem(page)).toBeEnabled();
});
// Bản đã đăng không mở được từ Tiến độ: hàng chỉ xem được lần đăng, câu nói vì sao, màn đứng yên (P-F46, ca 2).
for (const [name, reason] of [
  ["archived", /Chương này đang ở Lưu trữ nên chưa mở được bản đã đăng/],
  ["language", /Bản này thuộc .+, chưa mở được từ đây\./],
])
  test(
    "P-F46 case 2 · says why the published text cannot open: " + name,
    async ({ page }) => {
      await page.goto(route);
      await target(page);
      await page.evaluate((name) => {
        const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
        const p = Object.values(state.publications)[0];
        const c = state.chapters.find((c) => c.title === "Cầu Bến Gió");
        const archived = name === "archived";
        p.records.push({
          // Chương ở Lưu trữ không còn hàng trong `chapters`, lõi trả tên của nó kèm lần đăng.
          chapter_id: archived ? crypto.randomUUID() : c.chapter_id,
          ...(archived && {
            archived_chapter: { title: "Bến cũ", chapter_no: 9, version_no: 2 },
          }),
          target_id: p.targets[0].target_id,
          publication_id: crypto.randomUUID(),
          language_tag: archived ? "vi" : "en",
          record_kind: "publish",
          revision_id: state.docs[c.doc_id].revision_id,
          published_link: null,
          replaces_publication_id: null,
          published_utc_ms: Date.now(),
        });
        sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
      }, name);
      await page.reload();
      await page.getByRole("tab", { name: "Lần đăng" }).click();
      await expect(
        screen(page).getByRole("button", { name: /^Mở bản v/ }),
      ).toHaveCount(0);
      const before = page.url();
      await button(page, "Xem lần đăng").click();
      await expect(page.getByText(reason)).toBeVisible();
      expect(page.url()).toBe(before);
    },
  );
// Chương ghi lần đăng qua màn, rồi đổi số như khi chèn hai Chương phía trước.
async function renumber(page) {
  const number = await page.evaluate(() => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const c = state.chapters.find((c) => c.title === "Cầu Bến Gió");
    c.chapter_no += 2;
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    return c.chapter_no - 2;
  });
  await page.reload();
  await page.getByRole("tab", { name: "Lần đăng" }).click();
  return number;
}
test("P-G88 ca 1 · lần đăng nói số lúc đăng khi Chương đã đổi số", async ({
  page,
}) => {
  await page.goto(route);
  await target(page);
  await record(page, "https://example.com/1");
  expect(await close(page)).toBe(true);
  await page.reload();
  await page.getByRole("tab", { name: "Lần đăng" }).click();
  const row = screen(page).getByRole("listitem");
  const line = row.getByText(/lúc (đăng|ghi)/);
  await showRecord(page, row);
  await expect(row.getByText(/^Blog, ngày/)).toBeVisible();
  await expect(line).toHaveCount(0);
  const number = await renumber(page);
  await expect(row).toContainText(`Chương ${number + 2}`);
  await showRecord(page, row);
  await expect(line).toHaveText(`Chương ${number} lúc đăng`);
});
// Lần chưa gắn bản: nút của hàng vẫn là «Bổ sung bản…», số nằm ở ⋯ như hàng đã gắn bản.
test("P-G88 ca 1 · lần đăng chưa gắn bản cũng nói số lúc đăng", async ({
  page,
}) => {
  await fixture(page);
  const row = screen(page).getByRole("listitem");
  const more = row.getByRole("button", { name: /^Thêm lệnh của/ });
  await page.getByRole("tab", { name: "Lần đăng" }).click();
  // Lần đăng có từ trước, chưa có số: hàng như cũ.
  await expect(button(row, "Bổ sung bản…")).toBeVisible();
  await expect(more).toHaveCount(0);
  await page.evaluate(() => {
    const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
    const [item] = Object.values(state.publications)[0].records;
    const c = state.chapters.find((c) => c.title === "Cầu Bến Gió");
    Object.assign(item, {
      recorded_utc_ms: item.published_utc_ms,
      tz_offset_min: 0,
      recorded_series: "main",
      recorded_chapter_no: c.chapter_no,
    });
    sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
  });
  const number = await renumber(page);
  await showRecord(page, row);
  await expect(row.getByText(/lúc (đăng|ghi)/)).toHaveText(
    `Chương ${number} lúc đăng`,
  );
  await button(row, "Bổ sung bản…").first().click();
  await expect(page.getByRole("dialog")).toBeVisible();
});
test("P-G88 ca 3b · ghi sau ngày đăng thì nói số lúc ghi", async ({ page }) => {
  await page.goto(route);
  await target(page);
  await record(page, "https://example.com/1", "01/12/2025");
  expect(await close(page)).toBe(true);
  const number = await renumber(page);
  const row = screen(page).getByRole("listitem");
  await showRecord(page, row);
  const today = await page.evaluate(() => {
    const two = (value) => String(value).padStart(2, "0");
    const now = new Date();
    return `${two(now.getDate())}/${two(now.getMonth() + 1)}/${now.getFullYear()}`;
  });
  await expect(row.getByText(/lúc (đăng|ghi)/)).toHaveText(
    `Chương ${number} lúc ghi ${today}`,
  );
});
for (const readonly of [true, false])
  test(
    "A26 · giới hạn bổ sung bản, kho chỉ đọc " + readonly,
    async ({ page }) => {
      await fixture(page, readonly ? "vi" : "en", readonly);
      if (readonly) {
        await expect(button(page, "Ghi lần đăng…")).toBeDisabled();
        await moreChapter(page).click();
        await expect(confirmItem(page)).toBeDisabled();
        await expect(
          page.getByRole("menuitem", { name: "Thu hồi sẵn sàng đăng" }),
        ).toBeDisabled();
        await page.keyboard.press("Escape");
        await page.getByRole("tab", { name: "Kho sẵn sàng" }).click();
        await expect(
          page.getByRole("listitem").filter({ hasText: "Cầu Bến Gió" }),
        ).toHaveCount(1);
      }
      await page.getByRole("tab", { name: "Lần đăng" }).click();
      await expect(button(page, "Bổ sung bản…")).toBeDisabled();
    },
  );
for (const cmd of ["pubReadinessRevoke", "pubRecordBind"])
  for (const committed of [true, false])
    test("Đối chiếu " + cmd + " đã ghi " + committed, async ({ page }) => {
      await fixture(page);
      const hook = ipc(page);
      await hook.fail(cmd, 1, "op.timeout", { after: committed });
      await hook.fail(cmd, 2, "conflict.state");
      if (cmd === "pubReadinessRevoke") {
        await moreChapter(page).click();
        await page
          .getByRole("menuitem", { name: "Thu hồi sẵn sàng đăng" })
          .click();
      } else {
        await page.getByRole("tab", { name: "Lần đăng" }).click();
        await button(page, "Bổ sung bản…").click();
        await button(page.getByRole("dialog"), "Bổ sung bản").click();
      }
      await expect(button(page, "Hoàn tác")).toBeVisible();
      expect(await close(page)).toBe(committed);
      const calls = (await hook.calls()).filter((c) => c.command === cmd);
      expect(calls).toHaveLength(2);
      expect(calls[1].req).toEqual(calls[0].req);
      await expect(page.getByRole("alert")).toHaveCount(committed ? 0 : 1);
    });

test("A26 · vị trí dải và nút ở 840 px", async ({ page }) => {
  await page.setViewportSize({ width: 840, height: 800 });
  await page.goto(route);
  const add = button(page, "Thêm nơi đăng");
  await expect(add).toBeVisible();
  const tabs = await page.getByRole("tablist", { name: "Xem" }).boundingBox();
  const banner = await add.locator("..").boundingBox();
  const rect = await add.boundingBox();
  expect(banner.y).toBeGreaterThanOrEqual(tabs.y + tabs.height);
  expect(banner.x + banner.width - rect.x - rect.width).toBeCloseTo(15, 0);
});
test("A26 · lỗi dưới tab ở kho ghi được", async ({ page }) => {
  await page.setViewportSize({ width: 840, height: 800 });
  await page.goto(route);
  await target(page);
  await ipc(page).fail("pubRecordAdd", 1, "input.invalid");
  await record(page, "https://example.com/error");
  expect(await close(page)).toBe(false);
  const alert = page.getByRole("alert");
  await expect(alert).toBeVisible();
  const tabs = await page.getByRole("tablist", { name: "Xem" }).boundingBox();
  expect((await alert.boundingBox()).y).toBeGreaterThanOrEqual(
    tabs.y + tabs.height,
  );
  await expect(page.getByText(/Kho đang mở chỉ đọc/)).toHaveCount(0);
  await expect(button(page, "Ghi lần đăng…")).toBeDisabled();
});

test("Thử lại A thành công nhưng đọc lỗi vẫn nêu B", async ({ page }) => {
  await page.goto(route);
  await target(page);
  const hook = ipc(page);
  await hook.fail("pubRecordAdd", 1, "op.timeout", { hold: true, after: true });
  await hook.fail("pubRecordAdd", 2, "op.timeout", { after: true });
  await hook.fail("pubStoryProgressGet", 4, "input.invalid");
  await record(page, "https://example.com/A");
  await record(page, "https://example.com/B");
  await expect.poll(() => hook.held()).toHaveLength(1);
  const closing = close(page);
  await hook.release("pubRecordAdd", 1);
  expect(await closing).toBe(false);
  await button(page, "Thử lại").click();
  await expect(page.getByRole("alert")).toContainText("https://example.com/B");
  expect(await writes(page)).toHaveLength(3);
  await button(page, "Thử lại").click();
  await expect.poll(() => writes(page)).toHaveLength(4);
  expect((await writes(page))[3].published_link).toMatch(/B$/);
});

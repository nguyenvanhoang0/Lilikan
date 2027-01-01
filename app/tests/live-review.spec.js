// nhóm: review-queue
import { expect, test } from "@playwright/test";
import { readFileSync } from "node:fs";
import { sampleIpc } from "./support/sample-ipc.js";
import { PARAMS } from "../src/lib/types/gen/params.ts";

const list = "libReviewList",
  resolve = "libReviewResolve";
const path = "/#/story/a?tab=review-queue";
const rows = (page) => page.locator("[data-item-id]");
const button = (root, name) => root.getByRole("button", { name, exact: true });
const menu = (row) => row.getByRole("button", { name: /^Lệnh cho việc/ });
const batch = (n) => Array.from({ length: n }, () => "note_open");
const keys = [
  "wiki.prof",
  "wiki.time",
  "wiki.rel",
  "tl.lin",
  "wiki.prop",
  "idea.quick",
  "tl.world",
  "tl.cal",
  "lang.pair",
];
async function open(page, kinds, { off = [], faults = [], url = path } = {}) {
  const stories = ["a", "b"].map((id) => ({
    story: {
      story_id: id,
      title: "Truyện " + id,
      description: null,
      cover_asset_id: null,
      created_utc_ms: 0,
      updated_utc_ms: 0,
    },
    volumes: [],
    genre: null,
    word_count: null,
    context_id: "ctx-" + id,
  }));
  const reviews = kinds.map((kind, i) => ({
    item_id: "item-" + i,
    item_kind: kind,
    scope_id: "a",
    context_id: "ctx-a",
    story_title: "Truyện a",
    source_part: "n2",
    state: "open",
    target_id: null,
    target_title: "Đích " + i,
    target_kind: "wiki_profile",
    target_presence: "active",
    payload: null,
    created_utc_ms: 1700000000000 - i,
    resolved_utc_ms: null,
    ...(typeof kind === "string" ? {} : kind),
  }));
  const state = {
    stories,
    chapters: [],
    docs: {},
    ops: {},
    doc_points: {},
    space_point: null,
    diagnostics: [],
    reviews,
  };
  const features = Object.fromEntries(
    keys.map((key) => [
      key,
      { value: !off.includes(key), source: { kind: "catalog" } },
    ]),
  );
  await page.addInitScript(
    ({ state, faults, features }) => {
      if (!sessionStorage.getItem("lilikan.sample"))
        sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
      window.lilikanSample = {
        calls: [],
        held: [],
        faults: [{ command: "cfgScopeGet", patch: { features } }, ...faults],
      };
    },
    { state, features, faults },
  );
  await page.goto(url);
  const ipc = sampleIpc((run, arg) => page.evaluate(run, arg));
  return {
    ...ipc,
    requests: async (command) =>
      (await ipc.calls())
        .filter((call) => call.command === command)
        .map((call) => call.req),
  };
}
async function choose(page, name, option) {
  await page.getByRole("combobox", { name, exact: true }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}
async function run(page, label, index = 0) {
  await menu(rows(page).nth(index)).click();
  await page.getByRole("menuitem", { name: label, exact: true }).click();
}
// Trang Truyện bọc ngoài cũng đọc danh sách Chương, nhưng không nêu ngữ cảnh.
const chapterReads = async (ipc) =>
  (await ipc.requests("libChapterList")).filter((req) => req.context_id);
const undo = (page) => button(page, "Hoàn tác");
test.describe.configure({ mode: "parallel" });
test("opens via the story and persists the dismissal across reload", async ({
  page,
}) => {
  const ipc = await open(
    page,
    ["shared_ref_missing", "shared_ref_missing", "anchor_relink"],
    { url: "/#/story/a" },
  );
  const link = page.getByRole("tab", { name: "Cần xử lý", exact: true });
  await link.click();
  await expect(rows(page)).toHaveCount(3);
  expect(await ipc.requests(list)).toEqual([
    { scope_id: "a", state: "open", item_kinds: [], after: null, limit: 200 },
  ]);
  await choose(page, "Nguồn", "Gắn lại");
  await expect(rows(page)).toHaveCount(1);
  expect((await ipc.requests(list)).at(-1).item_kinds.sort()).toEqual([
    "anchor_relink",
    "idea_target_relink",
    "route_merge_broken",
    "turn_orphaned",
  ]);
  await ipc.hold(resolve, 1);
  await run(page, "Bỏ qua");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await expect(rows(page)).toHaveCount(0);
  await expect(undo(page)).toHaveCount(0);
  await ipc.release(resolve, 1);
  await expect(undo(page)).toBeVisible();
  expect(await ipc.requests(resolve)).toEqual([
    {
      item_id: "item-2",
      op_id: expect.any(String),
      expected_state: "open",
      state: "dismissed",
    },
  ]);
  await page.reload();
  await expect(rows(page)).toHaveCount(2);
  await choose(page, "Tình trạng", "Đã bỏ qua");
  await expect(rows(page)).toHaveAttribute("data-item-id", "item-2");
});
test("covers the catalog, unknown kinds, targets and anchor payload", async ({
  page,
}) => {
  const catalog = readFileSync(
    "../docs/phat-trien/sqlite/danh_muc_ma.toml",
    "utf8",
  )
    .split("[review_item]")[1]
    .split(/\n\[/)[0];
  const kinds = Array.from(catalog.matchAll(/^(\w+)\s*=/gm), (m) => m[1]);
  const need = {
    scene_id: "s",
    context_id: "c",
    scene_part_id: "part",
    anchor_role: "prose",
  };
  await open(page, [
    ...kinds,
    { item_kind: "new_kind", target_title: "", target_presence: "missing" },
    {
      item_kind: "anchor_relink",
      payload: [need, { ...need, scene_part_id: "other" }],
      target_presence: "archived",
      target_title: "",
    },
  ]);
  await expect(rows(page)).toHaveCount(kinds.length + 2);
  for (const [i, kind] of kinds.entries()) {
    const row = rows(page).nth(i);
    await expect(row).toContainText("Đích " + i);
    await expect(row.locator("b")).toHaveText(/[À-ỹ]/);
    await expect(row).not.toContainText(/Việc cần xem lại|«»|undefined/);
    await expect(row).not.toContainText(kind);
  }
  await expect(rows(page).nth(kinds.length)).toContainText("Việc cần xem lại");
  await expect(rows(page).nth(kinds.length)).toContainText("Đích không còn");
  await expect(rows(page).last()).toContainText("2 chỗ");
  await expect(rows(page).last()).toContainText("Lưu trữ");
  await expect(rows(page).last()).not.toContainText("«»");
  await expect(page.locator("[data-follow]")).toHaveCount(0);
});
test("keeps page three until the last of twelve leaves", async ({ page }) => {
  await open(page, batch(60));
  await button(page, "3").click();
  await expect(rows(page)).toHaveCount(12);
  expect(
    await rows(page).evaluateAll((nodes) => nodes.map((n) => n.dataset.itemId)),
  ).toEqual(batch(12).map((_, i) => "item-" + (48 + i)));
  for (let i = 11; i >= 0; i--) {
    await run(page, "Bỏ qua", i);
    await expect(page.locator("[data-count]")).toHaveText(48 + i + " việc");
  }
  await expect(page.locator(".queue [aria-current=page]")).toHaveText("2");
  await expect(rows(page)).toHaveCount(24);
});
for (const off of [[], ["tl.cal"]])
  test(
    "reads only required cursors with " + off.length + " disabled",
    async ({ page }) => {
      const ipc = await open(page, batch(450), { off });
      await button(page, "19").click();
      await expect(rows(page).first()).toHaveAttribute(
        "data-item-id",
        "item-432",
      );
      await button(page, "1").click();
      await expect(rows(page).first()).toHaveAttribute(
        "data-item-id",
        "item-0",
      );
      const calls = await ipc.requests(list);
      expect(calls.map((r) => r.limit)).toEqual([
        ...(off.length ? [1] : []),
        200,
        200,
        200,
      ]);
      expect(calls.slice(-2).map((r) => r.after.item_id)).toEqual([
        "item-199",
        "item-399",
      ]);
    },
  );
test("undo uses a new operation, focus moves, stale only closes", async ({
  page,
}) => {
  const ipc = await open(page, [
    "note_open",
    "rule_hit",
    { item_kind: "note_open", state: "stale" },
  ]);
  await run(page, "Bỏ qua");
  await expect(menu(rows(page).first())).toBeFocused();
  await undo(page).click();
  await expect(rows(page)).toHaveCount(2);
  const [first, second] = await ipc.requests(resolve);
  expect(second.op_id).not.toBe(first.op_id);
  expect(second).toMatchObject({
    expected_state: "dismissed",
    state: "open",
    item_id: first.item_id,
  });
  await run(page, "Đánh dấu xong");
  await expect(rows(page)).toHaveCount(1);
  await choose(page, "Tình trạng", "Đã xong");
  await run(page, "Mở lại");
  await expect(rows(page)).toHaveCount(0);
  await choose(page, "Tình trạng", "Nguồn đã đổi");
  await menu(rows(page)).click();
  await expect(page.getByRole("menuitem")).toHaveText(["Đóng việc"]);
  await page.getByRole("menuitem").click();
  await expect(undo(page)).toBeVisible();
  await undo(page).click();
  await expect(rows(page)).toHaveCount(1);
});
for (const code of [
  "conflict.stale",
  "notfound.archived",
  "notfound.object",
  "db.busy",
  "op.timeout",
])
  test("resolve handles " + code, async ({ page }) => {
    const after = code === "op.timeout" || code === "notfound.object";
    const ipc = await open(page, batch(2), {
      faults: [{ command: resolve, code, after }],
    });
    await run(page, "Bỏ qua");
    if (code === "op.timeout") {
      await expect(undo(page)).toBeVisible();
      const writes = await ipc.requests(resolve);
      expect(writes).toHaveLength(2);
      expect(writes[0]).toEqual(writes[1]);
      await expect(rows(page)).toHaveCount(1);
      return;
    }
    if (code === "notfound.archived") {
      await expect(page.getByText(/Truyện đang ở Lưu trữ/)).toBeVisible();
      await expect(button(page, "Về Thư viện")).toBeVisible();
    }
    if (code === "db.busy") {
      await expect(page.getByText(/Không thể cập nhật/)).toBeVisible();
      await expect(rows(page)).toHaveCount(2);
    }
    if (code === "notfound.object" || code === "conflict.stale") {
      await expect.poll(() => ipc.requests(list)).toHaveLength(2);
      await expect(rows(page)).toHaveCount(after ? 1 : 2);
      if (!after)
        await expect(
          page.getByText("Việc này vừa đổi ở nơi khác."),
        ).toBeVisible();
    }
    await expect(undo(page)).toHaveCount(0);
  });
test("deadline resends the identical request while first response is held", async ({
  page,
}) => {
  await page.clock.install();
  const ipc = await open(page, batch(2), {
    faults: [{ command: resolve, hold: true }],
  });
  await run(page, "Bỏ qua");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await page.clock.fastForward(PARAMS.luu.cho_ket_qua_toi_da);
  await expect(undo(page)).toBeVisible();
  const requests = await ipc.requests(resolve);
  expect(requests).toHaveLength(2);
  expect(requests[1]).toEqual(requests[0]);
  await ipc.release(resolve, 1);
  await expect(rows(page)).toHaveCount(1);
});
test("calendar is independent of timeline, unknown kinds stay visible", async ({
  page,
}) => {
  const ipc = await open(
    page,
    ["calendar_link_hidden", "scene_missing_time", "future"],
    { off: ["tl.cal"] },
  );
  await expect(rows(page)).toHaveCount(2);
  expect((await ipc.requests(list)).at(-1).item_kinds.sort()).toEqual([
    "future",
    "scene_missing_time",
  ]);
  await choose(page, "Nguồn", "Timeline");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("Đích 1");
});
// Nghiệm thu P-G13: việc dời mốc của quan hệ có câu riêng, ẩn khi tắt Quan hệ.
for (const off of [[], ["wiki.rel"]])
  test(`relation shift with ${off.length ? "disabled" : "enabled"} wiki.rel`, async ({
    page,
  }) => {
    await open(page, ["rel_shift_impact", "note_open"], { off });
    await expect(rows(page)).toHaveCount(off.length ? 1 : 2);
    await expect(page.getByText("Dời mốc ảnh hưởng đến quan hệ")).toHaveCount(
      off.length ? 0 : 1,
    );
    if (off.length) return;
    await choose(page, "Nguồn", "Wiki × Timeline");
    await expect(rows(page)).toHaveCount(1);
  });
test("disabled wiki is excluded before paging, hidden count only in open", async ({
  page,
}) => {
  await open(page, ["wiki_duplicate", "wiki_ref_purged", ...batch(24)], {
    off: ["wiki.prof"],
  });
  await expect(rows(page)).toHaveCount(24);
  await expect(page.getByText(/2 việc đang ẩn/)).toBeVisible();
  await choose(page, "Tình trạng", "Đã xong");
  await expect(rows(page)).toHaveCount(0);
  await expect(page.getByText(/việc đang ẩn/)).toHaveCount(0);
});
test("switching stories separates filters and retains an empty source choice", async ({
  page,
}) => {
  await open(page, [
    "note_open",
    "anchor_relink",
    { item_kind: "rule_hit", scope_id: "b" },
  ]);
  await choose(page, "Nguồn", "Gắn lại");
  await run(page, "Bỏ qua");
  await expect(undo(page)).toBeVisible();
  await page.evaluate(() => (location.hash = "#/story/b?tab=review-queue"));
  await expect(rows(page)).toContainText("Đích 2");
  await page.evaluate(() => (location.hash = "#/story/a?tab=review-queue"));
  await expect(
    page.getByRole("combobox", { name: "Nguồn", exact: true }),
  ).toContainText("Gắn lại");
  await expect(rows(page)).toHaveCount(0);
});
test("read only disables commands and a missing chapter loses its action", async ({
  page,
}) => {
  const chapter = {
    item_kind: "note_open",
    target_id: "missing",
    target_kind: "chapter",
  };
  const ipc = await open(
    page,
    [chapter, { ...chapter, target_id: "also-missing" }],
    { url: "/?vault=read-only" + path.slice(1) },
  );
  await menu(rows(page).first()).click();
  await expect(page.getByRole("menuitem").first()).toBeDisabled();
  await page.keyboard.press("Escape");
  await rows(page).first().locator("[data-follow] button").click();
  await expect(rows(page).first().locator("[data-follow]")).toHaveCount(0);
  await expect(page.getByText(/Không tìm thấy Chương/)).toBeVisible();
  expect(await chapterReads(ipc)).toHaveLength(1);
});
for (const width of [840, 1280])
  test(
    "A26 aligned columns, controls and row height at " + width,
    { tag: width === 840 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await open(page, [
        {
          item_kind: "wiki_ref_outside_package",
          target_title: "Tên ".repeat(50),
          target_kind: "volume",
          target_id: "v",
        },
      ]);
      await expect(rows(page)).toHaveCount(1);
      const geometry = await rows(page).evaluate((row) => {
        const rect = (el) => el.getBoundingClientRect();
        const cols = [...row.children].map(rect);
        const headers = [
          ...document.querySelectorAll(".queue .columns span"),
        ].map(rect);
        const filters = rect(document.querySelector(".queue .filters"));
        const strip = rect(document.querySelector("[role=tablist]"));
        return {
          height: rect(row).height,
          offsets: headers.map((r, i) => r.x - cols[i].x),
          gaps: cols.slice(1).map((r, i) => r.left - cols[i].right),
          fits:
            row.scrollWidth <= row.clientWidth &&
            rect(row).right <= innerWidth &&
            filters.top >= strip.bottom &&
            rect(row).top >= filters.bottom,
        };
      });
      expect(geometry.height).toBeGreaterThanOrEqual(52);
      expect(geometry.offsets).toEqual([0, 0, 0]);
      expect(geometry.gaps).toEqual([12, 12, 12]);
      expect(geometry.fits).toBe(true);
    },
  );

test("retries from the beginning, never unfilters a fully hidden selection", async ({
  page,
}) => {
  const ipc = await open(page, ["wiki_candidate"], {
    off: ["wiki.prof"],
    faults: [{ command: list, code: "db.busy" }],
  });
  await button(page, "Thử lại").click();
  await expect(page.getByText(/1 việc đang ẩn/)).toBeVisible();
  await expect(rows(page)).toHaveCount(0);
  expect((await ipc.requests(list)).map((q) => [q.after, q.limit])).toEqual([
    [null, 1],
    [null, 1],
  ]);
});
test("a late list cannot replace another story", async ({ page }) => {
  const ipc = await open(
    page,
    ["note_open", { item_kind: "rule_hit", scope_id: "b" }],
    { faults: [{ command: list, hold: true }] },
  );
  await expect.poll(() => ipc.held(), { timeout: 15000 }).toHaveLength(1);
  await page.evaluate(() => (location.hash = "#/story/b?tab=review-queue"));
  await expect(rows(page)).toContainText("Đích 1");
  await ipc.release(list, 1);
  await expect
    .poll(async () =>
      (await ipc.calls()).filter(
        (c) => c.command === list && c.req.scope_id === "a" && c.done,
      ),
    )
    .toHaveLength(1);
  await expect(rows(page)).toContainText("Đích 1");
});
for (const kind of ["chapter", "doc", "volume"])
  test(
    "follows active " + kind + " without showing a sample guide",
    async ({ page }) => {
      const ipc = await open(
        page,
        [{ item_kind: "note_open", target_kind: kind, target_id: "target" }],
        {
          faults: [
            {
              command: "libChapterList",
              match: { context_id: "ctx-a" },
              patch: {
                chapters: [{ chapter_id: "target", doc_id: "chapter-doc" }],
              },
            },
          ],
        },
      );
      await expect(rows(page)).toHaveCount(1);
      expect(await chapterReads(ipc)).toHaveLength(0);
      await rows(page).locator("[data-follow] button").click();
      const to =
        kind === "volume"
          ? "story/a/volume/target"
          : kind === "chapter"
            ? "studio/ctx-a/chapter-doc"
            : "studio/ctx-a/target";
      await expect
        .poll(
          async () =>
            (await ipc.calls()).some((c) =>
              kind === "volume"
                ? c.command === "libStoryGet" && c.callNumber > 1
                : c.req?.doc_id === to.split("/").at(-1),
            ) || page.url().endsWith(to),
        )
        .toBe(true);
      if (kind === "chapter")
        expect((await chapterReads(ipc))[0]).toEqual({
          story_id: "a",
          scope: "story",
          context_id: "ctx-a",
          volume_id: null,
        });
      await expect(page.locator("[data-guide]")).toHaveCount(0);
    },
  );

test("keeps a resolved row out while reloading, even if undo wins the race", async ({
  page,
}) => {
  const ipc = await open(page, batch(2), {
    faults: [{ command: list, callNumber: 2, hold: true }],
  });
  await run(page, "Bỏ qua");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await expect(undo(page)).toBeVisible();
  await expect(rows(page)).toHaveCount(1);
  await undo(page).click();
  await expect(rows(page)).toHaveCount(2);
  await ipc.release(list, 2);
  await expect
    .poll(async () =>
      (await ipc.calls()).filter((c) => c.command === list && c.done),
    )
    .toHaveLength(3);
  await expect(rows(page)).toHaveCount(2);
});
test("uses the same chapter list for more than one missing chapter", async ({
  page,
}) => {
  const ipc = await open(
    page,
    ["one", "two"].map((target_id) => ({
      target_id,
      target_kind: "chapter",
      item_kind: "note_open",
    })),
  );
  for (const row of [rows(page).first(), rows(page).last()]) {
    await row.locator("[data-follow] button").click();
    await expect(row.locator("[data-follow]")).toHaveCount(0);
  }
  expect(await chapterReads(ipc)).toHaveLength(1);
});
test("offers the catalog sources at the 5000 item boundary", async ({
  page,
}) => {
  const ipc = await open(page, batch(5000));
  await button(page, "209").click();
  await expect(rows(page)).toHaveCount(8);
  await expect(rows(page).last()).toHaveAttribute("data-item-id", "item-4999");
  expect(await ipc.requests(list)).toHaveLength(25);
  await page.getByRole("combobox", { name: "Nguồn", exact: true }).click();
  await expect(page.getByRole("option")).toHaveText(["Mọi nguồn", "Ghi chú"]);
  await page.keyboard.press("Escape");
  await page.getByRole("combobox", { name: "Tình trạng", exact: true }).click();
  await expect(page.getByRole("option")).toHaveText([
    "Đang mở",
    "Đã xong",
    "Đã bỏ qua",
    "Nguồn đã đổi",
  ]);
});
test("a lost reply after commit cannot overwrite an undo", async ({ page }) => {
  await page.clock.install();
  const ipc = await open(page, batch(2), {
    faults: [{ command: resolve, hold: true, after: true }],
  });
  const saved = () =>
    page.evaluate(
      () => JSON.parse(sessionStorage.getItem("lilikan.sample")).reviews[0],
    );
  await run(page, "Bỏ qua");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  const committed = await saved();
  expect(committed.state).toBe("dismissed");
  await expect(undo(page)).toHaveCount(0);
  await page.clock.fastForward(PARAMS.luu.cho_ket_qua_toi_da);
  await expect(undo(page)).toBeVisible();
  expect(await saved()).toEqual(committed);
  const writes = await ipc.requests(resolve);
  expect(writes).toEqual([writes[0], writes[0]]);
  await undo(page).click();
  await expect(rows(page)).toHaveCount(2);
  await ipc.release(resolve, 1);
  await expect
    .poll(async () =>
      (await ipc.calls()).filter(
        (call) => call.command === resolve && call.done,
      ),
    )
    .toHaveLength(3);
  expect((await saved()).state).toBe("open");
  await expect(undo(page)).toHaveCount(0);
});

// Hồi quy bố cục P-B81 trên màn thật.
test("A26 keeps its filter gaps and empty card at minimum width", async ({
  page,
}) => {
  await page.setViewportSize({ width: 840, height: 800 });
  await open(page, []);
  const empty = page.locator(".queue .empty-card");
  await expect(empty).toBeVisible();
  const { available, ...measurements } = await empty.evaluate((card) => {
    const root = card.closest(".queue");
    const box = (sel) => root.querySelector(sel).getBoundingClientRect();
    const filters = box(".filters");
    return {
      filterGap: filters.top - root.getBoundingClientRect().top,
      cardGap: card.getBoundingClientRect().top - filters.bottom,
      width: card.getBoundingClientRect().width,
      available: root.getBoundingClientRect().width,
      inside: root.scrollWidth <= root.clientWidth,
    };
  });
  expect(measurements).toEqual({
    filterGap: 0,
    cardGap: 52,
    width: Math.min(620, available),
    inside: true,
  });
});
test("does not read a library-wide queue when a story is missing or invalid", async ({
  page,
}) => {
  const ipc = await open(page, [], { url: "/#/p/review-queue" });
  await expect(page).toHaveURL(/#\/library$/);
  await page.evaluate(() => (location.hash = "#/p/review-queue?story=absent"));
  await expect
    .poll(() => ipc.requests("libStoryGet"))
    .toContainEqual({ story_id: "absent" });
  await expect(page).toHaveURL(/#\/library$/);
  expect(await ipc.requests(list)).toHaveLength(0);
});
test("keeps page and source across a trip to the story, and clamps on filter", async ({
  page,
}) => {
  const ipc = await open(page, [...batch(60), "anchor_relink"]);
  await button(page, "3").click();
  await expect(rows(page)).toHaveCount(13);
  await choose(page, "Nguồn", "Ghi chú");
  await expect(rows(page)).toHaveCount(12);
  await page.getByRole("tab", { name: "Quyển và Chương", exact: true }).click();
  await page.getByRole("tab", { name: "Cần xử lý", exact: true }).click();
  await expect(rows(page).first()).toHaveAttribute("data-item-id", "item-48");
  await choose(page, "Nguồn", "Gắn lại");
  await expect(rows(page)).toHaveCount(1);
  await expect(page.locator(".queue [aria-current=page]")).toHaveText("1");
  expect((await ipc.requests(list)).map((q) => q.after)).toEqual([
    null,
    null,
    null,
    null,
  ]);
});

test("keyboard source keeps focus through reload", async ({ page }) => {
  const ipc = await open(page, ["note_open", "anchor_relink"]);
  const source = page.getByRole("combobox", { name: "Nguồn", exact: true });
  await ipc.hold(list, 2);
  await source.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await expect(source).toBeFocused();
  await ipc.release(list, 2);
  await expect(rows(page)).toHaveCount(1);
  await expect(source).toBeFocused();
});
// Đã ghi xong thì chỉ một lượt đọc xong mới cho nói lại «chưa có gì bị đổi» (phiếu P-F78).
test("a write keeps the unchanged note away until a read succeeds", async ({
  page,
}) => {
  const ipc = await open(page, batch(3), {
    faults: [2, 3, 4, 6].map((callNumber) => ({
      command: list,
      callNumber,
      code: "db.busy",
    })),
  });
  const note = page.getByText(/chưa có gì bị đổi/);
  const failedRead = async (count) => {
    await expect.poll(() => ipc.requests(list)).toHaveLength(count);
    await expect(button(page, "Thử lại")).toBeVisible();
  };
  await run(page, "Bỏ qua");
  await failedRead(2);
  await expect(note).toHaveCount(0);
  await button(page, "Thử lại").click();
  await failedRead(3);
  await expect(note).toHaveCount(0);
  await choose(page, "Tình trạng", "Đã bỏ qua");
  await failedRead(4);
  await expect(note).toHaveCount(0);
  await button(page, "Thử lại").click();
  await expect(rows(page)).toHaveCount(1);
  // Lượt đọc đó đã xong: lần lỗi sau không đi sau lượt ghi nào.
  await choose(page, "Tình trạng", "Đang mở");
  await failedRead(6);
  await expect(note).toBeVisible();
});
test("busy retry focuses heading through loading", async ({ page }) => {
  const ipc = await open(page, batch(1), {
    faults: [
      { command: list, code: "db.busy" },
      { command: list, hold: true },
    ],
  });
  await expect
    .soft(page.getByRole("alert"))
    .toContainText("Kho đang bận. Thử lại sau giây lát.");
  await expect
    .soft(page.getByRole("alert"))
    .toContainText("Danh sách chưa đọc xong; chưa có gì bị đổi.");
  await button(page, "Thử lại").press("Enter");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  const h = page.locator(".queue h2");
  await expect(h).toBeFocused();
  await ipc.release(list, 2);
  await expect(rows(page)).toHaveCount(1);
  await expect(h).toBeFocused();
});
test("pending last row never announces an empty story", async ({ page }) => {
  const ipc = await open(page, batch(25));
  await button(page, "2").click();
  await expect(rows(page)).toHaveCount(1);
  await ipc.hold(resolve, 1);
  await ipc.hold(list, 2);
  await run(page, "Bỏ qua");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await expect(page.locator(".empty-card")).toHaveCount(0);
  await ipc.release(resolve, 1);
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await expect(page.locator(".empty-card")).toHaveCount(0);
  await ipc.release(list, 2);
  await expect(rows(page)).toHaveCount(24);
});
test("pending page survives a write completing first", async ({ page }) => {
  const ipc = await open(page, batch(450));
  await ipc.hold(resolve, 1);
  await ipc.hold(list, 2);
  await run(page, "Bỏ qua");
  await button(page, "19").click();
  await expect.poll(() => ipc.held()).toHaveLength(2);
  await ipc.release(resolve, 1);
  await expect(undo(page)).toBeVisible();
  await ipc.release(list, 2);
  await expect(rows(page).first()).toHaveAttribute("data-item-id", "item-433");
});
test("keyboard undo focuses restored middle row", async ({ page }) => {
  await open(page, batch(3));
  await run(page, "Bỏ qua", 1);
  await undo(page).press("Enter");
  await expect(rows(page)).toHaveCount(3);
  await expect(menu(rows(page).nth(1))).toBeFocused();
});
test("missing targets omit story and shared references name known kinds", async ({
  page,
}) => {
  await open(
    page,
    ["wiki_profile", "future"].map((object_kind) => ({
      item_kind: "shared_ref_missing",
      target_title: "",
      target_presence: "missing",
      payload: { object_kind },
    })),
  );
  await expect(rows(page).first().locator("small")).toHaveText(
    "Đích không còn",
  );
  await expect(rows(page).first()).toContainText("Thiếu hồ sơ Dùng chung");
  await expect(rows(page).last()).toContainText("Thiếu đối tượng Dùng chung");
});
for (const off of [["tl.world"], ["tl.world", "tl.cal"]])
  test("scene time with disabled " + off.join(","), async ({ page }) => {
    await open(page, ["scene_missing_time", "note_open"], { off });
    await expect(rows(page)).toHaveCount(off.length === 1 ? 2 : 1);
  });
test("keyboard undo respects focus moved during reload", async ({ page }) => {
  const ipc = await open(page, batch(3));
  await run(page, "Bỏ qua", 1);
  await expect(undo(page)).toBeVisible();
  await ipc.hold(list, 3);
  await undo(page).press("Enter");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  const source = page.getByRole("combobox", { name: "Nguồn", exact: true });
  await source.focus();
  await ipc.release(list, 3);
  await expect(rows(page)).toHaveCount(3);
  await expect(source).toBeFocused();
});

test("P-E56 case 8 a failed read after choosing a source by keyboard keeps focus on the filter", async ({
  page,
}) => {
  await open(page, batch(3), {
    faults: [{ command: "libReviewList", callNumber: 2, code: "db.busy" }],
  });
  await expect(rows(page)).toHaveCount(3);
  await page.getByRole("combobox", { name: "Nguồn", exact: true }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeVisible();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(button(page, "Thử lại")).toBeVisible();
  // Bộ lọc còn nguyên khi đọc lỗi (phiếu P-F78), nên không còn phải đưa tiêu điểm sang nút.
  await expect(
    page.getByRole("combobox", { name: "Nguồn", exact: true }),
  ).toBeFocused();
});

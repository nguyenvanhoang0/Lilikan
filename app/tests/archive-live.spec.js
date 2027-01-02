// nhóm: archive, library
import { readFile } from "node:fs/promises";
import { pageWidth } from "./support/page-scroll.js";
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Trang Lưu trữ trên kho thật, qua cầu mẫu cùng kiểu với lõi (phiếu P-E20).

const LIBRARY = "library-1";
const { library_context_id: LIBRARY_CONTEXT } = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const LIST = "vaultArchiveList";
const RESTORE = "vaultRestore";
const NOW = Date.UTC(2026, 11, 20, 5);
const FEATURES = ["wiki.prof", "tl.lin", "idea.quick", "wiki.prop"];

const item = (id, item_kind, extra = {}) => ({
  number: null,
  object_id: id,
  item_kind,
  title: `Mục ${id}`,
  scope_id: "a",
  story_id: "a",
  story_title: "Mùa gió chướng",
  archived_utc_ms: NOW,
  root_id: id,
  volume: null,
  attached: null,
  ...extra,
});
const volumeOf = (extra = {}) => ({
  number: 2,
  volume_id: "vol2",
  title: "Nước rong",
  archived: true,
  ...extra,
});
const chapter = (id, number, extra = {}) =>
  item(id, "chapter", {
    number,
    title: `Bến ${number}`,
    attached: { docs: 1, notes: 0, versions: 0 },
    ...extra,
  });
// Quyển 2 lưu trữ cùng Chương 4, 5, 6 trong một lượt.
const batch = (at = NOW) => {
  const along = { root_id: "vol2", archived_utc_ms: at, volume: volumeOf() };
  return [
    item("vol2", "volume", {
      number: 2,
      title: "Nước rong",
      archived_utc_ms: at,
    }),
    ...[4, 5, 6].map((number) => chapter(`c${number}`, number, along)),
  ];
};
// `count` bản thảo, mục số 1 mới nhất.
const drafts = (count, from = NOW) =>
  Array.from({ length: count }, (_, index) =>
    item(`d${index + 1}`, "doc", {
      title: `Nháp ${index + 1}`,
      archived_utc_ms: from - index,
    }),
  );

const rows = (page) =>
  page.getByRole("list", { name: "Mục trong Lưu trữ" }).getByRole("listitem");
const names = (page) => rows(page).locator("b");
const toast = (page) => page.locator("[data-toast]");
const dialog = (page) => page.getByRole("dialog");
const button = (root, name) => root.getByRole("button", { name, exact: true });
const undoButton = (page) => button(toast(page), "Hoàn tác");
const again = (page) => button(page.getByRole("alert"), "Thử lại");
const steps = (page) =>
  page.getByRole("navigation", { name: "Trang của Lưu trữ" });
const search = (page) =>
  page.getByRole("textbox", { name: "Tìm trong Lưu trữ" });
const go = (page, hash) =>
  page.evaluate((next) => (location.hash = next), hash);

async function choose(page, name, option) {
  await page.getByRole("combobox", { name }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

async function open(
  page,
  archived,
  { off = [], faults = [], query = "", hash = "#/p/archive" } = {},
) {
  const story = (id, title) => ({
    story: {
      story_id: id,
      title,
      description: null,
      cover_asset_id: null,
      created_utc_ms: 0,
      updated_utc_ms: 0,
    },
    volumes: [],
    genre: null,
    word_count: null,
    context_id: `ctx-${id}`,
  });
  const state = {
    stories: [story("a", "Mùa gió chướng"), story("b", "Chợ nổi")],
    chapters: [],
    docs: {},
    ops: {},
    doc_points: {},
    space_point: null,
    diagnostics: [],
    archive: { rows: archived, restored: {} },
  };
  const features = Object.fromEntries(
    FEATURES.map((key) => [
      key,
      { value: !off.includes(key), source: { kind: "catalog" } },
    ]),
  );
  const patch = { command: "cfgScopeGet", patch: { features } };
  await page.addInitScript(
    ({ state, faults }) => {
      if (!sessionStorage.getItem("lilikan.sample"))
        sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
      window.lilikanSample = { calls: [], held: [], faults };
    },
    { state, faults: [patch, patch, patch, ...faults] },
  );
  await page.goto(`/${query}${hash}`);
  const ipc = sampleIpc((run, arg) => page.evaluate(run, arg));
  return {
    ...ipc,
    requests: async (command) =>
      (await ipc.calls())
        .filter((call) => call.command === command)
        .map((call) => call.req),
  };
}

test.describe.configure({ mode: "parallel" });

test.describe("volume 2 with chapters 4, 5 and 6", () => {
  test("shows each number and returns whole, without an undo", async ({
    page,
  }) => {
    const ipc = await open(page, batch());
    await expect(names(page)).toHaveText([
      "Quyển 2 · Nước rong",
      "Chương 4 · Bến 4",
      "Chương 5 · Bến 5",
      "Chương 6 · Bến 6",
    ]);
    await expect(rows(page).nth(2)).toContainText("Đi cùng Quyển 2");
    await expect(rows(page).nth(2)).toContainText(
      "Mùa gió chướng › Quyển 2 · Nước rong",
    );
    await expect(
      page.getByRole("button", { name: /Xóa vĩnh viễn/ }),
    ).toHaveCount(0);
    await button(
      page,
      "Khôi phục Quyển 2, nơi Chương 5 · Bến 5 đi cùng",
    ).click();
    await expect(toast(page)).toContainText(
      "Đã khôi phục Quyển 2 · Nước rong về Mùa gió chướng.",
    );
    await expect(undoButton(page)).toHaveCount(0);
    await expect(
      page.getByText("Chưa có mục nào trong Lưu trữ."),
    ).toBeVisible();
    const requests = await ipc.requests(RESTORE);
    expect(requests).toEqual([
      {
        op_id: expect.any(String),
        object_id: "vol2",
        outside_volume: false,
      },
    ]);
    expect(await ipc.requests("libVolumeDelete")).toEqual([]);
    await page.reload();
    await expect(
      page.getByText("Chưa có mục nào trong Lưu trữ."),
    ).toBeVisible();
  });

  test("a chapter restores its volume even when the filter hides it", async ({
    page,
  }) => {
    const ipc = await open(page, [...drafts(3), ...batch(NOW - 100)]);
    await choose(page, /Loại/, "Chương");
    await expect(rows(page)).toHaveCount(3);
    await button(
      page,
      "Khôi phục Quyển 2, nơi Chương 6 · Bến 6 đi cùng",
    ).click();
    await expect(toast(page)).toContainText("Đã khôi phục Quyển 2");
    await expect(page.getByText("Không có mục khớp bộ lọc.")).toBeVisible();
    expect((await ipc.requests(RESTORE))[0].object_id).toBe("vol2");
  });
});

test.describe("one chapter", () => {
  const alone = (extra) => [
    chapter("c4", 4, { volume: volumeOf(extra) }),
    ...drafts(2, NOW - 50),
  ];

  test("returns to its volume; undo names that very restore", async ({
    page,
  }) => {
    const ipc = await open(page, alone({ archived: false }));
    await button(page, "Khôi phục Chương 4 · Bến 4").click();
    await expect(toast(page)).toContainText(
      "Đã khôi phục Chương 4 · Bến 4 và 1 mục đi kèm về Quyển 2, vị trí 4.",
    );
    await expect(rows(page)).toHaveCount(2);
    await expect(
      button(page, "Khôi phục «Nháp 1»".replace(/[«»]/g, "")),
    ).toBeFocused();
    await undoButton(page).click();
    await expect(toast(page)).toContainText("trở lại Lưu trữ");
    await expect(names(page).first()).toHaveText("Chương 4 · Bến 4");
    await expect(button(page, "Khôi phục Chương 4 · Bến 4")).toBeFocused();
    const [restored] = await ipc.requests(RESTORE);
    const [undone] = await ipc.requests("vaultArchive");
    expect(undone).toEqual({
      op_id: expect.any(String),
      object_id: "c4",
      undo_of_op_id: restored.op_id,
    });
    expect(undone.op_id).not.toBe(restored.op_id);
  });

  test("asks where to go when its volume is archived in another batch", async ({
    page,
  }) => {
    const ipc = await open(page, alone());
    // Quyển cũ không có trong danh sách đang hiện.
    await choose(page, /Loại/, "Chương");
    await button(page, "Khôi phục Chương 4 · Bến 4").click();
    await expect(dialog(page)).toContainText(
      "Quyển 2 · Nước rong, nơi Chương này nằm trước khi lưu trữ, cũng đang ở Lưu trữ.",
    );
    await dialog(page).getByText("Đặt ngoài Quyển").click();
    await button(dialog(page), "Khôi phục").click();
    await expect(toast(page)).toContainText("Chương ngoài Quyển");
    await expect(undoButton(page)).toBeVisible();
    expect(await ipc.requests(RESTORE)).toMatchObject([
      { object_id: "c4", outside_volume: true },
    ]);
  });

  const withVolume = () => [
    chapter("c4", 4, { volume: volumeOf() }),
    item("vol2", "volume", {
      number: 2,
      title: "Nước rong",
      archived_utc_ms: NOW - 9,
    }),
  ];

  test("volume first sends two writes and offers no undo", async ({ page }) => {
    const ipc = await open(page, withVolume());
    await button(page, "Khôi phục Chương 4 · Bến 4").click();
    // Quyển về thì các Chương của nó cũng về và số có thể đổi, nên hộp không hứa số.
    await expect(dialog(page)).toContainText("về đúng vị trí cũ.");
    await button(dialog(page), "Khôi phục").click();
    await expect(toast(page)).toContainText(
      "Đã khôi phục Quyển 2 · Nước rong và «Chương 4 · Bến 4» về Mùa gió chướng.",
    );
    await expect(undoButton(page)).toHaveCount(0);
    const requests = await ipc.requests(RESTORE);
    expect(requests.map((req) => req.object_id)).toEqual(["vol2", "c4"]);
    expect(requests[0].op_id).not.toBe(requests[1].op_id);
  });

  test("volume first: the second write fails and retries alone", async ({
    page,
  }) => {
    const ipc = await open(page, withVolume(), {
      faults: [{ command: RESTORE, callNumber: 2, code: "db.busy" }],
    });
    await button(page, "Khôi phục Chương 4 · Bến 4").click();
    await button(dialog(page), "Khôi phục").click();
    await expect(toast(page)).toContainText(
      "Đã khôi phục Quyển 2 · Nước rong về Mùa gió chướng. «Chương 4 · Bến 4» còn ở Lưu trữ.",
    );
    await expect(rows(page)).toHaveCount(1);
    await expect(page.getByRole("alert")).toContainText("Kho đang bận.");
    await again(page).click();
    await expect(
      page.getByText("Chưa có mục nào trong Lưu trữ."),
    ).toBeVisible();
    const requests = await ipc.requests(RESTORE);
    expect(requests.map((req) => req.object_id)).toEqual(["vol2", "c4", "c4"]);
    expect(requests[2]).toEqual(requests[1]);
  });

  test("a lost answer inside the box is sent again with the same id", async ({
    page,
  }) => {
    const ipc = await open(page, alone(), {
      faults: [
        { command: RESTORE, callNumber: 1, code: "internal.bug", after: true },
      ],
    });
    await button(page, "Khôi phục Chương 4 · Bến 4").click();
    await dialog(page).getByText("Đặt ngoài Quyển").click();
    await button(dialog(page), "Khôi phục").click();
    await expect(dialog(page).getByRole("alert")).toContainText(
      "Lilikan gặp lỗi ngoài dự kiến.",
    );
    await button(dialog(page), "Thử lại").click();
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toContainText("Đã khôi phục Chương 4");
    const requests = await ipc.requests(RESTORE);
    expect(requests).toHaveLength(2);
    expect(requests[1]).toEqual(requests[0]);
  });
});

test.describe("pages", () => {
  test("60 items make three pages, none missing, none twice", async ({
    page,
  }) => {
    const ipc = await open(page, drafts(60));
    await expect(page.getByText("60 mục", { exact: true })).toBeVisible();
    const seen = [];
    for (const [number, size] of [
      [1, 24],
      [2, 24],
      [3, 12],
    ]) {
      await expect(steps(page)).toContainText(`trang ${number} / 3`);
      await expect(rows(page)).toHaveCount(size);
      seen.push(...(await names(page).allTextContents()));
      if (number < 3) await button(steps(page), "Trang sau").click();
    }
    expect(seen).toEqual(drafts(60).map((row) => row.title));
    await expect(button(steps(page), "Trang sau")).toBeDisabled();
    await expect(button(steps(page), "Trang trước")).toBeFocused();
    const requests = await ipc.requests(LIST);
    expect(requests.map((req) => req.limit)).toEqual([24, 24, 24]);
    expect(requests.map((req) => req.after?.object_id ?? null)).toEqual([
      null,
      "d24",
      "d48",
    ]);
  });

  test("P-F20: a wanted row past the first read opens its page, in view", async ({
    page,
  }) => {
    await open(page, drafts(260), { hash: "#/p/archive?focus=d250" });
    const marked = page.locator("[data-highlighted]");
    await expect(marked).toContainText("Nháp 250");
    await expect(marked).toBeInViewport({ ratio: 1 });
    await expect(steps(page)).toContainText("trang 11 / 11");
    await expect(toast(page)).toHaveCount(0);
    // Tìm xong thì trang là của tác giả.
    await button(steps(page), "Trang trước").click();
    await expect(steps(page)).toContainText("trang 10 / 11");
  });

  test("P-F20: a wanted row that has left says so, also in an empty archive", async ({
    page,
  }) => {
    await open(page, drafts(60), { hash: "#/p/archive?focus=gone" });
    await expect(toast(page)).toContainText("Mục này đã được lấy lại.");
    await expect(steps(page)).toContainText("trang 1 / 3");
    await go(page, "#/p/archive?focus=d30");
    await expect(page.locator("[data-highlighted]")).toContainText("Nháp 30");
  });

  test("restoring the last row of a page moves focus to the next item", async ({
    page,
  }) => {
    await open(page, [
      ...drafts(30),
      ...Array.from({ length: 5 }, (_, index) =>
        item(`w${index}`, "wiki_profile", { archived_utc_ms: NOW + 5 }),
      ),
    ]);
    await choose(page, /Loại/, "Bản thảo");
    await expect(page.getByText("30 / 35 mục")).toBeVisible();
    await button(page, "Khôi phục Nháp 24").click();
    await expect(toast(page)).toContainText("Đã khôi phục «Nháp 24»");
    await expect(rows(page)).toHaveCount(24);
    await expect(button(page, "Khôi phục Nháp 25")).toBeFocused();
    await expect(page.getByText("29 / 34 mục")).toBeVisible();
  });

  test("restoring the only row of the last page goes back one page", async ({
    page,
  }) => {
    await open(page, drafts(25));
    await button(steps(page), "Trang sau").click();
    await button(page, "Khôi phục Nháp 25").click();
    await expect(rows(page)).toHaveCount(24);
    await expect(button(page, "Khôi phục Nháp 24")).toBeFocused();
  });

  test("a batch cut by the page still restores through its volume", async ({
    page,
  }) => {
    const ipc = await open(page, [...drafts(23), ...batch(NOW - 100)]);
    await expect(names(page).last()).toHaveText("Quyển 2 · Nước rong");
    await button(steps(page), "Trang sau").click();
    await expect(rows(page)).toHaveCount(3);
    await button(
      page,
      "Khôi phục Quyển 2, nơi Chương 4 · Bến 4 đi cùng",
    ).click();
    await expect(rows(page)).toHaveCount(23);
    expect((await ipc.requests(RESTORE))[0].object_id).toBe("vol2");
  });
});

test.describe("kinds", () => {
  test("each kind goes through its own command, and so does undo", async ({
    page,
  }) => {
    const ipc = await open(page, [
      item("w", "wiki_profile", { title: "Người giữ bến" }),
      item("i", "idea", {
        title: "Lá thư gấp tư",
        scope_id: LIBRARY,
        story_id: null,
        story_title: null,
        archived_utc_ms: NOW - 1,
      }),
      item("s", "tl_scene", { title: "Đêm", archived_utc_ms: NOW - 2 }),
      item("d", "doc", { title: "Nháp", archived_utc_ms: NOW - 3 }),
    ]);
    const cases = [
      ["Người giữ bến", "wikiProfile", { profile_id: "w" }, "Mùa gió chướng"],
      ["Lá thư gấp tư", "idea", { idea_id: "i" }, "Thư viện"],
      [
        "Đêm",
        "tlScene",
        { scene_id: "s", context_id: "ctx-a" },
        "Mùa gió chướng",
      ],
    ];
    for (const [name, prefix, target, place] of cases) {
      await button(page, `Khôi phục ${name}`).click();
      await expect(toast(page)).toContainText(
        `Đã khôi phục «${name}» về ${place}.`,
      );
      await expect(rows(page)).toHaveCount(3);
      await undoButton(page).click();
      await expect(rows(page)).toHaveCount(4);
      const [restored] = await ipc.requests(`${prefix}Restore`);
      const [undone] = await ipc.requests(`${prefix}Archive`);
      expect(restored).toEqual({ op_id: expect.any(String), ...target });
      expect(undone).toEqual({ op_id: expect.any(String), ...target });
      expect(undone.op_id).not.toBe(restored.op_id);
    }
    await button(page, "Khôi phục Nháp").click();
    await expect(toast(page)).toContainText("Mùa gió chướng › Bản thảo");
    expect(await ipc.requests(RESTORE)).toHaveLength(1);
  });

  // Timeline độc lập không thuộc Truyện nào (duyệt vòng 1 #1081).
  test("a scene on a Library timeline goes back through the Library", async ({
    page,
  }) => {
    const ipc = await open(page, [
      item("s", "tl_scene", {
        title: "Đêm",
        scope_id: LIBRARY,
        story_id: null,
        story_title: null,
      }),
      item("d", "doc", { title: "Nháp", archived_utc_ms: NOW - 1 }),
    ]);
    await button(page, "Khôi phục Đêm").click();
    await expect(toast(page)).toContainText("Đã khôi phục «Đêm» về Thư viện.");
    await undoButton(page).click();
    await expect(rows(page)).toHaveCount(2);
    const target = {
      op_id: expect.any(String),
      scene_id: "s",
      context_id: LIBRARY_CONTEXT,
    };
    expect(await ipc.requests("tlSceneRestore")).toEqual([target]);
    expect(await ipc.requests("tlSceneArchive")).toEqual([target]);
    expect(await ipc.requests("libStoryGet")).toEqual([]);
  });

  test("wiki off: the core skips profiles, so page 1 is still full", async ({
    page,
  }) => {
    const profiles = Array.from({ length: 24 }, (_, index) =>
      item(`w${index}`, "wiki_profile", { archived_utc_ms: NOW + 100 + index }),
    );
    const ipc = await open(page, [...profiles, ...drafts(30)], {
      off: ["wiki.prof"],
    });
    await expect(rows(page)).toHaveCount(24);
    await expect(names(page).first()).toHaveText("Nháp 1");
    await expect(page.getByText("30 mục", { exact: true })).toBeVisible();
    await expect(page.getByText("Đang tắt: Wiki.")).toBeVisible();
    expect((await ipc.requests(LIST))[0].item_kinds).toEqual([
      "volume",
      "chapter",
      "doc",
      "tl_scene",
      "idea",
      "prop_proposition",
    ]);
    expect((await ipc.requests("cfgScopeGet"))[0].target.kind).toBe("library");
    await page.getByRole("combobox", { name: /Loại/ }).click();
    await expect(page.getByRole("option")).toHaveText([
      "Tất cả",
      "Quyển",
      "Chương",
      "Bản thảo",
      "Cảnh",
      "Ý tưởng",
      "Mệnh đề",
    ]);
  });

  test("an unknown kind shows its name and date, nothing to press", async ({
    page,
  }) => {
    await open(page, [item("x", "future_kind", { title: "Thứ mới" })]);
    await expect(rows(page)).toContainText(["Thứ mới"]);
    await expect(rows(page)).toContainText(["20/12/2026"]);
    await expect(rows(page).getByRole("button")).toHaveCount(0);
  });

  test("story and library filters are sent to the core", async ({ page }) => {
    const ipc = await open(page, [
      ...drafts(2),
      item("i", "idea", {
        title: "Ý rời",
        scope_id: "00000000-0000-0000-0000-000000000001",
        story_id: null,
        story_title: null,
      }),
    ]);
    await choose(page, "Truyện", "Mùa gió chướng");
    await expect(rows(page)).toHaveCount(2);
    await choose(page, "Truyện", "Độc lập");
    await expect.poll(() => ipc.requests(LIST)).toHaveLength(3);
    const [, story, free] = await ipc.requests(LIST);
    expect(story.scope_id).toBe("a");
    const [target] = (await ipc.requests("cfgScopeGet")).slice(1);
    expect(target).toEqual({ target: { kind: "story", id: "a" } });
    const shelf = (await ipc.requests("cfgScopeGet"))[0].target.id;
    expect(free.scope_id).toBe(shelf);
    await choose(page, "Truyện", "Chợ nổi");
    await expect(
      page.getByText("Bỏ lọc để xem mục của các Truyện khác."),
    ).toBeVisible();
  });
});

test.describe("search", () => {
  test("concludes only after every page is read", async ({ page }) => {
    const ipc = await open(page, drafts(60));
    await expect(rows(page)).toHaveCount(24);
    await ipc.hold(LIST, 2);
    await search(page).fill("nhap 57");
    await expect(page.getByText("Đang đọc hết Lưu trữ để tìm…")).toBeVisible();
    await expect(page.getByText("Không có mục khớp bộ lọc.")).toHaveCount(0);
    await expect.poll(() => ipc.held()).toHaveLength(1);
    await ipc.release(LIST, 2);
    await expect(names(page)).toHaveText(["Nháp 57"]);
    await expect(page.getByText("1 / 60 mục")).toBeVisible();
    // Đã đọc đủ thì gõ tiếp không đọc nữa.
    await search(page).fill("không có");
    await expect(page.getByText("Không có mục khớp bộ lọc.")).toBeVisible();
    expect(await ipc.requests(LIST)).toHaveLength(2);
  });

  test("typing while the next page is being read still finishes", async ({
    page,
  }) => {
    const ipc = await open(page, drafts(60));
    await ipc.hold(LIST, 2);
    await button(steps(page), "Trang sau").click();
    await expect.poll(() => ipc.held()).toHaveLength(1);
    await search(page).fill("nháp 6");
    await ipc.release(LIST, 2);
    await expect(names(page)).toHaveText(["Nháp 6", "Nháp 60"]);
  });

  test("restoring inside a search keeps the search", async ({ page }) => {
    await open(page, drafts(60));
    await search(page).fill("nháp 5");
    await expect(rows(page)).toHaveCount(11);
    await button(page, "Khôi phục Nháp 51").click();
    await expect(rows(page)).toHaveCount(10);
    await expect(button(page, "Khôi phục Nháp 52")).toBeFocused();
  });
});

test.describe("late and lost answers", () => {
  test("the answer of an old filter never replaces the new one", async ({
    page,
  }) => {
    const ipc = await open(page, [...drafts(2), ...batch(NOW - 100)]);
    await expect(rows(page)).toHaveCount(6);
    await ipc.hold(LIST, 2);
    await choose(page, /Loại/, "Bản thảo");
    await expect.poll(() => ipc.held()).toHaveLength(1);
    await choose(page, /Loại/, "Quyển");
    await expect(names(page)).toHaveText(["Quyển 2 · Nước rong"]);
    await ipc.release(LIST, 2);
    await expect
      .poll(async () => (await ipc.calls()).every((call) => call.done))
      .toBe(true);
    await expect(names(page)).toHaveText(["Quyển 2 · Nước rong"]);
  });

  for (const how of ["the retry button", "the row again"])
    test(`a lost answer writes once through ${how}`, async ({ page }) => {
      const ipc = await open(page, drafts(2), {
        faults: [
          { command: RESTORE, callNumber: 1, code: "op.timeout", after: true },
        ],
      });
      await button(page, "Khôi phục Nháp 1").click();
      await expect(page.getByRole("alert")).toContainText(
        "Chưa khôi phục được «Nháp 1».",
      );
      await expect(toast(page)).toHaveCount(0);
      if (how === "the retry button") await again(page).click();
      else await button(page, "Khôi phục Nháp 1").click();
      await expect(toast(page)).toContainText("Đã khôi phục «Nháp 1»");
      await expect(page.getByRole("alert")).toHaveCount(0);
      await expect(names(page)).toHaveText(["Nháp 2"]);
      const requests = await ipc.requests(RESTORE);
      expect(requests).toHaveLength(2);
      expect(requests[1]).toEqual(requests[0]);
    });

  test("leaving while a write runs still reports it once", async ({ page }) => {
    const ipc = await open(page, drafts(3), {
      faults: [{ command: RESTORE, callNumber: 1, hold: true }],
    });
    await page.evaluate(() => {
      window.reports = [];
      new MutationObserver(() => {
        const text = document.querySelector("[data-toast]")?.textContent;
        if (text && text !== window.reports.at(-1)) window.reports.push(text);
      }).observe(document.body, { childList: true, subtree: true });
    });
    await button(page, "Khôi phục Nháp 1").click();
    await expect.poll(() => ipc.held()).toHaveLength(1);
    await go(page, "#/");
    await expect(rows(page)).toHaveCount(0);
    // Mở lại màn trước khi lượt ghi xong: trang mới cũng phải thấy kết quả.
    await go(page, "#/p/archive");
    await expect(rows(page)).toHaveCount(3);
    await ipc.release(RESTORE, 1);
    await expect(toast(page)).toContainText("Đã khôi phục «Nháp 1»");
    await expect(rows(page)).toHaveCount(2);
    const reports = await page.evaluate(() => window.reports);
    expect(
      reports.filter((text) => text.includes("Đã khôi phục")),
    ).toHaveLength(1);
    await undoButton(page).click();
    await expect(rows(page)).toHaveCount(3);
  });

  test("a write that fails after leaving names the item", async ({ page }) => {
    const ipc = await open(page, drafts(2), {
      faults: [{ command: RESTORE, hold: true, code: "db.busy" }],
    });
    await button(page, "Khôi phục Nháp 1").click();
    await expect.poll(() => ipc.held()).toHaveLength(1);
    await go(page, "#/");
    await expect(rows(page)).toHaveCount(0);
    await ipc.release(RESTORE, 1);
    await expect(toast(page)).toContainText(
      "Chưa khôi phục được «Nháp 1». Kho đang bận.",
    );
  });

  test("undo with a lost answer keeps its own id", async ({ page }) => {
    const ipc = await open(page, drafts(2), {
      faults: [{ command: "vaultArchive", code: "op.timeout", after: true }],
    });
    await button(page, "Khôi phục Nháp 1").click();
    await undoButton(page).click();
    await expect(toast(page)).toContainText("Chưa hoàn tác được «Nháp 1».");
    await undoButton(page).click();
    await expect(toast(page)).toContainText("«Nháp 1» trở lại Lưu trữ.");
    await expect(rows(page)).toHaveCount(2);
    const requests = await ipc.requests("vaultArchive");
    expect(requests).toHaveLength(2);
    expect(requests[1]).toEqual(requests[0]);
  });

  test("undo refused because the item changed says so", async ({ page }) => {
    await open(page, drafts(2), {
      faults: [{ command: "vaultArchive", code: "conflict.state" }],
    });
    await button(page, "Khôi phục Nháp 1").click();
    await undoButton(page).click();
    await expect(toast(page)).toContainText(
      "«Nháp 1» đã đổi từ lúc khôi phục nên không hoàn tác được.",
    );
    await expect(undoButton(page)).toHaveCount(0);
  });
});

test.describe("situations", () => {
  test("nothing archived: an explanation and no filters", async ({ page }) => {
    await open(page, []);
    await expect(
      page.getByText("Chưa có mục nào trong Lưu trữ."),
    ).toBeVisible();
    await expect(search(page)).toHaveCount(0);
  });

  test("loading, then a read error with retry", async ({ page }) => {
    const ipc = await open(page, drafts(2), {
      faults: [{ command: LIST, callNumber: 1, hold: true, code: "db.busy" }],
    });
    await expect(page.getByText("Đang tải Lưu trữ…")).toBeVisible();
    await expect.poll(() => ipc.held()).toHaveLength(1);
    await ipc.release(LIST, 1);
    await expect(page.getByRole("alert")).toContainText(
      "Chưa đọc được Lưu trữ. Kho đang bận.",
    );
    await expect(page.getByText("Chưa có mục nào")).toHaveCount(0);
    await again(page).click();
    await expect(rows(page)).toHaveCount(2);
  });

  test("a read-only vault still shows everything", async ({ page }) => {
    await open(page, drafts(30), { query: "?vault=read-only" });
    await expect(page.getByText("Kho đang mở chỉ đọc.")).toBeVisible();
    await expect(rows(page)).toHaveCount(24);
    for (const action of await rows(page).getByRole("button").all())
      await expect(action).toBeDisabled();
    await button(steps(page), "Trang sau").click();
    await expect(rows(page)).toHaveCount(6);
  });

  test("the vault turning read only locks every restore", async ({ page }) => {
    await open(page, drafts(2), {
      faults: [{ command: RESTORE, code: "vault.read_only" }],
    });
    await button(page, "Khôi phục Nháp 1").click();
    await expect(page.getByText("Kho đang mở chỉ đọc.")).toBeVisible();
    await expect(button(page, "Khôi phục Nháp 1")).toBeDisabled();
    await expect(toast(page)).toHaveCount(0);
  });

  test("an item changed elsewhere reads the list again", async ({ page }) => {
    const ipc = await open(page, drafts(2), {
      faults: [{ command: RESTORE, code: "conflict.state" }],
    });
    await button(page, "Khôi phục Nháp 1").click();
    await expect(toast(page)).toContainText("«Nháp 1» đã đổi ở nơi khác");
    await expect.poll(() => ipc.requests(LIST)).toHaveLength(2);
    await expect(button(page, "Khôi phục Nháp 1")).toBeFocused();
    await expect(page.getByRole("alert")).toHaveCount(0);
    // Lệnh bị từ chối đã đóng, lần sau là một lượt mới.
    await button(page, "Khôi phục Nháp 1").click();
    await expect(toast(page)).toContainText("Đã khôi phục «Nháp 1»");
    const [first, second] = await ipc.requests(RESTORE);
    expect(second.op_id).not.toBe(first.op_id);
  });

  test("the Library has the tab, with no sample data", async ({ page }) => {
    await open(page, [], { hash: "#/" });
    await page.getByRole("tab", { name: "Lưu trữ" }).click();
    await expect(
      page.getByText("Chưa có mục nào trong Lưu trữ."),
    ).toBeVisible();
  });
});

for (const width of [1440, 1100])
  test(
    `fits at ${width} px and works from the keyboard`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await open(page, [...batch(), ...drafts(40, NOW - 10)]);
      await expect(rows(page)).toHaveCount(24);
      const frame = await page.locator("[data-feature-frame]").boundingBox();
      for (const target of [rows(page).nth(1), steps(page)]) {
        const box = await target.boundingBox();
        expect(box.x).toBeGreaterThanOrEqual(frame.x);
        expect(box.x + box.width).toBeLessThanOrEqual(frame.x + frame.width);
      }
      const viewport = await page.evaluate(() => innerWidth);
      expect(await pageWidth(page)).toBe(viewport);
      await button(page, "Khôi phục Nháp 1").focus();
      await page.keyboard.press("Enter");
      await expect(button(page, "Khôi phục Nháp 2")).toBeFocused();
    },
  );

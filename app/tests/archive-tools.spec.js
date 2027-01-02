// nhóm: archive, library
// Lưu trữ khi có công cụ đang tắt, số đếm, và mọi lối mở tab của Thư viện (phiếu P-F97, Bảng ca 1 đến 8).
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const LIBRARY = "00000000-0000-0000-0000-000000000001";
const LIST = "vaultArchiveList";
const NOW = Date.UTC(2026, 11, 20, 5);
const READ_ONLY = "Kho đang mở chỉ đọc.";

const item = (id, item_kind, title, extra = {}) => ({
  number: null,
  object_id: id,
  item_kind,
  title,
  scope_id: extra.story_id ?? "a",
  story_id: "a",
  story_title: "Mùa gió chướng",
  archived_utc_ms: NOW,
  root_id: id,
  volume: null,
  attached: null,
  ...extra,
});
const SHARED = { scope_id: LIBRARY, story_id: null, story_title: null };
const PROFILE = item("w", "wiki_profile", "Ông Sáu");
const SCENE = item("s", "tl_scene", "Đêm thứ nhất", {
  archived_utc_ms: NOW - 1,
});
const ARC = item("arc", "tl_arc", "Mối thù cũ", { archived_utc_ms: NOW - 2 });
const drafts = (count) =>
  Array.from({ length: count }, (_, index) =>
    item(`d${index + 1}`, "doc", `Nháp ${index + 1}`, {
      archived_utc_ms: NOW + 100 - index,
    }),
  );

const rows = (page) =>
  page.getByRole("list", { name: "Mục trong Lưu trữ" }).getByRole("listitem");
const row = (page, name) =>
  rows(page).filter({ has: page.locator("b", { hasText: name }) });
const button = (root, name) => root.getByRole("button", { name, exact: true });
const marked = (page) => page.locator("[data-highlighted]");
const toast = (page) => page.locator("[data-toast]");
const title = (page) => page.getByRole("heading", { level: 1 });
const strip = (page) =>
  page.getByRole("tablist", { name: "Mục khác trong Thư viện" });
const tab = (page, name) => strip(page).getByRole("tab", { name });
const ipcOf = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const requests = async (page, command) =>
  (await ipcOf(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);
const go = (page, hash) =>
  page.evaluate((next) => (location.hash = next), hash);
const toolset = (query) => new RegExp(`#/p/toolset\\?${query}$`);

// `off`: phạm vi → công cụ đang tắt ở đó.
async function open(
  page,
  archived,
  { off = {}, faults = [], query = "", hash = "#/p/archive" } = {},
) {
  const story = (id, name) => ({
    story: {
      story_id: id,
      title: name,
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
  const scopes = [
    { kind: "library", id: LIBRARY },
    { kind: "story", id: "a" },
    { kind: "story", id: "b" },
  ].flatMap((target) => {
    const features = Object.fromEntries(
      ["wiki.prof", "wiki.prop", "tl.lin", "idea.quick"].map((key) => [
        key,
        {
          value: !(off[target.id] ?? []).includes(key),
          source: { kind: "catalog" },
        },
      ]),
    );
    // Mỗi phép đổi chỉ dùng một lần, mà cờ có thể được đọc lại.
    return Array(4).fill({
      command: "cfgScopeGet",
      match: { target },
      patch: { features },
    });
  });
  await page.addInitScript(
    ({ state, faults }) => {
      if (!sessionStorage.getItem("lilikan.sample"))
        sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
      window.lilikanSample = { calls: [], held: [], faults };
    },
    { state, faults: [...scopes, ...faults] },
  );
  await page.goto(`/${query}${hash}`);
}

test.describe.configure({ mode: "parallel" });

test.describe("new stories start without Wiki and Timeline, the old one keeps both", () => {
  const off = { [LIBRARY]: ["wiki.prof", "tl.lin"] };

  for (const [name, id] of [
    ["Ông Sáu", "w"],
    ["Đêm thứ nhất", "s"],
    ["Mối thù cũ", "arc"],
  ])
    test(`case 1: «${name}» is shown and marked`, async ({ page }) => {
      await open(page, [PROFILE, SCENE, ARC], {
        off,
        hash: `#/p/archive?focus=${id}`,
      });
      await expect(marked(page)).toContainText(name);
      await expect(marked(page)).toBeInViewport({ ratio: 1 });
      await expect(toast(page)).toHaveCount(0);
    });

  test("case 2: every kind is listed and the tab counts the same rows", async ({
    page,
  }) => {
    await open(page, [PROFILE, SCENE, ARC, ...drafts(3)], { off });
    await expect(rows(page)).toHaveCount(6);
    await expect(page.getByText("6 mục", { exact: true })).toBeVisible();
    await expect(page.getByText(/Đang tắt/)).toHaveCount(0);
    await expect(tab(page, /^Lưu trữ/)).toHaveText("Lưu trữ 6");
    await expect(button(page, "Khôi phục Ông Sáu")).toBeEnabled();
    const lists = await requests(page, LIST);
    expect(lists.every(({ item_kinds }) => item_kinds === null)).toBe(true);
  });
});

test("case 3: a story without Wiki keeps the row, dimmed, with a way to its tools", async ({
  page,
}) => {
  const other = { story_id: "b", scope_id: "b", story_title: "Chợ nổi" };
  await open(
    page,
    [PROFILE, item("w2", "wiki_profile", "Hạnh", other), SCENE, ...drafts(2)],
    { off: { a: ["wiki.prof"] } },
  );
  await expect(rows(page)).toHaveCount(5);
  await expect(button(page, "Khôi phục Ông Sáu")).toBeDisabled();
  await expect(button(page, "Khôi phục Ông Sáu")).toHaveAccessibleDescription(
    "Wiki đang tắt ở Truyện này",
  );
  await expect(row(page, "Ông Sáu")).toContainText(
    "Wiki đang tắt ở Truyện này",
  );
  for (const name of ["Khôi phục Hạnh", "Khôi phục Đêm thứ nhất"])
    await expect(button(page, name)).toBeEnabled();
  // Một lượt hỏi cho mỗi Truyện có mặt, không hỏi từng hàng và không hỏi mức Thư viện.
  const asked = (await requests(page, "cfgScopeGet")).map(
    ({ target }) => target,
  );
  expect(asked).toHaveLength(2);
  expect(asked.every(({ kind }) => kind === "story")).toBe(true);

  await row(page, "Ông Sáu").getByRole("link", { name: "Bộ công cụ" }).click();
  await expect(page).toHaveURL(toolset("story=a&focus=m02_wiki"));
});

test("case 3b: a shared row follows the default for new stories", async ({
  page,
}) => {
  await open(
    page,
    [
      item("w", "wiki_profile", "Ông Sáu", SHARED),
      item("s", "tl_scene", "Đêm thứ nhất", SHARED),
    ],
    { off: { [LIBRARY]: ["wiki.prof"] } },
  );
  await expect(button(page, "Khôi phục Ông Sáu")).toBeDisabled();
  await expect(row(page, "Ông Sáu")).toContainText(
    "Wiki đang tắt ở mặc định cho Truyện mới",
  );
  await expect(button(page, "Khôi phục Đêm thứ nhất")).toBeEnabled();
  await row(page, "Ông Sáu").getByRole("link", { name: "Bộ công cụ" }).click();
  await expect(page).toHaveURL(toolset("scope=new-story&focus=m02_wiki"));
});

test("case 3c: a scene whose volume has no Timeline says it is the volume", async ({
  page,
}) => {
  await open(page, [SCENE], {
    faults: [{ command: "tlSceneRestore", code: "module.off" }],
  });
  await button(page, "Khôi phục Đêm thứ nhất").click();
  await expect(toast(page)).toContainText("Timeline đang tắt ở Quyển này");
  await expect(rows(page)).toHaveCount(1);
  await button(toast(page), "Bộ công cụ").click();
  await expect(page).toHaveURL(toolset("story=a&focus=m04_tl"));
});

test("case 3c: a tool switched off meanwhile in the story dims the row", async ({
  page,
}) => {
  await open(page, [PROFILE], {
    faults: [{ command: "wikiProfileRestore", code: "module.off" }],
  });
  await expect(button(page, "Khôi phục Ông Sáu")).toBeEnabled();
  await page.evaluate(() => {
    for (const fault of window.lilikanSample.faults)
      if (fault.match?.target.id === "a")
        fault.patch.features["wiki.prof"].value = false;
  });
  await button(page, "Khôi phục Ông Sáu").click();
  await expect(toast(page)).toContainText("Wiki đang tắt ở Truyện này");
  await expect(button(page, "Khôi phục Ông Sáu")).toBeDisabled();
});

test("case 4: filtering that very story hides nothing", async ({ page }) => {
  await open(page, [PROFILE, ...drafts(2)], { off: { a: ["wiki.prof"] } });
  await page.getByRole("combobox", { name: "Truyện" }).click();
  await page.getByRole("option", { name: "Mùa gió chướng" }).click();
  await expect(rows(page)).toHaveCount(3);
  await expect(button(page, "Khôi phục Ông Sáu")).toBeDisabled();
  await expect(page.getByText(/Đang tắt/)).toHaveCount(0);
});

test("case 5: an item not in the list is only said to have left", async ({
  page,
}) => {
  await open(page, drafts(2), { hash: "#/p/archive?focus=gone" });
  await expect(toast(page)).toContainText("Mục này không còn trong Lưu trữ.");
  await expect(toast(page)).not.toContainText("lấy lại");
});

test.describe("case 6: with Wiki off, an Arc is counted and shown", () => {
  const off = { [LIBRARY]: ["wiki.prof"], a: ["wiki.prof"] };

  test("25 items are 25 rows over two pages", async ({ page }) => {
    await open(page, [...drafts(24), ARC], { off });
    await expect(page.getByText("25 mục", { exact: true })).toBeVisible();
    await expect(rows(page)).toHaveCount(24);
    await button(
      page.getByRole("navigation", { name: "Trang của Lưu trữ" }),
      "Trang sau",
    ).click();
    await expect(rows(page)).toHaveCount(1);
    await expect(rows(page)).toContainText("Mối thù cũ");
  });

  test("a lone Arc is one row", async ({ page }) => {
    await open(page, [ARC], { off });
    await expect(page.getByText("1 mục", { exact: true })).toBeVisible();
    await expect(rows(page)).toHaveCount(1);
  });
});

test.describe("case 7: one place for the Archive", () => {
  test.beforeEach(({ page }) => page.addInitScript(installSampleHook));

  for (const [id, name] of [
    ["archive", /^Lưu trữ/],
    ["wiki", /^Wiki/],
    ["ideas", /^Ý tưởng/],
    ["timelines", /^Timeline/],
  ])
    test(`#/p/${id} opens the Library at that tab, strip in view`, async ({
      page,
    }) => {
      await page.setViewportSize({ width: 1100, height: 720 });
      await page.goto("/#/settings");
      await expect(title(page)).toHaveText("Cài đặt");
      await go(page, `#/p/${id}`);
      await expect(title(page)).toHaveText("Thư viện");
      await expect(tab(page, name)).toHaveAttribute("aria-selected", "true");
      await expect(tab(page, name)).toBeFocused();
      await expect(strip(page)).toBeInViewport({ ratio: 1 });
      await expect(page).toHaveURL(new RegExp(`#/library\\?tab=${id}$`));
      await page.goBack();
      await expect(title(page)).toHaveText("Cài đặt");
    });

  test("the strip reaches the top even though the tab was still empty on arrival", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 600 });
    await page.goto("/#/settings");
    await expect(title(page)).toHaveText("Cài đặt");
    await go(page, "#/p/wiki");
    await expect(page.locator("[data-profile-id]").first()).toBeVisible();
    await expect
      .poll(() =>
        strip(page).evaluate(
          (node) =>
            node.getBoundingClientRect().top -
            document.querySelector(".scroll-pane").getBoundingClientRect().top,
        ),
      )
      .toBeLessThan(2);
  });

  test("going back returns to the tab one came from, and a choice stays put", async ({
    page,
  }) => {
    await page.goto("/");
    await tab(page, /^Ý tưởng/).click();
    await go(page, "#/p/archive?focus=x");
    await expect(tab(page, /^Lưu trữ/)).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await page.goBack();
    await expect(tab(page, /^Ý tưởng/)).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await page.goForward();
    await expect(tab(page, /^Lưu trữ/)).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await tab(page, /^Wiki/).click();
    await page.reload();
    await expect(tab(page, /^Wiki/)).toHaveAttribute("aria-selected", "true");
  });

  // Lùi ngay sau khi mở: địa chỉ đã về nơi cũ rồi app mới nhận hashchange của Lưu trữ. Giữ cả hai sự kiện rồi phát lại
  // đúng thứ tự đó, để ca không phụ thuộc tốc độ máy. Phải đăng ký trước app, vì sự kiện của `window` tới các nơi nghe
  // theo thứ tự đăng ký.
  const holdArrivals = (page) =>
    page.addInitScript(() => {
      const held = [];
      addEventListener("hashchange", (event) => {
        if (!globalThis.backAtOnce) return;
        event.stopImmediatePropagation();
        held.push(event);
        if (held.length === 1) {
          history.back();
          return;
        }
        globalThis.backAtOnce = false;
        const late = {
          opened: new URL(held[0].newURL).hash,
          at: location.hash,
        };
        for (const { oldURL, newURL } of held)
          dispatchEvent(new HashChangeEvent("hashchange", { oldURL, newURL }));
        globalThis.lateArrival = late;
      });
    });
  const backAtOnce = (page) =>
    page.evaluate(() => (globalThis.backAtOnce = true));
  const lateArrival = (page) => page.evaluate(() => globalThis.lateArrival);

  test("going back at once keeps the way back of the page one returns to", async ({
    page,
  }) => {
    await holdArrivals(page);
    await page.goto("/#/settings/help");
    await button(page, "Mở Thư viện chức năng").click();
    const open = button(
      page.locator('[data-feature-entry="archive"]'),
      "Mở Lưu trữ",
    );
    await expect(open).toBeVisible();
    await backAtOnce(page);
    await open.click();
    await expect
      .poll(() => lateArrival(page))
      .toEqual({ opened: "#/library?tab=archive", at: "#/p/feature-library" });
    await expect(open).toBeVisible();
    await expect(page).toHaveURL(/#\/p\/feature-library$/);
    await button(page, "Quay lại").click();
    await expect(page).toHaveURL(/#\/settings\/help$/);
  });

  // Hai nơi đầu đỏ trên mã cũ. Tab Wiki là ca hồi quy: app ghi lại địa chỉ của tab khi về tới.
  for (const [place, heading] of [
    ["#/settings", "Cài đặt"],
    ["#/library", "Thư viện"],
    ["#/library?tab=wiki", "Thư viện"],
  ])
    test(`going back at once to ${place} keeps its address`, async ({
      page,
    }) => {
      await holdArrivals(page);
      await page.goto(`/${place}`);
      await expect(title(page)).toHaveText(heading);
      await backAtOnce(page);
      await go(page, "#/library?tab=archive");
      await expect
        .poll(() => lateArrival(page))
        .toEqual({ opened: "#/library?tab=archive", at: place });
      await expect(title(page)).toHaveText(heading);
      expect(await page.evaluate(() => location.hash)).toBe(place);
      await page.reload();
      await expect(title(page)).toHaveText(heading);
      if (heading === "Thư viện")
        await expect(tab(page, /^Lưu trữ/)).toHaveAttribute(
          "aria-selected",
          "false",
        );
    });

  test("a profile opened from the Wiki tab leads back to that tab", async ({
    page,
  }) => {
    await page.goto("/#/p/wiki");
    await page.locator("[data-profile-id]").last().click();
    await expect(page).toHaveURL(/#\/p\/wiki-profile/);
    await button(page, "Quay lại").click();
    await expect(title(page)).toHaveText("Thư viện");
    await expect(tab(page, /^Wiki/)).toHaveAttribute("aria-selected", "true");
    await expect(page.locator("[data-profile-id]").last()).toBeFocused();
    await expect(page.locator("[data-profile-id]").last()).toBeInViewport();
  });
});

test.describe("case 8: one read-only notice", () => {
  for (const name of [/^Lưu trữ/, /^Wiki/, /^Timeline/])
    test(`on the tab ${name.source.slice(1)}`, async ({ page }) => {
      await page.goto("/?vault=read-only#/");
      await tab(page, name).click();
      await expect(tab(page, name)).toHaveAttribute("aria-selected", "true");
      await expect(page.getByRole("tabpanel")).toBeVisible();
      await expect(page.getByText(READ_ONLY)).toHaveCount(1);
    });
});

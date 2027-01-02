// nhóm: wiki-browse
import { expect, test } from "@playwright/test";
import {
  filterRows,
  tagOptions,
} from "../src/lib/features/wiki-browse/browse.ts";
import { sampleIpc } from "./support/sample-ipc.js";

// Gắn, bỏ và lọc tag của hồ sơ Wiki trên cầu mẫu (phiếu P-F17).
const uuid = (i) => "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
const LIBRARY = uuid(1);
const STORY = uuid(10);
const [SAU, HAI, SHARED] = [21, 22, 23].map(uuid);
const TYPES = [
  ["character", "Nhân vật"],
  ["place", "Địa điểm"],
].map(([code, name]) => ({ code, name, hidden: false, builtin: true }));

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const tagRow = (page) => page.getByRole("group", { name: "Tag", exact: true });
const chips = (page) => tagRow(page).getByRole("listitem");
const toast = (page) => page.locator("[data-toast]");
const filterBox = (page, name) =>
  page.getByRole("combobox", { name: new RegExp("^" + name) });
const rowNames = (page) => page.locator("[data-profile-name]");
const profileUrl = (id, query = "") => `/${query}#/p/wiki-profile?id=${id}`;
const tag = (name, merged = false) => ({ name, merged });

function profile(id, title, tags = [], extra = {}) {
  return {
    id,
    scope_id: STORY,
    title,
    summary: null,
    type_codes: ["character"],
    types: TYPES,
    archived: false,
    shared: false,
    updated_utc_ms: 0,
    redirected_from: null,
    sections: [],
    suggestions: [],
    aliases: [],
    other_names: [],
    tags,
    ...extra,
  };
}

const relatedTo = (id, title) => ({
  code: "status",
  name: "Tình trạng",
  parent_code: null,
  hidden: false,
  on_page: true,
  collapsed: false,
  position: 0,
  fields: [
    {
      name: "Người",
      code: "who",
      kind: "ref",
      value: {
        kind: "ref",
        targets: [{ id, title, archived: false, purged: false, types: [] }],
      },
      unit: null,
      hidden: false,
      unreadable: false,
      position: 0,
      updated_utc_ms: 0,
      attribute_id: "who",
    },
  ],
});

const PAIR = [profile(SAU, "Ông Sáu"), profile(HAI, "Hai Đò")];
const TAGGED = [
  profile(SAU, "Ông Sáu", [tag("Bến Gió"), tag("Lái đò", true)]),
  profile(HAI, "Hai Đò", [tag("Bến Giò")]),
  profile(SHARED, "Bến chung", [tag("bến  gió")], {
    scope_id: LIBRARY,
    shared: true,
    type_codes: ["place"],
  }),
];

async function open(page, url, profiles = PAIR, faults = []) {
  await page.addInitScript(
    ({ story, wiki, faults }) => {
      if (!sessionStorage.getItem("lilikan.sample"))
        sessionStorage.setItem(
          "lilikan.sample",
          JSON.stringify({
            stories: [
              {
                story: {
                  story_id: story,
                  title: "Mùa gió chướng",
                  description: null,
                  cover_asset_id: null,
                  created_utc_ms: 0,
                  updated_utc_ms: 0,
                },
                context_id: "00000000-0000-0000-0004-000000000000",
                volumes: [],
              },
            ],
            chapters: [],
            docs: {},
            ops: {},
            diagnostics: [],
            doc_points: {},
            space_point: null,
            wiki,
          }),
        );
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    { story: STORY, wiki: profiles, faults },
  );
  await page.goto(url);
  return sampleIpc(page.evaluate.bind(page));
}

const requests = async (ipc) =>
  (await ipc.calls())
    .filter(({ command }) => command === "wikiProfileTagSet")
    .map(({ req }) => req);
const withoutOp = (list) =>
  list.map(({ profile_id, name, linked }) => ({ profile_id, name, linked }));

async function choose(page, name) {
  await button(tagRow(page), "Thêm tag…").click();
  await page.getByRole("menuitem", { name, exact: true }).click();
}

async function pick(page, filter, option) {
  await filterBox(page, filter).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

test("creates a tag, offers it to the next profile and filters by it after a reload", async ({
  page,
}) => {
  // Ca 1.
  const ipc = await open(page, profileUrl(SAU));
  await expect(tagRow(page)).toContainText("Thêm tag…");
  await expect(chips(page)).toHaveCount(0);
  await choose(page, "Tạo tag mới…");
  const dialog = page.getByRole("dialog", { name: "Tạo tag cho «Ông Sáu»" });
  await expect(dialog.getByRole("textbox", { name: "Tên tag" })).toBeFocused();
  await page.keyboard.type("Bến Gió");
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(chips(page)).toHaveText(/Bến Gió/);
  await expect(button(tagRow(page), "Thêm tag…")).toBeFocused();

  await page.reload();
  await expect(chips(page)).toHaveText(/Bến Gió/);
  await page.goto(profileUrl(HAI));
  await expect(page.getByRole("heading", { name: "Hai Đò" })).toBeVisible();
  await choose(page, "Bến Gió");
  await expect(chips(page)).toHaveText(/Bến Gió/);
  // Tag đã gắn thì không còn trong menu.
  await button(tagRow(page), "Thêm tag…").click();
  await expect(page.getByRole("menuitem")).toHaveText(["Tạo tag mới…"]);
  await page.keyboard.press("Escape");
  expect(withoutOp(await requests(ipc))).toEqual([
    { profile_id: HAI, name: "Bến Gió", linked: true },
  ]);
  await button(page, "Quay lại").click();
  await page.goto("/#/p/wiki");
  await pick(page, "Tag", "Bến Gió");
  await expect(rowNames(page)).toHaveText(["Hai Đò", "Ông Sáu"]);
});

test("reuses the spelling already in the scope", async ({ page }) => {
  // Ca 2 trên màn: lõi quyết định, màn hiện tên lõi trả.
  await open(page, profileUrl(HAI), [
    profile(SAU, "Ông Sáu", [tag("Bến Gió")]),
    profile(HAI, "Hai Đò"),
  ]);
  await choose(page, "Tạo tag mới…");
  await page.keyboard.type("bến  gió");
  await page.keyboard.press("Enter");
  await expect(chips(page)).toHaveText(/^\s*Bến Gió/);
});

test("lists one entry per name, keeping accents apart", async ({ page }) => {
  // Ca 3.
  await open(page, "/#/p/wiki", TAGGED);
  await filterBox(page, "Tag").click();
  const options = page.getByRole("option");
  await expect(options).toHaveCount(4);
  await expect(options).toHaveText([
    /Mọi tag/,
    /bến\s+gió/i,
    /Bến Giò/,
    /Lái đò/,
  ]);
  await options.nth(1).click();
  await expect(rowNames(page)).toHaveText(["Bến chung", "Ông Sáu"]);
  // Tag của hồ sơ đã gộp lọc ra hồ sơ giữ lại (ca 7).
  await pick(page, "Tag", "Lái đò");
  await expect(rowNames(page)).toHaveText(["Ông Sáu"]);
});

test("combines with the other filters and survives a visit to a profile", async ({
  page,
}) => {
  // Ca 4.
  await open(page, "/#/p/wiki", TAGGED);
  await filterBox(page, "Tag").click();
  await page.getByRole("option").nth(1).click();
  await expect(rowNames(page)).toHaveCount(2);
  await pick(page, "Nguồn", "Dùng chung");
  await expect(rowNames(page)).toHaveText(["Bến chung"]);
  await pick(page, "Nguồn", "Mọi nguồn");
  await pick(page, "Loại", "Nhân vật");
  await expect(rowNames(page)).toHaveText(["Ông Sáu"]);
  const search = page.getByRole("textbox", {
    name: "Tìm theo tên hoặc nội dung",
  });
  await search.fill("chung");
  await expect(rowNames(page)).toHaveCount(0);
  await search.fill("sau");
  await page.getByRole("link", { name: /Ông Sáu/ }).click();
  await button(page, "Quay lại").click();
  await expect(rowNames(page)).toHaveText(["Ông Sáu"]);
  await expect(filterBox(page, "Tag")).toContainText(/bến\s+gió/i);
  await expect(search).toHaveValue("sau");
});

test("removing the last use drops the filter, undo brings the tag back", async ({
  page,
}) => {
  // Ca 5, 6.
  const ipc = await open(page, "/#/p/wiki", [
    profile(SAU, "Ông Sáu", [tag("Bến Gió")]),
    profile(HAI, "Hai Đò", [tag("Phe ta")]),
  ]);
  await pick(page, "Tag", "Bến Gió");
  await page.getByRole("link", { name: /Ông Sáu/ }).click();
  await button(tagRow(page), "Bỏ tag Bến Gió").click();
  await expect(toast(page)).toContainText(
    "Đã bỏ tag «Bến Gió» khỏi «Ông Sáu».",
  );
  await expect(chips(page)).toHaveCount(0);
  await expect(tagRow(page).getByText("Tag", { exact: true })).toBeFocused();
  await button(page, "Quay lại").click();
  await expect(rowNames(page)).toHaveText(["Hai Đò", "Ông Sáu"]);
  await expect(filterBox(page, "Tag")).toContainText("Mọi tag");
  await button(toast(page), "Hoàn tác").click();
  await filterBox(page, "Tag").click();
  await expect(page.getByRole("option")).toHaveText([
    /Mọi tag/,
    /Bến Gió/,
    /Phe ta/,
  ]);
  await page.keyboard.press("Escape");
  // Bộ lọc đã về «Mọi tag» thì tag trở lại không kéo bộ lọc theo.
  await expect(rowNames(page)).toHaveCount(2);
  const sent = await requests(ipc);
  expect(withoutOp(sent)).toEqual([
    { profile_id: SAU, name: "Bến Gió", linked: false },
    { profile_id: SAU, name: "Bến Gió", linked: true },
  ]);
  expect(sent[0].op_id).not.toBe(sent[1].op_id);
});

test("has no tag filter until some profile carries a tag", async ({ page }) => {
  await open(page, "/#/p/wiki");
  await expect(rowNames(page)).toHaveCount(2);
  await expect(filterBox(page, "Nguồn")).toBeVisible();
  await expect(filterBox(page, "Tag")).toHaveCount(0);
});

test("a list cut short by an error keeps the tag chosen on a profile", async ({
  page,
}) => {
  // Hồ sơ mang tag nằm ở lô thứ hai, lô đó lỗi lần đầu.
  const fillers = Array.from({ length: 500 }, (_, i) =>
    profile(uuid(1000 + i), `Người ${i}`, [tag("Phe ta")]),
  );
  await open(
    page,
    profileUrl(SAU),
    [...fillers, profile(SAU, "Ông Sáu", [tag("Bến Gió")])],
    [{ command: "wikiProfileList", callNumber: 3, code: "db.busy" }],
  );
  await button(tagRow(page), "Bến Gió").click();
  await expect(page.getByText("500 hồ sơ", { exact: true })).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(filterBox(page, "Tag")).toContainText("Bến Gió");
  await expect(rowNames(page)).toHaveText(["Ông Sáu"]);
});

test("dims tags of merged profiles and opens the list from a tag", async ({
  page,
}) => {
  // Ca 7: tag của hồ sơ đã gộp không có nút bỏ.
  await open(page, "/#/p/wiki", TAGGED);
  await page
    .getByRole("textbox", { name: "Tìm theo tên hoặc nội dung" })
    .fill("sáu");
  await page.getByRole("link", { name: /Ông Sáu/ }).click();
  const merged = chips(page).filter({ hasText: "Lái đò" });
  await expect(merged).toContainText("từ hồ sơ đã gộp");
  await expect(button(merged, "Bỏ tag Lái đò")).toHaveCount(0);
  await expect(button(tagRow(page), "Bỏ tag Bến Gió")).toBeEnabled();
  const color = (item) => item.evaluate((node) => getComputedStyle(node).color);
  expect(await color(merged)).not.toBe(
    await color(chips(page).filter({ hasText: "Bến Gió" })),
  );
  await button(tagRow(page), "Bến Gió").click();
  await expect(page).toHaveURL(/#\/library\?tab=wiki$/);
  await expect(rowNames(page)).toHaveText(["Bến chung", "Ông Sáu"]);
  await expect(
    page.getByRole("textbox", { name: "Tìm theo tên hoặc nội dung" }),
  ).toHaveValue("");
});

test("an archived profile shows its tags without any control", async ({
  page,
}) => {
  // Ca 8.
  await open(page, profileUrl(SAU), [
    profile(SAU, "Ông Sáu", [tag("Bến Gió")], { archived: true }),
    profile(HAI, "Hai Đò", [tag("Phe ta")]),
  ]);
  await expect(chips(page)).toHaveText(["Bến Gió"]);
  await expect(tagRow(page).getByRole("button")).toHaveCount(0);
  await page.goto("/#/p/wiki");
  await filterBox(page, "Tag").click();
  await expect(page.getByRole("option")).toHaveText([/Mọi tag/, /Phe ta/]);
});

test("a rejected name is reported at the field and stays", async ({ page }) => {
  // Ca 9.
  const ipc = await open(page, profileUrl(SAU), PAIR, [
    { command: "wikiProfileTagSet", callNumber: 1, code: "input.invalid" },
  ]);
  await choose(page, "Tạo tag mới…");
  const dialog = page.getByRole("dialog");
  const field = dialog.getByRole("textbox", { name: "Tên tag" });
  await field.fill("   ");
  await page.keyboard.press("Enter");
  await expect(field).toHaveAccessibleDescription("Nhập ít nhất một chữ.");
  await field.fill("Bến\tGió");
  await button(dialog, "Tạo tag").click();
  await expect(field).toHaveAccessibleDescription(/ký tự không dùng được/);
  await expect(field).toHaveValue("Bến\tGió");
  expect(await requests(ipc)).toHaveLength(0);
  // Lõi từ chối thì chữ cũng còn nguyên.
  await field.fill("Bến Gió");
  await page.keyboard.press("Enter");
  await expect(field).toHaveAccessibleDescription(/chưa hợp lệ/);
  await expect(field).toHaveValue("Bến Gió");
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(chips(page)).toHaveText(/Bến Gió/);
});

for (const [query, reason] of [
  [
    "?vault=read-only",
    "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
  ],
  ["?wiki=off", "Tính năng này đang tắt ở đây."],
])
  test(`keeps reading but blocks writing with ${query}`, async ({ page }) => {
    // Ca 10.
    await open(page, profileUrl(SAU, query), TAGGED);
    const add = button(tagRow(page), "Thêm tag…");
    const remove = button(tagRow(page), "Bỏ tag Bến Gió");
    await expect(add).toBeDisabled();
    await expect(remove).toBeDisabled();
    await expect(remove).toHaveAttribute("title", reason);
    await expect(tagRow(page).getByTitle(reason).first()).toBeVisible();
    await button(tagRow(page), "Bến Gió").click();
    await expect(rowNames(page)).toHaveText(["Bến chung", "Ông Sáu"]);
  });

test("a lost answer is resent as the same request", async ({ page }) => {
  // Ca 11 ở phía màn: cùng `op_id`, một viên tag.
  const ipc = await open(page, profileUrl(SAU), PAIR, [
    { command: "wikiProfileTagSet", callNumber: 1, code: "op.timeout" },
  ]);
  await choose(page, "Tạo tag mới…");
  await page.keyboard.type("Bến Gió");
  await page.keyboard.press("Enter");
  const dialog = page.getByRole("dialog");
  await expect(
    dialog.getByRole("textbox", { name: "Tên tag" }),
  ).toHaveAccessibleDescription(/./);
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(chips(page)).toHaveCount(1);
  const [first, second] = await requests(ipc);
  expect(second).toEqual(first);
});

test("an unanswered request is not reused for another profile", async ({
  page,
}) => {
  const ipc = await open(
    page,
    profileUrl(SAU),
    [
      profile(SAU, "Ông Sáu", [], { sections: [relatedTo(HAI, "Hai Đò")] }),
      profile(HAI, "Hai Đò"),
    ],
    [{ command: "wikiProfileTagSet", callNumber: 1, code: "op.timeout" }],
  );
  const dialog = page.getByRole("dialog");
  const create = async () => {
    await choose(page, "Tạo tag mới…");
    await page.keyboard.type("Bến Gió");
    await page.keyboard.press("Enter");
  };
  await create();
  await expect(
    dialog.getByRole("textbox", { name: "Tên tag" }),
  ).toHaveAccessibleDescription(/./);
  await button(dialog, "Hủy").click();
  // Đi theo liên kết trong hồ sơ thì màn không dựng lại.
  await page.getByRole("link", { name: "Hai Đò" }).click();
  await expect(page.getByRole("heading", { name: "Hai Đò" })).toBeVisible();
  await create();
  await expect(dialog).toBeHidden();
  const [first, second] = await requests(ipc);
  expect([first.profile_id, second.profile_id]).toEqual([SAU, HAI]);
  expect(second.op_id).not.toBe(first.op_id);
});

test("Enter while composing does not send", async ({ page }) => {
  // Ca 12.
  const ipc = await open(page, profileUrl(SAU));
  await choose(page, "Tạo tag mới…");
  const field = page
    .getByRole("dialog")
    .getByRole("textbox", { name: "Tên tag" });
  await field.fill("Bến Gió");
  await field.evaluate((node) => {
    const enter = { key: "Enter", bubbles: true, cancelable: true };
    node.dispatchEvent(
      new KeyboardEvent("keydown", { ...enter, isComposing: true }),
    );
    node.dispatchEvent(
      new KeyboardEvent("keydown", { ...enter, keyCode: 229 }),
    );
  });
  await expect(page.getByRole("dialog")).toBeVisible();
  expect(await requests(ipc)).toHaveLength(0);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toBeHidden();
  expect(await requests(ipc)).toHaveLength(1);
});

test("filters 5,000 profiles with 100 tags quickly", () => {
  // Ca 13: mỗi hồ sơ 20 tag.
  const names = Array.from({ length: 100 }, (_, i) => `Phe Bến  Gió ${i}`);
  const rows = Array.from({ length: 5000 }, (_, i) => ({
    ...profile(uuid(i), `Hồ sơ ${i}`),
    types: ["character"],
    summary: "",
    source: { kind: "story", title: "" },
    tags: Array.from({ length: 20 }, (_, j) => names[(i + j) % 100]),
  }));
  const plain = { query: "", type: "", source: "", tag: "" };
  const time = (run) => {
    const started = performance.now();
    run();
    return performance.now() - started;
  };
  const best = (run) => Math.min(...Array.from({ length: 5 }, () => time(run)));
  const options = tagOptions(rows);
  expect(options).toHaveLength(100);
  const [{ value }] = options;
  expect(filterRows(rows, { ...plain, tag: value })).toHaveLength(1000);
  expect(best(() => tagOptions(rows))).toBeLessThan(50);
  expect(best(() => filterRows(rows, { ...plain, tag: value }))).toBeLessThan(
    50,
  );
});

for (const width of [1100, 1440])
  test(
    `twenty long tags stay inside the page at ${width}px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      const many = Array.from({ length: 19 }, (_, i) =>
        tag(`Phe bến sông ${i}`),
      );
      await open(page, profileUrl(SAU), [
        profile(SAU, "Ông Sáu", [...many, tag("Rất".repeat(120))]),
      ]);
      await expect(chips(page)).toHaveCount(20);
      const box = await tagRow(page).boundingBox();
      for (const chip of await chips(page).all()) {
        const inner = await chip.boundingBox();
        expect(inner.x).toBeGreaterThanOrEqual(box.x);
        expect(inner.x + inner.width).toBeLessThanOrEqual(
          box.x + box.width + 1,
        );
      }
      const header = await page.locator("header.bar").boundingBox();
      expect(box.y).toBeGreaterThanOrEqual(header.y + header.height);
      expect(
        await page.evaluate(
          () =>
            document.documentElement.scrollWidth -
            document.documentElement.clientWidth,
        ),
      ).toBe(0);
    },
  );

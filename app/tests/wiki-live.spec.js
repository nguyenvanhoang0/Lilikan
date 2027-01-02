// nhóm: wiki-browse
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Danh sách nằm trong tab của Thư viện (phiếu P-F97): lượt đọc đầu tiên đếm cho số trên tab, danh sách bắt đầu từ lượt 2.
// Quay lại từ một hồ sơ thì danh sách đọc trước, số đếm đọc sau.
const list = "wikiProfileList",
  get = "wikiProfileGet";
const button = (p, name) => p.getByRole("button", { name, exact: true });
const search = (p) =>
  p.getByRole("textbox", { name: "Tìm theo tên hoặc nội dung" });
const rows = (p) => p.locator("[data-profile-id]");
const listReads = async (ipc) =>
  (await ipc.calls()).filter((c) => c.command === list && c.req.limit !== 1);
const profile = (id) => "/#/p/wiki-profile?id=" + id;
const id = (i) => "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
const entry = (i, title) => ({
  id: id(i),
  scope_id: id(10),
  title,
  summary: "Tóm tắt riêng",
  type_codes: ["character"],
  types: [
    { code: "character", name: "Nhân vật", hidden: false, builtin: true },
  ],
  archived: false,
  shared: false,
  aliases: [],
  other_names: [],
  tags: [],
  updated_utc_ms: 0,
  redirected_from: null,
  sections: [],
  suggestions: [],
});
function fixture() {
  const hanh = entry(21, "Hạnh");
  hanh.other_names = [
    { text: "Hạt", merged: false },
    { text: "Tên cũ", merged: true },
  ];
  const field = (name, value, extra = {}) => ({
    name,
    code: name,
    value,
    kind: value?.kind ?? null,
    unit: null,
    hidden: false,
    unreadable: false,
    position: 0,
    updated_utc_ms: 0,
    attribute_id: name,
    ...extra,
  });
  const section = (code, name, fields, extra = {}) => ({
    code,
    name,
    fields,
    parent_code: null,
    hidden: false,
    on_page: true,
    collapsed: false,
    position: 0,
    ...extra,
  });
  hanh.sections = [
    section(
      "status",
      "Mục ẩn",
      [field("Che", { kind: "text", text: "Ẩn mục" })],
      { hidden: true },
    ),
    section(
      "child",
      "Chi tiết",
      [
        field("Chữ", { kind: "text", text: "Bến Gió" }),
        field("Cao", { kind: "number", number: 175 }, { unit: "cm" }),
        field("Sinh", { kind: "date", date: "1/2/2000" }),
        field("Màu", { kind: "option", id: id(3), hidden: true, name: "Xanh" }),
        field("Hỏng", null, { unreadable: true }),
        field("Che", { kind: "text", text: "Ẩn trường" }, { hidden: true }),
        field("Người", {
          kind: "ref",
          targets: [
            {
              id: id(22),
              title: "Ông Sáu",
              archived: true,
              purged: false,
              types: [],
            },
            {
              id: id(23),
              title: null,
              archived: false,
              purged: true,
              types: [],
            },
            {
              id: id(24),
              title: "",
              archived: false,
              purged: false,
              types: [],
            },
          ],
        }),
      ],
      { parent_code: "status" },
    ),
    section(
      "custom",
      "Ngoài trang",
      [field("Còn", { kind: "text", text: "Còn đọc" })],
      { on_page: false },
    ),
  ];
  const kept = { ...entry(22, "Ông Sáu"), archived: true, shared: true };
  return [
    hanh,
    kept,
    { ...kept, redirected_from: { id: id(25), title: null } },
  ];
}
async function open(
  page,
  { url = "/#/p/wiki", profiles = fixture(), count = 0, faults = [] } = {},
) {
  await page.addInitScript(
    ({ profiles, count, faults }) => {
      const storyId = (i) =>
        "00000000-0000-0000-0001-" + String(i % 500).padStart(12, "0");
      const wiki = count
        ? Array.from({ length: count }, (_, i) => ({
            ...profiles[0],
            id: "00000000-0000-0000-0002-" + String(i).padStart(12, "0"),
            scope_id: storyId(i),
            title: "Tên " + i,
            sections: [],
            other_names: [],
          }))
        : profiles;
      sessionStorage.setItem(
        "lilikan.sample",
        JSON.stringify({
          stories: count
            ? Array.from({ length: 500 }, (_, i) => ({
                story: {
                  story_id: storyId(i),
                  title: "Truyện " + i,
                  description: null,
                  cover_asset_id: null,
                  created_utc_ms: 0,
                  updated_utc_ms: 0,
                },
                context_id: "ctx-" + i,
                volumes: [],
              }))
            : [
                {
                  story: {
                    story_id: profiles[0]?.scope_id,
                    title: "Mùa gió chướng",
                    description: null,
                    cover_asset_id: null,
                    created_utc_ms: 0,
                    updated_utc_ms: 0,
                  },
                  context_id: "ctx",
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
    { profiles, count, faults },
  );
  await page.goto(url);
  return sampleIpc(page.evaluate.bind(page));
}
test("reads aliases, restores focus during refresh and reloads a direct link", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [{ command: list, callNumber: 3, hold: true }],
  });
  await search(page).fill("hat");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("Mùa gió chướng");
  await expect(button(page, "+ Tạo hồ sơ")).toBeEnabled();
  const before = await rows(page).boundingBox();
  expect(
    await rows(page).evaluate((el) => getComputedStyle(el).columnGap),
  ).toBe("12px");
  expect(before.height).toBeGreaterThanOrEqual(44);
  await rows(page).click();
  await expect(page.getByText("Tóm tắt riêng")).toBeVisible();
  await button(page, "Quay lại").click();
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await expect(rows(page)).toBeFocused();
  expect((await rows(page).boundingBox()).y).toBeCloseTo(before.y, 0);
  await ipc.release(list, 3);
  await rows(page).click();
  await page.waitForURL("**/wiki-profile?id=*");
  await page.reload();
  await expect(page.getByText("Tóm tắt riêng")).toBeVisible();
});
for (const value of [
  "Bến Gió",
  "175 cm",
  "1/2/2000",
  "Xanh",
  "Không đọc được giá trị này",
  "Tên cũ (đã gộp)",
  "Còn đọc",
]) {
  test("shows " + value, async ({ page }) => {
    await open(page, { url: profile(id(21)) });
    await expect(page.locator("dd").filter({ hasText: value })).toHaveCount(1);
  });
}
test("shows visible children, resolved references and archived targets at 840px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 840, height: 650 });
  await open(page, { url: profile(id(21)) });
  const group = page.getByRole("region", { name: "Tình trạng" });
  await expect(group).toContainText("Chi tiết");
  await expect(page.getByText(/Mục ẩn|Ẩn trường|Ẩn mục/)).toHaveCount(0);
  await expect(page.getByRole("region", { name: "Mục khác" })).toContainText(
    "Còn đọc",
  );
  await expect(page.getByText("Hồ sơ đã xóa", { exact: true })).toHaveCount(2);
  await expect(page.getByRole("link", { name: /Hồ sơ đã xóa/ })).toHaveCount(0);
  await expect(button(page, "Lệnh của hồ sơ")).toHaveCount(1);
  await expect(page.getByRole("group", { name: "Thêm nội dung" })).toHaveCount(
    0,
  );
  expect(await group.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(
    true,
  );
  const label = await group.locator("dt").first().boundingBox();
  const content = await group.locator("dd").first().boundingBox();
  expect(
    await group.evaluate((el) => [
      getComputedStyle(el).padding,
      getComputedStyle(el).borderRadius,
    ]),
  ).toEqual(["12px 16px", "8px"]);
  expect(label.width).toBeCloseTo(216, 0);
  expect(content.x - label.x - label.width).toBeCloseTo(12, 0);
  await group.getByRole("link", { name: /Ông Sáu/ }).click();
  await expect(page.getByText("Đang ở Lưu trữ", { exact: true })).toBeVisible();
});
test("redirect without old title", async ({ page }) => {
  await open(page, { url: profile(id(25)) });
  await expect(page.getByText("Đã gộp vào Ông Sáu")).toBeVisible();
  await expect(page.getByText(/giờ là một tên/)).toHaveCount(0);
  await page.getByRole("link", { name: "Mở Ông Sáu" }).click();
  await expect(page.locator("h1")).toContainText("Ông Sáu");
});
test("filters only after ten pages", async ({ page }) => {
  const ipc = await open(page, {
    count: 5000,
    faults: [{ command: list, callNumber: 11, hold: true }],
  });
  await expect
    .poll(() => ipc.held())
    .toEqual([{ command: list, callNumber: 11 }]);
  await expect(search(page)).toHaveCount(0);
  await expect(page.getByText("Đang đọc hồ sơ…")).toBeVisible();
  await ipc.release(list, 11);
  await expect(page.getByText("5000 hồ sơ", { exact: true })).toBeVisible();
  await search(page).fill("Tên 4999");
  await expect(rows(page)).toHaveCount(1);
  const calls = await listReads(ipc);
  expect(calls).toHaveLength(10);
  expect(calls.every((c) => c.req.limit === 500)).toBe(true);
});
test("keeps page one on error and retries", async ({ page }) => {
  await open(page, {
    count: 501,
    faults: [{ command: list, callNumber: 3, code: "db.busy" }],
  });
  await expect(page.getByText("500 hồ sơ", { exact: true })).toBeVisible();
  await button(page, "Thử lại").click();
  await expect(page.getByText("501 hồ sơ", { exact: true })).toBeVisible();
});
test("empty vault invites the first profile", async ({ page }) => {
  await open(page, { profiles: [] });
  await expect(page.getByText("Chưa có hồ sơ nào.")).toBeVisible();
  await button(page, "+ Tạo hồ sơ").click();
  await expect(page).toHaveURL(/#\/p\/wiki-new$/);
});
test("retries a profile read in a read-only vault", async ({ page }) => {
  await open(page, {
    url: "/?vault=read-only#/p/wiki-profile?id=" + id(21),
    faults: [{ command: get, code: "db.busy", callNumber: 1 }],
  });
  await button(page, "Thử lại").click();
  await expect(page.getByText(/Kho đang mở chỉ đọc/).first()).toBeVisible();
  await expect(page.getByText("Tóm tắt riêng")).toBeVisible();
});
for (const change of [false, true])
  test(
    "drops delayed page after " + (change ? "changing vault" : "leaving"),
    async ({ page }) => {
      // Mở kho khác thì về Thư viện, số trên tab lại đọc trước danh sách.
      const second = change ? 4 : 3;
      const ipc = await open(page, {
        url: "/?backup-generations=3#/p/wiki",
        count: 501,
        faults: [
          { command: list, callNumber: 2, hold: true },
          { command: list, callNumber: second, hold: true },
        ],
      });
      await expect.poll(() => ipc.held()).toHaveLength(1);
      await page.evaluate(() => (location.hash = "#/settings/data"));
      await expect(button(page, "Phục hồi toàn Thư viện…")).toBeVisible();
      if (change) {
        await button(page, "Phục hồi toàn Thư viện…").click();
        for (const name of ["Tiếp", "Phục hồi", "Mở kho mới"])
          await button(page.getByRole("dialog"), name).click();
        await expect(
          page.getByRole("heading", { name: "Thư viện", exact: true }),
        ).toBeVisible();
        expect(
          (await ipc.calls()).filter(
            (c) => c.command === "vaultOpen" && c.done,
          ),
        ).toHaveLength(2);
      }
      await ipc.release(list, 2);
      // Kho mới không có bản thảo nên Thư viện tự mở tab Wiki.
      if (!change) await page.evaluate(() => (location.hash = "#/p/wiki"));
      await expect
        .poll(() => ipc.held())
        .toEqual([{ command: list, callNumber: second }]);
      await expect(rows(page)).toHaveCount(0);
      await ipc.release(list, second);
      await expect(page.getByText("501 hồ sơ", { exact: true })).toBeVisible();
    },
  );

// Nghiệm thu P-B47: không dùng thời gian chờ giả ở ca đo.
test("times the first filter on 500 stories", async ({ page }, info) => {
  const ipc = await open(page, { count: 5000 });
  await expect(search(page)).toBeVisible();
  const elapsed = await page.evaluate(() => performance.now());
  await search(page).fill("Tên 4999");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("Truyện 499");
  expect(await listReads(ipc)).toHaveLength(10);
  info.annotations.push({
    type: "filter-ms",
    description: String(Math.round(elapsed)),
  });
});
test("unknown profile has a way back", async ({ page }) => {
  await open(page, { url: profile(id(999)) });
  await expect(page.getByText("Không tìm thấy hồ sơ này.")).toBeVisible();
  await expect(button(page, "Quay lại")).toBeEnabled();
});

// Mở trong tab Thư viện thật để kiểm cả đường về qua vỏ.
test("returns to the selected Library tab and the same row", async ({
  page,
}) => {
  await page.goto("/#/library");
  await page.getByRole("tab", { name: /^Wiki/ }).click();
  const row = rows(page).filter({ hasText: /^\s*Hạnh/ });
  await row.click();
  await expect(
    page.getByRole("heading", { name: "Hạnh", exact: true }),
  ).toBeVisible();
  await button(page, "Quay lại").click();
  await expect(page.getByRole("tab", { name: /^Wiki/ })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(row).toBeFocused();
});

for (const changeVault of [true, false]) {
  test(
    "resets the remembered tab when " +
      (changeVault ? "the vault changes" : "the tab disappears"),
    async ({ page }) => {
      await page.goto("/?backup-generations=3#/library");
      const tab = page.getByRole("tab", { name: /^Wiki/ });
      const settings = () =>
        page.getByRole("link", { name: "Cài đặt", exact: true }).click();
      const library = () =>
        page.getByRole("link", { name: "Thư viện", exact: true }).click();
      await tab.click();
      await settings();
      await library();
      await expect(tab).toHaveAttribute("aria-selected", "true");
      await settings();
      if (changeVault) {
        await page.getByRole("button", { name: /^Dữ liệu/ }).click();
        await button(page, "Phục hồi toàn Thư viện…").click();
        for (const name of ["Tiếp", "Phục hồi", "Mở kho mới"])
          await button(page.getByRole("dialog"), name).click();
      } else {
        // Thay ID đã đăng ký trong trang thử để tab đã nhớ không còn khi vỏ dựng lại Thư viện.
        await page.evaluate(async () => {
          const { findFeatureView } =
            await import("/src/lib/shell/registry.ts");
          findFeatureView("wiki").id = "probe-replacement";
        });
        await library();
        await expect(tab).toHaveAttribute("id", /-tab-probe-replacement$/);
      }
      await expect(
        page.getByRole("tab", { name: /^Bản thảo/ }),
      ).toHaveAttribute("aria-selected", "true");
    },
  );
}

// Hàng của danh sách cũng mang tóm tắt này: chờ tiêu đề trang hồ sơ rồi mới tìm, và chỉ tìm trong trang đó.
async function profileShown(page, title) {
  await expect(
    page.getByRole("heading", { level: 1, name: title, exact: true }),
  ).toBeVisible();
  await expect(
    page.getByRole("region", { name: "Tổng quan" }).getByText("Tóm tắt riêng"),
  ).toBeVisible();
}

// B1: 500 hồ sơ trong bộ lọc, chỉ 24 hàng của trang giao diện được dựng.
test("B1 restores a partial list and its retry until the refresh succeeds", async ({
  page,
}) => {
  const ipc = await open(page, {
    count: 501,
    faults: [
      { command: list, callNumber: 3, code: "db.busy" },
      { command: list, callNumber: 4, hold: true },
    ],
  });
  const retry = button(page, "Thử lại");
  await expect(retry).toBeVisible();
  const first = rows(page).first();
  const opened = await first.getAttribute("data-profile-id");
  const top = (await first.boundingBox()).y;
  const title = await first.locator("[data-profile-name]").innerText();
  await first.click();
  await profileShown(page, title);
  await button(page, "Quay lại").click();
  await expect
    .poll(() => ipc.held())
    .toEqual([{ command: list, callNumber: 4 }]);
  await expect(page.getByText("500 hồ sơ", { exact: true })).toBeVisible();
  await expect(rows(page)).toHaveCount(24);
  await expect(retry).toBeVisible();
  await expect(page.getByText("Đang đọc hồ sơ…")).toHaveCount(0);
  await expect(first).toHaveAttribute("data-profile-id", opened);
  await expect(first).toBeFocused();
  expect((await first.boundingBox()).y).toBeCloseTo(top, 0);
  await ipc.release(list, 4);
  await expect(page.getByText("501 hồ sơ", { exact: true })).toBeVisible();
  await expect(retry).toHaveCount(0);
  await expect(first).toHaveAttribute("data-profile-id", opened);
  await expect(first).toBeFocused();
});

test("B1 retains a complete list after a partial refresh fails", async ({
  page,
}) => {
  const ipc = await open(page, { count: 501 });
  await expect(page.getByText("501 hồ sơ", { exact: true })).toBeVisible();
  // Lần đọc lại hỏng ở trang hai; số trên tab đọc xen vào nên không đếm theo lượt.
  const { after } = (await listReads(ipc)).at(-1).req;
  await page.evaluate((fault) => window.lilikanSample.faults.push(fault), {
    command: list,
    match: { after },
    code: "db.busy",
  });
  const first = rows(page).first();
  const title = await first.locator("[data-profile-name]").innerText();
  await first.click();
  await profileShown(page, title);
  await button(page, "Quay lại").click();
  await expect(button(page, "Thử lại")).toBeVisible();
  await expect(page.getByText("501 hồ sơ", { exact: true })).toBeVisible();
  await expect(rows(page).first()).toBeFocused();
});

test("B1 switching vaults clears the partial list and retry", async ({
  page,
}) => {
  const ipc = await open(page, {
    url: "/?backup-generations=3#/p/wiki",
    count: 501,
    faults: [
      { command: list, callNumber: 3, code: "db.busy" },
      // Lượt 4 là số trên tab của kho mới.
      { command: list, callNumber: 5, hold: true },
    ],
  });
  await expect(button(page, "Thử lại")).toBeVisible();
  await expect(page.getByText("500 hồ sơ", { exact: true })).toBeVisible();
  await page.evaluate(() => (location.hash = "#/settings/data"));
  await button(page, "Phục hồi toàn Thư viện…").click();
  for (const name of ["Tiếp", "Phục hồi", "Mở kho mới"])
    await button(page.getByRole("dialog"), name).click();
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  await expect
    .poll(() => ipc.held())
    .toEqual([{ command: list, callNumber: 5 }]);
  await expect(rows(page)).toHaveCount(0);
  await expect(button(page, "Thử lại")).toHaveCount(0);
  await expect(page.getByText("Đang đọc hồ sơ…")).toBeVisible();
  await ipc.release(list, 5);
  await expect(page.getByText("501 hồ sơ", { exact: true })).toBeVisible();
});
